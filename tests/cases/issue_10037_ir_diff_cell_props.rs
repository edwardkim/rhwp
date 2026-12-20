//! [Issue #10037] `ir-diff` 는 표 셀 속성 변경을 보고하고, 중첩 표의 차이에 바깥 경로를 붙인다.
//!
//! 종전 `diff_table_cells` 는 셀 안의 문단만 비교해 `edit set-cell-props` 결과가 「차이 없음」
//! 이었다. 또 셀 안의 표로 내려갈 때 바깥 `ctrl[ci]` 를 그대로 쓰고 바깥 셀·문단·컨트롤
//! 위치를 버려, 안쪽 표의 셀 좌표가 바깥 표의 셀처럼 읽혔다.
#![cfg(not(target_arch = "wasm32"))]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const NESTED: &str = "samples/issue3637/regulatory_impact_nested_table_escape.hwpx";

fn rhwp_bin() -> String {
    std::env::var("CARGO_BIN_EXE_rhwp").unwrap_or_else(|_| env!("CARGO_BIN_EXE_rhwp").to_string())
}

fn sample(rel: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(rel)
}

fn temp(tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "rhwp-irdiff-cell-{tag}-{}-{}.hwpx",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ))
}

fn run(args: &[&str]) -> Output {
    Command::new(rhwp_bin())
        .args(args)
        .output()
        .expect("rhwp 실행 실패")
}

fn run_ok(args: &[&str]) -> String {
    let output = run(args);
    assert_eq!(
        output.status.code(),
        Some(0),
        "명령: rhwp {}\nstdout:\n{}\nstderr:\n{}",
        args.join(" "),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn diff_lines(text: &str) -> Vec<&str> {
    text.lines()
        .filter_map(|l| l.trim_start().strip_prefix("[차이] "))
        .collect()
}

#[test]
fn issue10037_ir_diff_reports_cell_padding_change() {
    let src = sample(NESTED);
    let src = src.to_str().unwrap();
    let out = temp("padding");
    let out_s = out.to_str().unwrap();
    run_ok(&[
        "edit",
        "set-cell-props",
        src,
        "--table",
        "0",
        "--row",
        "0",
        "--col",
        "0",
        "--props",
        r#"{"paddingLeft":900}"#,
        "-o",
        out_s,
    ]);
    let report = run_ok(&["ir-diff", src, out_s]);
    let _ = std::fs::remove_file(&out);

    let diffs = diff_lines(&report);
    assert!(
        diffs.contains(
            &"ctrl[2] tbl cell[0:0,0] padding: A=(510,510,141,141,aim=false) vs B=(900,510,141,141,aim=false)"
        ),
        "셀 안 여백 변경이 보고돼야 한다:\n{report}"
    );
    let other_cell_diffs: Vec<_> = diffs
        .iter()
        .filter(|d| d.contains(" cell[") && !d.starts_with("ctrl[2] tbl cell[0:0,0] padding:"))
        .collect();
    assert!(
        other_cell_diffs.is_empty(),
        "바꾸지 않은 셀은 차이가 없어야 한다: {other_cell_diffs:?}\n{report}"
    );
}

#[test]
fn issue10037_ir_diff_nested_table_diff_keeps_outer_path() {
    let src = sample(NESTED);
    let src = src.to_str().unwrap();
    let out = temp("nested");
    let out_s = out.to_str().unwrap();
    run_ok(&[
        "edit",
        "replace-text",
        src,
        "--find",
        "인원수 또는 규모",
        "--replace",
        "인원 또는 규모",
        "-o",
        out_s,
    ]);
    let report = run_ok(&["ir-diff", src, out_s]);
    let _ = std::fs::remove_file(&out);

    let diffs = diff_lines(&report);
    let text_diffs: Vec<_> = diffs.iter().filter(|d| d.contains(" text: ")).collect();
    assert_eq!(
        text_diffs,
        vec![
            &r#"ctrl[0] tbl cell[17:6,2] tb_p[1].ctrl[0] tbl cell[1:0,2] tb_p[0] text: A="인원수 또는 규모" vs B="인원 또는 규모""#
        ],
        "중첩 표의 글 변경은 바깥 셀부터의 경로로 보고돼야 한다:\n{report}"
    );
}

#[test]
fn issue10037_ir_diff_same_file_has_no_cell_diffs() {
    let src = sample(NESTED);
    let src = src.to_str().unwrap();
    let report = run_ok(&["ir-diff", src, src]);
    assert!(
        diff_lines(&report).is_empty(),
        "같은 파일끼리는 차이가 없어야 한다:\n{report}"
    );
}
