//! 관계형. 문서 #1291의 생략된 EQEDIT 선택 문자열과 수식 줄 소속을 검사한다.
//! 주석 갱신 2026-12-25T03:03:12+09:00.
//! 원본은 HWP5에서 수식 버전·글꼴 문자열을 생략한 수식 82개를 가진 1쪽 문서다.
//! 한글 2020 인쇄본(pdf/docs1291)은 첫 두 식을 저장 줄대로 서로 다른 줄에 그린다. 화면 좌표는 고정하지 않는다.
//! 측정 2026-12-25, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율).
//! 16826677.hwp: 전체 1쪽, 1쪽 Native 98.80 / fresh WASM 98.74, 전쪽 최저 98.80 / 98.74.
//! 위 원본을 rhwp로 저장한 HWPX: 전체 1쪽, 1쪽 98.80 / 98.74, 전쪽 최저 98.80 / 98.74.
//! 나머지 검사는 합성 입력으로 저장 값만 보며 시각 측정 대상이 아니다.
//! 증거: mydocs/pr/assets/issue_1291_legacy_equation_font/
use rhwp::model::{
    control::Control,
    document::{Document, HWP5_ORIGIN_HWPX_MARKER_PATH, HWP5_ORIGIN_HWPX_PARAGRAPH_AXIS},
    paragraph::Paragraph,
};
use rhwp::parser::hwpx::{parse_hwpx, section::parse_hwpx_section};
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::serializer::hwpx::serialize_hwpx;
use rhwp::DocumentCore;
use std::io::Read;

fn section(items: &str) -> rhwp::model::document::Document {
    let xml = format!(
        r#"<hs:sec xmlns:hp="http://www.hancom.co.kr/hwpml/2011/paragraph"
        xmlns:hc="http://www.hancom.co.kr/hwpml/2011/core"
        xmlns:hs="http://www.hancom.co.kr/hwpml/2011/section">
      <hp:p id="0" paraPrIDRef="0" styleIDRef="0"><hp:run charPrIDRef="0">
        {items}<hp:t/></hp:run></hp:p></hs:sec>"#
    );
    let mut blank = DocumentCore::new_empty();
    blank.create_blank_document_native().unwrap();
    let mut doc = blank.document().clone();
    doc.sections = vec![parse_hwpx_section(&xml).unwrap()];
    doc
}

fn equations(doc: &Document) -> Vec<(bool, &str, &str)> {
    doc.sections[0].paragraphs[0]
        .controls
        .iter()
        .filter_map(|control| match control {
            Control::Equation(e) => Some((
                e.implicit_legacy_font,
                e.version_info.as_str(),
                e.font_name.as_str(),
            )),
            _ => None,
        })
        .collect()
}

fn pair() -> Document {
    let mut doc = section(
        r#"<hp:equation id="1" version="" font="" numberingType="EQUATION"><hp:script>B</hp:script></hp:equation>
        <hp:equation id="2" version="" font="" numberingType="EQUATION"><hp:script>O</hp:script></hp:equation>"#,
    );
    doc.hwpx_aux_entries.push((
        HWP5_ORIGIN_HWPX_MARKER_PATH.to_owned(),
        HWP5_ORIGIN_HWPX_PARAGRAPH_AXIS.to_vec(),
    ));
    let Control::Equation(e) = &mut doc.sections[0].paragraphs[0].controls[0] else {
        panic!()
    };
    e.implicit_legacy_font = true;
    doc
}

#[test]
fn omitted_strings_and_two_empty_strings_are_distinct_after_repeated_saves() {
    let mut doc = pair();
    for _ in 0..2 {
        let bytes = serialize_hwpx(&doc).unwrap();
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(&bytes)).unwrap();
        let mut xml = String::new();
        archive
            .by_name("Contents/section0.xml")
            .unwrap()
            .read_to_string(&mut xml)
            .unwrap();
        let xml = roxmltree::Document::parse(&xml).unwrap();
        let attrs: Vec<_> = xml
            .descendants()
            .filter(|n| n.has_tag_name("equation"))
            .map(|n| (n.attribute("version"), n.attribute("font")))
            .collect();
        assert_eq!(attrs, [(Some(""), None), (Some(""), Some(""))]);
        doc = parse_hwpx(&bytes).unwrap();
        assert_eq!(equations(&doc), [(true, "", ""), (false, "", "")]);
    }
}

#[test]
fn ordinary_hwpx_uses_schema_defaults_even_with_an_empty_version() {
    let doc = section(
        r#"<hp:equation id="3" version=""><hp:script>B</hp:script></hp:equation>
        <hp:equation id="4"><hp:script>B</hp:script></hp:equation>"#,
    );
    assert_eq!(
        equations(&doc),
        [
            (false, "", "HYhwpEQ"),
            (false, "Equation Version 60", "HYhwpEQ")
        ]
    );
}

#[test]
fn set_font_supersedes_implicit_source_after_edit() {
    let mut doc = pair();
    let Control::Equation(e) = &mut doc.sections[0].paragraphs[0].controls[0] else {
        panic!()
    };
    e.font_name = "HYhwpEQ".to_owned();
    let saved = parse_hwpx(&serialize_hwpx(&doc).unwrap()).unwrap();
    assert_eq!(equations(&saved), [(false, "", "HYhwpEQ"), (false, "", "")]);
}

