//! 고정형·관계형: 한/글 클립보드 문서모델(hwpjson)의 각주·미주·자동 번호·머리말·수식·책갈피·글자 겹치기·감추기가
//! HWPX 조각으로 옮겨지고(고정형: 한컴이 같은 문서를 HWPX 로 저장한 요소 문자열), 붙여넣은 문서에 그 개체가
//! 그대로 남는지(관계형: 저장본 개체 수·다시 읽은 컨트롤 종류) 검사한다(#9172).
//! 주석 갱신: 2026-12-19 14:47 KST (+09:00). 새 파일이다.
//! 시각 측정: 비해당. 변환 결과 XML 문자열과 개체 수만 검사하며 화면 좌표는 고정하지 않는다.
//!
//! 입력: `tests/fixtures/issue_9172/s14-controls.json` — 가짜 시험 문서(가나다복지관 등 지어낸 글)를 한/글 2022 가
//! 클립보드에 올린 문서모델이다(메모 작성자 이름만 `tester` 로 바꿈). 기대 XML 은 같은 문서를 한/글 2022 가
//! HWPX 로 저장한 `section0.xml` 에서 옮겼다. 이 저장본은 클립보드에 올린 판과 고친 시점이 달라, 수식의
//! `id`·`baseLine`·`sz` 는 모델 값을 기대값으로 두고 글자 겹치기·감추기는 저장본에 없어 다시 읽기로 본다.
//! 각주·미주의 `instId` 는 모델에 없는 값이라 비교에서 뺀다.
//! 수정 전 devel 은 첫 각주에서 `지원하지 않는 hwpjson control 종류: ci=1718493216` 으로 변환 전체가 실패했다.
//! 기존 개체 비교는 메모 표시 두 개를 뺀 원본으로 유지한다. 실제 메모가 든 전체 모델은
//! 메모 작성자·본문·범위·번호 및 HWP/HWPX 재저장 후 유지 여부를 별도로 검사한다.
#![cfg(not(target_arch = "wasm32"))]

use std::io::{Cursor, Read};

use rhwp::document_core::hwpjson::hwpjson_to_hwpx_parts;
use rhwp::model::control::Control;
use rhwp::parser::hwpx::section::parse_hwpx_section;
use rhwp::wasm_api::HwpDocument;
use serde_json::Value;

const S14: &str = include_str!("../fixtures/issue_9172/s14-controls.json");
/// 메모 필드 시작(`%%me`)·끝(`\0%me`) — 문서모델 `cs` 의 키.
const MEMO_BEGIN: &str = "01DD684C83582CA000000032";
const MEMO_END: &str = "01DD684C835853B00000027F";

/// s14 에서 메모 시작·끝 제어문자만 뺀 모델(메모 안 글과 나머지 개체는 그대로).
fn s14_without_memo() -> String {
    fn strip(v: &mut Value) {
        match v {
            Value::Object(map) => {
                if let Some(Value::Array(ch)) = map.get_mut("ch") {
                    ch.retain(|c| {
                        !matches!(
                            c.get("co").and_then(Value::as_str),
                            Some(MEMO_BEGIN | MEMO_END)
                        )
                    });
                }
                map.values_mut().for_each(strip);
            }
            Value::Array(items) => items.iter_mut().for_each(strip),
            _ => {}
        }
    }
    let mut v: Value = serde_json::from_str(S14).unwrap();
    assert!(v["cs"].get(MEMO_BEGIN).is_some() && v["cs"].get(MEMO_END).is_some());
    strip(&mut v);
    v.to_string()
}

fn section() -> String {
    hwpjson_to_hwpx_parts(&s14_without_memo())
        .expect("변환 성공")
        .section_xml
}

/// `open` 으로 시작해 `close` 로 끝나는 첫 조각.
fn piece<'a>(xml: &'a str, open: &str, close: &str) -> &'a str {
    let i = xml.find(open).unwrap_or_else(|| panic!("{open} 없음"));
    let j = xml[i..]
        .find(close)
        .unwrap_or_else(|| panic!("{close} 없음"))
        + i
        + close.len();
    &xml[i..j]
}

/// `instId="…"` 값을 `#` 로 바꾼다(클립보드 모델에 없는 값이라 변환기가 겹치지 않게만 매긴다).
fn mask_inst_id(xml: &str) -> String {
    let mut out = String::new();
    let mut rest = xml;
    while let Some(i) = rest.find("instId=\"") {
        let (head, tail) = rest.split_at(i + 8);
        out.push_str(head);
        out.push('#');
        rest = &tail[tail.find('"').unwrap_or(tail.len())..];
    }
    out.push_str(rest);
    out
}

