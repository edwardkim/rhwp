//! 원본이 쓴 네임스페이스 접두어를 저장본이 쓰는 접두어로 맞춘다.
//!
//! 번호·글머리표의 `paraHead`, `memoProperties`, 문서 설정, 필드 매개변수, 글맵시는 읽을 때
//! 원문 XML을 보관했다가 저장할 때 그대로 끼워 넣는다. 저장본 루트는 [`SAVED_NAMESPACES`]만
//! 선언하므로, 원본이 `ns0:`처럼 다른 접두어를 쓰면 끼워 넣은 이름이 선언을 잃는다.
//! 읽기 전에 문서 전체를 저장본의 접두어로 바꾸면 조각을 자르고 읽는 코드가 접두어를
//! 신경 쓰지 않아도 된다.

use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap, HashSet};

use quick_xml::escape::{escape, partial_escape, unescape};
use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;

use crate::serializer::hwpx::header::SAVED_NAMESPACES;

/// 원문 그대로 보관하는 요소의 이름. 저장본 루트에 없는 네임스페이스는 여기에 선언을 붙인다.
/// 번호·글머리표와 `head`는 자식들을 이름과 상관없이 보관한다.
const RAW_ELEMENTS: [&str; 3] = ["memoProperties", "parameters", "textart"];
const RAW_PARENTS: [&str; 2] = ["numbering", "bullet"];

/// `xsi:type`처럼 값에 이름을 적는 속성의 네임스페이스.
const XSI: &str = "http://www.w3.org/2001/XMLSchema-instance";

/// 저장본 루트가 `uri`를 선언하는 접두어. 2024판 OWPML의 주소는 저장본이 쓰는 2011판으로 본다.
fn saved_prefix(uri: &str) -> Option<&'static str> {
    let part_2024 = uri.strip_prefix("http://www.owpml.org/owpml/2024/");
    SAVED_NAMESPACES
        .iter()
        .find(|(_, saved)| {
            *saved == uri
                || part_2024.is_some_and(|part| {
                    saved.strip_prefix("http://www.hancom.co.kr/hwpml/2011/") == Some(part)
                })
        })
        .and_then(|(name, _)| declared_prefix(name))
}

fn is_saved_prefix(prefix: &str) -> bool {
    SAVED_NAMESPACES
        .iter()
        .any(|(name, _)| declared_prefix(name) == Some(prefix))
}

/// `xmlns`·`xmlns:p` 속성이 선언하는 접두어.
fn declared_prefix(attr_name: &str) -> Option<&str> {
    match attr_name {
        "xmlns" => Some(""),
        _ => attr_name.strip_prefix("xmlns:"),
    }
}

/// 문서의 이름을 저장본의 접두어로 바꾼다. 바꿀 이름도 보탤 선언도 없으면 원문
/// 그대로다. 태그나 속성이 깨졌거나 뜻을 정할 수 없는 접두어가 있으면 문서를 고치지 않는다. 바꾼
/// 문서에는 주석과 처리 명령이 없다.
pub(super) fn canonicalize_prefixes(xml: &str) -> Cow<'_, str> {
    if uses_saved_prefixes(xml) {
        return Cow::Borrowed(xml);
    }
    Canonicalizer::default()
        .run(xml)
        .map_or(Cow::Borrowed(xml), Cow::Owned)
}

/// 루트에서만 저장본과 같은 접두어를 선언한 문서인지. 한글이 저장한 문서가 이렇다.
fn uses_saved_prefixes(xml: &str) -> bool {
    let mut reader = Reader::from_str(xml);
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                let same = e.attributes().flatten().all(|attr| {
                    declared_prefix(attr.key.as_ref()).is_none_or(|prefix| {
                        saved_prefix(&super::utils::attr_str(&attr)) == Some(prefix)
                    })
                });
                let end = reader.buffer_position() as usize;
                return same && xml.get(end..).is_some_and(|rest| !rest.contains("xmlns"));
            }
            Ok(Event::Eof) | Err(_) => return true,
            _ => {}
        }
    }
}

struct Element {
    /// 이 요소가 선언한 원본 접두어.
    declared: Vec<String>,
    /// 저장본에서 쓸 요소 이름의 접두어.
    prefix: String,
    /// 자식들을 원문으로 보관하는 요소인지.
    is_raw_parent: bool,
}

