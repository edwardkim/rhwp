//! 관계형 — rowspan 시작 블록 이어진 조각의 뒤 온전한 행은 선언 행 높이를 유지한다(#10869).
//! 주석 갱신: 2026-12-26 15:40 KST
//!
//! 측정일 2026-12-26, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`,
//! 판정값 `silhouette_raw_match_percent`. 원본
//! `samples/issue10869/design_service_capability_eval.hwpx`(조달청 「설계 등 용역사업자
//! 사업수행능력 세부평가항목 및 배점」 별표 1, 공개 행정 문서, 한컴 2020 저장, 26쪽), 기준
//! `pdf/issue10869/design_service_capability_eval-2020.pdf`(한컴 2020 Print, 26쪽).
//!
//! - 수정 전 Native(stream/devel 23039c5b26): 6쪽 44.78, 26/26쪽(전쪽 최저 44.78).
//! - 수정 후 Native: 6쪽 98.24, 26/26쪽(전쪽 최저 95.19, 23쪽).
//! - 수정 후 fresh WASM: 6쪽 98.24, 26/26쪽(전쪽 최저 95.17, 23쪽).
//! - 23쪽은 좁은 칸 글자 줄바꿈 차이로 수정 전후 같다(별건).
//! - 증거: `mydocs/pr/assets/issue_10869/` 의 Native·fresh WASM TSV 와 PNG.
//!
//! 6쪽은 36행×24열 RowBreak 표의 행 27..34 이어진 조각이다. 행 27–29 를 덮는 rowspan 칸이
//! 행 27 에서 시작 컷을 갖는다. 행 28·29 는 이 조각에서 처음 열리는 온전한 행이라 한/글은
//! 선언 높이(11286HU·39688HU)로 그린다. 기대값은 원본 칸 선언 높이에서 정했다.
#![cfg(not(target_arch = "wasm32"))]

use std::process::Command;

const SAMPLE: &str = "samples/issue10869/design_service_capability_eval.hwpx";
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
    let dir = std::env::temp_dir().join(format!("rhwp_issue_10869_{}_{page}", std::process::id()));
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

/// (행, 열) → (위끝, 높이)
fn cells(node: &serde_json::Value, out: &mut std::collections::BTreeMap<(u64, u64), (f64, f64)>) {
    if node.get("type").and_then(|t| t.as_str()) == Some("Cell") {
        let row = node.get("row").and_then(|v| v.as_u64());
        let col = node.get("col").and_then(|v| v.as_u64());
        let bbox = node.get("bbox");
        let y = bbox.and_then(|b| b.get("y")).and_then(|v| v.as_f64());
        let h = bbox.and_then(|b| b.get("h")).and_then(|v| v.as_f64());
        if let (Some(row), Some(col), Some(y), Some(h)) = (row, col, y, h) {
            out.entry((row, col)).or_insert((y, h));
        }
        return;
    }
    for child in node
        .get("children")
        .and_then(|c| c.as_array())
        .into_iter()
        .flatten()
    {
        cells(child, out);
    }
}

#[test]
fn opened_rows_in_continued_rowspan_block_keep_declared_height() {
    let tree = render_tree(5);
    let mut map = std::collections::BTreeMap::new();
    cells(&tree, &mut map);
    let cell = |row: u64, col: u64| {
        *map.get(&(row, col))
            .unwrap_or_else(|| panic!("6쪽에 칸 ({row},{col}) 이 없다"))
    };

    // 행 28·29 의 모든 칸(열 1·2·4·5)은 선언 높이를 그대로 쓴다.
    for (row, declared) in [(28u64, 11286), (29, 39688)] {
        for col in [1u64, 2, 4, 5] {
            let (_, h) = cell(row, col);
            let expected = hu(declared);
            assert!(
                (h - expected).abs() <= 1.0,
                "칸 ({row},{col}) 높이 {h:.1}px — 선언 {expected:.1}px \
                 (온전한 행을 내용 높이로 줄이면 뒤 행이 위로 당겨진다)"
            );
        }
    }

    // 행 순서와 rowspan 칸 소유: 27 → 28 → 29 → 30 이 이어지고, 행 27 의 rowspan 칸(열 0)은
    // 행 29 바닥에서 끝난다.
    let (top27, h27) = cell(27, 1);
    let (top28, h28) = cell(28, 1);
    let (top29, h29) = cell(29, 1);
    let (top30, _) = cell(30, 1);
    assert!(
        (top28 - (top27 + h27)).abs() <= 0.5,
        "행 28 이 행 27 바로 아래가 아니다"
    );
    assert!(
        (top29 - (top28 + h28)).abs() <= 0.5,
        "행 29 가 행 28 바로 아래가 아니다"
    );
    assert!(
        (top30 - (top29 + h29)).abs() <= 0.5,
        "행 30 이 행 29 바로 아래가 아니다"
    );
    let (span_top, span_h) = cell(27, 0);
    assert!(
        (span_top - top27).abs() <= 0.5,
        "rowspan 칸이 행 27 에서 시작하지 않는다"
    );
    assert!(
        (span_top + span_h - top30).abs() <= 0.5,
        "rowspan 칸 바닥 {:.1} 이 행 30 위끝 {top30:.1} 과 다르다",
        span_top + span_h
    );
}

#[test]
fn document_keeps_hancom_page_count() {
    let out = Command::new(rhwp_bin())
        .current_dir(repo_root())
        .args(["dump-pages", SAMPLE])
        .output()
        .expect("rhwp 실행");
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("(26페이지)"),
        "한컴 2020 Print 는 26쪽이다: {}",
        text.lines().next().unwrap_or("")
    );
}

/// 23쪽 한컴 2020 Print의 두 칸은 문단 모양과 음수 오른쪽 여백이 같다.
/// (8,23)의 ‘업무중첩도’는 한 글자씩 아래로 이어진다. (9,17)의 ‘업무정지’는
/// 실제 줄 폭이 더 넓어 ‘업무’, ‘정지’가 각각 한 줄을 차지한다.
#[test]
fn narrow_cell_keeps_stored_line_breaks_with_a_negative_right_margin() {
    use serde_json::Value;

    fn find_cell(node: &Value, row: u64, col: u64) -> Option<&Value> {
        if node["type"] == "Cell" && node["row"] == row && node["col"] == col {
            return Some(node);
        }
        node["children"]
            .as_array()?
            .iter()
            .find_map(|child| find_cell(child, row, col))
    }

    let tree = render_tree(22);
    for (row, col, expected) in [
        (8, 23, &["업", "무", "중", "첩", "도"][..]),
        (9, 17, &["업무", "정지"][..]),
    ] {
        let cell = find_cell(&tree, row, col).expect("23쪽 평가표의 제목 칸");
        let mut labels = Vec::new();
        let mut previous_bottom = f64::NEG_INFINITY;
        for line in cell["children"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|node| node["type"] == "TextLine")
        {
            let label: String = line["children"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(|run| run["text"].as_str())
                .collect();
            let top = line["bbox"]["y"].as_f64().unwrap();
            assert!(
                top >= previous_bottom,
                "칸 ({row},{col})의 {label} 줄이 앞줄과 겹친다"
            );
            previous_bottom = top + line["bbox"]["h"].as_f64().unwrap();
            labels.push(label);
        }
        assert_eq!(labels, expected, "23쪽 평가표 칸 ({row},{col})의 줄 나눔");
    }
}