const NOTE_SUBLIST: &str = concat!(
    r#"<hp:subList id="" textDirection="HORIZONTAL" lineWrap="BREAK" vertAlign="TOP" "#,
    r#"linkListIDRef="0" linkListNextIDRef="0" textWidth="0" textHeight="0" hasTextRef="0" hasNumRef="0">"#
);

#[test]
fn footnote_and_endnote_match_hancom_hwpx() {
    let xml = mask_inst_id(&section());
    let foot = piece(&xml, "<hp:ctrl><hp:footNote", "</hp:footNote></hp:ctrl>");
    assert!(
        foot.starts_with(&format!(
            r##"<hp:ctrl><hp:footNote number="1" suffixChar="41" instId="#">{NOTE_SUBLIST}"##
        )),
        "{foot}"
    );
    assert!(
        foot.contains(concat!(
            r#"<hp:ctrl><hp:autoNum num="1" numType="FOOTNOTE"><hp:autoNumFormat type="DIGIT" "#,
            r#"userChar="" prefixChar="" suffixChar=")" supscript="0"/></hp:autoNum></hp:ctrl>"#,
            "<hp:t> 가나다복지관 운영규정 제12조 기준</hp:t>"
        )),
        "{foot}"
    );
    let end = piece(&xml, "<hp:ctrl><hp:endNote", "</hp:endNote></hp:ctrl>");
    assert!(
        end.starts_with(&format!(
            r##"<hp:ctrl><hp:endNote number="1" suffixChar="41" instId="#">{NOTE_SUBLIST}"##
        )),
        "{end}"
    );
    assert!(
        end.contains(concat!(
            r#"<hp:autoNum num="1" numType="ENDNOTE"><hp:autoNumFormat type="DIGIT" "#,
            r#"userChar="" prefixChar="" suffixChar=")" supscript="0"/></hp:autoNum></hp:ctrl>"#,
            "<hp:t> 2026년 사회복지시설 평가지표 안내서 참조</hp:t>"
        )),
        "{end}"
    );
}

#[test]
fn note_inst_ids_are_unique() {
    let xml = section();
    let mut ids: Vec<&str> = xml
        .match_indices("instId=\"")
        .map(|(i, _)| {
            let tail = &xml[i + 8..];
            &tail[..tail.find('"').unwrap()]
        })
        .collect();
    assert_eq!(ids.len(), 2, "각주 1 + 미주 1");
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 2, "instId 가 겹침");
}