/// 원문으로 보관하는 요소 가운데 지금 열려 있는 가장 바깥 것.
struct RawElement {
    depth: usize,
    /// 출력에서 요소 이름이 끝나는 자리.
    name_end: usize,
    /// 이 요소 안에서 쓴, 저장본 루트에 없는 접두어와 주소.
    extra: BTreeMap<String, String>,
}

#[derive(Default)]
struct Canonicalizer {
    /// 원본 접두어마다 선언한 주소와 요소 깊이. 안쪽 선언이 뒤에 온다.
    scope: HashMap<String, Vec<(String, usize)>>,
    open: Vec<Element>,
    raw: Option<RawElement>,
    /// 원문 조각에서 태그와 태그 사이의 글자. 참조와 CDATA로 나뉘어 있어도 하나로 모은다.
    text: String,
    /// 저장본 루트에 없는 주소에 문서 전체에서 하나씩 정한 접두어.
    extra: BTreeMap<String, String>,
    taken: HashSet<String>,
    changed: bool,
    out: String,
}

impl Canonicalizer {
    /// 바꾼 문서. 바꿀 것이 없거나 바꿀 수 없으면 `None`이다.
    fn run(mut self, xml: &str) -> Option<String> {
        let xml = xml.strip_prefix('\u{feff}').unwrap_or(xml);
        self.out.reserve(xml.len());
        let mut reader = Reader::from_str(xml);
        let mut root_name_end = None;
        loop {
            let begin = reader.buffer_position() as usize;
            let event = reader.read_event().ok()?;
            let source = xml.get(begin..reader.buffer_position() as usize)?;
            if self.open.is_empty() && root_name_end.is_some() {
                // 루트가 둘이면 올바른 XML이 아니다.
                if matches!(event, Event::Start(_) | Event::Empty(_)) {
                    return None;
                }
            }
            if matches!(event, Event::Start(_) | Event::Empty(_) | Event::End(_)) {
                self.check_value(&self.text)?;
                self.text.clear();
            }
            match &event {
                Event::Start(e) => {
                    let name_end = self.start(e, source)?;
                    root_name_end.get_or_insert(name_end);
                }
                Event::Empty(e) => {
                    let name_end = self.start(e, source)?;
                    root_name_end.get_or_insert(name_end);
                    self.close()?;
                }
                Event::End(e) => {
                    let name = e.name();
                    let (_, local) = split_name(name.as_ref())?;
                    let tail = source.strip_prefix("</")?.strip_prefix(name.as_ref())?;
                    let prefix = self.open.last()?.prefix.clone();
                    self.out.push_str("</");
                    self.push_name(&prefix, local);
                    self.out.push_str(tail);
                    self.close()?;
                }
                Event::DocType(_) => return None,
                // 주석, 처리 명령, CDATA에 적힌 태그를 요소로 잘못 찾지 않게 한다.
                Event::Comment(_) | Event::PI(_) => {}
                Event::CData(_) => {
                    let text = source.strip_prefix("<![CDATA[")?.strip_suffix("]]>")?;
                    self.push_text(text);
                    self.out.push_str(&partial_escape(text));
                }
                Event::Text(_) | Event::GeneralRef(_) => {
                    self.push_text(&unescape(source).ok()?);
                    self.out.push_str(source);
                }
                Event::Eof => break,
                _ => self.out.push_str(source),
            }
        }
        if !self.open.is_empty() || !self.changed {
            return None;
        }
        let mut declarations = String::new();
        for (name, uri) in SAVED_NAMESPACES {
            push_declaration(&mut declarations, declared_prefix(name)?, uri);
        }
        for (uri, prefix) in &self.extra {
            push_declaration(&mut declarations, prefix, uri);
        }
        self.out.insert_str(root_name_end?, &declarations);
        Some(self.out)
    }

