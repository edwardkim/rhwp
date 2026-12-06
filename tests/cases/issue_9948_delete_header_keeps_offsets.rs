//! 관계형: 머리말·꼬리말을 만들고 지운 문단을 만들기 전과 비교한다. 편집 직후와 저장 뒤를 함께 본다.
//! 주석 갱신: 2026-12-06 (KST). 렌더러·조판 코드는 바꾸지 않아 시각 측정은 없다.
//!
//! #9948: 머리말·꼬리말을 지우면 그것을 품었던 문단이 만들기 전으로 돌아간다.
//!
//! `delete_header_footer_native`는 컨트롤을 지우고 `char_count`만 8 줄였다. 머리말 뒤에 글이나
//! 컨트롤이 있으면 그 8유닛 자리가 남아, 같은 문단에서 머리말 뒤의 컨트롤이 앞으로 당겨 읽혔다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::wasm_api::HwpDocument;

/// 문단마다 (글, [(컨트롤, 글자 위치)]).
type Layout = Vec<(String, Vec<(&'static str, usize)>)>;

fn layout(doc: &HwpDocument) -> Layout {
    let paragraphs = &doc.document().sections[0].paragraphs;
    paragraphs
        .iter()
        .map(|para| {
            let controls = para
                .controls
                .iter()
                .zip(para.control_text_positions())
                .map(|(control, at)| {
                    let kind = match control {
                        Control::SectionDef(_) => "구역 정의",
                        Control::ColumnDef(_) => "단 정의",
                        Control::Header(_) => "머리말",
                        Control::Footer(_) => "꼬리말",
                        Control::Table(_) => "표",
                        Control::Field(_) => "누름틀",
                        _ => "기타",
                    };
                    (kind, at)
                })
                .collect();
            (para.text.clone(), controls)
        })
        .collect()
}

/// 세 저장 경로(`export_hwp`, `export_hwp_native`, `export_hwpx_native`)로 두 번씩 저장해
/// 다시 연 문서.
fn saved_twice(doc: &HwpDocument) -> Vec<(String, HwpDocument)> {
    type Save = fn(&HwpDocument) -> Vec<u8>;
    let paths: [(&str, Save); 3] = [
        ("export_hwp", |d| d.export_hwp().unwrap()),
        ("export_hwp_native", |d| d.export_hwp_native().unwrap()),
        ("export_hwpx_native", |d| d.export_hwpx_native().unwrap()),
    ];
    let mut out = Vec::new();
    for (name, save) in paths {
        let once = HwpDocument::from_bytes(&save(doc)).unwrap();
        let twice = HwpDocument::from_bytes(&save(&once)).unwrap();
        out.push((format!("{name} 1회"), once));
        out.push((format!("{name} 2회"), twice));
    }
    out
}

/// 구역 첫 문단 "가나다라": 글자 2에 글자처럼 취급하는 표.
fn with_table() -> HwpDocument {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().unwrap();
    doc.insert_text_native(0, 0, 0, "가나다라").unwrap();
    doc.create_table_ex_native(0, 0, 2, 2, 2, true, None, None)
        .unwrap();
    doc
}

#[test]
fn deleting_a_header_or_footer_restores_its_paragraph() {
    for is_header in [true, false] {
        let mut doc = with_table();
        let before = layout(&doc);
        let offsets_before = doc.document().sections[0].paragraphs[0]
            .char_offsets
            .clone();
        doc.create_header_footer_native(0, is_header, 0).unwrap();
        doc.delete_header_footer_native(0, is_header, 0).unwrap();
        assert_eq!(
            doc.document().sections[0].paragraphs[0].char_offsets,
            offsets_before,
            "머리말 {is_header}: 글자 자리가 만들기 전과 같다"
        );
        assert_eq!(layout(&doc), before, "머리말 {is_header}: 편집 직후");
        for (name, reopened) in saved_twice(&doc) {
            assert_eq!(
                layout(&reopened),
                before,
                "머리말 {is_header}: {name} 저장 뒤"
            );
        }
    }
}

/// 머리말을 먼저 만들어 문단 맨 앞(글자 위치 0)에 두고, 그 뒤에 글 "가나다라"와 글자 2에 글자처럼
/// 취급하는 표를 넣는다. 파일에서 읽은 문서처럼 머리말 뒤에 글과 컨트롤이 있는 문단이다.
#[test]
fn deleting_a_header_at_the_paragraph_start_keeps_the_rest_of_the_paragraph() {
    for (is_header, kind) in [(true, "머리말"), (false, "꼬리말")] {
        let mut doc = HwpDocument::create_empty();
        doc.create_blank_document_native().unwrap();
        doc.create_header_footer_native(0, is_header, 0).unwrap();
        doc.insert_text_native(0, 0, 0, "가나다라").unwrap();
        doc.create_table_ex_native(0, 0, 2, 2, 2, true, None, None)
            .unwrap();
        let first = |doc: &HwpDocument| layout(doc).into_iter().next().unwrap();
        let (text, controls) = first(&doc);
        assert_eq!(
            controls,
            [("구역 정의", 0), ("단 정의", 0), (kind, 0), ("표", 2)],
            "{kind}이 문단 맨 앞, 표 앞에 있다"
        );
        let expected = (
            text,
            controls
                .into_iter()
                .filter(|(control, _)| *control != kind)
                .collect::<Vec<_>>(),
        );
        let offsets: Vec<u32> = doc.document().sections[0].paragraphs[0]
            .char_offsets
            .iter()
            .map(|offset| offset - 8)
            .collect();

        doc.delete_header_footer_native(0, is_header, 0).unwrap();
        assert_eq!(first(&doc), expected, "{kind}: 편집 직후");
        assert_eq!(
            doc.document().sections[0].paragraphs[0].char_offsets,
            offsets,
            "{kind} 자리 8유닛이 빠진다"
        );
        for (name, reopened) in saved_twice(&doc) {
            assert_eq!(first(&reopened), expected, "{kind}: {name} 저장 뒤");
        }
    }
}
