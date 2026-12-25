//! 관계형 — 글자 없는 TAC 도형 전용 줄(lh < ls)의 저장 사다리 전진을 보존한다(#10865).
//! 주석 갱신: 2026-12-26 06:18 KST
//!
//! 측정일 2026-12-26, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`,
//! 판정값 `silhouette_raw_match_percent`. 원본 `samples/issue10865/youth_drug_film_copyright_p5.hwp`
//! (공개 공문 첨부 「청소년 마약 예방 영상제」 출품 양식 11쪽 중 5쪽을 `rhwp extract-pages --from 5 --to 5`
//! 로 발췌 — 원본 끝부분에 개인 연락처가 있어 원본 전체는 넣지 않는다), 기준
//! `pdf/issue10865/youth_drug_film_copyright_p5-2020.pdf`(한컴 2020 Print, 1쪽).
//!
//! - 발췌본 수정 전 Native: 1쪽 73.69, 1/1쪽.
//! - 발췌본 수정 후 Native: 1쪽 99.25, 1/1쪽(전쪽 최저 99.25).
//! - 발췌본 수정 후 fresh WASM: 1쪽 99.13, 1/1쪽(전쪽 최저 99.13).
//! - 원본 11쪽(엔진 2020 재출력) 5쪽: 수정 전 73.75 → 수정 후 Native 99.26 · fresh WASM 99.13, 나머지 쪽 변화 없음(전쪽 최저 Native 98.39 · WASM 98.40, 10쪽).
//! - 증거: PR 본문의 Native·fresh WASM TSV 와 `mydocs/pr/assets/issue_10865/` PNG.
//!
//! 문단 4 는 글자 없이 높이 0 직선 하나(글자처럼)만 담고 저장 줄은 vpos 13000 · lh 1000 ·
//! ls 1500 이다. 다음 문단 5 는 vpos 15500(= lh + ls). 도형 전용 줄 접힘으로 줄 루프가 ls
//! 20.0px 만 전진하고, TAC 도형 바닥값(lh 13.3px)은 그보다 위라 적용되지 않아 문단 5~9 가
//! 13.3px 위로 올라왔다. 기대 간격은 원본 저장 vpos 차에서 정했다.
#![cfg(not(target_arch = "wasm32"))]

use std::process::Command;

const SAMPLE: &str = "samples/issue10865/youth_drug_film_copyright_p5.hwp";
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
    let dir = std::env::temp_dir().join(format!("rhwp_issue_10865_{}_{page}", std::process::id()));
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

/// 문단별 첫 글줄의 위끝.
fn first_line_tops(node: &serde_json::Value, out: &mut std::collections::BTreeMap<u64, f64>) {
    if node.get("type").and_then(|t| t.as_str()) == Some("TextLine") {
        if let (Some(pi), Some(y)) = (
            node.get("pi").and_then(|p| p.as_u64()),
            node.get("bbox")
                .and_then(|b| b.get("y"))
                .and_then(|y| y.as_f64()),
        ) {
            out.entry(pi).or_insert(y);
        }
        return;
    }
    for child in node
        .get("children")
        .and_then(|c| c.as_array())
        .into_iter()
        .flatten()
    {
        first_line_tops(child, out);
    }
}

#[test]
fn paragraphs_after_shape_only_line_keep_the_stored_ladder() {
    let tree = render_tree(0);
    let mut tops = std::collections::BTreeMap::new();
    first_line_tops(&tree, &mut tops);
    let top = |pi: u64| {
        *tops
            .get(&pi)
            .unwrap_or_else(|| panic!("문단 {pi} 글줄이 없다"))
    };

    // 문단 3(본문 첫 문단, vpos 8000)을 기준으로 뒤 문단의 저장 간격을 확인한다.
    let base = top(3);
    for (pi, vpos) in [
        (5u64, 15500),
        (6, 18000),
        (7, 21752),
        (10, 30252),
        (11, 32752),
    ] {
        let gap = top(pi) - base;
        let expected = hu(vpos - 8000);
        assert!(
            (gap - expected).abs() <= 1.0,
            "문단 {pi} 가 문단 3 아래 {gap:.1}px — 저장 간격 {expected:.1}px \
             (직선 줄의 lh 13.3px 를 잃으면 문단 5~9 가 그만큼 위다)"
        );
    }
    // 문단 순서는 저장 순서 그대로다.
    let ordered: Vec<f64> = (3u64..=11).map(top).collect();
    assert!(
        ordered.windows(2).all(|pair| pair[0] < pair[1]),
        "문단 3~11 의 세로 순서가 저장 순서와 다르다: {ordered:?}"
    );
}

#[test]
fn excerpt_keeps_one_page() {
    let out = Command::new(rhwp_bin())
        .current_dir(repo_root())
        .args(["info", "--json", SAMPLE])
        .output()
        .expect("rhwp 실행");
    assert!(out.status.success());
    let info: serde_json::Value = serde_json::from_slice(&out.stdout).expect("info JSON");
    let pages = info.pointer("/pageCount").and_then(|v| v.as_u64());
    assert_eq!(pages, Some(1), "한컴 2020 Print 와 같이 1쪽이어야 한다");
}
