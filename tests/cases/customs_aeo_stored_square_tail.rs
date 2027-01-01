//! 관계형·고정형. 관세청 AEO 7쪽의 어울림 표 괘선과 칸 안의 글줄, 전체 쪽수를 검사한다.
//! 주석 갱신 2027-01-01T20:36:38+09:00. 직전 변경 3d29df8319 2027-01-01 19:16:59 +0900.
//! 원 PR 보정 전 마지막 변경 82ab6fed1b 2026-12-14 17:16:26 +0900.
//! 2027-01-01 한컴 2020 Print 96 DPI 2px 보정 전 실루엣 Native / fresh WASM 7쪽 99.81/99.92%,
//! 전체 9쪽 최저 97.96/98.19%. mydocs/pr/assets/edit-flow-11228/README.md 참조.
//! 한컴 2020 독립 Print와 96 DPI로 렌더링한 2px 실루엣 원값을 비교했다.
//! - 156793437 (한컴 PDF와 같은 쪽 번호)
//!   2026-12-13 18:23 KST Native Skia 7쪽 99.81%, 전체 9쪽 최저 98.61%.
//!   `mydocs/pr/assets/customs-aeo-chart-numlit/head/native/437_silhouette.tsv`
//!   2026-12-13 18:31 KST fresh WASM Canvas2D 7쪽 99.80%, 전체 9쪽 최저 98.55%.
//!   `mydocs/pr/assets/customs-aeo-chart-numlit/head/wasm/437_silhouette.tsv`
//!
//! 2026-12-13 한컴 2020 독립 Print와 PDFium 96dpi 보정 전 실루엣 비교.
//! 기준 4f21e105a53 Native 7쪽 97.82%, 전체 9쪽 최저 93.64%.
//! 근거는 mydocs/pr/assets/customs-aeo-chart-numlit/README.md에 있다.
//!
//! 표 밖만 편집한 문서의 기대값은 저장된 행 높이 7105 HWPUNIT이다. 한글 2024는 원본과, 2번째 문단에
//! 글자 하나를 넣어 저장한 문서의 7쪽 표 괘선을 모두 같은 자리에 인쇄한다(마지막 두 괘선 949.5px, 1044.0px).
//!
//! 원본의 행별 선언 합은 69,100 HU이고 개체 높이는 68,729 HU다.
//! 한컴 7쪽의 앞 아홉 행은 저장 높이를 유지하고 마지막 행만 약 94.6px다.
//! 아래 변형은 같은 표의 저장 정보 수용 경계를 검사하는 합성 대조군이다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::{
    control::Control,
    document::Section,
    shape::TextWrap,
    table::{Table, TablePageBreak},
};
use rhwp::renderer::{
    composer::compose_section,
    height_measurer::HeightMeasurer,
    render_tree::{RenderNode, RenderNodeType},
    style_resolver::resolve_styles,
};
use rhwp::DocumentCore;

const INPUT: &[u8] = include_bytes!(
    "../../samples/customs-aeo-chart-numlit/156793437-aeo-formatted-numlit-chart.hwpx"
);
const HOST: usize = 82;
const HU_PER_PX: f64 = 7200.0 / 96.0;

fn bottom(node: &RenderNode) -> f64 {
    node.bbox.y + node.bbox.height
}

