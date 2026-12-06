//! 관계형·고정형: 표 조각이 본문 아래 경계 안에 들고 행·컷 사슬이 내용을 보존하며(관계형), 전체 쪽수가 독립 Print와 같다(고정형).
//! 주석 갱신: 2026-12-06 14:15 +09:00 (신규 파일).
//! 측정: 2026-12-06, `scripts/visual_sweep.py --silhouette-only`, PDFium 96 DPI, 색상 경계 보정 전 2px raw 실루엣,
//! compat 2024, `RHWP_FONT_PATH=C:\Windows\Fonts`(Native·fresh WASM 동일 공급), source c9b90c47b7.
//! - issue-docs #350 `samples/issue9909_origin_label_decree_amendment.hwp` ↔ `pdf/issue9909/origin_label_decree_amendment-2024.pdf`
//!   (한컴 2024 Print), 16쪽 = 16쪽. 대상 14쪽 Native 99.80 / WASM 99.81, 15쪽 99.44 / 99.44.
//!   전쪽 최저 Native 98.38(16쪽) / WASM 98.36(16쪽). 수정 전 devel 02979c5c51 Native 14쪽 88.22, 15쪽 0.77.
//! - issue-docs #1109 `samples/issue9909_serious_accident_cases_2026_06.hwp` ↔ `pdf/issue9909/serious_accident_cases_2026_06-2024.pdf`
//!   (한컴 2024 Print), 15쪽 = 15쪽. 대상 8쪽 Native 100.00 / WASM 100.00, 9쪽 100.00 / 100.00.
//!   전쪽 최저 Native 98.69(1쪽) / WASM 98.67(1쪽). 수정 전 devel 02979c5c51 Native 8쪽 81.93, 9쪽 50.14.
//!
//! 증거: `mydocs/pr/assets/issue_9909/{native,wasm}/<문서>_silhouette.tsv`. 좌표 고정 검사는 두지 않는다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::DocumentCore;
use serde_json::Value;
use std::{fs, path::PathBuf, process::Command};

/// 본문 아래 경계를 넘는 허용치. `body_overflow_baseline`과 같은 2px 이다.
const TOLERANCE_PX: f64 = 2.0;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn core(name: &str, hangul2024: bool) -> DocumentCore {
    let bytes = fs::read(root().join("samples").join(name)).unwrap();
    let mut core = DocumentCore::from_bytes(&bytes).unwrap();
    core.set_hangul2024_compat(hangul2024);
    core
}

fn page_tree(core: &DocumentCore, page: u32) -> Value {
    serde_json::from_str(&core.build_page_render_tree(page).unwrap().root.to_json()).unwrap()
}

fn children(node: &Value) -> impl Iterator<Item = &Value> {
    node.get("children")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
}

fn collect<'a>(node: &'a Value, kind: &str, out: &mut Vec<&'a Value>) {
    if node["type"] == kind {
        out.push(node);
    }
    for child in children(node) {
        collect(child, kind, out);
    }
}

fn bottom(node: &Value) -> f64 {
    let b = &node["bbox"];
    b["y"].as_f64().unwrap() + b["h"].as_f64().unwrap()
}

/// 각 쪽의 최상위 본문 표 조각(문단 번호, 아래 괘선)과 본문 아래 경계.
fn body_tables(tree: &Value) -> (f64, Vec<(u64, f64)>) {
    let mut bodies = Vec::new();
    collect(tree, "Body", &mut bodies);
    assert_eq!(bodies.len(), 1, "쪽마다 본문 영역은 하나다");
    let body = bodies[0];
    let mut tables = Vec::new();
    for column in children(body).filter(|node| node["type"] == "Column") {
        for table in children(column).filter(|node| node["type"] == "Table") {
            tables.push((table["pi"].as_u64().unwrap(), bottom(table)));
        }
    }
    (bottom(body), tables)
}

/// 모든 쪽에서 본문 흐름의 표 조각이 본문 아래 경계 안에 있는지 검사하고 쪽별 소속을 돌려준다.
fn assert_tables_inside_body(core: &DocumentCore, label: &str) -> Vec<Vec<u64>> {
    let mut owners = Vec::new();
    for page in 0..core.page_count() {
        let (body_bottom, tables) = body_tables(&page_tree(core, page));
        for &(pi, table_bottom) in &tables {
            assert!(
                table_bottom <= body_bottom + TOLERANCE_PX,
                "{label} {}쪽 pi={pi} 표 아래 괘선 {table_bottom:.1}px 가 본문 아래 경계 {body_bottom:.1}px 를 넘는다",
                page + 1
            );
        }
        owners.push(tables.into_iter().map(|(pi, _)| pi).collect());
    }
    owners
}

struct Fragment {
    page: usize,
    rows: (usize, usize),
    start_cut: String,
    end_cut: String,
}

