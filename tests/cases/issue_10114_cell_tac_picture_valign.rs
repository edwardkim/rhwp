//! 관계형·고정형 회귀. 저장 줄 없는 칸 문단의 글자처럼 취급 그림 줄 구성과 칸 세로 정렬(#10114).
//! 주석 갱신: 2026-12-23 00:38 KST(+09:00). 이번 회귀 추가 전 파일 변경 `b62591fa7208`(2026-12-10 06:10:31 +09:00).
//! 2026-12-23 Native/fresh WASM: #7683 두 실제 독립 인쇄 입력 전 4쪽 모두 100.00%.
//! 증적: mydocs/pr/assets/issues-oldest-batch20-20261222/.
//!
//! 측정일 2026-12-10, `scripts/visual_sweep.py --silhouette-only --compat 2022` 96 DPI raw
//! (`silhouette_raw_match_percent`, 색상 경계 보정 전 2px 내용 실루엣). 기준은 각 입력의 한/글 2020
//! (11.0.0.9172) Print PDF 이며 모두 1쪽이다(rhwp 쪽수도 1쪽). 전쪽 = 대상 쪽이다.
//! - 원 표본 `cell_tac_pictures.hwp`(`pdf/issue10114/cell_tac_pictures-hancom2020.pdf`):
//!   Native 99.67% / fresh WASM 99.67%.
//! - 대조군 12개(`cell_tac_pictures_{center,bottom}_{one,same_line,two_lines}.{hwp,hwpx}`,
//!   기준 `pdf/issue10114/<같은 이름>-{hwp,hwpx}-2020.pdf`): Native 최저 99.65%(one) ·
//!   same_line 99.66% · two_lines 99.70%, fresh WASM 최저 99.65% · 99.66% · 99.69%.
//!   HWP 와 HWPX 가 같은 값이다.
//!
//! 정식 증거: `mydocs/pr/assets/issue_10114/{native,wasm,png}/`.
//!
//! 재현물 `samples/issue10114/cell_tac_pictures.hwp` 는 공개 조례 서식(구미시 상징물 조례
//! 별표 2)에서 2행의 문단 기준 자리차지 그림 하나만 뺀 HWP 다. 4행 왼쪽 칸은 세로 가운데
//! 정렬이고 「그림 4. 색상」 줄 아래 저장 줄 없는 문단 넷이 각각 글자처럼 취급한 색 막대 그림
//! (2551HU)을 담으며, 그 사이 빈 문단(lh 1200HU, 줄간격 −600HU)이 하나씩 있다. 대조군은
//! `tools/fixture_generators/build_cell_tac_picture_rows_fixture.rs` 가 첫 막대 문단만 바꿔
//! 만든다(한 장 폭 6330HU, 같은 줄 두 장, 원래 폭 두 장이 넘쳐 다른 줄).
//!
//! 수정 전에는 세로 정렬 높이가 그림 문단을 400HU 자리 줄로 세거나(원 표본), 같은 줄 그림의
//! 높이를 그림마다 더해(같은 줄 두 장, 내용이 약 17px 위로) 정렬이 어긋났고, 폭을 넘친 그림은
//! 다음 줄로 내리지 않고 칸 밖까지 이어 그렸다. 기대 관계는 각 테스트 문서 주석에 있다.
//! 쪽수는 한/글 Print 와 같은 1쪽(고정형).
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const FIXTURE: &str = "samples/issue10114/cell_tac_pictures.hwp";
const HU: f64 = 96.0 / 7200.0;
const BAR_H_PX: f64 = 2551.0 * HU;
/// 막대 사이 빈 문단 점유: lh 1200HU + 줄간격 −600HU.
const GAP_PARA_PX: f64 = (1200.0 - 600.0) * HU;
/// 대조군의 줄인 막대 폭(생성기 `build_cell_tac_picture_rows_fixture`).
const NARROW_W_PX: f64 = 6330.0 * HU;
const TOL_PX: f64 = 1.0;

#[derive(Debug, Clone, Copy)]
struct Rect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

impl Rect {
    fn bottom(&self) -> f64 {
        self.y + self.h
    }
    fn right(&self) -> f64 {
        self.x + self.w
    }
}

#[derive(Debug)]
struct BarCell {
    cell: Rect,
    first_line: Rect,
    /// 위에서 아래, 같은 줄은 왼쪽에서 오른쪽 순서.
    bars: Vec<Rect>,
}

