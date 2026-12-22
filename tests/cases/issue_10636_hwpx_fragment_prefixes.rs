//! 관계형·고정형: 접두어만 다른 두 HWPX의 저장본이 같은 원문 조각을 갖는지, 저장본의 모든 이름이 선언된 접두어를 쓰는지 본다.
//! 주석 갱신: 2026-12-22T11:51:00+09:00 (Asia/Seoul).
//! 근거는 XML 이름공간 규격이다. 접두어는 URI의 별칭이므로 `hh:`와 `ns0:`는 같은 요소다.
//! 저장된 XML만 검사하고 그림을 비교하지 않으므로 렌더링 측정값은 해당하지 않는다.

use std::io::{Cursor, Read, Write};

use quick_xml::events::Event;
use quick_xml::name::ResolveResult;
use quick_xml::NsReader;
use rhwp::wasm_api::HwpDocument;

/// 번호, 글머리표, 메모 모양, 문서 설정과 필드 매개변수가 모두 있는 저장소 표본.
const SAMPLE: &[u8] = include_bytes!("../../samples/issue5729/stacked_tac_band_om_top.hwpx");
const HEADER: &str = "Contents/header.xml";
const SECTION: &str = "Contents/section0.xml";

fn read_part(bytes: &[u8], name: &str) -> String {
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut xml = String::new();
    zip.by_name(name).unwrap().read_to_string(&mut xml).unwrap();
    xml
}

/// header와 구역의 접두어만 바꾼다. URI와 내용은 그대로다.
fn with_prefixes(names: &[(&str, &str)]) -> Vec<u8> {
    with_parts(|mut xml| {
        for (from, to) in names {
            let element = |p: &str| {
                if p.is_empty() {
                    String::new()
                } else {
                    format!("{p}:")
                }
            };
            let declaration = if to.is_empty() {
                "xmlns=".to_owned()
            } else {
                format!("xmlns:{to}=")
            };
            xml = xml
                .replace(&format!("<{from}:"), &format!("<{}", element(to)))
                .replace(&format!("</{from}:"), &format!("</{}", element(to)))
                .replace(&format!(" {from}:"), &format!(" {}", element(to)))
                .replace(&format!("xmlns:{from}="), &declaration);
        }
        xml
    })
}

/// header와 구역의 XML만 바꾼 표본.
fn with_parts(change: impl Fn(String) -> String) -> Vec<u8> {
    let mut zip = zip::ZipArchive::new(Cursor::new(SAMPLE)).unwrap();
    let mut out = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for index in 0..zip.len() {
        let mut entry = zip.by_index(index).unwrap();
        let name = entry.name().unwrap().into_owned();
        let mut data = Vec::new();
        entry.read_to_end(&mut data).unwrap();
        if name == HEADER || name.starts_with("Contents/section") {
            data = change(String::from_utf8(data).unwrap()).into_bytes();
        }
        out.start_file(name, zip::write::SimpleFileOptions::default())
            .unwrap();
        out.write_all(&data).unwrap();
    }
    out.finish().unwrap().into_inner()
}

