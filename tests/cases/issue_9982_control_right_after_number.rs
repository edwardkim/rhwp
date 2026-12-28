//! 2026-12-29T02:51:54+09:00 저장 줄이 없는 합성 HWP의 각주·미주 문단이 단 안에서 줄을 바꾸는지 검사한다.
//! 직전 변경 2026-12-29T02:47:21+09:00 (bc37c4a02b559aedd12377e8fd618566844de4f3).
//! [관계형 회귀] 자동 번호 바로 뒤에 있는 컨트롤을 번호 다음 자리에서 읽는다.
//! 주석 갱신 2026-12-07 11:36:30 KST. 직전 파일 변경 2026-12-07T10:03:32+09:00 `9746ca6782`.
//! 2026-12-07 한컴 2024 Print와 96 DPI·2px raw 실루엣을 대조했다.
//! 쪽 번호·각주 번호 바로 뒤 수식 각 1쪽은 Native와 fresh WASM 모두 100.00%였다.
//! 전쪽 TSV, 비교 PNG 및 기준 인쇄는 mydocs/pr/assets/arcsolver-20261207/README.md에 있다.
//!
//! 번호는 자리표 글자 한 칸과 원시 8유닛을 차지한다. 번호 판별은 자리표 다음 글자가 정확히
//! 8유닛 뒤에 있을 때만 맞아서, 바로 뒤 컨트롤의 8유닛이 더해진 16유닛 틈에서는 번호를
//! 알아보지 못했다. 그래서 번호가 한 칸 뒤로, 뒤 컨트롤은 문단 끝으로 밀렸다.
//! 각주·미주 문단은 번호로 시작하므로 번호 바로 뒤에 수식을 두면 이렇게 된다.
//! 2026-12-29T02:47:18+09:00 미주 보강. 직전 변경 2026-12-07T11:37:01+09:00 (abd218ced20d6a8824ade35b5be58d145f85d76c).
//! 빈 문서의 미주에 자동 번호와 두 수식을 넣고 렌더 트리에서 구분 기호의 상대 위치를 검사한다.
#![cfg(not(target_arch = "wasm32"))]

use std::io::{Cursor, Read, Write};

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::paragraph::Paragraph;

const EQUATION: &str = concat!(
    r#"<hp:equation id="1" zOrder="0" numberingType="EQUATION" textWrap="TOP_AND_BOTTOM" "#,
    r#"textFlow="BOTH_SIDES" lock="0" dropcapstyle="None" version="Equation Version 60" "#,
    r##"baseLine="86" textColor="#000000" baseUnit="1000" lineMode="CHAR" font="HYhwpEQ">"##,
    r#"<hp:script>x</hp:script><hp:sz width="600" widthRelTo="ABSOLUTE" height="975" "#,
    r#"heightRelTo="ABSOLUTE"/><hp:pos treatAsChar="1" affectLSpacing="0" flowWithText="1" "#,
    r#"allowOverlap="0" holdAnchorAndSO="0" vertRelTo="PARA" horzRelTo="PARA" vertAlign="TOP" "#,
    r#"horzAlign="LEFT" vertOffset="0" horzOffset="0"/><hp:outMargin left="56" right="56" "#,
    r#"top="0" bottom="0"/></hp:equation>"#
);

const PAGE_NUMBER: &str = concat!(
    r#"<hp:ctrl><hp:autoNum num="1" numType="PAGE"><hp:autoNumFormat type="DIGIT" "#,
    r#"userChar="" prefixChar="" suffixChar="" supscript="0"/></hp:autoNum></hp:ctrl>"#
);

/// 문단 글과 번호·수식의 (종류, 글자 위치).
fn content(p: &Paragraph) -> (String, Vec<(&'static str, usize)>) {
    let controls = p
        .controls
        .iter()
        .zip(p.control_text_positions())
        .filter_map(|(control, at)| match control {
            Control::AutoNumber(_) => Some(("번호", at)),
            Control::Equation(_) => Some(("수식", at)),
            _ => None,
        });
    (p.text.clone(), controls.collect())
}

/// HWPX로 저장한 본문 XML을 고쳐 다시 연다.
fn rewrite_section(core: &DocumentCore, edit: impl Fn(&str) -> String) -> DocumentCore {
    let bytes = core.export_hwpx_native().unwrap();
    let mut input = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut output = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for i in 0..input.len() {
        let mut entry = input.by_index(i).unwrap();
        let mut data = Vec::new();
        entry.read_to_end(&mut data).unwrap();
        let name = entry.name().expect("HWPX ZIP 엔트리 이름").to_string();
        if name == "Contents/section0.xml" {
            let xml = String::from_utf8(data).unwrap();
            let edited = edit(&xml);
            assert_ne!(edited, xml, "본문 XML을 고치지 못했다");
            data = edited.into_bytes();
        }
        output
            .start_file(
                name,
                zip::write::SimpleFileOptions::default().compression_method(entry.compression()),
            )
            .unwrap();
        output.write_all(&data).unwrap();
    }
    DocumentCore::from_bytes(&output.finish().unwrap().into_inner()).unwrap()
}

fn blank_with(text: &str) -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, text).unwrap();
    core
}

