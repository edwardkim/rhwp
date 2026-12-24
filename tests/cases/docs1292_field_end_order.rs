//! 고정형·관계형 저장 회귀. 앞 문단에서 이어진 누름틀이 끝난 자리에서 다음 누름틀이 열릴 때
//! 표지 순서와 값의 소속, 누름틀 `hp:metaTag`가 저장 뒤에도 남는지 검사한다.
//! 주석 갱신 2026-12-24 09:56 KST. `17745693-han.hwpx`는 `17745693.hwp`를 한글 13.0.0.564로
//! 저장한 파일이며 표지 순서의 독립 기대값이다. 화면 좌표나 쪽수는 검사하지 않는다.
//! 측정 2026-12-24, 96 DPI, 색상 경계 보정 전 2px 실루엣: `17745693.hwp`의 HWPX 저장본을 한글 2024
//! Print PDF `pdf/docs1292/17745693-2024.pdf`와 대조해 전체 1쪽이 Native 100.00%, fresh WASM
//! 100.00%다. 증거는 `mydocs/pr/assets/docs1292/`에 있다. `156542924.hwpx`는 저장 글만 검사하므로
//! 시각 측정 대상이 아니다.
use rhwp::serializer::hwpx::roundtrip::diff_documents;
use rhwp::DocumentCore;
use serde_json::Value;
use std::collections::HashMap;
use std::io::{Cursor, Read, Write};

fn sample(name: &str) -> Vec<u8> {
    std::fs::read(format!("samples/docs1292/{name}")).unwrap()
}

fn section_xml(hwpx: &[u8]) -> String {
    let mut xml = String::new();
    zip::ZipArchive::new(Cursor::new(hwpx))
        .unwrap()
        .by_name("Contents/section0.xml")
        .unwrap()
        .read_to_string(&mut xml)
        .unwrap();
    xml
}

fn attribute<'a>(tag: &'a str, name: &str) -> &'a str {
    let rest = tag.split_once(&format!(" {name}=\"")).unwrap().1;
    rest.split_once('"').unwrap().0
}

/// 문서 순서대로 놓인 필드 표지. 끝 표지는 짝이 되는 시작의 이름으로 적는다.
fn marker_order(hwpx: &[u8]) -> Vec<String> {
    let xml = section_xml(hwpx);
    let mut names = HashMap::new();
    let mut order = Vec::new();
    for tag in xml.split('<') {
        if tag.starts_with("hp:fieldBegin ") {
            names.insert(attribute(tag, "id"), attribute(tag, "name"));
            order.push(format!("시작 {}", attribute(tag, "name")));
        } else if tag.starts_with("hp:fieldEnd ") {
            order.push(format!("끝 {}", names[attribute(tag, "beginIDRef")]));
        }
    }
    order
}

/// 필드 목록의 (이름, 값).
fn values(doc: &DocumentCore) -> Vec<(String, String)> {
    let list: Value = serde_json::from_str(&doc.get_field_list_json()).unwrap();
    list.as_array()
        .unwrap()
        .iter()
        .map(|field| {
            let text = |key: &str| field[key].as_str().unwrap_or_default().to_string();
            (text("name"), text("value"))
        })
        .collect()
}

/// HWPX와 HWP로 각각 두 번 저장하고 다시 연 문서.
fn resaved(doc: &DocumentCore) -> Vec<DocumentCore> {
    let mut out = Vec::new();
    let mut hwpx = DocumentCore::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
    let mut hwp = DocumentCore::from_bytes(&doc.export_hwp_native().unwrap()).unwrap();
    for _ in 0..2 {
        let next_hwpx = DocumentCore::from_bytes(&hwpx.export_hwpx_native().unwrap()).unwrap();
        let next_hwp = DocumentCore::from_bytes(&hwp.export_hwp_native().unwrap()).unwrap();
        out.push(std::mem::replace(&mut hwpx, next_hwpx));
        out.push(std::mem::replace(&mut hwp, next_hwp));
    }
    out
}

#[test]
fn docs1292_saved_marker_order_matches_hancom() {
    let expected = marker_order(&sample("17745693-han.hwpx"));
    assert_eq!(expected.len(), 18, "누름틀 9개의 시작과 끝");
    let doc = DocumentCore::from_bytes(&sample("17745693.hwp")).unwrap();
    let saved = doc.export_hwpx_native().unwrap();
    assert_eq!(marker_order(&saved), expected);
}

#[test]
fn docs1292_field_values_survive_edit_and_repeated_save() {
    let mut doc = DocumentCore::from_bytes(&sample("17745693.hwp")).unwrap();
    doc.insert_text_native(0, 0, 0, "확인").unwrap();
    let expected = values(&doc);
    let date = expected
        .iter()
        .find(|(name, _)| name.contains("ApplicationPoliceArea/cr:Document.Created.DateTime"));
    assert_eq!(date.unwrap().1, "0000.00.00.");
    for state in resaved(&doc) {
        assert_eq!(values(&state), expected);
    }
}

