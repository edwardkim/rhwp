//! 관계형·고정형: 쪽 끝 사진 행의 글·그림 소유, 이어받기 높이, 내용 순서와 인쇄 쪽수를 확인한다.
//! 주석 갱신 2026-12-04T23:49:51+09:00, 직전 파일 커밋 2026-12-04T23:09:57+09:00 (13ba40c04125270ea7aef25c10a07a7e1422917c).
//! 2026-12-04 측정, 96 DPI 색상 경계 보정 전 2px 실루엣, compat 2024, 코드 bf6d89816e13.
//! 입력 HWP/HWPX 각각 2쪽, 1·2쪽 Native와 fresh WASM 모두 100.00%, 전쪽 최저 각각 100.00%.
//! 독립 인쇄 pdf/issue9702/topbottom-photo-rows-2024.pdf, 전쪽 TSV mydocs/pr/assets/issue_9702/integration/.
//! 전체 페이지 수 2는 독립 인쇄값이다. 배치는 칸 포함·내용 순서 및 상대 높이를 검사한다.
//!
//! 저장 줄(LINE_SEG)이 없는 칸에서 글자 없는 문단 하나가 문단 기준 위아래(TopAndBottom) 사진
//! 한 장을 앵커하면, 그 칸은 `사진 바닥 + 안 여백` 높이로 그려진다. 종전 쪽 나눔 판정은 같은
//! 칸을 자리 줄(400HU) + 사진 높이로 쌓아 사진 행마다 약 5.3px 를 더 예약했다. 사진 행이
//! 여럿이면 그 차이가 쌓여, 그린 높이로는 1쪽 끝에 들어가는 짧은 행이 다음 쪽으로 넘어갔다.
//! 칸 선언 높이가 사진을 다 담지 못해 사진이 행을 키우는 칸에서도 같다.
//!
//! 실문서(저장 줄 없는 생성계 주간 계획표) 정답(웹한글기안기 쪽 그림)에서 사진 행은 사진 높이 +
//! 안 여백으로 그려지고, 1쪽 끝의 한 줄 행(안전교육 등)은 1쪽에 남았다.
//!
//! 재현물 `samples/topbottom_photo_rows/topbottom-photo-rows.hwp` 는 공개 샘플
//! (`samples/test-image.hwpx`, `samples/issue3738/tac_sibling_shape_line_advance.hwpx`)만 조합한
//! 합성본이다(저장 줄 없음, 원본 HWP5 경로, 생성기는 같은 폴더의 `make_topbottom_photo_rows.py`).
//! 자리차지 표 하나, 12행 x 2칸: 행 0..7 은 칸 0 "R{n}", 칸 1 글자 없는 문단 하나에 위아래 사진
//! (세로 오프셋 0, 7420HU, 겹침 허용 끔, 칸 선언 = 사진 + 안 여백 - 228HU), 행 8 은 한 줄 글 행
//! "TAIL", 행 9..11 은 다시 사진 행이다. 기대값은 규칙으로 적는다: 사진 행은 사진 높이 + 안
//! 여백으로 그려지고, 그 높이로 1쪽에 들어가는 TAIL 행은 1쪽에 남는다. 절대 좌표는 핀하지 않는다.
#![cfg(not(target_arch = "wasm32"))]

use std::collections::BTreeMap;
use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const FIXTURE: &str = "samples/topbottom_photo_rows/topbottom-photo-rows.hwp";
const PHOTO_ROWS_BEFORE_TAIL: u16 = 8;
/// 사진 높이 7420HU + 안 여백 141HU x 2 (px).
const ROW_PX: f64 = (7420.0 + 2.0 * 141.0) * 96.0 / 7200.0;
const TOL_PX: f64 = 0.5;

#[derive(Debug, Clone, Copy)]
struct Band {
    top: f64,
    bottom: f64,
}

fn page_rows(core: &DocumentCore, page: u32) -> BTreeMap<u16, Band> {
    fn walk(n: &RenderNode, rows: &mut BTreeMap<u16, Band>) {
        if let RenderNodeType::TableCell(cell) = &n.node_type {
            let band = rows.entry(cell.row).or_insert(Band {
                top: f64::MAX,
                bottom: f64::MIN,
            });
            band.top = band.top.min(n.bbox.y);
            band.bottom = band.bottom.max(n.bbox.y + n.bbox.height);
            return;
        }
        for c in &n.children {
            walk(c, rows);
        }
    }
    let tree = core.build_page_render_tree(page).expect("render tree");
    let mut rows = BTreeMap::new();
    walk(&tree.root, &mut rows);
    rows
}

fn load(fixture: &str) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(fixture);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).expect("문서 로드")
}

