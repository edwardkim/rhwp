//! 관계형 — 오른쪽 정렬 어울림 OLE 차트 옆 본문 줄이 차트 왼쪽 차선 안에 머문다.
//! 주석 갱신: 2026-12-10 23:05 KST(+0900)
//!
//! 원본: 공공 보고서(HWP 5.0.1.6 배포용 문서, 82쪽) 물리 6–7쪽을 `rhwp extract-pages` 로 발췌하고
//! 한컴 2020(11.0.0.9172)으로 다시 저장한 입력. 6쪽 host 문단은 글자처럼 취급한 제목 표와 문단
//! 기준 오른쪽 정렬 어울림 OLE 차트(오프셋 542·폭 25511·왼쪽 여백 1417 HU)를 함께 가지며, 뒤
//! 문단은 한컴이 차트 왼쪽 차선(cs=0, sw=20718 = 단 해석기 폭 48188 − 542 − 25511 − 1417)으로
//! 저장했다. 수정 전 rhwp 는 차선 증거를 만들지 못해 이 줄을 단 전폭으로 다시 짜 차트 밑으로
//! 겹쳤다.
//!
//! 측정: 2026-12-10, 후보 7ff4140e03, `scripts/visual_sweep.py --silhouette-only --dpi 96`(4열
//! `silhouette_raw_match_percent`, 색상 경계 보정 전 2px 실루엣), 기준 PDF
//! `pdf/issue10166/square_ole_right_lane-hancom2020.pdf`(한컴 2020 Print, 2쪽), rhwp 2쪽.
//! - 1쪽(OLE 차트 둘과 옆 차선 본문): Native 99.35, fresh WASM 99.39 (수정 전 devel 3e53eba9f0 Native 72.61).
//! - 2쪽: Native 99.19, fresh WASM 99.24 (수정 전 Native 83.37).
//! - 전쪽 최저: Native 99.19, fresh WASM 99.24.
//! - 증거: `mydocs/pr/assets/issue_10166/` (Native·fresh WASM TSV, review·overlay PNG).
//! - 절대 좌표는 고정하지 않는다. 차트 세로 범위에 걸친 글 조각이 차트 왼쪽 변 앞에서 끝나는지,
//!   차트 옆 글 조각이 실제로 있는지, 쪽수와 본문 순서가 보존되는지를 관계로 검사한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue10166/square_ole_right_lane.hwp";

fn load() -> DocumentCore {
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

type Rect = (f64, f64, f64, f64);

/// 쪽의 OLE 개체 상자와 글 조각(문자열, 상자) 목록.
fn page_objects(core: &DocumentCore, page: u32) -> (Vec<Rect>, Vec<(String, Rect)>) {
    let tree = core.build_page_render_tree(page).expect("렌더 트리");
    let mut all = Vec::new();
    walk(&tree.root, &mut all);
    let mut oles = Vec::new();
    let mut runs = Vec::new();
    for node in all {
        let b = &node.bbox;
        let rect = (b.x, b.y, b.width, b.height);
        match &node.node_type {
            RenderNodeType::RawSvg(_) => oles.push(rect),
            RenderNodeType::TextRun(run) if !run.text.trim().is_empty() => {
                runs.push((run.text.clone(), rect))
            }
            _ => {}
        }
    }
    (oles, runs)
}

#[test]
fn square_ole_right_lane_text_stays_left_of_chart() {
    let core = load();
    assert_eq!(core.page_count(), 2, "한컴 2020 Print 쪽수");
    let (oles, runs) = page_objects(&core, 0);
    assert_eq!(oles.len(), 2, "1쪽 어울림 OLE 차트 2개");
    for (cx, cy, _cw, ch) in &oles {
        let beside: Vec<_> = runs
            .iter()
            .filter(|(_, (_, y, _, h))| {
                let mid = y + h / 2.0;
                mid > *cy && mid < cy + ch
            })
            .collect();
        assert!(
            beside.len() >= 4,
            "차트(y {cy:.1}..{:.1}) 옆 글 조각 {}개 — 차선 본문이 있어야 한다",
            cy + ch,
            beside.len()
        );
        for (text, (x, y, w, _)) in &beside {
            assert!(
                x + w <= cx + 1.0,
                "「{text}」(x {x:.1}..{:.1}, y {y:.1})가 차트 왼쪽 변 {cx:.1} 을 넘는다",
                x + w
            );
        }
    }
}

#[test]
fn square_ole_right_lane_keeps_paragraph_order() {
    let core = load();
    let (_, runs) = page_objects(&core, 0);
    let text: String = runs.iter().map(|(t, _)| t.as_str()).collect();
    let order = [
        "서비스업",
        "전년동월대비로는",
        "1/4분기로는",
        "소매판매는",
        "소매업태별로는",
    ];
    let mut at = 0;
    for key in order {
        let pos = text[at..]
            .find(key)
            .unwrap_or_else(|| panic!("「{key}」가 앞 내용 뒤에 없다"));
        at += pos + key.len();
    }
}