    /// 여는 태그를 쓰고 출력에서 요소 이름이 끝나는 자리를 돌려준다.
    fn start(&mut self, e: &BytesStart<'_>, source: &str) -> Option<usize> {
        let name = e.name();
        let (source_prefix, local) = split_name(name.as_ref())?;
        let attributes = scan_attributes(source.strip_prefix('<')?.strip_prefix(name.as_ref())?)?;
        // 따로 훑은 결과가 읽기와 같을 때만 믿는다. 겹치거나 깨진 속성도 여기서 걸린다.
        let mut keys = attributes.iter().map(|attr| attr.name);
        for attr in e.attributes() {
            if keys.next()? != attr.ok()?.key.as_ref() {
                return None;
            }
        }
        if keys.next().is_some() {
            return None;
        }

        let mut declared = Vec::new();
        for attr in &attributes {
            if let Some(prefix) = declared_prefix(attr.name) {
                let uri = unescape(attr.value).ok()?.into_owned();
                let uris = self.scope.entry(prefix.to_owned()).or_default();
                uris.push((uri, self.open.len()));
                declared.push(prefix.to_owned());
            }
        }

        let is_raw = self.raw.is_none()
            && (RAW_ELEMENTS.contains(&local)
                || self.open.last().is_some_and(|parent| parent.is_raw_parent)
                    && !(self.open.len() == 1 && local == "refList"));
        if is_raw {
            self.raw = Some(RawElement {
                depth: self.open.len(),
                name_end: 0,
                extra: BTreeMap::new(),
            });
        }
        // 접두어 없는 값도 기본 네임스페이스의 이름일 수 있다.
        if self.raw.is_some() && declared.iter().any(String::is_empty) {
            return None;
        }
        let prefix = self.resolve(source_prefix, true)?;
        let is_raw_parent = RAW_PARENTS.contains(&local)
            || self.open.is_empty() && prefix == "hh" && local == "head";
        self.out.push('<');
        self.push_name(&prefix, local);
        let name_end = self.out.len();
        if is_raw {
            self.raw.as_mut()?.name_end = name_end;
        }
        let mut names = HashSet::new();
        for attr in &attributes {
            // 선언은 루트와 원문 조각에 다시 쓴다.
            if declared_prefix(attr.name).is_some() {
                continue;
            }
            let (source_prefix, local) = split_name(attr.name)?;
            let prefix = self.resolve(source_prefix, false)?;
            // 원본의 두 접두어가 하나가 되면 같은 이름의 속성이 둘이 될 수 있다.
            if !names.insert((prefix.clone(), local)) {
                return None;
            }
            self.check_value(&unescape(attr.value).ok()?)?;
            self.out.push_str(attr.space);
            self.push_name(&prefix, local);
            self.out.push_str(attr.rest);
        }
        self.out
            .push_str(if source.ends_with("/>") { "/>" } else { ">" });
        self.open.push(Element {
            declared,
            prefix,
            is_raw_parent,
        });
        Some(name_end)
    }

    fn close(&mut self) -> Option<()> {
        for prefix in self.open.pop()?.declared {
            self.scope.get_mut(&prefix)?.pop();
        }
        if let Some(raw) = self.raw.take_if(|raw| raw.depth == self.open.len()) {
            let mut declarations = String::new();
            for (prefix, uri) in &raw.extra {
                push_declaration(&mut declarations, prefix, uri);
            }
            self.out.insert_str(raw.name_end, &declarations);
        }
        Some(())
    }

    fn push_text(&mut self, text: &str) {
        if self.raw.is_some() {
            self.text.push_str(text);
        }
    }

    /// 원문 조각의 값이 접두어로 이름을 가리키면 이름만 바꿔서는 뜻을 지킬 수 없다.
    /// 값의 형식은 알 수 없으므로 유효한 접두어와 `:`이 이어져 있으면 모두 이름으로 본다.
    fn check_value(&self, value: &str) -> Option<()> {
        let names_a_prefix = || {
            self.scope.iter().any(|(prefix, uris)| {
                !prefix.is_empty() && !uris.is_empty() && value.contains(&format!("{prefix}:"))
            })
        };
        (self.raw.is_none() || !value.contains(':') || !names_a_prefix()).then_some(())
    }