#[test]
fn customs_aeo_page_seven_keeps_all_rows_and_text_inside_the_body() {
    let core = DocumentCore::from_bytes(INPUT).expect("관세청 보도자료");
    assert_eq!(core.page_count(), 9);
    let Control::Table(source) = &core.document().sections[0].paragraphs[HOST].controls[0] else {
        panic!("붙임 3 표");
    };
    assert_eq!(source.common.text_wrap, TextWrap::Square);
    let mut heights = source.get_raw_row_heights();
    assert_eq!(heights.len(), 10);
    let surplus = heights.iter().sum::<u32>() - source.common.height;
    assert!(surplus > 0);
    heights[9] -= surplus;

    let tree = core.build_page_render_tree(6).expect("7쪽");
    let body = tree
        .root
        .children
        .iter()
        .find(|n| matches!(n.node_type, RenderNodeType::Body { .. }))
        .expect("본문");
    let table = body
        .children
        .iter()
        .flat_map(|column| &column.children)
        .find(|n| matches!(&n.node_type, RenderNodeType::Table(t) if t.para_index == Some(HOST)))
        .expect("7쪽 붙임 3 표");
    assert!(bottom(table) <= bottom(body), "표가 본문 아래로 넘쳤다");
    assert!((table.bbox.height - f64::from(source.common.height) / HU_PER_PX).abs() <= 0.5);

    let mut seen = std::collections::BTreeSet::new();
    for node in &table.children {
        let RenderNodeType::TableCell(cell) = &node.node_type else {
            continue;
        };
        let (row, col) = (cell.row, cell.col);
        assert!(seen.insert((row, col)), "중복된 칸 ({row}, {col})");
        let source_cell = source.cell_at(row, col).expect("원본 칸");
        let index = usize::from(row);
        let top = table.bbox.y + f64::from(heights[..index].iter().sum::<u32>()) / HU_PER_PX;
        assert!((node.bbox.y - top).abs() <= 0.5, "{row}행 위끝");
        assert!(
            (node.bbox.height - f64::from(heights[index]) / HU_PER_PX).abs() <= 0.5,
            "{row}행 높이"
        );

        let mut actual = Vec::new();
        for line in node
            .children
            .iter()
            .filter(|n| matches!(n.node_type, RenderNodeType::TextLine(_)))
        {
            assert!(
                line.bbox.y >= node.bbox.y && bottom(line) <= bottom(node),
                "칸 ({row}, {col}) 글줄 침범"
            );
            let mut text = String::new();
            for child in &line.children {
                if let RenderNodeType::TextRun(run) = &child.node_type {
                    text.push_str(&run.text);
                }
            }
            actual.push(text);
        }

        // 강제 줄바꿈은 TextRun에 출력되는 문자가 아니라 두 TextLine의 경계다.
        // 원본의 줄별 문자열과 비교해 글자뿐 아니라 줄의 소유와 순서도 검사한다.
        let mut expected = Vec::new();
        for para in &source_cell.paragraphs {
            let chars: Vec<_> = para.text.chars().collect();
            let mut start = 0;
            for i in 0..para.line_segs.len() {
                let end = if i + 1 == para.line_segs.len() {
                    chars.len()
                } else {
                    para.utf16_pos_to_char_idx(para.line_seg_text_start(i + 1))
                };
                let line = &chars[start..end];
                expected.push(
                    line.strip_suffix(&['\n'])
                        .unwrap_or(line)
                        .iter()
                        .collect::<String>(),
                );
                start = end;
            }
            assert_eq!(start, chars.len(), "원본 칸 ({row}, {col})의 저장 줄 범위");
        }
        assert_eq!(
            actual, expected,
            "칸 ({row}, {col}) 줄별 글자 누락·중복·순서"
        );
    }
    assert_eq!(seen.len(), 30);
}

#[test]
fn customs_aeo_only_reclaims_unused_tail_in_an_intact_stored_frame() {
    let doc = rhwp::parser::parse_document(INPUT).unwrap();
    let styles = resolve_styles(&doc.doc_info, 96.0);
    let host = &doc.sections[0].paragraphs[HOST];
    let measure = |edited: bool, change: fn(&mut Table)| {
        let mut section = Section {
            paragraphs: vec![host.clone()],
            ..Default::default()
        };
        let Control::Table(table) = &mut section.paragraphs[0].controls[0] else {
            panic!("붙임 3 표");
        };
        change(table);
        let composed = compose_section(&section);
        let measured = HeightMeasurer::new(96.0)
            .with_hwpx_stored_layout(true)
            .with_session_edited(edited)
            .measure_section(&section.paragraphs, &composed, &styles, None);
        let rows = &measured
            .get_measured_table(0, 0)
            .expect("표 측정")
            .row_heights;
        (rows[9] * HU_PER_PX).round() as i32
    };
    // 앞 9행 합 61,624 HU. 원본 마지막 행 7,476 HU 중 7,105 HU를 쓴다.
    assert_eq!(measure(false, |_| {}), 7105);
    assert_eq!(
        measure(false, |t| t.common.text_wrap = TextWrap::TopAndBottom),
        7105,
        "기존 자리차지 표"
    );
    // 마지막 글줄 1,100 HU와 안 여백 282 HU를 포함해 딱 맞는 경계와 1 HU 초과.
    fn move_last(t: &mut Table, y: i32) {
        t.cell_at_mut(9, 2).unwrap().paragraphs[2].line_segs[2].vertical_pos = y;
    }
    assert_eq!(measure(false, |t| move_last(t, 5723)), 7105);
    assert!(
        measure(false, |t| move_last(t, 5724)) >= 7476,
        "안 여백 침범"
    );
    assert!(
        measure(false, |t| move_last(t, 0)) >= 7476,
        "마지막 줄이 쪽 경계에서 되감긴 표"
    );
    // 표 밖을 편집해도 글이 그대로인 표는 연 화면과 행 높이가 같고, 이 표의 칸을 편집하면 다시 잰다.
    assert_eq!(measure(true, |_| {}), 7105, "표 밖을 편집한 문서");
    assert!(
        measure(true, |t| t.cells[0].dirty_flag = true) >= 7476,
        "편집한 문서에서 이 표의 칸을 고침"
    );
    assert!(
        measure(false, |t| t.cells[0].dirty_flag = true) >= 7476,
        "앞 칸 편집"
    );
    assert!(
        measure(false, |t| t.cells[0].width -= 1) >= 7476,
        "불완전한 열 폭"
    );
    assert!(
        measure(false, |t| t.page_break = TablePageBreak::CellBreak) >= 7476,
        "셀 단위 나눔"
    );
}
