//! 스타일의 실제 모양은 기존 HWP·HWPX 필드에 저장한다. 부모 관계와 자식이
//! 직접 고친 항목만 rhwp 전용 부가 데이터로 보관한다. 다른 편집기가 이를
//! 버려도 저장 시점의 모양은 남는다. 동명 스타일은 부모로 선택할 수 없다.
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::document::Document;
use super::style::Style;

pub(crate) const STREAM: &str = "/RhwpStyleLinks";
pub(crate) const ENTRY: &str = "META-INF/rhwp-style-links.json";
pub(crate) const LIMIT: usize = 256 * 1024;

#[derive(Clone, Default, Deserialize, Serialize)]
pub(crate) struct Links(BTreeMap<String, Link>);

#[derive(Clone, Deserialize, Serialize)]
struct Link {
    parent: String,
    character: BTreeSet<String>,
    paragraph: BTreeSet<String>,
}

pub(crate) fn unique(styles: &[Style], name: &str) -> Option<usize> {
    let mut matches = styles
        .iter()
        .enumerate()
        .filter(|(_, s)| s.local_name == name);
    let (index, _) = matches.next()?;
    matches.next().is_none().then_some(index)
}

pub(crate) fn valid_name(name: &str) -> bool {
    !name.trim().is_empty() && name.encode_utf16().count() <= 250
}

/// 같은 저장 필드에 쓰거나 서로를 해제하는 항목은 하나의 재정의로 취급한다.
/// 글꼴은 언어별 배열까지 한 묶음으로 보존해 다른 표기로 덮어쓰지 않는다.
fn property_group(key: &str) -> &str {
    match key {
        "underline" | "underlineType" => "underline",
        "fontId" | "fontIds" | "fontSlotIds" => "fontIds",
        "superscript" | "subscript" => "scriptPosition",
        "emboss" | "engrave" => "relief",
        "lineSpacing" | "lineSpacingType" => "lineSpacing",
        k if k.starts_with("border") || k.starts_with("fill") => "border",
        k if k.starts_with("tab") => "tabs",
        _ => key,
    }
}

pub(crate) fn modifications(value: &str) -> Map<String, Value> {
    serde_json::from_str(value).unwrap_or_default()
}

impl Links {
    pub(crate) fn bytes(doc: &Document) -> Option<&[u8]> {
        doc.extra_streams
            .iter()
            .find(|(path, _)| path == STREAM)
            .map(|(_, data)| data.as_slice())
            .filter(|b| b.len() <= LIMIT)
    }

    pub(crate) fn read(doc: &Document) -> Self {
        let Some(mut links) =
            Self::bytes(doc).and_then(|bytes| serde_json::from_slice::<Self>(bytes).ok())
        else {
            return Self::default();
        };
        links.validate(&doc.doc_info.styles);
        links
    }

    fn validate(&mut self, styles: &[Style]) {
        // 문단 스타일 ID는 1바이트다. 파일에서 읽은 연결을 확인한 뒤에만
        // 스타일 편집에 사용한다. 실제 스타일에 저장된 모양은 그대로 둔다.
        if self.0.len() > 256 {
            self.0.clear();
            return;
        }
        self.0.retain(|name, link| {
            if !valid_name(name) || !valid_name(&link.parent) {
                return false;
            }
            let (Some(child), Some(parent)) = (unique(styles, name), unique(styles, &link.parent))
            else {
                return false;
            };
            if child > 255 || parent > 255 || styles[child].style_type != styles[parent].style_type
            {
                return false;
            }
            // 초기 확장본에서 저장한 별칭도 현재 입력과 같은 기준으로 읽는다.
            for keys in [&mut link.character, &mut link.paragraph] {
                *keys = keys.iter().map(|k| property_group(k).to_owned()).collect();
            }
            true
        });
        // 부모를 따라가서 순환에 들어가는 잘못된 연결만 버린다.
        let mut invalid = Vec::new();
        for name in self.0.keys() {
            let mut current = name.as_str();
            let mut seen = BTreeSet::new();
            while let Some(parent) = self.parent(current) {
                if !seen.insert(current) {
                    invalid.push(name.clone());
                    break;
                }
                current = parent;
            }
        }
        for child in invalid {
            self.0.remove(&child);
        }
    }

    pub(crate) fn uses(&self, name: &str) -> bool {
        self.0.contains_key(name) || self.0.values().any(|link| link.parent == name)
    }

    pub(crate) fn write(&self, doc: &mut Document) -> bool {
        let bytes = serde_json::to_vec(self).expect("style links are JSON strings");
        if bytes.len() > LIMIT {
            return false;
        }
        doc.extra_streams.retain(|(path, _)| path != STREAM);
        if !self.0.is_empty() {
            doc.extra_streams.push((STREAM.into(), bytes));
        }
        true
    }