    /// 이 자리에서 원본 접두어가 뜻하는 네임스페이스의 저장본 접두어.
    fn resolve(&mut self, source: &str, is_element: bool) -> Option<String> {
        if source == "xml" || source.is_empty() && !is_element {
            return Some(source.to_owned());
        }
        let (uri, depth) = match self.scope.get(source).and_then(|uris| uris.last()) {
            Some((uri, depth)) if !uri.is_empty() => (uri.clone(), *depth),
            // 네임스페이스가 없는 요소는 저장본에서도 접두어 없이 쓴다.
            _ if source.is_empty() => return Some(String::new()),
            _ => return None,
        };
        if uri == XSI && self.raw.is_some() {
            return None;
        }
        let prefix = match saved_prefix(&uri) {
            Some(saved) => saved.to_owned(),
            None => {
                let prefix = self.extra_prefix(source, &uri);
                if let Some(raw) = &mut self.raw {
                    self.changed |= depth < raw.depth;
                    raw.extra.insert(prefix.clone(), uri);
                }
                prefix
            }
        };
        self.changed |= prefix != source;
        Some(prefix)
    }

    /// 저장본 루트에 없는 주소의 접두어. 되도록 원본 접두어를 쓰되 다른 뜻과 겹치면 새로 짓는다.
    fn extra_prefix(&mut self, source: &str, uri: &str) -> String {
        if let Some(prefix) = self.extra.get(uri) {
            return prefix.clone();
        }
        let free = |prefix: &str| {
            !prefix.is_empty() && !is_saved_prefix(prefix) && !self.taken.contains(prefix)
        };
        let prefix = if free(source) {
            source.to_owned()
        } else {
            (1..)
                .map(|n| format!("x{n}"))
                .find(|prefix| free(prefix))
                .unwrap_or_default()
        };
        self.taken.insert(prefix.clone());
        self.extra.insert(uri.to_owned(), prefix.clone());
        prefix
    }

    fn push_name(&mut self, prefix: &str, local: &str) {
        if !prefix.is_empty() {
            self.out.push_str(prefix);
            self.out.push(':');
        }
        self.out.push_str(local);
    }
}

fn push_declaration(out: &mut String, prefix: &str, uri: &str) {
    out.push_str(" xmlns:");
    out.push_str(prefix);
    out.push_str("=\"");
    out.push_str(&escape(uri));
    out.push('"');
}

/// 접두어와 이름. XML 이름으로 쓸 수 없으면 `None`이다.
fn split_name(name: &str) -> Option<(&str, &str)> {
    let (prefix, local) = match name.split_once(':') {
        Some((prefix, local)) if !prefix.is_empty() => (prefix, local),
        Some(_) => return None,
        None => ("", name),
    };
    let valid = !local.is_empty()
        && !name.contains(|c: char| c.is_whitespace() || "=<>/&'\"".contains(c))
        && !local.contains(':');
    valid.then_some((prefix, local))
}

struct Attribute<'a> {
    space: &'a str,
    name: &'a str,
    /// `=`와 따옴표, 앞뒤 빈칸까지 원문 그대로.
    rest: &'a str,
    value: &'a str,
}