/// 사진 행은 사진 높이 + 안 여백으로 그려진다(자리 줄을 쌓지 않는다).
#[test]
fn topbottom_photo_rows_paint_picture_plus_padding() {
    let core = load(FIXTURE);
    let first = page_rows(&core, 0);
    for row in 0..PHOTO_ROWS_BEFORE_TAIL {
        let band = first
            .get(&row)
            .unwrap_or_else(|| panic!("1쪽에 사진 행 {row} 이 있어야 한다: {:?}", first.keys()));
        let height = band.bottom - band.top;
        assert!(
            (height - ROW_PX).abs() <= TOL_PX,
            "행 {row}: 그린 높이 {height:.2} 가 사진 + 안 여백 {ROW_PX:.2} 이어야 한다"
        );
    }
}

/// 그린 높이로 1쪽에 들어가는 한 줄 행은 1쪽 끝에 남는다.
#[test]
fn tail_row_that_fits_by_painted_height_stays_on_first_page() {
    let core = load(FIXTURE);
    let first = page_rows(&core, 0);
    let second = page_rows(&core, 1);
    assert!(
        first.contains_key(&PHOTO_ROWS_BEFORE_TAIL),
        "TAIL 행(행 {PHOTO_ROWS_BEFORE_TAIL})이 1쪽에 남아야 한다 — 사진 행마다 자리 줄 몫을 \
         예약하면 다음 쪽으로 밀린다: 1쪽 {:?}, 2쪽 {:?}",
        first.keys().collect::<Vec<_>>(),
        second.keys().collect::<Vec<_>>()
    );
    assert!(
        !second.contains_key(&PHOTO_ROWS_BEFORE_TAIL),
        "TAIL 행이 두 쪽에 걸치면 안 된다: 2쪽 {:?}",
        second.keys().collect::<Vec<_>>()
    );
}

#[test]
fn split_photo_row_preserves_each_cell_and_the_following_text() {
    #[derive(Default)]
    struct PageContent {
        text: Vec<String>,
        photos: Vec<(u16, u16)>,
    }

    fn collect<'a>(
        node: &'a RenderNode,
        owner: Option<(u16, u16, &'a RenderNode)>,
        content: &mut PageContent,
    ) {
        let owner = match &node.node_type {
            RenderNodeType::TableCell(cell) => Some((cell.row, cell.col, node)),
            _ => owner,
        };
        match &node.node_type {
            RenderNodeType::TextRun(run) if !run.text.trim().is_empty() => {
                if run.text == "R9" {
                    let (row, col, cell) = owner.expect("R9 글은 표 칸에 속한다");
                    assert_eq!((row, col), (9, 0));
                    assert_inside_cell(node, cell);
                }
                content.text.push(run.text.clone());
            }
            RenderNodeType::Image(_) => {
                let (row, col, cell) = owner.expect("사진은 표 칸에 속한다");
                assert_inside_cell(node, cell);
                content.photos.push((row, col));
            }
            _ => {}
        }
        for child in &node.children {
            collect(child, owner, content);
        }
    }

    fn assert_inside_cell(node: &RenderNode, cell: &RenderNode) {
        assert!(node.bbox.y >= cell.bbox.y - TOL_PX);
        assert!(node.bbox.y + node.bbox.height <= cell.bbox.y + cell.bbox.height + TOL_PX);
    }

    let mut first_labels: Vec<String> = (0..8).map(|row| format!("R{row}")).collect();
    first_labels.extend(["TAIL", "TAIL", "R9"].map(str::to_owned));
    let first_photos: Vec<_> = (0..8).map(|row| (row, 1)).collect();
    for fixture in [
        FIXTURE,
        "samples/topbottom_photo_rows/topbottom-photo-rows.hwpx",
    ] {
        let core = load(fixture);
        assert_eq!(core.page_count(), 2, "{fixture}");
        let mut first = PageContent::default();
        let mut second = PageContent::default();
        let first_tree = core.build_page_render_tree(0).expect("첫 쪽 렌더 트리");
        let second_tree = core.build_page_render_tree(1).expect("둘째 쪽 렌더 트리");
        collect(&first_tree.root, None, &mut first);
        collect(&second_tree.root, None, &mut second);
        assert_eq!(first.text, first_labels, "{fixture} 첫 쪽의 글 순서");
        assert_eq!(
            second.text,
            ["R10", "R11", "END"],
            "{fixture} 둘째 쪽의 글 순서"
        );
        assert_eq!(first.photos, first_photos, "{fixture} 첫 쪽 사진의 칸 소유");
        assert_eq!(
            second.photos,
            [(9, 1), (10, 1), (11, 1)],
            "{fixture} 둘째 쪽 사진의 칸 소유"
        );

        let second_rows = page_rows(&core, 1);
        let carried = second_rows[&9];
        let next = second_rows[&10];
        assert!(((carried.bottom - carried.top) - (next.bottom - next.top)).abs() <= TOL_PX);
    }
}