/// `dump-pages`가 보고하는 한 표의 쪽별 조각(행 범위와 시작·끝 컷).
fn fragments(name: &str, compat: &str, paragraph: usize) -> Vec<Fragment> {
    let binary =
        std::env::var("CARGO_BIN_EXE_rhwp").unwrap_or_else(|_| env!("CARGO_BIN_EXE_rhwp").into());
    let output = Command::new(binary)
        .arg("dump-pages")
        .arg(root().join("samples").join(name))
        .args(["--compat", compat])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = String::from_utf8(output.stdout).unwrap();
    let marker = format!("PartialTable   pi={paragraph} ci=0");
    let mut page = 0;
    let mut result = Vec::new();
    for line in text.lines() {
        if line.starts_with("=== 페이지 ") {
            page += 1;
        }
        let line = line.trim();
        if !line.starts_with(&marker) {
            continue;
        }
        let field = |key: &str| {
            let start = line.find(key).unwrap() + key.len();
            let rest = &line[start..];
            // 컷 값은 `[8, 8]`처럼 쉼표 뒤 공백을 가지므로 닫는 괄호까지 읽는다.
            let end = if rest.starts_with('[') {
                rest.find(']').unwrap() + 1
            } else {
                rest.find(' ').unwrap_or(rest.len())
            };
            rest[..end].to_string()
        };
        let (from, to) = field("rows=")
            .split_once("..")
            .map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap()))
            .unwrap();
        result.push(Fragment {
            page,
            rows: (from, to),
            start_cut: field("start_cut="),
            end_cut: field("end_cut="),
        });
    }
    result
}

/// 조각 사슬이 모든 행을 한 번씩 덮는다: 끝 컷이 있으면 다음 조각이 같은 행을 같은 컷에서 이어받고,
/// 없으면 다음 행에서 컷 없이 시작한다.
fn assert_chain_preserves_rows(chain: &[Fragment], rows: usize) {
    assert!(!chain.is_empty());
    assert_eq!(chain[0].rows.0, 0);
    assert_eq!(chain[0].start_cut, "[]");
    for pair in chain.windows(2) {
        let (prev, next) = (&pair[0], &pair[1]);
        assert_eq!(next.page, prev.page + 1, "조각은 연속한 쪽에 놓인다");
        if prev.end_cut == "[]" {
            assert_eq!(next.rows.0, prev.rows.1, "{}쪽 다음 행 시작", next.page);
            assert_eq!(next.start_cut, "[]");
        } else {
            assert_eq!(
                next.rows.0 + 1,
                prev.rows.1,
                "{}쪽 같은 행 이어받기",
                next.page
            );
            assert_eq!(next.start_cut, prev.end_cut, "{}쪽 컷 이어받기", next.page);
        }
    }
    let last = chain.last().unwrap();
    assert_eq!(last.rows.1, rows);
    assert_eq!(last.end_cut, "[]");
}

/// issue-docs #350: 28행 셀은 선언 최소 높이를 넘는 저장 줄을 가진다.
/// 끝 행 예외가 선언 높이로 수용해 14쪽 조각이 본문 아래 1165px 까지 그려졌다.
#[test]
fn stored_row_frame_keeps_terminal_fragment_inside_the_body() {
    const NAME: &str = "issue9909_origin_label_decree_amendment.hwp";
    let core = core(NAME, true);
    // 독립 한컴 Print PDF(pdf/issue9909/origin_label_decree_amendment-2024.pdf)의 전체 쪽수.
    assert_eq!(core.page_count(), 16);
    let owners = assert_tables_inside_body(&core, "#350");
    let chain = fragments(NAME, "2024", 1);
    assert_chain_preserves_rows(&chain, 30);
    // 14쪽 조각은 끝 행 예외 대상인 28행 안에서 끝나고 15쪽이 같은 행을 이어받는다.
    let p14 = chain.iter().find(|fragment| fragment.page == 14).unwrap();
    assert_ne!(p14.end_cut, "[]", "14쪽 조각이 행 안에서 나뉜다");
    assert!(owners[13].contains(&1) && owners[14].contains(&1));
}

/// issue-docs #1109: 그림 셀처럼 첫 유닛이 남은 공간보다 큰 원자 첫 행은
/// 앞 표 뒤의 63.7px 에서 시작하지 못한다. 표 전체가 다음 쪽 첫머리로 넘어간다.
#[test]
fn atomic_first_row_moves_whole_table_when_its_first_cut_cannot_fit() {
    let core = core("issue9909_serious_accident_cases_2026_06.hwp", true);
    // 독립 한컴 Print PDF(pdf/issue9909/serious_accident_cases_2026_06-2024.pdf)의 전체 쪽수.
    assert_eq!(core.page_count(), 15);
    let owners = assert_tables_inside_body(&core, "#1109");
    let pages_of = |pi: u64| -> Vec<usize> {
        (0..owners.len())
            .filter(|&page| owners[page].contains(&pi))
            .collect()
    };
    // 구역 1의 사례 표(pi=10·11·12)는 각각 한 쪽만 소유하고 순서대로 놓인다.
    assert_eq!(pages_of(10), vec![7]);
    assert_eq!(pages_of(11), vec![8]);
    assert_eq!(pages_of(12), vec![9]);
    assert_eq!(owners[8].first(), Some(&11), "옮긴 표가 9쪽 본문의 첫 표다");
}