#[test]
fn docs1292_adjoining_fields_keep_their_own_values() {
    // `f1` 안에서 문단을 나누면 그 끝과 같은 자리에서 `f2` 가 열린다. f2 가 비었거나, 값이
    // 있거나, 다음 문단까지 이어지는 경우를 모두 저장해 본다.
    for (second_value, split_second) in [("", false), ("둘둘", false), ("둘둘", true)] {
        let mut doc = DocumentCore::new_empty();
        doc.create_blank_document_native().unwrap();
        doc.insert_text_native(0, 0, 0, "ABCD").unwrap();
        doc.insert_click_here_field_at(0, 0, 2, "안내", "메모", "f1", true)
            .unwrap();
        doc.set_field_value_by_name("f1", "값값").unwrap();
        doc.insert_click_here_field_at(0, 0, 4, "안내", "메모", "f2", true)
            .unwrap();
        if !second_value.is_empty() {
            doc.set_field_value_by_name("f2", second_value).unwrap();
        }
        doc.split_paragraph_native(0, 0, 3, None).unwrap();
        if split_second {
            doc.split_paragraph_native(0, 1, 2, None).unwrap();
        }
        let second = &doc.document().sections[0].paragraphs[1];
        assert_eq!(second.orphan_field_ends[0].char_idx, 1);
        let expected = values(&doc);
        assert_eq!(
            expected,
            [
                ("f1".to_string(), "값값".to_string()),
                ("f2".to_string(), second_value.to_string())
            ]
        );
        for state in resaved(&doc) {
            assert_eq!(
                values(&state),
                expected,
                "f2 {second_value:?}, f2 분할 {split_second}"
            );
        }
    }
}

fn with_section(hwpx: &[u8], edit: impl Fn(String) -> String) -> Vec<u8> {
    let mut source = zip::ZipArchive::new(Cursor::new(hwpx)).unwrap();
    let mut target = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for index in 0..source.len() {
        let mut entry = source.by_index(index).unwrap();
        let name = entry.name().unwrap().to_string();
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes).unwrap();
        if name == "Contents/section0.xml" {
            bytes = edit(String::from_utf8(bytes).unwrap()).into_bytes();
        }
        target
            .start_file(name, zip::write::SimpleFileOptions::default())
            .unwrap();
        target.write_all(&bytes).unwrap();
    }
    target.finish().unwrap().into_inner()
}

const META_TAG: &str = r##"<hp:metaTag>{"name":"#본문"}</hp:metaTag></hp:fieldBegin>"##;

/// 저장본의 `hp:metaTag` 글.
fn meta_tags(hwpx: &[u8]) -> Vec<String> {
    section_xml(hwpx)
        .split("<hp:metaTag>")
        .skip(1)
        .map(|rest| rest.split_once("</hp:metaTag></hp:fieldBegin>").unwrap().0)
        .map(|text| text.replace("&quot;", "\"").replace("&amp;", "&"))
        .collect()
}

#[test]
fn docs1292_click_here_meta_tag_survives_edit_and_repeated_save() {
    let source = sample("156542924.hwpx");
    assert!(section_xml(&source).contains(META_TAG));
    let escaped = with_section(&source, |xml| {
        xml.replace("\"#본문\"}", "\"#본문&amp;붙임\"}")
    });
    let empty = with_section(&source, |xml| {
        xml.replace(META_TAG, "<hp:metaTag/></hp:fieldBegin>")
    });
    for (input, expected) in [
        (source, r##"{"name":"#본문"}"##),
        (sample("156617668.hwpx"), r##"{"name":"#본문"}"##),
        (escaped, r##"{"name":"#본문&붙임"}"##),
        (empty, ""),
    ] {
        let mut doc = DocumentCore::from_bytes(&input).unwrap();
        doc.insert_text_native(0, 0, 0, "확인").unwrap();
        for _ in 0..2 {
            let saved = doc.export_hwpx_native().unwrap();
            assert_eq!(meta_tags(&saved), [expected]);
            doc = DocumentCore::from_bytes(&saved).unwrap();
        }
    }
}

#[test]
fn docs1292_verifier_reports_moved_field_ends_and_lost_meta_tag() {
    let original = DocumentCore::from_bytes(&sample("156542924.hwpx")).unwrap();
    let stripped = with_section(&sample("156542924.hwpx"), |xml| {
        xml.replace(META_TAG, "</hp:fieldBegin>")
    });
    let stripped = DocumentCore::from_bytes(&stripped).unwrap();
    let report = diff_documents(original.document(), stripped.document()).differences;
    assert_eq!(report.len(), 1, "{report:?}");
    assert!(report[0].to_string().contains("metaTag"));

    // 앞 필드의 끝을 다음 필드 시작 뒤로 옮기면 값이 필드 밖으로 나간다.
    let ordered = sample("17745693-han.hwpx");
    let moved = with_section(&ordered, |xml| {
        let date = xml
            .find("ApplicationPoliceArea/cr:Document.Created.DateTime")
            .unwrap();
        let begin = xml[..date].rfind("<hp:ctrl>").unwrap();
        let end = xml[..begin].rfind("<hp:ctrl><hp:fieldEnd ").unwrap();
        let after = date + xml[date..].find("</hp:fieldBegin></hp:ctrl>").unwrap() + 26;
        assert!(xml[end..begin].ends_with("</hp:ctrl>"));
        format!(
            "{}{}{}{}",
            &xml[..end],
            &xml[begin..after],
            &xml[end..begin],
            &xml[after..]
        )
    });
    let (ordered, moved) = (
        DocumentCore::from_bytes(&ordered).unwrap(),
        DocumentCore::from_bytes(&moved).unwrap(),
    );
    assert!(diff_documents(ordered.document(), ordered.document())
        .differences
        .is_empty());
    let report = diff_documents(ordered.document(), moved.document()).differences;
    assert!(
        report
            .iter()
            .any(|difference| difference.to_string().contains("fieldScope")),
        "{report:?}"
    );
}