#[test]
fn header_equation_bookmark_match_hancom_hwpx() {
    let xml = section();
    let head = piece(&xml, "<hp:ctrl><hp:header", "<hp:p ");
    assert_eq!(
        head,
        concat!(
            r#"<hp:ctrl><hp:header id="1" applyPageType="BOTH"><hp:subList id="" "#,
            r#"textDirection="HORIZONTAL" lineWrap="BREAK" vertAlign="TOP" linkListIDRef="0" "#,
            r#"linkListNextIDRef="0" textWidth="42520" textHeight="4252" hasTextRef="0" hasNumRef="0"><hp:p "#
        )
    );
    // 요소·속성 순서는 한컴 저장본, id·baseLine·sz 는 클립보드 모델 값(eq.bl=86, swi=500)
    let eq = piece(&xml, "<hp:equation", "</hp:equation>");
    assert_eq!(
        eq,
        concat!(
            r#"<hp:equation id="1234255545" zOrder="3" numberingType="EQUATION" textWrap="TOP_AND_BOTTOM" "#,
            r#"textFlow="BOTH_SIDES" lock="0" dropcapstyle="None" version="Equation Version 60" "#,
            r##"baseLine="86" textColor="#000000" baseUnit="1000" lineMode="CHAR" font="HancomEQN">"##,
            r#"<hp:sz width="500" widthRelTo="ABSOLUTE" height="1000" heightRelTo="ABSOLUTE" protect="0"/>"#,
            r#"<hp:pos treatAsChar="1" affectLSpacing="0" flowWithText="1" allowOverlap="0" "#,
            r#"holdAnchorAndSO="0" vertRelTo="PARA" horzRelTo="PARA" vertAlign="TOP" horzAlign="LEFT" "#,
            r#"vertOffset="0" horzOffset="0"/><hp:outMargin left="56" right="56" top="0" bottom="0"/>"#,
            r#"<hp:shapeComment>수식입니다.</hp:shapeComment><hp:script/></hp:equation>"#
        )
    );
    assert!(xml.contains(r#"<hp:ctrl><hp:bookmark name="BM_예산기준"/></hp:ctrl>"#));
}

#[test]
fn compose_uses_a_real_char_shape_and_parses_back() {
    let parts = hwpjson_to_hwpx_parts(&s14_without_memo()).unwrap();
    let compose = piece(&parts.section_xml, "<hp:compose", "</hp:compose>");
    // 글자모양 번호는 변환기가 header 에 새로 매긴다 → 첫 칸이 header 에 실제로 있는 글자모양인지,
    // 나머지 9칸이 「지정 안 함」(4294967295)인지 본다.
    let first = compose
        .split(r#"<hp:charPr prIDRef=""#)
        .nth(1)
        .and_then(|t| t.split('"').next())
        .expect("첫 charPr");
    assert!(
        parts
            .header_xml
            .contains(&format!(r#"<hh:charPr id="{first}""#)),
        "{first}"
    );
    assert_eq!(
        compose,
        format!(
            concat!(
                r#"<hp:compose circleType="CHAR" charSz="-3" composeType="SPREAD" charPrCnt="10" composeText="가">"#,
                r#"<hp:charPr prIDRef="{}"/>{}</hp:compose>"#
            ),
            first,
            r#"<hp:charPr prIDRef="4294967295"/>"#.repeat(9)
        )
    );
}

#[test]
fn page_hiding_matches_hancom_hwpx_and_parses_back() {
    let json = r#"{
        "ro": {"hp": "p0", "p0": {"id": 0, "ru": [{"cp": "", "ch": [
            {"cc": 21, "ci": 1885825124, "co": "h"}, {"t": "글"}]}]}},
        "cs": {"h": {"cc": 21, "ci": 1885825124,
               "ph": {"hh": false, "hf": false, "hm": false, "hb": false, "hi": false, "hp": true}}}
    }"#;
    let xml = hwpjson_to_hwpx_parts(json).unwrap().section_xml;
    assert!(
        xml.contains(concat!(
            r#"<hp:ctrl><hp:pageHiding hideHeader="0" hideFooter="0" hideMasterPage="0" "#,
            r#"hideBorder="0" hideFill="0" hidePageNum="1"/></hp:ctrl>"#
        )),
        "{xml}"
    );
    let sec = parse_hwpx_section(&xml).unwrap();
    let ctrls: Vec<&Control> = sec.paragraphs.iter().flat_map(|p| &p.controls).collect();
    assert!(
        matches!(ctrls.as_slice(), [Control::PageHide(ph)] if ph.hide_page_num && !ph.hide_header),
        "{ctrls:?}"
    );
}

#[test]
fn converted_controls_parse_back_as_the_same_kinds() {
    let sec = parse_hwpx_section(&section()).unwrap();
    let ctrls: Vec<&Control> = sec.paragraphs.iter().flat_map(|p| &p.controls).collect();
    let count = |f: fn(&Control) -> bool| ctrls.iter().filter(|c| f(c)).count();
    assert_eq!(count(|c| matches!(c, Control::Footnote(_))), 1);
    assert_eq!(count(|c| matches!(c, Control::Endnote(_))), 1);
    assert_eq!(count(|c| matches!(c, Control::Header(_))), 1);
    assert_eq!(count(|c| matches!(c, Control::Equation(_))), 1);
    assert_eq!(count(|c| matches!(c, Control::Bookmark(_))), 1);
    assert_eq!(count(|c| matches!(c, Control::CharOverlap(_))), 1);
}

/// 빈 문서에 붙여 넣고 HWPX 로 저장한 본문의 개체 수. 표 12개·그림 1개도 그대로 남아야 한다.
#[test]
fn pasted_document_keeps_every_control_after_hwpx_save() {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document().unwrap();
    doc.paste_hwp_json_native(0, 0, 0, &s14_without_memo())
        .expect("붙여넣기 성공");
    let mut zip = zip::ZipArchive::new(Cursor::new(doc.export_hwpx_native().unwrap())).unwrap();
    let mut xml = String::new();
    zip.by_name("Contents/section0.xml")
        .unwrap()
        .read_to_string(&mut xml)
        .unwrap();
    let n = |tag: &str| {
        xml.matches(&format!("<hp:{tag} ")).count() + xml.matches(&format!("<hp:{tag}>")).count()
    };
    for (tag, want) in [
        ("footNote", 1),
        ("endNote", 1),
        ("autoNum", 2),
        ("header", 1),
        ("equation", 1),
        ("bookmark", 1),
        ("compose", 1),
        ("tbl", 12),
        ("pic", 1),
    ] {
        assert_eq!(n(tag), want, "{tag}");
    }
    assert!(xml.contains("가나다복지관 운영규정 제12조 기준"));
}

/// 원래 메모의 본문·범위를 보존하고 대상 문서에서 새 번호를 발급한다.
#[test]
fn pasted_document_preserves_real_clipboard_memo() {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document().unwrap();
    doc.paste_hwp_json_native(0, 0, 0, S14).unwrap();
    fn check(doc: &HwpDocument) {
        let memos: Vec<Value> = serde_json::from_str(&doc.get_memo_list_json()).unwrap();
        assert_eq!(memos.len(), 1, "{memos:?}");
        assert_eq!(memos[0]["author"], "tester");
        assert_eq!(memos[0]["text"], "검토의견: 단가 재확인 필요");
        assert!(memos[0]["endCharIdx"].as_u64() > memos[0]["startCharIdx"].as_u64());
    }
    check(&doc);
    for bytes in [doc.export_hwp().unwrap(), doc.export_hwpx().unwrap()] {
        check(&HwpDocument::new(&bytes).unwrap());
    }
}

/// 한/글 2020 데스크톱의 실제 전체 선택·복사 CF_HTML과 같은 문서의 Hancom
/// HWPX 저장본으로 양쪽·짝수·홀수 꼬리말을 검증한다. `foot.fo`는 각
/// 적용 범위, subList 크기·정렬, 본문을 포함한다.
#[test]
fn authentic_clipboard_footers_survive_hwp_and_hwpx_reopen() {
    let cases = [
        (
            include_str!("../fixtures/issue_9172/footer-0-clipboard-2020.html"),
            include_bytes!("../../samples/issue9172/footer-0-hancom-2020.hwpx").as_slice(),
            "BOTH",
        ),
        (
            include_str!("../fixtures/issue_9172/footer-1-clipboard-2020.html"),
            include_bytes!("../../samples/issue9172/footer-1-hancom-2020.hwpx").as_slice(),
            "EVEN",
        ),
        (
            include_str!("../fixtures/issue_9172/footer-2-clipboard-2020.html"),
            include_bytes!("../../samples/issue9172/footer-2-hancom-2020.hwpx").as_slice(),
            "ODD",
        ),
    ];
    for (apply, (html, reference, page_type)) in cases.into_iter().enumerate() {
        let model = html
            .split_once("[data-hwpjson]")
            .unwrap()
            .1
            .split_once("-->")
            .unwrap()
            .0
            .trim();
        let mut original_zip = zip::ZipArchive::new(Cursor::new(reference)).unwrap();
        let mut original_xml = String::new();
        original_zip
            .by_name("Contents/section0.xml")
            .unwrap()
            .read_to_string(&mut original_xml)
            .unwrap();
        let parts = hwpjson_to_hwpx_parts(model).unwrap();
        let expected = piece(&original_xml, "<hp:footer", "<hp:p ");
        let actual = piece(&parts.section_xml, "<hp:footer", "<hp:p ");
        assert_eq!(actual, expected, "{page_type} 꼬리말 속성 및 subList");
        assert!(actual.contains(&format!("applyPageType=\"{page_type}\"")));
        assert!(actual.contains("vertAlign=\"BOTTOM\""));
        assert!(actual.contains("textWidth=\"42520\" textHeight=\"4252\""));

        let source = HwpDocument::new(reference).unwrap();
        let expected: Value = serde_json::from_str(
            &source
                .get_header_footer_native(0, false, apply as u8)
                .unwrap(),
        )
        .unwrap();
        assert_eq!(expected["exists"], true);
        assert_eq!(expected["text"], format!("FOOTER-9172-{apply}"));
        let mut pasted = HwpDocument::create_empty();
        pasted.create_blank_document().unwrap();
        pasted.paste_hwp_json_native(0, 0, 0, model).unwrap();
        for doc in [
            HwpDocument::new(&pasted.export_hwp().unwrap()).unwrap(),
            HwpDocument::new(&pasted.export_hwpx().unwrap()).unwrap(),
            pasted,
        ] {
            let footer: Value =
                serde_json::from_str(&doc.get_header_footer_native(0, false, apply as u8).unwrap())
                    .unwrap();
            assert_eq!(footer, expected, "{page_type} 꼬리말 저장·재열기");
        }
    }
}
