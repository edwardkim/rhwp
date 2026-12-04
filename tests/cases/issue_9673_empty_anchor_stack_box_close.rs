//! [#9673] 관계형·고정형 회귀 — 빈 앵커 자리차지 표 뒤에 다시 빈 앵커 자리차지 표가 오고 저장
//! 사다리가 뒤 문단 첫 줄을 앞 표의 바깥 상자 아래끝에 두면, 뒤 표는 그 띠 아래에서 시작한다.
//!
//! 주석 갱신: 2026-11-30 22:05 KST, 새 파일.
//!
//! 입력: `samples/issue9673/156365417_moj_foreign_entertainer_rights.hwp` — 공개 보도자료
//! 「법무부, 외국인 호텔·유흥 분야 종사자 인권보호 강화한다」(HWP 5.0.3.4 저장, 원본 그대로).
//! - 구역 0 문단 0: 글자 없는 빈 앵커, 문단 기준 세로 오프셋 40HU 의 6×7 자리차지 표(높이 23395,
//!   바깥 위·아래 여백 141), 문단 뒤 간격 852HU, 저장 줄간격 1052HU.
//! - 문단 1: 빈 앵커, 앞 간격 200HU, 세로 오프셋 2866HU 의 1×1 RowBreak 자리차지 표(바깥 위 여백 138).
//!   저장 첫 줄 vpos 23717 = 40 + 141 + 23395 + 141(앞 표 바깥 상자 아래끝).
//! - 문단 1 칸의 저장 줄 사다리는 유닛 17·44 에서 vpos 가 되감긴다(한/글이 그 줄에서 쪽을 넘김).
//!
//! 독립 기준: `pdf/issue9673/156365417_moj_foreign_entertainer_rights-2020.pdf` — 원격 한/글 2020
//! 11.0.0.9172 Print → Hancom PDF 1.3.0.550, 8쪽.
//! - 1쪽 끝은 「* 붙임 2, 호텔․유흥 분야 제도 개선 경과 참조」, 3쪽 끝은 「3. 인신매매 피해자
//!   식별 지표(양식) 1부」.
//! - 1쪽 표 괘선(960dpi 중심): 앞 표 위 96.8 · 아래 408.5px, 뒤 표 위 447.65px
//!   = 앞 상자 아래끝 − 뒤 문단 앞 간격 + 오프셋 + 바깥 위 여백.
//!
//! 측정: 2026-11-30, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`(4열
//! `silhouette_raw_match_percent`, 색상 경계 보정 전 2px 실루엣), source e9e5aa637a, 전체 8쪽 = PDF 8쪽.
//! - Native 1~8쪽: 99.51 99.20 99.25 99.49 98.89 99.82 99.85 99.95 (최저 98.89, 5쪽)
//! - fresh WASM 1~8쪽: 99.71 99.83 99.56 99.57 99.61 99.88 99.97 99.96 (최저 99.56, 3쪽)
//! - 수정 전(devel cb0e19c271) 9쪽, 같은 번호 1~8쪽 Native 76.54 … 4.47, WASM 77.10 … 4.58.
//! - 증거: `mydocs/pr/assets/issue_9673/` (Native·fresh WASM 전쪽 TSV, base/head, 1·4쪽 review·overlay).
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue9673/156365417_moj_foreign_entertainer_rights.hwp";
const HANCOM_PAGES: u32 = 8;

fn core() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).unwrap_or_else(|e| panic!("parse {SAMPLE}: {e:?}"))
}

fn hu(value: f64) -> f64 {
    value / 75.0
}

/// (startCut, endCut) — 쪽 `page`(0-기준)에 놓인 표 `para` 조각.
fn table_cuts(core: &DocumentCore, page: u32, para: u64) -> (Vec<u64>, Vec<u64>) {
    let items = core.dump_page_items_json(Some(page));
    let cut = |item: &serde_json::Value, key: &str| -> Vec<u64> {
        item.get(key)
            .and_then(|v| v.as_array())
            .map(|cut| cut.iter().filter_map(|u| u.as_u64()).collect())
            .unwrap_or_default()
    };
    items
        .as_array()
        .and_then(|pages| pages.first())
        .and_then(|page| page.get("columns"))
        .and_then(|columns| columns.as_array())
        .into_iter()
        .flatten()
        .filter_map(|column| column.get("items").and_then(|items| items.as_array()))
        .flatten()
        .find(|item| {
            item.get("paraIndex").and_then(|v| v.as_u64()) == Some(para)
                && item.get("kind").and_then(|v| v.as_str()) == Some("partialTable")
        })
        .map(|item| (cut(item, "startCut"), cut(item, "endCut")))
        .unwrap_or_else(|| panic!("{}쪽에 표 pi={para} 조각이 없다", page + 1))
}