fn assert_all_prefixes_bound(xml: &str, context: &str) {
    let mut reader = NsReader::from_str(xml);
    loop {
        let (namespace, event) = reader.read_resolved_event().expect(context);
        assert!(
            !matches!(namespace, ResolveResult::Unknown(_)),
            "{context}: 선언 없는 접두어 {event:?}"
        );
        match event {
            Event::Start(e) | Event::Empty(e) => {
                assert!(
                    namespace != ResolveResult::Unbound,
                    "{context}: 네임스페이스 없는 요소 {e:?}"
                );
                for attr in e.attributes().flatten() {
                    let (namespace, _) = reader.resolver().resolve_attribute(attr.key);
                    assert!(
                        !matches!(namespace, ResolveResult::Unknown(_)),
                        "{context}: 선언 없는 속성 접두어 {:?}",
                        attr.key
                    );
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
}

fn between<'a>(xml: &'a str, open: &str, close: &str) -> &'a str {
    let start = xml.find(open).unwrap_or_else(|| panic!("{open} 없음"));
    let end = xml[start..]
        .find(close)
        .unwrap_or_else(|| panic!("{close} 없음"))
        + start;
    &xml[start..end]
}

/// 원문을 끼워 넣는 다섯 구간.
fn fragments(saved: &[u8]) -> Vec<String> {
    let header = read_part(saved, HEADER);
    let section = read_part(saved, SECTION);
    vec![
        between(&header, "<hh:numberings", "</hh:numberings>").to_owned(),
        between(&header, "<hh:bullets", "</hh:bullets>").to_owned(),
        between(&header, "<hh:memoProperties", "</hh:refList>").to_owned(),
        between(&header, "</hh:refList>", "</hh:head>").to_owned(),
        section
            .split("<hp:parameters")
            .skip(1)
            .map(|part| part.split("</hp:parameters>").next().unwrap())
            .collect(),
    ]
}

fn check(names: &[(&str, &str)], export: impl Fn(&HwpDocument) -> Vec<u8>) {
    let expected = fragments(&export(&HwpDocument::from_bytes(SAMPLE).unwrap()));
    assert!(
        expected[4].contains("<hp:stringParam"),
        "필드 매개변수가 있는 표본"
    );

    let mut bytes = with_prefixes(names);
    for part in [HEADER, SECTION] {
        assert_all_prefixes_bound(&read_part(&bytes, part), &format!("입력 {part}"));
    }
    for pass in 1..=2 {
        let mut doc = HwpDocument::from_bytes(&bytes).unwrap();
        doc.insert_text_native(0, 0, 0, "x").unwrap();
        bytes = export(&doc);
        for part in [HEADER, SECTION] {
            assert_all_prefixes_bound(&read_part(&bytes, part), &format!("{part} {pass}회"));
        }
        for (index, (saved, original)) in fragments(&bytes).iter().zip(&expected).enumerate() {
            assert_eq!(saved, original, "조각 {index} {pass}회");
        }
    }
}

const RENAMED: &[(&str, &str)] = &[("hh", "ns0"), ("hc", "ns1"), ("hp", "ns2"), ("hs", "ns3")];

#[test]
fn renamed_prefixes_save_bound_fragments() {
    check(RENAMED, |doc| doc.export_hwpx().unwrap());
}

#[test]
fn renamed_prefixes_save_bound_fragments_native() {
    check(RENAMED, |doc| doc.export_hwpx_native().unwrap());
}

#[test]
fn default_namespace_header_saves_bound_fragments() {
    check(&[("hh", "")], |doc| doc.export_hwpx().unwrap());
}

#[test]
fn saved_prefixes_stay_byte_exact() {
    let original = read_part(SAMPLE, HEADER);
    let saved = read_part(
        &HwpDocument::from_bytes(SAMPLE)
            .unwrap()
            .export_hwpx()
            .unwrap(),
        HEADER,
    );
    for (open, close) in [
        ("<hh:memoProperties", "</hh:refList>"),
        ("</hh:refList>", "</hh:head>"),
    ] {
        assert_eq!(
            between(&saved, open, close),
            between(&original, open, close)
        );
    }
    for raw in original.split("<hh:numbering ").skip(1) {
        assert!(saved.contains(between(raw, "<hh:paraHead", "</hh:numbering>")));
    }
}

#[test]
fn anonymized_namespace_root_keeps_existing_parameter_names() {
    let source = include_bytes!("../../samples/issue9660/square-tac.hwpx");
    let original = read_part(source, SECTION);
    let expected = between(&original, "<hp:parameters", "</hp:parameters>");
    let document = HwpDocument::from_bytes(source).unwrap();
    let saved = read_part(&document.export_hwpx().unwrap(), SECTION);
    assert_all_prefixes_bound(&saved, "익명화된 namespace 원본의 저장본");
    assert!(saved.contains(expected), "{expected}");
}

/// 저장본 루트가 모르는 네임스페이스는 조각에 선언을 붙여 내용과 함께 남긴다.
/// 원본의 선언은 루트에도, 조각과 루트 사이의 요소에도 있을 수 있다.
#[test]
fn namespaces_the_saved_root_lacks_are_declared_in_the_fragment() {
    let mut bytes = with_parts(|xml| {
        let xml = xml
            .replacen("xmlns:hp=", "xmlns:ext=\"urn:example:ext\" xmlns:hp=", 1)
            .replace("<hh:paraHead ", "<hh:paraHead ext:note=\"n\" ")
            .replace("<hp:stringParam ", "<hp:stringParam ext:note=\"n\" ");
        match xml.split_once("</hh:numberings>") {
            Some((numberings, rest)) => {
                let numberings = numberings
                    .replace(
                        "<hh:numbering ",
                        "<hh:numbering xmlns:in=\"urn:example:in\" ",
                    )
                    .replace("</hh:paraHead>", "<in:x/></hh:paraHead>");
                format!("{numberings}</hh:numberings>{rest}")
            }
            None => xml,
        }
    });
    let count = |bytes: &[u8]| {
        [HEADER, SECTION].map(|part| {
            let xml = read_part(bytes, part);
            assert_all_prefixes_bound(&xml, part);
            (
                xml.matches(" ext:note=\"n\"").count(),
                xml.matches("<in:x/>").count(),
            )
        })
    };
    let original = count(&bytes);
    assert!(original[0].0 > 0 && original[0].1 > 0 && original[1].0 > 0);
    for pass in 1..=2 {
        bytes = HwpDocument::from_bytes(&bytes)
            .unwrap()
            .export_hwpx()
            .unwrap();
        assert_eq!(count(&bytes), original, "{pass}회");
    }
}

/// 안쪽에서 접두어를 다시 선언한 문서는 접두어 글자가 아니라 그 자리의 URI를 따른다.
#[test]
fn prefixes_declared_again_inside_follow_their_uri() {
    const HEAD: &str = "http://www.hancom.co.kr/hwpml/2011/head";
    const CORE: &str = "http://www.hancom.co.kr/hwpml/2011/core";
    const PARAGRAPH: &str = "http://www.hancom.co.kr/hwpml/2011/paragraph";
    let bytes = with_parts(|xml| {
        if let Some((before, rest)) = xml.split_once("<hh:refList>") {
            let (list, tail) = rest.split_once("</hh:refList>").unwrap();
            let swapped = format!("xmlns:hh=\"{CORE}\" xmlns:n=");
            let before = before.replace("<hh:", "<n:").replace("xmlns:hh=", &swapped);
            let tail = tail.replace("<hh:", "<n:").replace("</hh:", "</n:");
            return format!("{before}<n:refList xmlns:hh=\"{HEAD}\">{list}</n:refList>{tail}");
        }
        let scoped = format!("<p:integerParam xmlns:p=\"{PARAGRAPH}\" xmlns:hp=\"{CORE}\"");
        xml.replace("<hp:integerParam", &scoped)
            .replace("</hp:integerParam>", "</p:integerParam>")
    });
    for part in [HEADER, SECTION] {
        assert_all_prefixes_bound(&read_part(&bytes, part), &format!("입력 {part}"));
    }
    let save = |bytes: &[u8]| {
        let doc = HwpDocument::from_bytes(bytes).unwrap();
        fragments(&doc.export_hwpx().unwrap())
    };
    assert_eq!(save(&bytes), save(SAMPLE));
}

/// 주석에 적힌 태그를 문서 설정이나 메모 모양으로 잘못 찾지 않는다.
#[test]
fn tags_written_in_comments_are_not_fragments() {
    let bytes = with_parts(|xml| {
        xml.replace("xmlns:hh=", "xmlns:n=")
            .replace("<hh:", "<n:")
            .replace("</hh:", "</n:")
            .replace(
                "<n:refList>",
                "<n:refList><!-- <n:memoProperties itemCnt=\"0\"/></n:refList></n:head> -->",
            )
    });
    let save = |bytes: &[u8]| {
        let doc = HwpDocument::from_bytes(bytes).unwrap();
        fragments(&doc.export_hwpx().unwrap())
    };
    assert_eq!(save(&bytes), save(SAMPLE));
}

/// 표준 접두어가 다른 판의 URI를 가리켜도 원문 조각을 버리지 않는다.
#[test]
fn standard_prefix_with_another_uri_keeps_the_fragments() {
    let expected = fragments(
        &HwpDocument::from_bytes(SAMPLE)
            .unwrap()
            .export_hwpx()
            .unwrap(),
    );
    let bytes = with_parts(|xml| {
        xml.replace(
            "http://www.hancom.co.kr/hwpml/2011/head",
            "http://www.owpml.org/owpml/2024/head",
        )
    });
    let saved = HwpDocument::from_bytes(&bytes)
        .unwrap()
        .export_hwpx()
        .unwrap();
    assert_eq!(fragments(&saved), expected);
}

/// 접두어를 바꾼 표본의 문서 설정 끝에 XML을 더한 문서.
fn renamed_with_tail(names: &[(&str, &str)], tail: &str) -> Vec<u8> {
    with_parts(|mut xml| {
        for (from, to) in names {
            xml = xml
                .replace(&format!("<{from}:"), &format!("<{to}:"))
                .replace(&format!("</{from}:"), &format!("</{to}:"))
                .replace(&format!(" {from}:"), &format!(" {to}:"))
                .replace(&format!("xmlns:{from}="), &format!("xmlns:{to}="));
        }
        for close in ["</hh:head>", "</ns0:head>"] {
            xml = xml.replace(close, &format!("{tail}{close}"));
        }
        xml
    })
}

fn saved_header(bytes: &[u8]) -> String {
    let doc = HwpDocument::from_bytes(bytes).unwrap();
    read_part(&doc.export_hwpx().unwrap(), HEADER)
}

/// 이름만 바꾸고 값, 글, 태그 안의 공백은 둔다. 태그가 아닌 글을 태그로 보지 않는다.
#[test]
fn only_names_change_in_a_fragment() {
    for (tail, expected) in [
        (
            r#"<ns0:a  t = 'ns0>'  ns1:u="&lt;" >ns0 : t &amp;<ns1:b /></ns0:a >"#,
            r#"<hh:a  t = 'ns0>'  hc:u="&lt;">ns0 : t &amp;<hc:b/></hh:a >"#,
        ),
        (
            "<!-- </hh:head> --><?x </hh:head>?><ns0:a><![CDATA[</hh:head>&]]></ns0:a>",
            "<hh:a>&lt;/hh:head&gt;&amp;</hh:a>",
        ),
        (
            r#"<ns0:a><q:a xmlns:q="urn:b"/><q:a xmlns:q="urn:c"/></ns0:a>"#,
            r#"<hh:a xmlns:q="urn:b" xmlns:x1="urn:c"><q:a/><x1:a/></hh:a>"#,
        ),
    ] {
        let saved = saved_header(&renamed_with_tail(RENAMED, tail));
        assert_all_prefixes_bound(&saved, tail);
        assert!(
            saved.contains(&format!("{expected}</hh:head>")),
            "{tail}\n{}",
            between(&saved, "</hh:refList>", "</hh:head>")
        );
    }
}

/// 뜻을 확정할 수 없는 문서는 고치지 않는다. 원문 조각이 그대로 남는다.
#[test]
fn documents_that_cannot_be_resolved_stay() {
    // 문서를 고치면 `ns1:z`가 `hc:z`로 바뀐다.
    const MARK: &str = "<ns1:z/>";
    let save = |tail: &str| saved_header(&renamed_with_tail(&[("hc", "ns1")], tail));
    assert!(save(&format!("<hh:a/>{MARK}")).contains("<hh:a/><hc:z/>"));
    for tail in [
        "<y:a/>",
        "<hh:a y:k='1'/>",
        // 원문 조각의 값이 접두어로 이름을 가리킨다.
        "<hh:a t='ns1:Custom'/>",
        "<hh:a>ns1:Custom</hh:a>",
        "<hh:a t='ns1&#58;Custom'/>",
        "<hh:a>ns1&#58;Custom</hh:a>",
        "<hh:a>ns<![CDATA[1:]]>Custom</hh:a>",
        "<hh:a>Local <!-- --><![CDATA[ns1:Custom]]></hh:a>",
        "<hh:a t='x:y (ns1:Custom)'/>",
        "<hh:a xmlns:수·식='urn:x'>수·식:Custom</hh:a>",
        "<hh:a xmlns:ana='urn:x'>banana:1</hh:a>",
        "<hh:a xmlns:e\u{301}='urn:x' t='e\u{301}:Custom'/>",
        "<hh:a><b xmlns='urn:b'>Custom</b></hh:a>",
        "<hh:a xmlns:i='http://www.w3.org/2001/XMLSchema-instance' i:type='Custom'/>",
    ] {
        let tail = format!("{tail}{MARK}");
        assert!(save(&tail).contains(&tail), "{tail}");
    }
}

/// 깊이 겹친 조각도 문서 크기에 비례하는 시간 안에 읽는다.
#[test]
fn deeply_nested_fragments_are_renamed() {
    let depth = 100_000;
    let nest = |p: &str| format!("<{p}:a>").repeat(depth) + &format!("</{p}:a>").repeat(depth);
    let saved = saved_header(&renamed_with_tail(RENAMED, &nest("ns0")));
    assert!(saved.contains(&nest("hh")));
}
