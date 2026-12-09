//! 관계형·고정형: 쪽 아래 고정 표 띠 아래로 내려온 본문의 쪽 소속·순서·겹침 없음(관계), 전체 쪽수(고정).
//! 주석 갱신: 2026-12-09 15:38 KST.
//!
//! 입력: 공개 문서 「2022년 어린이집 이용자 만족도 조사 결과보고서」(보건복지부, HWP5) 1~2쪽을
//! `rhwp extract-pages` 로 발췌하고 한/글 2024(13.0.0.4225)로 HWPX 변환한 뒤, 발췌가 남긴
//! 뒤 구역 14개(장 표지 쪽)를 패키지에서 빼고 구역 0(원본 1~2쪽)만 남겨 한/글 2024 로 다시
//! 저장한 `samples/issue10102/bottom_fixed_band_below.hwp`. 기준은 그 저장본의 한/글 2024 Print
//! `pdf/issue10102/bottom_fixed_band_below-2024.pdf`(2쪽).
//!
//! 2쪽 문단 9 의 판권 표(14×2, 자리차지, 세로 쪽 기준 아래 정렬, 오프셋 39.1mm)는 쪽 아래에
//! 고정된 띠다. 띠 아래에도 39.1mm 가 남는다. 문단 20 의 저장 vpos 는 띠 바닥이고, 그 뒤
//! 빈 문단 21 과 안내문 표(문단 22, 1×1 TAC)가 띠 아래에 놓인다(한/글 2024 Print 2쪽).
//! 띠 위끝부터 쪽 바닥까지를 배타 영역으로 두면 문단 20 이 들어가지 못해 다음 쪽으로 넘어간다.
//!
//! 측정(2026-12-09, `scripts/visual_sweep.py --silhouette-only --dpi 96`,
//! `silhouette_raw_match_percent`, devel `6907a7264d` 위 수정 커밋 `f8fd4daf4e`, 자동 웹폰트 공급):
//! 전체 2쪽 Native 100.00·100.00, fresh WASM 98.81·100.00 — 두 경로 전쪽 최저 98.81.
//! fresh WASM 1쪽 98.81 은 devel `6907a7264d` 와 출력 PNG 가 바이트 단위로 같다(본문 대체 글꼴 폭 차이, 배치 동일).
//! devel `4b1fd7c080` Native 는 3쪽(1·2쪽 100.00·70.87). devel `6907a7264d` 도 Native·WASM 3쪽으로 같다.
//! 증거: `mydocs/pr/assets/issue_10102/{native,wasm,base-native}/bottom_fixed_band_below_silhouette.tsv`.

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const FIXTURE: &str = "samples/issue10102/bottom_fixed_band_below.hwp";
/// 한/글 2024 Print 의 전체 쪽수.
const PRINT_PAGE_COUNT: u32 = 2;
/// 판권 표(쪽 아래 고정 띠)를 단 문단.
const BAND: (usize, usize) = (9, 0);
/// 띠 아래 안내문 표를 단 문단.
const NOTICE: (usize, usize) = (22, 0);

fn core() -> DocumentCore {
    let bytes = std::fs::read(FIXTURE).unwrap_or_else(|error| panic!("{FIXTURE}: {error}"));
    DocumentCore::from_bytes(&bytes).expect("fixture 를 연다")
}

/// 쪽의 최상위 표(문단, 컨트롤) 와 상자. 셀 안 중첩 표는 내려가지 않는다.
fn collect_tables(node: &RenderNode, out: &mut Vec<((usize, usize), BoundingBox)>) {
    if let RenderNodeType::Table(table) = &node.node_type {
        if let (Some(para), Some(ctrl)) = (table.para_index, table.control_index) {
            out.push(((para, ctrl), node.bbox));
        }
        return;
    }
    for child in &node.children {
        collect_tables(child, out);
    }
}

fn find_body(node: &RenderNode) -> Option<BoundingBox> {
    if matches!(node.node_type, RenderNodeType::Body { .. }) {
        return Some(node.bbox);
    }
    node.children.iter().find_map(find_body)
}

/// 쪽마다 본문 영역과 최상위 표. fixture 는 구역 하나다.
fn page_tables(core: &DocumentCore) -> Vec<(BoundingBox, Vec<((usize, usize), BoundingBox)>)> {
    (0..core.page_count())
        .map(|page| {
            let tree = core.build_page_render_tree(page).expect("쪽 렌더 트리");
            let mut tables = Vec::new();
            collect_tables(&tree.root, &mut tables);
            (find_body(&tree.root).expect("본문 영역"), tables)
        })
        .collect()
}

#[test]
fn page_count_matches_independent_print() {
    assert_eq!(core().page_count(), PRINT_PAGE_COUNT);
}

#[test]
fn content_below_bottom_fixed_band_stays_on_its_page() {
    let pages = page_tables(&core());
    let page_of = |key: (usize, usize)| -> Vec<usize> {
        pages
            .iter()
            .enumerate()
            .filter(|(_, (_, tables))| tables.iter().any(|(k, _)| *k == key))
            .map(|(index, _)| index)
            .collect()
    };
    // 관계: 안내문 표는 판권 표와 같은 2쪽에 놓인다(한/글 2024 Print).
    assert_eq!(page_of(BAND), vec![1]);
    assert_eq!(
        page_of(NOTICE),
        vec![1],
        "안내문 표가 판권 표 띠 아래에 남지 않았다"
    );

    // 관계: 안내문 표는 판권 표 띠 아래에 겹치지 않게 놓이고 본문 안에 든다.
    let (body, tables) = &pages[1];
    let bbox = |key| {
        tables
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, b)| *b)
            .unwrap()
    };
    let band = bbox(BAND);
    let notice = bbox(NOTICE);
    assert!(
        band.y + band.height <= notice.y + 0.5,
        "안내문 표 {notice:?} 가 판권 표 띠 {band:?} 와 겹치거나 그 위에 놓였다"
    );
    assert!(
        notice.y + notice.height <= body.y + body.height + 0.5,
        "안내문 표가 본문 아래로 넘쳤다: {notice:?} / {body:?}"
    );
}
