//! 관계형(글줄의 쪽 소속·순서·겹침) — 저장 줄이 쪽 경계에서 되감긴 한 행 표는 칸 안에서 나뉜다(#11062).
//! 주석 갱신: 2026-12-28 22:29 KST
//!
//! 측정일 2026-12-28, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`,
//! 판정값 `silhouette_raw_match_percent`. 기준은 모두 MCP 한컴 2020 11.0.0.9172 Print 다.
//! 수정 전은 devel 68bab3e354 의 Native 다. 두 문서 모두 전체 16쪽으로 한컴과 같다.
//! `fire_contract.hwpx` 의 1쪽 아래와 2쪽 위는 192DPI 로 확대해 PDF 와 Native 를 나란히 판독했다.
//! 라틴 글자와 숫자의 글꼴이 다르고 글줄 위치와 내용은 같다.
//!
//! - `samples/issue11062/fire_contract.hwpx`(공개 고시 별표)
//!   ↔ `pdf/issue11062/fire_contract-2020.pdf`:
//!   1·2쪽 수정 전 19.08·12.64, 수정 후 Native 99.99·99.99, fresh WASM 99.97·99.99
//! - `samples/issue11062/fire_contract_saved2020.hwp`(위 문서를 한컴 2020 이 HWP 로 저장)
//!   ↔ `pdf/issue11062/fire_contract_saved2020-2020.pdf`:
//!   1·2쪽 수정 전 18.99·12.60, 수정 후 Native 99.99·100.00, fresh WASM 99.97·99.99
//! - 두 문서 전쪽 최저는 Native 99.67, fresh WASM 99.69 다(둘 다 4쪽).
//!
//! 증거: `mydocs/pr/assets/issue_11062/{devel,native,wasm}/<문서이름>_silhouette.tsv`
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const NAMES: [&str; 2] = ["fire_contract.hwpx", "fire_contract_saved2020.hwp"];

/// 같은 글줄에 놓인 글자를 왼쪽부터 이어 (위끝, 아래끝, 글) 로 모은다.
fn text_lines(core: &DocumentCore, page: u32) -> Vec<(f64, f64, String)> {
    fn collect(node: &RenderNode, found: &mut Vec<(f64, f64, f64, String)>) {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            if !run.text.trim().is_empty() {
                let top = node.bbox.y;
                found.push((top, node.bbox.x, top + node.bbox.height, run.text.clone()));
            }
        }
        for child in &node.children {
            collect(child, found);
        }
    }
    let tree = core.build_page_render_tree(page).expect("렌더 트리");
    let mut runs = Vec::new();
    collect(&tree.root, &mut runs);
    runs.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let mut lines: Vec<(f64, f64, String)> = Vec::new();
    for (top, _, bottom, text) in runs {
        match lines.last_mut() {
            Some(line) if (line.0 - top).abs() < 1.0 => {
                line.1 = line.1.max(bottom);
                line.2.push_str(&text);
            }
            _ => lines.push((top, bottom, text)),
        }
    }
    for line in &mut lines {
        line.2.retain(|ch| !ch.is_whitespace());
    }
    lines
}

/// 한 행 한 칸 표가 쪽 경계에서 나뉘면 칸 끝의 서명 표는 다음 쪽 맨 위에 온전히 놓이고
/// 본문은 그 아래에서 시작한다.
#[test]
fn single_row_table_splits_before_its_rewound_signature_table() {
    for name in NAMES {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("samples/issue11062")
            .join(name);
        let core =
            DocumentCore::from_bytes(&std::fs::read(&path).expect("원본 읽기")).expect("문서 열기");
        let first = text_lines(&core, 0);
        let second = text_lines(&core, 1);

        // 첫 쪽은 서명 표 앞의 마지막 글줄에서 끝난다.
        let closing = first.last().expect("1쪽 글줄");
        assert!(
            closing.2.starts_with("의에따라공정하게공사계약을체결하고"),
            "{name}: 1쪽 마지막 글줄은 {:?}",
            closing.2
        );

        // 서명 표의 네 줄이 다음 쪽 맨 위에 차례대로 한 번씩 놓이고 본문이 뒤따른다.
        let heads = [
            "발주자공사업자",
            "상호:상호:",
            "주소:주소:",
            "대표자:",
            "제1조(총칙)이계약은",
        ];
        for (line, head) in second.iter().zip(heads) {
            assert!(
                line.2.starts_with(head),
                "{name}: 2쪽 글줄 {:?} 은 {head:?} 로 시작해야 한다",
                line.2
            );
        }
        for pair in second[..heads.len()].windows(2) {
            assert!(
                pair[0].1 <= pair[1].0 + 1.0,
                "{name}: 글줄이 겹친다 {pair:?}"
            );
        }
    }
}