    pub(crate) fn link(&mut self, child: &str, parent: &str) {
        self.0.insert(
            child.into(),
            Link {
                parent: parent.into(),
                character: BTreeSet::new(),
                paragraph: BTreeSet::new(),
            },
        );
    }

    pub(crate) fn parent(&self, child: &str) -> Option<&str> {
        self.0.get(child).map(|link| link.parent.as_str())
    }

    pub(crate) fn remove(&mut self, name: &str) {
        self.0
            .retain(|child, link| child != name && link.parent != name);
    }

    pub(crate) fn rename(&mut self, old: &str, new: &str) {
        if let Some(link) = self.0.remove(old) {
            self.0.insert(new.into(), link);
        }
        for link in self.0.values_mut() {
            if link.parent == old {
                link.parent = new.into();
            }
        }
    }

    pub(crate) fn updates(
        &mut self,
        styles: &[Style],
        root: usize,
        chars: Map<String, Value>,
        paras: Map<String, Value>,
    ) -> Vec<(u32, String, String)> {
        let mut result = Vec::new();
        if self.0.is_empty() {
            return result;
        }
        let mut pending = vec![(root, chars, paras)];
        let mut visited = BTreeSet::new();
        while let Some((id, chars, paras)) = pending.pop() {
            let name = &styles[id].local_name;
            if !visited.insert(id) || unique(styles, name) != Some(id) {
                continue;
            }
            if root == id {
                if let Some(link) = self.0.get_mut(name) {
                    link.character
                        .extend(chars.keys().map(|k| property_group(k).to_string()));
                    link.paragraph
                        .extend(paras.keys().map(|k| property_group(k).to_string()));
                }
            } else {
                result.push((
                    id as u32,
                    Value::Object(chars.clone()).to_string(),
                    Value::Object(paras.clone()).to_string(),
                ));
            }
            for (child, link) in &self.0 {
                if &link.parent != name {
                    continue;
                }
                let Some(index) = unique(styles, child) else {
                    continue;
                };
                if styles[index].style_type != styles[id].style_type {
                    continue;
                }
                let inherited = |input: &Map<String, Value>,
                                 excluded: &BTreeSet<String>|
                 -> Map<String, Value> {
                    input
                        .iter()
                        .filter(|(key, _)| !excluded.contains(property_group(key)))
                        .map(|(key, value)| (key.clone(), value.clone()))
                        .collect()
                };
                let next_chars = inherited(&chars, &link.character);
                let next_paras = inherited(&paras, &link.paragraph);
                if !next_chars.is_empty() || !next_paras.is_empty() {
                    pending.push((index, next_chars, next_paras));
                }
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn styles() -> Vec<Style> {
        ["부모", "자식", "손자", "옆 스타일"]
            .into_iter()
            .map(|name| Style {
                local_name: name.to_string(),
                ..Style::default()
            })
            .collect()
    }

    #[test]
    fn aliases_share_the_same_override_even_after_reading_an_older_link() {
        let mut links = Links::default();
        links.link("자식", "부모");
        links.link("손자", "자식");
        let styles = styles();
        // 초기 확장본이 개별 이름으로 기록한 재정의도 보호한다.
        links
            .0
            .get_mut("자식")
            .unwrap()
            .character
            .insert("fontId".into());
        links.validate(&styles);
        links.updates(
            &styles,
            1,
            modifications(r#"{"underline":false}"#),
            Map::new(),
        );
        for fonts in [
            r#""fontIds":[1,1,1,1,1,1,1]"#,
            r#""fontSlotIds":[1,null,null,null,null,null,null]"#,
        ] {
            let updates = links.updates(
                &styles,
                0,
                modifications(&format!(r#"{{"underlineType":"Top","bold":true,{fonts}}}"#)),
                Map::new(),
            );
            assert_eq!(updates.len(), 2);
            for (_, chars, _) in updates {
                assert_eq!(chars, r#"{"bold":true}"#);
            }
        }
    }

    #[test]
    fn invalid_links_do_not_propagate_or_hide_other_families() {
        let mut links = Links::default();
        links.link("부모", "자식");
        links.link("자식", "부모");
        links.link("손자", "옆 스타일");
        links.link("없는 자식", "옆 스타일");
        links.validate(&styles());
        assert_eq!(links.0.len(), 1);
        assert_eq!(links.parent("손자"), Some("옆 스타일"));
        links.link("자식", "자식");
        let mut differing = styles();
        differing[2].style_type = 1;
        links.validate(&differing);
        assert!(links.0.is_empty());
    }
}
