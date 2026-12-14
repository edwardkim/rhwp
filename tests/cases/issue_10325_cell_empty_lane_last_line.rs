//! 관계형·고정형 — 표 셀 문단의 같은 행 빈 조각 앞 줄은 문단 마지막 줄이라 양쪽 정렬로 늘리지 않아 「인」 상자 앞에서 끝난다(관계형), 전체 쪽수 = 한컴 1쪽(고정형).
//! 주석 갱신: 2026-12-14 22:57 KST (신규 파일).
//! 측정: 2026-12-14, 수정 소스(upstream/devel fb0b80dd14 위 paragraph_layout.rs 변경), `scripts/visual_sweep.py
//! --silhouette-only --compat 2024 --dpi 96`(silhouette_raw_match_percent, 한컴 2024 Print PDF 기준, 전체 1쪽 = 한컴 1쪽).
//! 1쪽 Native 92.60 · fresh WASM 92.61(devel 86.16), 전쪽 최저 Native 92.60 · WASM 92.61.
//! 남은 차이는 글꼴(문서 `신명 태명조` HFT 를 한컴은 자체 프로그램으로, rhwp 는 `HY신명조` 로 그림 — 제목·본문 글리프 모양과
//! 굵은 서명 줄의 HFT 굵기 전진 약 0.054em)뿐이며 서명 줄 첫 글자·줄 위치·「인」 상자는 PDF 와 같다. 좌표 고정 검사는 두지 않는다.
//! 증거: samples/issue10325/mapo_appointment_cell_empty_lane.hwp, pdf/issue10325/mapo_appointment_cell_empty_lane-2024.pdf,
//! mydocs/pr/assets/issue_10325/{native,wasm}/.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::paragraph::LineSeg;
use rhwp::renderer::layout::{EmbeddedTextMeasurer, TextMeasurer};
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue10325/mapo_appointment_cell_empty_lane.hwp";

fn core() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).unwrap_or_else(|e| panic!("parse {SAMPLE}: {e:?}"))
}

fn walk<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
    out.push(node);
    for child in &node.children {
        walk(child, out);
    }
}

fn has_text(node: &RenderNode, needle: &str) -> bool {
    matches!(&node.node_type, RenderNodeType::TextRun(run) if run.display_or_text().contains(needle))
        || node.children.iter().any(|child| has_text(child, needle))
}

#[test]
fn cell_line_before_same_row_empty_lane_is_last_line() {
    let core = core();
    assert_eq!(core.page_count(), 1, "한컴 2024 Print 와 같은 1쪽");

    // 바깥 표 셀의 마지막 문단: 줄 0 = 「서 울 … 의 장」(양쪽 정렬), 줄 1 = 같은 vpos 에서
    // 「인」 상자 오른쪽의 빈 조각(글자 없음, 빈 조각 비트). 줄 1 은 다음 글줄이 아니므로
    // 줄 0 이 문단 마지막 줄이다 — 한컴은 자연 폭으로 그린다.
    let outer = core.document().sections[0]
        .paragraphs
        .iter()
        .flat_map(|para| para.controls.iter())
        .find_map(|control| match control {
            Control::Table(table) => Some(table),
            _ => None,
        })
        .expect("본문의 바깥 표");
    let para = outer.cells[0].paragraphs.last().expect("셀 마지막 문단");
    assert!(para.text.contains("서 울 특 별 시"), "서명 줄 문단");
    assert_eq!(para.line_segs.len(), 2);
    let (line, lane) = (&para.line_segs[0], &para.line_segs[1]);
    assert_eq!(lane.vertical_pos, line.vertical_pos, "같은 물리 행");
    assert_ne!(lane.tag & LineSeg::TAG_EMPTY_SEGMENT, 0, "줄 1 은 빈 조각");
    assert!(
        lane.text_start as usize >= para.text.encode_utf16().count(),
        "빈 조각은 글자 뒤(문단 끝 표시 위치)에서 시작해 글자가 없다"
    );

    let tree = core.build_page_render_tree(0).expect("1쪽 렌더 트리");
    let mut nodes = Vec::new();
    walk(&tree.root, &mut nodes);
    let stamp: BoundingBox = nodes
        .iter()
        .filter(|node| matches!(node.node_type, RenderNodeType::Table(_)) && has_text(node, "인"))
        .map(|node| node.bbox)
        .min_by(|a, b| (a.width * a.height).total_cmp(&(b.width * b.height)))
        .expect("「인」 상자 표");
    // 줄 끝 공백은 정렬 폭에 들지 않으므로 마지막 보이는 글자의 오른끝으로 판정한다.
    let measurer = EmbeddedTextMeasurer;
    let visible_rights: Vec<f64> = nodes
        .iter()
        .filter(|node| {
            node.bbox.y + node.bbox.height > stamp.y && node.bbox.y < stamp.y + stamp.height
        })
        .filter_map(|node| match &node.node_type {
            RenderNodeType::TextRun(run)
                if run
                    .display_or_text()
                    .chars()
                    .any(|c| "서울특별시마포구의회장".contains(c)) =>
            {
                let text = run.display_or_text();
                let visible = text.trim_end().chars().count();
                let positions = run
                    .layout_positions
                    .clone()
                    .unwrap_or_else(|| measurer.compute_char_positions(text, &run.style));
                Some(node.bbox.x + positions[visible])
            }
            _ => None,
        })
        .collect();
    assert!(
        !visible_rights.is_empty(),
        "서명 줄 글자가 「인」 상자 행에 있다"
    );
    let text_right = visible_rights.iter().copied().fold(f64::MIN, f64::max);
    assert!(
        text_right <= stamp.x + 0.5,
        "서명 줄 끝({text_right:.1})이 「인」 상자 왼쪽({:.1})을 넘지 않는다 — 마지막 줄은 늘리지 않는다",
        stamp.x
    );
}
