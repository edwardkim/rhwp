//! 관계형·고정형 회귀. 저장 줄 없는 칸 글 문단의 자리차지 그림과 글줄의 문단 원점 공유(#10124).
//! 주석 갱신: 2026-12-10 13:08 KST(+09:00). 직전 파일 변경 커밋 `5c09a6c0f1`(2026-12-09 14:05 +09:00).
//!
//! 측정일 2026-12-10(#10123 같은 줄 점유 보정 반영 head), `scripts/visual_sweep.py
//! --silhouette-only --compat 2022` 96 DPI raw(`silhouette_raw_match_percent`, 색상 경계 보정 전
//! 2px 내용 실루엣). 기준은 한/글 2020 Print(`pdf/issue10124/gumi_symbol_mascot_cell-hancom2020.pdf`,
//! 1쪽). 원본 1쪽 중 1쪽: Native 99.68% / fresh WASM 99.68%. rhwp 로 HWP 저장·재열기한 사본도
//! 1쪽, Native 99.68% / fresh WASM 99.68%. 전쪽 최저값도 같다(수정 전 devel+#10123 Native 2쪽,
//! 1쪽 53.79%, 2026-12-09 측정). 정식 증거: `mydocs/pr/assets/issue_10124/`.
//!
//! 재현물 `samples/issue10124/gumi_symbol_mascot_cell.hwp` 는 공개 조례 서식(구미시 상징물
//! 조례 별표 2) 원본 그대로다. 2행 왼쪽 칸(세로 가운데 정렬, 선언 높이 22753HU)의 첫 문단은
//! 저장 줄 없이 「(1)기본형」 글줄과 문단 기준 자리차지(TopAndBottom) 마스코트 그림(세로
//! 오프셋 1465HU, 높이 19440HU)을 담고, 뒤에 빈 문단(lh 1000HU) 하나가 있다.
//!
//! 한/글이 같은 문서를 HWPX 로 저장한 줄 정보는 호스트 줄 vpos 0·lh 1000, 다음 문단 vpos
//! 20905(= 오프셋 + 그림 높이)다. 곧 오프셋(1465) ≥ 글줄 높이(1000)라 글줄은 그림 위 공간에
//! 놓이고, 그림은 문단 원점 + 오프셋에, 문단 점유는 오프셋 + 그림 높이다. 수정 전 rhwp 는
//! 글줄 전진과 그림 띠를 더해 행이 23px 늘고 문서가 2쪽이 되었다. 기대 관계:
//! - 쪽수는 한/글 Print 와 같은 1쪽(고정형).
//! - 마스코트 위끝 = 「(1)기본형」 글줄 위끝 + 세로 오프셋(원본 값에서 계산).
//! - 2행은 내용(21905HU + 안 여백)이 선언 높이에 들어가므로 늘지 않는다.
//! - 마스코트는 칸 안에 있다.
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const FIXTURE: &str = "samples/issue10124/gumi_symbol_mascot_cell.hwp";
const HU: f64 = 96.0 / 7200.0;
const MASCOT_H_PX: f64 = 19440.0 * HU;
const MASCOT_OFFSET_PX: f64 = 1465.0 * HU;
const DECLARED_CELL_H_PX: f64 = 22753.0 * HU;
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
struct MascotCell {
    cell: Rect,
    host_line: Rect,
    mascot: Rect,
}

fn text_of(n: &RenderNode, out: &mut String) {
    if let RenderNodeType::TextRun(run) = &n.node_type {
        out.push_str(&run.text);
    }
    for c in &n.children {
        text_of(c, out);
    }
}

fn mascot_cell() -> (usize, MascotCell) {
    fn rect(n: &RenderNode) -> Rect {
        Rect {
            y: n.bbox.y,
            h: n.bbox.height,
        }
    }
    fn collect(n: &RenderNode, lines: &mut Vec<(String, Rect)>, images: &mut Vec<Rect>) {
        match &n.node_type {
            RenderNodeType::TextLine(_) => {
                let mut text = String::new();
                text_of(n, &mut text);
                lines.push((text, rect(n)));
            }
            RenderNodeType::Image(_) => images.push(rect(n)),
            _ => {}
        }
        for c in &n.children {
            collect(c, lines, images);
        }
    }
    fn walk(n: &RenderNode, out: &mut Vec<MascotCell>) {
        if matches!(n.node_type, RenderNodeType::TableCell(_)) {
            let mut lines = Vec::new();
            let mut images = Vec::new();
            collect(n, &mut lines, &mut images);
            if let Some((_, host_line)) = lines.iter().find(|(text, _)| text.contains("기본형"))
            {
                if let [mascot] = images.as_slice() {
                    out.push(MascotCell {
                        cell: rect(n),
                        host_line: *host_line,
                        mascot: *mascot,
                    });
                }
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
    let pages = core.page_count() as usize;
    let mut cells = Vec::new();
    for page in 0..pages {
        let tree = core
            .build_page_render_tree(page as u32)
            .expect("render tree");
        walk(&tree.root, &mut cells);
    }
    assert_eq!(
        cells.len(),
        1,
        "「(1)기본형」 글줄과 마스코트를 담은 칸 하나: {cells:?}"
    );
    (pages, cells.pop().unwrap())
}

#[test]
fn unstored_text_host_shares_origin_with_topbottom_picture() {
    let (pages, c) = mascot_cell();
    assert_eq!(pages, 1, "한/글 2020 Print 와 같은 1쪽");
    assert!(
        (c.mascot.h - MASCOT_H_PX).abs() <= TOL_PX,
        "마스코트 높이 {} ≠ 저장 높이 {MASCOT_H_PX}",
        c.mascot.h
    );
    let gap = c.mascot.y - c.host_line.y;
    assert!(
        (gap - MASCOT_OFFSET_PX).abs() <= TOL_PX,
        "마스코트 위끝은 글줄 위끝 + 세로 오프셋 {MASCOT_OFFSET_PX:.2}: 실제 {gap:.2} ({c:?})"
    );
    assert!(
        c.host_line.bottom() <= c.mascot.y + 0.01,
        "글줄은 그림 위 공간에 놓인다: {c:?}"
    );
    assert!(
        (c.cell.h - DECLARED_CELL_H_PX).abs() <= TOL_PX,
        "내용이 선언 높이에 들어가 행이 늘지 않는다: 칸 {:.2} / 선언 {DECLARED_CELL_H_PX:.2}",
        c.cell.h
    );
    assert!(
        c.mascot.y >= c.cell.y && c.mascot.bottom() <= c.cell.bottom() + 0.01,
        "마스코트가 칸 안에 있어야 한다: {c:?}"
    );
}
