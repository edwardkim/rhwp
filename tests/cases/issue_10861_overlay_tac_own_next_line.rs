//! 관계형 — 글앞으로 TAC 표 뒤 같은 문단의 남은 줄을 한 번만 전진한다(#10861). 쪽수는 고정형(3쪽).
//! 주석 갱신: 2026-12-26 04:39 KST
//!
//! 측정일 2026-12-26, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`,
//! 판정값 `silhouette_raw_match_percent`. 원본 `samples/issue10861/heritage_honorary_holder_press.hwp`
//! (문화재청 공개 보도자료, HWP 5.0.2.5), 기준 `pdf/issue10861/heritage_honorary_holder_press-2020.pdf`
//! (한컴 2020 Print, 3쪽).
//!
//! - devel 계열 Native: 1쪽 67.89, 2쪽 98.48, 3쪽 100.00, 3/3쪽.
//! - 수정 후 Native: 1쪽 99.95, 2쪽 98.48, 3쪽 100.00, 3/3쪽, 전쪽 최저 98.48.
//! - 수정 후 fresh WASM: 1쪽 100.00, 2쪽 100.00, 3쪽 100.00, 3/3쪽, 전쪽 최저 100.00.
//! - 증거: PR 본문의 Native·fresh WASM 전쪽 TSV 와 `mydocs/pr/assets/issue_10861/` 1쪽 PNG.
//!
//! 1쪽 문단 2 는 `ls[0]` 에 1×1 표(글앞으로, 글자처럼, 위 바깥 여백 141HU, 저장 vpos 14545)를,
//! `ls[1]` 에 빈 줄(vpos 22047, lh 1300, ls 520)을 담는다. 한/글은 다음 문단 3 을 저장 vpos 23867,
//! 곧 앵커 줄 위끝에서 9322HU 아래에 그린다. 종전에는 마지막 TAC 표의 overlay 사다리가 다음
//! 문단까지의 델타(남은 줄 포함)로 전진한 뒤 남은 줄을 다시 배치해 1820HU(24.3px) 더 내려갔다.
//! 기대 간격은 원본 저장 줄 메트릭에서 정했다.
#![cfg(not(target_arch = "wasm32"))]

use std::process::Command;

const SAMPLE: &str = "samples/issue10861/heritage_honorary_holder_press.hwp";
const DPI: f64 = 96.0;

fn rhwp_bin() -> String {
    std::env::var("CARGO_BIN_EXE_rhwp").unwrap_or_else(|_| env!("CARGO_BIN_EXE_rhwp").to_string())
}

fn repo_root() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn hu(value: i32) -> f64 {
    f64::from(value) * DPI / 7200.0
}

fn render_tree(page: usize) -> serde_json::Value {
    let dir = std::env::temp_dir().join(format!("rhwp_issue_10861_{}_{page}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("출력 디렉토리 생성");
    let done = Command::new(rhwp_bin())
        .current_dir(repo_root())
        .args([
            "export-render-tree",
            SAMPLE,
            "-p",
            &page.to_string(),
            "-o",
            dir.to_str().expect("경로"),
        ])
        .output()
        .expect("rhwp 실행");
    assert!(
        done.status.success(),
        "export-render-tree 실패: {}",
        String::from_utf8_lossy(&done.stderr)
    );
    let path = std::fs::read_dir(&dir)
        .expect("출력 디렉토리")
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .find(|path| path.extension().is_some_and(|ext| ext == "json"))
        .expect("render tree 산출물");
    let tree = serde_json::from_str(&std::fs::read_to_string(path).expect("render tree 읽기"))
        .expect("render tree 파싱");
    let _ = std::fs::remove_dir_all(&dir);
    tree
}

/// 본문 직속 노드만 모은다 — 표 칸 안 글줄은 제외한다.
fn body_nodes(node: &serde_json::Value, out: &mut Vec<serde_json::Value>) {
    let kind = node.get("type").and_then(|t| t.as_str());
    if matches!(kind, Some("Table") | Some("TextLine")) {
        out.push(node.clone());
        return;
    }
    for child in node
        .get("children")
        .and_then(|c| c.as_array())
        .into_iter()
        .flatten()
    {
        body_nodes(child, out);
    }
}

fn top_of(nodes: &[serde_json::Value], kind: &str, pi: u64) -> f64 {
    nodes
        .iter()
        .find(|node| {
            node.get("type").and_then(|t| t.as_str()) == Some(kind)
                && node.get("pi").and_then(|p| p.as_u64()) == Some(pi)
        })
        .and_then(|node| node.get("bbox")?.get("y")?.as_f64())
        .unwrap_or_else(|| panic!("1쪽에 문단 {pi} 의 {kind} 가 없다"))
}

#[test]
fn paragraph_after_overlay_tac_table_line_keeps_the_stored_ladder() {
    let tree = render_tree(0);
    let mut nodes = Vec::new();
    body_nodes(&tree, &mut nodes);

    let header_table = top_of(&nodes, "Table", 1);
    let title_table = top_of(&nodes, "Table", 2);
    let first_body = top_of(&nodes, "TextLine", 3);
    let second_body = top_of(&nodes, "TextLine", 4);
    assert!(
        header_table < title_table && title_table < first_body && first_body < second_body,
        "1쪽 순서가 표1 → 표2 → 문단3 → 문단4 이어야 한다"
    );

    // 표 bbox 는 위 바깥 여백(141HU) 아래에서 시작한다. 그 줄 위끝 = 저장 vpos 14545.
    let anchor_top = title_table - hu(141);
    let gap = first_body - anchor_top;
    assert!(
        (gap - hu(23867 - 14545)).abs() <= 1.0,
        "문단 3 이 앵커 줄 위끝에서 {gap:.1}px 아래다 — 저장 간격 {:.1}px \
         (남은 빈 줄 1820HU 를 이중 전진하면 24.3px 길다)",
        hu(23867 - 14545)
    );
    // 뒤 문단도 저장 간격 그대로 따라온다(문단 3 vpos 23867 → 문단 4 vpos 32027).
    assert!(
        (second_body - first_body - hu(32027 - 23867)).abs() <= 1.0,
        "문단 3→4 간격 {:.1}px 가 저장 {:.1}px 와 다르다",
        second_body - first_body,
        hu(32027 - 23867)
    );
}

#[test]
fn document_keeps_three_pages() {
    let out = Command::new(rhwp_bin())
        .current_dir(repo_root())
        .args(["info", "--json", SAMPLE])
        .output()
        .expect("rhwp 실행");
    assert!(out.status.success());
    let info: serde_json::Value = serde_json::from_slice(&out.stdout).expect("info JSON");
    let pages = info.pointer("/pageCount").and_then(|v| v.as_u64());
    assert_eq!(pages, Some(3), "한컴 2020 Print 와 같이 3쪽이어야 한다");
}