/// 여는 태그에서 요소 이름 뒤의 속성들.
fn scan_attributes(mut tag: &str) -> Option<Vec<Attribute<'_>>> {
    tag = tag.strip_suffix('>')?;
    let mut attributes = Vec::new();
    loop {
        let body = tag.trim_start();
        if body.is_empty() || body == "/" {
            return Some(attributes);
        }
        let space = &tag[..tag.len() - body.len()];
        if space.is_empty() {
            return None;
        }
        let equals = body.find('=')?;
        let name = body[..equals].trim_end();
        let quoted = body[equals + 1..].trim_start();
        let quote = quoted.chars().next().filter(|c| matches!(c, '"' | '\''))?;
        let value = &quoted[1..1 + quoted[1..].find(quote)?];
        let rest_len = body.len() - quoted.len() + value.len() + 2;
        attributes.push(Attribute {
            space,
            name,
            rest: &body[name.len()..rest_len],
            value,
        });
        tag = &body[rest_len..];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEAD: &str = "http://www.hancom.co.kr/hwpml/2011/head";
    const CORE: &str = "http://www.hancom.co.kr/hwpml/2011/core";
    const PARAGRAPH: &str = "http://www.hancom.co.kr/hwpml/2011/paragraph";
    const SECTION: &str = "http://www.hancom.co.kr/hwpml/2011/section";

    /// 바꾼 문서에서 루트에 새로 쓴 선언을 뺀 나머지.
    fn canonical(xml: &str) -> String {
        let out = canonicalize_prefixes(xml);
        assert!(matches!(out, Cow::Owned(_)), "바뀌지 않음: {xml}");
        let mut declarations = String::new();
        for (name, uri) in SAVED_NAMESPACES {
            push_declaration(&mut declarations, declared_prefix(name).unwrap(), uri);
        }
        assert_eq!(out.matches(&declarations).count(), 1);
        out.replace(&declarations, "")
    }

    fn unchanged(xml: &str) {
        let out = canonicalize_prefixes(xml);
        assert!(matches!(out, Cow::Borrowed(same) if same == xml), "{out}");
    }

    #[test]
    fn saved_prefixes_keep_the_document() {
        unchanged(&format!(
            r#"<?xml version="1.0"?><hh:head xmlns:hh="{HEAD}" xmlns:hc='{CORE}'><!-- ns0:x --><hh:a  b = '1' ></hh:a ></hh:head>"#
        ));
        // 안쪽에서 선언하고 안쪽에서만 쓰는 네임스페이스는 원문에 선언이 있다.
        unchanged(&format!(
            r#"<hh:head xmlns:hh="{HEAD}"><hh:docOption xmlns:x="urn:x"><x:a/></hh:docOption></hh:head>"#
        ));
        unchanged(r#"<hh:head xmlns:hh="http://www.owpml.org/owpml/2024/head"><hh:a/></hh:head>"#);
        unchanged("<hh:head><hh:a/></hh:head>");
    }

    #[test]
    fn only_names_change() {
        assert_eq!(
            canonical(&format!(
                r#"<ns0:head xmlns:ns0="{HEAD}" xmlns:ns1="{CORE}" v="ns0:v"><ns0:a  t = 'ns0>'  ns1:u="&lt;" >ns0 : t &amp;<ns1:b /></ns0:a ></ns0:head>"#
            )),
            r#"<hh:head v="ns0:v"><hh:a  t = 'ns0>'  hc:u="&lt;">ns0 : t &amp;<hc:b/></hh:a ></hh:head>"#
        );
        assert_eq!(
            canonical(&format!(r#"<head xmlns="{HEAD}"><a b="1 : 2"/></head>"#)),
            r#"<hh:head><hh:a b="1 : 2"/></hh:head>"#
        );
    }

    #[test]
    fn names_follow_the_declaration_in_scope() {
        // 접두어가 서로 바뀐 문서, 안쪽에서 다시 선언한 문서.
        assert_eq!(
            canonical(&format!(
                r#"<hc:head xmlns:hc="{HEAD}" xmlns:hh="{CORE}"><hh:a/><hc:b xmlns:hc="{CORE}"><hc:c/></hc:b><hc:d/></hc:head>"#
            )),
            "<hh:head><hc:a/><hc:b><hc:c/></hc:b><hh:d/></hh:head>"
        );
        assert_eq!(
            canonical(&format!(
                r#"<hs:sec xmlns:hs="{SECTION}"><hs:f xmlns:p="{PARAGRAPH}" xmlns:hp="{CORE}"><p:integerParam/><hp:x/></hs:f></hs:sec>"#
            )),
            "<hs:sec><hs:f><hp:integerParam/><hc:x/></hs:f></hs:sec>"
        );
        assert_eq!(
            canonical(
                r#"<ns0:head xmlns:ns0="http://www.owpml.org/owpml/2024/head"><ns0:a/></ns0:head>"#
            ),
            "<hh:head><hh:a/></hh:head>"
        );
    }

    #[test]
    fn raw_elements_carry_the_declarations_the_saved_root_lacks() {
        let out = canonicalize_prefixes(&format!(
            r#"<hh:head xmlns:hh="{HEAD}" xmlns:x="urn:x?a=1&amp;b=2"><hh:refList><hh:numbering xmlns:y="urn:y"><hh:paraHead y:k="1"><x:b/></hh:paraHead></hh:numbering></hh:refList><hh:docOption x:k="1"/></hh:head>"#
        ))
        .into_owned();
        assert!(out.contains(
            r#"<hh:paraHead xmlns:x="urn:x?a=1&amp;b=2" xmlns:y="urn:y" y:k="1"><x:b/></hh:paraHead>"#
        ), "{out}");
        assert!(
            out.contains(r#"<hh:docOption xmlns:x="urn:x?a=1&amp;b=2" x:k="1"/></hh:head>"#),
            "{out}"
        );
    }

    #[test]
    fn every_child_of_a_numbering_or_bullet_is_raw() {
        for parent in ["ns0:numbering", "ns0:bullet", "numbering", "bullet"] {
            let out = canonicalize_prefixes(&format!(
                r#"<ns0:head xmlns:ns0="{HEAD}"><ns0:refList><{parent}><x:a xmlns:x="urn:x"/><ns0:paraHead>x:1</ns0:paraHead></{parent}></ns0:refList></ns0:head>"#
            ))
            .into_owned();
            assert!(
                out.contains(r#"<x:a xmlns:x="urn:x"/><hh:paraHead>x:1</hh:paraHead>"#),
                "{out}"
            );
        }
    }

    #[test]
    fn a_prefix_with_two_meanings_gets_a_new_name() {
        let out = canonicalize_prefixes(&format!(
            r#"<hs:sec xmlns:hs="{SECTION}" xmlns:p="{PARAGRAPH}" xmlns:hp="urn:a"><p:parameters hp:k="1"><q:a xmlns:q="urn:b"/><q:a xmlns:q="urn:c"/></p:parameters></hs:sec>"#
        ))
        .into_owned();
        assert!(out.contains(
            r#"<hp:parameters xmlns:q="urn:b" xmlns:x1="urn:a" xmlns:x2="urn:c" x1:k="1"><q:a/><x2:a/></hp:parameters>"#
        ), "{out}");
    }

    #[test]
    fn markup_that_is_not_an_element_cannot_be_mistaken_for_one() {
        assert_eq!(
            canonical(&format!(
                r#"<ns0:head xmlns:ns0="{HEAD}"><!-- </hh:refList><hh:memoProperties/> --><?x </hh:head>?><ns0:a><![CDATA[</hh:head>&]]></ns0:a></ns0:head>"#
            )),
            "<hh:head><hh:a>&lt;/hh:head&gt;&amp;</hh:a></hh:head>"
        );
    }

    #[test]
    fn documents_that_cannot_be_resolved_stay() {
        for body in [
            "<y:a/>",
            "<ns0:a y:k='1'/>",
            "<ns0:a k='1' k='2'/>",
            "<ns0:a ns0:k='1' n1:k='2'/>",
            "<ns0:a k=v/>",
            "<ns0:a=b/>",
            "<ns0:/>",
            "<:a/>",
            "<></>",
            "<ns0:a>",
            "<ns0:a></ns0:b>",
            "</ns0:head><ns0:head>",
            // 원문 조각의 값이 접두어로 이름을 가리킨다.
            "<ns0:a t='n1:Custom'/>",
            "<ns0:a>n1:Custom</ns0:a>",
            "<ns0:a t='n1&#58;Custom'/>",
            "<ns0:a>n1&#58;Custom</ns0:a>",
            "<ns0:a>n<![CDATA[1:]]>Custom</ns0:a>",
            "<ns0:a>Local <!-- --><![CDATA[n1:Custom]]></ns0:a>",
            "<ns0:a t='x:y (n1:Custom)'/>",
            "<ns0:a xmlns:수·식='urn:x'>수·식:Custom</ns0:a>",
            "<ns0:a xmlns:ana='urn:x'>banana:1</ns0:a>",
            "<ns0:a xmlns:e\u{301}='urn:x' t='e\u{301}:Custom'/>",
            "<ns0:a><b xmlns='urn:b'>Custom</b></ns0:a>",
            "<ns0:a xmlns:i='http://www.w3.org/2001/XMLSchema-instance' i:type='Custom'/>",
        ] {
            unchanged(&format!(
                r#"<ns0:head xmlns:ns0="{HEAD}" xmlns:n1="http://www.owpml.org/owpml/2024/head">{body}</ns0:head>"#
            ));
        }
        unchanged("");
        unchanged("<ns0:head");
    }

    #[test]
    fn deep_nesting_takes_linear_time() {
        let depth = 200_000;
        let body = "<ns0:a>".repeat(depth) + &"</ns0:a>".repeat(depth);
        assert_eq!(
            canonical(&format!(
                r#"<ns0:head xmlns:ns0="{HEAD}">{body}</ns0:head>"#
            )),
            format!("<hh:head>{}</hh:head>", body.replace("ns0:", "hh:"))
        );
    }
}