/// 같은 문단을 열었을 때와 HWP·HWPX로 저장해 다시 열었을 때 본다.
fn check(
    core: &DocumentCore,
    paragraph: impl Fn(&DocumentCore) -> Paragraph,
    want: (&str, Vec<(&'static str, usize)>),
) {
    let want = (want.0.to_string(), want.1);
    let hwp = DocumentCore::from_bytes(&core.export_hwp_native().unwrap()).unwrap();
    let hwpx = DocumentCore::from_bytes(&core.export_hwpx_native().unwrap()).unwrap();
    let mut broken = Vec::new();
    for (state, doc) in [("연 직후", core), ("HWP 저장", &hwp), ("HWPX 저장", &hwpx)] {
        let got = content(&paragraph(doc));
        if got != want {
            broken.push(format!("{state}: {got:?}, 기대 {want:?}"));
        }
    }
    assert!(broken.is_empty(), "{}", broken.join("\n"));
}

#[test]
fn an_equation_right_after_a_page_number_stays_after_it() {
    let core = rewrite_section(&blank_with("앞뒤"), |xml| {
        xml.replacen(
            "<hp:t>앞뒤</hp:t>",
            &format!("<hp:t>앞</hp:t>{PAGE_NUMBER}{EQUATION}<hp:t>뒤</hp:t>"),
            1,
        )
    });
    check(
        &core,
        |doc| doc.document().sections[0].paragraphs[0].clone(),
        ("앞 뒤", vec![("번호", 1), ("수식", 2)]),
    );
}

#[test]
fn an_equation_right_after_a_footnote_number_stays_after_it() {
    let mut core = blank_with("가나");
    core.insert_footnote_native(0, 0, 1).unwrap();
    let core = rewrite_section(&core, |xml| {
        xml.replacen(
            "</hp:autoNum></hp:ctrl><hp:t> </hp:t>",
            &format!("</hp:autoNum></hp:ctrl>{EQUATION}<hp:t> 풀이</hp:t>"),
            1,
        )
    });
    let note = |doc: &DocumentCore| {
        doc.document().sections[0].paragraphs[0]
            .controls
            .iter()
            .find_map(|c| match c {
                Control::Footnote(f) => Some(f.paragraphs[0].clone()),
                _ => None,
            })
            .expect("각주")
    };
    check(&core, note, ("  풀이", vec![("번호", 0), ("수식", 1)]));
}

#[test]
fn a_number_followed_by_text_still_reads_as_before() {
    let mut core = blank_with("가나");
    core.insert_footnote_native(0, 0, 1).unwrap();
    let note = |doc: &DocumentCore| {
        doc.document().sections[0].paragraphs[0]
            .controls
            .iter()
            .find_map(|c| match c {
                Control::Footnote(f) => Some(f.paragraphs[0].clone()),
                _ => None,
            })
            .expect("각주")
    };
    check(&core, note, ("  ", vec![("번호", 0)]));
}

#[test]
fn endnote_marker_keeps_inline_equations_on_both_sides_of_the_separator() {
    use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

    fn positions(node: &RenderNode, equations: &mut Vec<f64>, separators: &mut Vec<f64>) {
        match &node.node_type {
            RenderNodeType::Equation(_) => equations.push(node.bbox.x),
            RenderNodeType::TextRun(run) if run.text.trim() == "," => separators.push(node.bbox.x),
            _ => {}
        }
        for child in &node.children {
            positions(child, equations, separators);
        }
    }

    let mut core = blank_with("가나");
    core.insert_endnote_native(0, 0, 1).unwrap();
    let core = rewrite_section(&core, |xml| {
        let second = EQUATION
            .replace("id=\"1\"", "id=\"2\"")
            .replace(">x<", ">y<");
        let marker = "</hp:autoNum></hp:ctrl>";
        assert!(xml.contains(marker));
        xml.replacen(
            marker,
            &format!("{marker}{EQUATION}<hp:t>,</hp:t>{second}<hp:t> 끝</hp:t>"),
            1,
        )
    });
    let mut equations = Vec::new();
    let mut separators = Vec::new();
    positions(
        &core.build_page_render_tree(0).unwrap().root,
        &mut equations,
        &mut separators,
    );
    equations.sort_by(f64::total_cmp);
    assert_eq!(equations.len(), 2);
    assert_eq!(separators.len(), 1);
    assert!(
        equations[0] < separators[0] && separators[0] < equations[1],
        "{equations:?} {separators:?}"
    );
}

#[test]
fn note_host_without_stored_lines_wraps_inside_the_body_column() {
    use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

    fn collect(node: &RenderNode, lines: &mut Vec<f64>, column: &mut Option<f64>) {
        match &node.node_type {
            RenderNodeType::Column(_) => *column = Some(node.bbox.x + node.bbox.width),
            RenderNodeType::TextRun(t) if t.text.contains("한글") => {
                assert!(node.bbox.x + node.bbox.width <= column.unwrap() + 1.0);
                lines.push(node.bbox.y);
            }
            _ => {}
        }
        for child in &node.children {
            collect(child, lines, column);
        }
    }

    for endnote in [true, false] {
        let mut source = blank_with("앞");
        source.split_paragraph_native(0, 0, 1, None).unwrap();
        source
            .insert_text_native(0, 1, 0, &"한글".repeat(100))
            .unwrap();
        if endnote {
            source.insert_endnote_native(0, 1, 5).unwrap();
        } else {
            source.insert_footnote_native(0, 1, 5).unwrap();
        }
        let mut doc = source.document().clone();
        let sec = &mut doc.sections[0];
        sec.raw_stream = None;
        for para in &mut sec.paragraphs {
            para.line_segs.clear();
        }
        let bytes = rhwp::serializer::cfb_writer::serialize_hwp(&doc).unwrap();
        let core = DocumentCore::from_bytes(&bytes).unwrap();
        let mut lines = Vec::new();
        collect(
            &core.build_page_render_tree(0).unwrap().root,
            &mut lines,
            &mut None,
        );
        lines.sort_by(f64::total_cmp);
        lines.dedup();
        assert!(lines.len() > 1, "endnote={endnote}, {lines:?}");
    }
}