#[test]
fn verification_detects_a_dropped_implicit_font() {
    let doc = pair();
    let mut changed = doc.clone();
    let Control::Equation(e) = &mut changed.sections[0].paragraphs[0].controls[0] else {
        panic!()
    };
    e.implicit_legacy_font = false;
    let diff = rhwp::serializer::hwpx::roundtrip::diff_documents(&doc, &changed);
    assert_eq!(diff.differences.len(), 1);
    assert!(diff.differences[0]
        .to_string()
        .contains("implicitLegacyFont"));
}

#[test]
fn hwp5_optional_equation_strings_survive_two_conversions_back_to_hwp() {
    let mut bytes = serialize_hwpx(&pair()).unwrap();
    for _ in 0..2 {
        let doc = DocumentCore::from_bytes(&bytes).unwrap();
        assert_eq!(equations(doc.document()), [(true, "", ""), (false, "", "")]);
        let stream = doc.export_hwp_with_adapter().unwrap();
        let reopened = DocumentCore::from_bytes(&stream).unwrap();
        assert_eq!(
            equations(reopened.document()),
            [(true, "", ""), (false, "", "")]
        );
        bytes = reopened.export_hwpx_native().unwrap();
    }
}

#[test]
fn ordinary_hwpx_fills_a_missing_equation_font_when_lowering_to_hwp() {
    let mut doc =
        section(r#"<hp:equation id="4" version="" font=""><hp:script>B</hp:script></hp:equation>"#);
    rhwp::document_core::converters::hwpx_to_hwp::convert_hwpx_to_hwp_ir(&mut doc);
    assert_eq!(equations(&doc), [(false, "", "HYhwpEQ")]);
}

const ORIGINAL: &[u8] = include_bytes!("../../samples/docs1291/16826677.hwp");

fn implicit_count(paragraphs: &[Paragraph]) -> (usize, usize) {
    let mut count = (0, 0);
    for control in paragraphs.iter().flat_map(|p| &p.controls) {
        match control {
            Control::Equation(e) => {
                count.0 += 1;
                count.1 += usize::from(e.implicit_legacy_font);
            }
            Control::Table(table) => {
                for cell in &table.cells {
                    let inner = implicit_count(&cell.paragraphs);
                    count.0 += inner.0;
                    count.1 += inner.1;
                }
            }
            _ => {}
        }
    }
    count
}

/// 수식 하나와 그 수식을 담은 가장 안쪽 칸의 상자.
fn boxes(node: &RenderNode, cell: Option<[f64; 4]>, out: &mut Vec<(String, [f64; 4], [f64; 4])>) {
    let frame = |n: &RenderNode| {
        let b = &n.bbox;
        [b.x, b.y, b.x + b.width, b.y + b.height]
    };
    let cell = match &node.node_type {
        RenderNodeType::TableCell(_) => Some(frame(node)),
        _ => cell,
    };
    if let RenderNodeType::Equation(e) = &node.node_type {
        out.push((
            e.script.clone(),
            frame(node),
            cell.expect("원본 수식은 모두 칸 안"),
        ));
    }
    for child in &node.children {
        boxes(child, cell, out);
    }
}

#[test]
fn original_equations_keep_omission_after_two_saves() {
    let mut bytes = ORIGINAL.to_vec();
    for pass in 0..3 {
        let core = DocumentCore::from_bytes(&bytes).unwrap();
        assert_eq!(
            implicit_count(&core.document().sections[0].paragraphs),
            (82, 82),
            "{pass}"
        );
        bytes = core.export_hwpx_native().unwrap();
    }
}

#[test]
fn original_equations_stay_on_their_stored_rows_after_two_saves() {
    let mut bytes = ORIGINAL.to_vec();
    for pass in 0..3 {
        let core = DocumentCore::from_bytes(&bytes).unwrap();
        let mut all = Vec::new();
        boxes(
            &core.build_page_render_tree(0).unwrap().root,
            None,
            &mut all,
        );
        assert_eq!(all.len(), 82, "{pass}");
        let first = all.iter().position(|e| e.0 == "l=a(L-L_O)").unwrap();
        let (_, upper, _) = &all[first];
        let (script, lower, cell) = &all[first + 1];
        assert!(script.starts_with("b-b_O = beta"), "{script}");
        // 저장 줄 0과 8이 두 식을 다른 줄에 둔다.
        assert!(upper[3] <= lower[1] + 2.0, "{pass} {upper:?} {lower:?}");
        assert!(
            (upper[0] - lower[0]).abs() <= 2.0,
            "{pass} {upper:?} {lower:?}"
        );
        assert!(lower[2] <= cell[2], "{pass} {lower:?} {cell:?}");
        bytes = core.export_hwpx_native().unwrap();
    }
}

#[test]
fn missing_legacy_face_draws_minus_instead_of_a_public_hyphen() {
    let core = DocumentCore::from_bytes(ORIGINAL).unwrap();
    let svg = core.render_page_svg_native(0).unwrap();
    // 저장소에 구형 수식 face가 없으므로, 그 face의 '-' 코드가 남으면 붙임표로 보인다.
    let raw = svg
        .split("<text")
        .filter(|t| t.contains("RHWP Hancom Legacy Equation") && t.contains(">-</text>"))
        .count();
    assert_eq!(raw, 0);
    assert!(svg.contains(">\u{2212}</text>"));
}
