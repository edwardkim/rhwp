//! 관계형 — 쪽 첫 리셋 줄의 TAC 표 뒤 문단이 저장 줄 간격을 유지한다(#10853). 쪽수는 고정형(4쪽).
//! 주석 갱신: 2026-12-26 09:40 KST
//!
//! 측정일 2026-12-25, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`,
//! 판정값 `silhouette_raw_match_percent`. 원본 `samples/issue10853/tech_sharing_press.hwp`
//! (산업통상자원부 공개 보도자료, HWP 5.1.0.1), 기준 `pdf/issue10853/tech_sharing_press-2020.pdf`
//! (한컴 2020 Print, 4쪽).
//!
//! - devel `dd02c9d02b` Native: 2쪽 82.32, 나머지 100.00, 4/4쪽.
//! - 수정 후 Native: 1~4쪽 모두 100.00, 4/4쪽.
//! - 수정 후 fresh WASM: 1~4쪽 모두 100.00, 4/4쪽. 두 경로 전쪽 최저 100.00.
//! - 증거: PR 본문의 Native·fresh WASM 전쪽 TSV 와 `mydocs/pr/assets/issue_10853/` 2쪽 PNG.
//!
//! 2쪽 첫머리는 문단 17 의 둘째 줄(저장 vpos 0, lh 3348, ls 584)로, 「참고 1」 1×3 TAC 표
//! (위 바깥 여백 283HU)를 담는다. 한/글은 뒤 문단을 저장 vpos 자리에 그린다 — 「□ 행사목적」
//! (문단 19, vpos 5384) 은 표 바깥 위끝에서 5384HU 아래, 문단 37(vpos 41384)과 다음 TAC 표
//! (문단 38, vpos 42664, 위 바깥 여백 0) 사이는 1280HU 다. 종전에는 조판이 단 첫 표 원점을 `origin == 0.0` 으로
//! 정확히 비교해 부동소수 잔차(−7.1e−15)로 실패했고, 그리기가 뒤 문단의 기준을 584HU 낮게
//! 역산해 문단 18~37 이 7.8px 위로 올라갔다. 기대 간격은 원본 저장 줄 메트릭에서 정했다.
#![cfg(not(target_arch = "wasm32"))]

use std::process::Command;

const SAMPLE: &str = "samples/issue10853/tech_sharing_press.hwp";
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
    let dir = std::env::temp_dir().join(format!("rhwp_issue_10853_{}_{page}", std::process::id()));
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
        .unwrap_or_else(|| panic!("2쪽에 문단 {pi} 의 {kind} 가 없다"))
}

#[test]
fn paragraphs_after_reset_line_tac_table_keep_the_stored_line_spacing() {
    let tree = render_tree(1);
    let mut nodes = Vec::new();
    body_nodes(&tree, &mut nodes);

    // 문단 17 둘째 줄의 「참고 1」 표가 2쪽 첫 항목이다.
    let title_table = top_of(&nodes, "Table", 17);
    let first_heading = top_of(&nodes, "TextLine", 19);
    let last_spacer = top_of(&nodes, "TextLine", 37);
    let schedule_table = top_of(&nodes, "Table", 38);
    assert!(
        title_table < first_heading && last_spacer < schedule_table,
        "2쪽 순서가 표17 → 문단19 → 문단37 → 표38 이어야 한다"
    );

    // 표 bbox 는 위 바깥 여백(283HU) 아래에서 시작한다. 그 줄 위끝 = 저장 vpos 0.
    let heading_gap = first_heading - (title_table - hu(283));
    assert!(
        (heading_gap - hu(5384)).abs() <= 1.0,
        "「□ 행사목적」 이 저장 줄 위끝에서 {heading_gap:.1}px 아래다 — 저장 간격 {:.1}px \
         (줄간격 584HU 를 잃으면 7.8px 짧다)",
        hu(5384)
    );
    // 행사일정 표는 위 바깥 여백이 0 이라 bbox 위끝이 곧 저장 줄 위끝이다.
    let tail_gap = schedule_table - last_spacer;
    assert!(
        (tail_gap - hu(42664 - 41384)).abs() <= 1.0,
        "문단 37 과 행사일정 표 사이가 {tail_gap:.1}px 다 — 저장 간격 {:.1}px",
        hu(42664 - 41384)
    );
}

#[test]
fn page_count_matches_hancom_print() {
    let dir = std::env::temp_dir().join(format!("rhwp_issue_10853_txt_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("출력 디렉토리 생성");
    let exported = Command::new(rhwp_bin())
        .current_dir(repo_root())
        .args(["export-text", SAMPLE, "-o", dir.to_str().expect("경로")])
        .output()
        .expect("rhwp 실행");
    assert!(
        exported.status.success(),
        "export-text 실패: {}",
        String::from_utf8_lossy(&exported.stderr)
    );
    let pages = std::fs::read_dir(&dir)
        .expect("출력 디렉토리")
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "txt"))
        .count();
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(pages, 4, "한컴 2020 Print 는 4쪽이다");
}