/// 막대 그림 `images` 장을 담은 칸 하나와 문서 쪽수.
fn bar_cell(fixture: &str, images: usize) -> (usize, BarCell) {
    fn rect(n: &RenderNode) -> Rect {
        Rect {
            x: n.bbox.x,
            y: n.bbox.y,
            w: n.bbox.width,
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
    fn walk(n: &RenderNode, want: usize, out: &mut Vec<BarCell>) {
        if matches!(n.node_type, RenderNodeType::TableCell(_)) {
            let mut lines = Vec::new();
            let mut images = Vec::new();
            collect(n, &mut lines, &mut images);
            if images.len() == want && images.iter().all(|i| (i.h - BAR_H_PX).abs() <= TOL_PX) {
                lines.sort_by(|a, b| a.y.total_cmp(&b.y));
                images.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
                out.push(BarCell {
                    cell: rect(n),
                    first_line: *lines.first().expect("제목 줄"),
                    bars: images,
                });
            }
            return;
        }
        for c in &n.children {
            walk(c, want, out);
        }
    }
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(fixture);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("문서 로드");
    let pages = core.page_count();
    let mut cells = Vec::new();
    for page in 0..pages {
        let tree = core.build_page_render_tree(page).expect("render tree");
        walk(&tree.root, images, &mut cells);
    }
    assert_eq!(
        cells.len(),
        1,
        "{fixture}: 막대 그림 {images}장을 담은 칸 하나: {cells:?}"
    );
    (pages as usize, cells.pop().unwrap())
}

fn assert_inside(fixture: &str, c: &BarCell) {
    for (i, bar) in c.bars.iter().enumerate() {
        assert!(
            bar.y >= c.cell.y
                && bar.bottom() <= c.cell.bottom() + 0.01
                && bar.x >= c.cell.x - 0.01
                && bar.right() <= c.cell.right() + 0.01,
            "{fixture}: 막대 {i}({:.2},{:.2}~{:.2},{:.2})가 칸({:.2},{:.2}~{:.2},{:.2}) 안에 있어야 한다",
            bar.x,
            bar.y,
            bar.right(),
            bar.bottom(),
            c.cell.x,
            c.cell.y,
            c.cell.right(),
            c.cell.bottom()
        );
    }
    assert!(
        c.first_line.bottom() <= c.bars[0].y + 0.01,
        "{fixture}: 제목 줄이 첫 막대 위에 있어야 한다"
    );
}

/// 원 표본: 막대 넷은 칸 안에서 겹치지 않고, 간격 = 그림 높이 + 빈 문단 점유(1200 − 600HU),
/// 제목 줄 위끝 ~ 마지막 막대 바닥이 칸 안에서 가운데(위 여유 = 아래 여유)다.
#[test]
fn unstored_tac_picture_paragraphs_count_picture_height_in_cell_valign() {
    let (pages, c) = bar_cell(FIXTURE, 4);
    assert_eq!(pages, 1, "한/글 2020 Print 와 같은 1쪽");
    assert_inside(FIXTURE, &c);

    for w in c.bars.windows(2) {
        let step = w[1].y - w[0].y;
        assert!(
            (step - (BAR_H_PX + GAP_PARA_PX)).abs() <= TOL_PX,
            "막대 간격 {step:.2} ≠ 그림 높이 + 빈 문단 점유 {:.2}",
            BAR_H_PX + GAP_PARA_PX
        );
    }

    let top_room = c.first_line.y - c.cell.y;
    let bottom_room = c.cell.bottom() - c.bars[3].bottom();
    assert!(
        (top_room - bottom_room).abs() <= 2.0 * TOL_PX,
        "세로 가운데: 위 여유 {top_room:.2} 와 아래 여유 {bottom_room:.2} 가 같아야 한다"
    );
}

/// 대조군(`build_cell_tac_picture_rows_fixture`): 첫 막대 문단만 바꾼 한 장·같은 줄 두 장·
/// 다른 줄 두 장. 기대 관계는 저장 그림 크기와 원 표본의 관계에서 정한다.
/// - 같은 줄 두 장: 같은 y 에 나란히(둘째 x = 첫째 오른쪽 끝), 한 장 대조군과 같은 세로
///   위치 — 같은 줄을 두 번 세지 않는다.
/// - 다른 줄 두 장: 둘째가 다음 줄 시작(같은 x)에 빈틈없이 이어진다(y 차 = 그림 높이).
///   가운데 정렬은 한 줄 높이의 절반, 아래 정렬은 한 줄 높이만큼 첫 막대가 위로 간다.
/// - 아래 정렬은 셋 모두 마지막 막대 바닥이 같다. 쪽수는 한/글 Print 와 같은 1쪽.
#[test]
fn unstored_tac_pictures_share_one_row_composition_in_cell_valign() {
    for ext in ["hwp", "hwpx"] {
        for align in ["center", "bottom"] {
            let path =
                |mode: &str| format!("samples/issue10114/cell_tac_pictures_{align}_{mode}.{ext}");
            let (p1, one) = bar_cell(&path("one"), 4);
            let (p2, same) = bar_cell(&path("same_line"), 5);
            let (p3, two) = bar_cell(&path("two_lines"), 5);
            assert_eq!(
                (p1, p2, p3),
                (1, 1, 1),
                "{align}.{ext}: 한/글 Print 와 같은 1쪽"
            );
            for (name, c) in [("one", &one), ("same_line", &same), ("two_lines", &two)] {
                assert_inside(&path(name), c);
            }

            assert!(
                (one.bars[0].w - NARROW_W_PX).abs() <= TOL_PX,
                "{align}.{ext}: 줄인 막대 폭"
            );
            let (a, b) = (same.bars[0], same.bars[1]);
            assert!(
                (a.y - b.y).abs() <= 0.01 && (b.x - a.right()).abs() <= TOL_PX,
                "{align}.{ext} same_line: 두 막대가 같은 줄에 나란히 — {a:?} {b:?}"
            );
            assert!(
                (a.y - one.bars[0].y).abs() <= TOL_PX,
                "{align}.{ext} same_line: 첫 막대 y {:.2} 가 한 장 대조군 {:.2} 과 같아야 한다",
                a.y,
                one.bars[0].y
            );

            let (a, b) = (two.bars[0], two.bars[1]);
            assert!(
                (a.x - b.x).abs() <= 0.01 && (b.y - a.bottom()).abs() <= TOL_PX,
                "{align}.{ext} two_lines: 둘째 막대가 다음 줄 시작에 빈틈없이 — {a:?} {b:?}"
            );
            let shift = if align == "center" {
                BAR_H_PX / 2.0
            } else {
                BAR_H_PX
            };
            assert!(
                (one.bars[0].y - a.y - shift).abs() <= TOL_PX,
                "{align}.{ext} two_lines: 첫 막대가 한 장 대조군보다 {shift:.2} 위 — {:.2} vs {:.2}",
                a.y,
                one.bars[0].y
            );

            let last = |c: &BarCell| c.bars.last().unwrap().bottom();
            if align == "bottom" {
                assert!(
                    (last(&one) - last(&same)).abs() <= TOL_PX
                        && (last(&one) - last(&two)).abs() <= TOL_PX,
                    "{align}.{ext}: 아래 정렬 마지막 막대 바닥이 같아야 한다"
                );
            } else {
                for (name, c) in [("one", &one), ("same_line", &same), ("two_lines", &two)] {
                    let top_room = c.first_line.y - c.cell.y;
                    let bottom_room = c.cell.bottom() - last(c);
                    assert!(
                        (top_room - bottom_room).abs() <= 2.0 * TOL_PX,
                        "{align}.{ext} {name}: 위 여유 {top_room:.2} = 아래 여유 {bottom_room:.2}"
                    );
                }
            }
        }
    }
}

/// #7683 제보와 같은 크기·줄 간격을 가진 공개 합성 재현물. 한컴 2020 Print에서
/// 둘째 쪽 온전한 셀의 두 그림 높이와 상단 좌표가 유지된다.
#[test]
fn issue_7683_split_table_keeps_unstored_picture_cell_alignment() {
    fn images(node: &RenderNode, out: &mut Vec<(f64, f64)>) {
        if matches!(node.node_type, RenderNodeType::Image(_)) {
            out.push((node.bbox.y, node.bbox.height));
        }
        for child in &node.children {
            images(child, out);
        }
    }
    for (name, first_y, second_y) in [
        ("tall-source-nols", 185.6, 477.1),
        ("reported-y-nols", 275.9, 567.4),
    ] {
        let path =
            Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("samples/issue7683/{name}.hwp"));
        let core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
        assert_eq!(core.page_count(), 2, "{name}");
        let mut first = Vec::new();
        images(&core.build_page_render_tree(0).unwrap().root, &mut first);
        assert!(first.is_empty(), "{name}");
        let mut second = Vec::new();
        images(&core.build_page_render_tree(1).unwrap().root, &mut second);
        second.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert_eq!(second.len(), 2, "{name}");
        for ((y, height), (want_y, want_height)) in second
            .into_iter()
            .zip([(first_y, 283.5), (second_y, 329.6)])
        {
            assert!((y - want_y).abs() <= 1.0, "{name}: y={y}");
            assert!(
                (height - want_height).abs() <= 1.0,
                "{name}: height={height}"
            );
        }
    }
}
