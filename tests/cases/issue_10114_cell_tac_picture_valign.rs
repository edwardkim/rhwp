//! 관계형·고정형 회귀. 저장 줄 없는 칸 문단의 글자처럼 취급 그림과 칸 세로 가운데 정렬(#10114).
//! 주석 갱신: 2026-12-09 09:50 KST(+09:00), 새 파일.
//!
//! 측정일 2026-12-09, `scripts/visual_sweep.py --silhouette-only` 96 DPI raw
//! (`silhouette_raw_match_percent`, 색상 경계 보정 전 2px 내용 실루엣). 기준은 한/글 2020
//! Print(`pdf/issue10114/cell_tac_pictures-hancom2020.pdf`, 1쪽). 원본 1쪽 중 1쪽:
//! Native 99.67% / fresh WASM 99.57%(수정 전 devel Native 87.21%). 전쪽 최저값도 같다.
//! 정식 증거: `mydocs/pr/assets/issue_10114/`.
//!
//! 재현물 `samples/issue10114/cell_tac_pictures.hwp` 는 공개 조례 서식(구미시 상징물 조례
//! 별표 2)에서 2행의 문단 기준 자리차지 그림 하나만 뺀 HWP 다(별건: 그 그림이 줄 없는 글
//! 호스트 줄과 원점을 공유하지 않아 행이 늘어나는 문제). 4행 왼쪽 칸은 세로 가운데 정렬이고
//! 「그림 4. 색상」 줄 아래 저장 줄 없는 문단 넷이 각각 글자처럼 취급한 색 막대 그림
//! (2551HU)을 담으며, 그 사이 빈 문단(lh 1200HU, 줄간격 −600HU)이 하나씩 있다.
//!
//! 수정 전에는 세로 정렬 높이가 그림 문단을 400HU 자리 줄로 세어, 내용이 그림 높이와의 차이
//! 만큼 아래로 내려가 마지막 막대가 칸 밖으로 나갔다. 기대 관계:
//! - 막대 넷은 모두 칸 안(안 여백 안쪽)에 있고 위에서 아래로 겹치지 않는다.
//! - 막대 간격 = 그림 높이 + 빈 문단 점유(1200 − 600HU), 저장 원본 값에서 계산한다.
//! - 내용(제목 줄 위끝 ~ 마지막 막대 바닥)이 칸 안에서 가운데: 위 여유 = 아래 여유.
//! - 쪽수는 한/글 Print 와 같은 1쪽(고정형).
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const FIXTURE: &str = "samples/issue10114/cell_tac_pictures.hwp";
const HU: f64 = 96.0 / 7200.0;
const BAR_H_PX: f64 = 2551.0 * HU;
/// 막대 사이 빈 문단 점유: lh 1200HU + 줄간격 −600HU.
const GAP_PARA_PX: f64 = (1200.0 - 600.0) * HU;
const TOL_PX: f64 = 1.0;

#[derive(Debug, Clone, Copy)]
struct Rect {
    y: f64,
    h: f64,
}

impl Rect {
    fn bottom(&self) -> f64 {
        self.y + self.h
    }
}

#[derive(Debug)]
struct BarCell {
    cell: Rect,
    first_line: Rect,
    bars: Vec<Rect>,
}

fn bar_cell() -> (usize, BarCell) {
    fn rect(n: &RenderNode) -> Rect {
        Rect {
            y: n.bbox.y,
            h: n.bbox.height,
        }
    }
    fn collect(n: &RenderNode, lines: &mut Vec<Rect>, images: &mut Vec<Rect>) {
        match &n.node_type {
            RenderNodeType::TextLine(_) => lines.push(rect(n)),
            RenderNodeType::Image(_) => images.push(rect(n)),
            _ => {}
        }
        for c in &n.children {
            collect(c, lines, images);
        }
    }
    fn walk(n: &RenderNode, out: &mut Vec<BarCell>) {
        if matches!(n.node_type, RenderNodeType::TableCell(_)) {
            let mut lines = Vec::new();
            let mut images = Vec::new();
            collect(n, &mut lines, &mut images);
            if images.len() == 4 {
                lines.sort_by(|a, b| a.y.total_cmp(&b.y));
                images.sort_by(|a, b| a.y.total_cmp(&b.y));
                out.push(BarCell {
                    cell: rect(n),
                    first_line: *lines.first().expect("제목 줄"),
                    bars: images,
                });
            }
            return;
        }
        for c in &n.children {
            walk(c, out);
        }
    }
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(FIXTURE);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("문서 로드");
    let pages = core.page_count();
    let mut cells = Vec::new();
    for page in 0..pages {
        let tree = core.build_page_render_tree(page).expect("render tree");
        walk(&tree.root, &mut cells);
    }
    assert_eq!(cells.len(), 1, "막대 그림 넷을 담은 칸 하나: {cells:?}");
    (pages as usize, cells.pop().unwrap())
}

#[test]
fn unstored_tac_picture_paragraphs_count_picture_height_in_cell_valign() {
    let (pages, c) = bar_cell();
    assert_eq!(pages, 1, "한/글 2020 Print 와 같은 1쪽");

    for (i, bar) in c.bars.iter().enumerate() {
        assert!(
            (bar.h - BAR_H_PX).abs() <= TOL_PX,
            "막대 {i} 높이 {} ≠ 저장 높이 {BAR_H_PX}",
            bar.h
        );
        assert!(
            bar.y >= c.cell.y && bar.bottom() <= c.cell.bottom() + 0.01,
            "막대 {i}({:.2}~{:.2})가 칸({:.2}~{:.2}) 안에 있어야 한다",
            bar.y,
            bar.bottom(),
            c.cell.y,
            c.cell.bottom()
        );
    }
    for w in c.bars.windows(2) {
        let step = w[1].y - w[0].y;
        assert!(
            (step - (BAR_H_PX + GAP_PARA_PX)).abs() <= TOL_PX,
            "막대 간격 {step:.2} ≠ 그림 높이 + 빈 문단 점유 {:.2}",
            BAR_H_PX + GAP_PARA_PX
        );
    }
    assert!(
        c.first_line.bottom() <= c.bars[0].y + 0.01,
        "제목 줄이 첫 막대 위에 있어야 한다"
    );

    let top_room = c.first_line.y - c.cell.y;
    let bottom_room = c.cell.bottom() - c.bars[3].bottom();
    assert!(
        (top_room - bottom_room).abs() <= 2.0 * TOL_PX,
        "세로 가운데: 위 여유 {top_room:.2} 와 아래 여유 {bottom_room:.2} 가 같아야 한다"
    );
}