/// 쪽 `page` 의 본문 표 상자(위, 아래) — 구역 0 문단 `para` 의 바깥 표.
fn table_box(core: &DocumentCore, page: u32, para: usize) -> (f64, f64) {
    fn walk<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
        out.push(node);
        for child in &node.children {
            walk(child, out);
        }
    }
    let tree = core.build_page_render_tree(page).expect("렌더 트리");
    let mut nodes = Vec::new();
    walk(&tree.root, &mut nodes);
    nodes
        .iter()
        .find_map(|node| match &node.node_type {
            RenderNodeType::Table(table)
                if table.para_index == Some(para) && table.cell_context.is_none() =>
            {
                Some((node.bbox.y, node.bbox.y + node.bbox.height))
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("{}쪽 표 pi={para}", page + 1))
}

/// 쪽수와 쪽 끝 내용이 한/글과 같다. 상자 안 「* 붙임 2…」 줄이 1쪽에 남고, 4쪽에 상자 꼬리가
/// 생겨 뒤 쪽이 한 쪽씩 밀리지 않는다.
#[test]
fn stack_close_keeps_hancom_page_count_and_page_ends() {
    let core = core();
    assert_eq!(core.page_count(), HANCOM_PAGES, "한/글 2020 Print 쪽수");
    let page = |p: u32| core.extract_page_text_native(p).expect("쪽 글");
    let p1 = page(0);
    assert!(
        p1.contains("붙임 2, 호텔"),
        "1쪽은 상자 안 「* 붙임 2, 호텔․유흥 분야 제도 개선 경과 참조」 줄까지 담는다"
    );
    assert!(
        !page(1).contains("붙임 2, 호텔"),
        "「* 붙임 2…」 줄은 2쪽으로 넘어가지 않는다"
    );
    let p3 = page(2);
    assert!(
        p3.contains("식별 지표(양식) 1부"),
        "3쪽은 붙임 목록 「3. 인신매매 피해자 식별 지표(양식) 1부」까지 담는다"
    );
    assert!(
        !page(3).contains("식별 지표(양식) 1부"),
        "붙임 목록 끝 줄은 4쪽으로 넘어가지 않는다"
    );
}

/// 문단 1 의 1×1 상자는 칸 저장 줄 사다리가 되감기는 유닛 17·44 에서 1·2·3쪽으로 나뉜다.
#[test]
fn box_splits_at_the_stored_cell_ladder_restarts() {
    let core = core();
    assert_eq!(table_cuts(&core, 0, 1), (vec![], vec![17]), "1쪽 조각");
    assert_eq!(table_cuts(&core, 1, 1), (vec![17], vec![44]), "2쪽 조각");
    assert_eq!(table_cuts(&core, 2, 1).0, vec![44], "3쪽 조각 시작");
}

/// 뒤 표 위 괘선 = 앞 표 바깥 상자 아래끝 − 뒤 문단 앞 간격 + 세로 오프셋 + 바깥 위 여백.
/// host 의 문단 뒤 간격(852HU)과 줄간격(1052HU)은 더하지 않는다. 값은 원본 저장 속성이다.
#[test]
fn next_table_starts_below_the_previous_outer_box() {
    let core = core();
    let (_, first_bottom) = table_box(&core, 0, 0);
    let (second_top, _) = table_box(&core, 0, 1);
    let expected = first_bottom + hu(141.0) - hu(200.0) + hu(2866.0) + hu(138.0);
    assert!(
        (second_top - expected).abs() <= 1.0,
        "뒤 표 위 괘선 {second_top:.2} = 앞 상자 아래끝 − 앞 간격 + 오프셋 + 위 여백 {expected:.2}"
    );
}
