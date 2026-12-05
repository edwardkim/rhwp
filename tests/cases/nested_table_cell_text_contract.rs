//! [#9587] 칸 글 명령의 칸 안 표 주소(`--table 표/행,열/안쪽 표`) 계약.
#![cfg(not(target_arch = "wasm32"))]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use rhwp::document_core::queries::table_extract::{extract_tables, GridCell, TableGrid};
use rhwp::wasm_api::HwpDocument;

fn rhwp_bin() -> String {
    std::env::var("CARGO_BIN_EXE_rhwp").unwrap_or_else(|_| env!("CARGO_BIN_EXE_rhwp").to_string())
}

fn sample(name: &str) -> String {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples")
        .join(name)
        .to_string_lossy()
        .into_owned()
}

const HWP5: &str = "issue5787/nested_square_table_horz_offset.hwp";
const HWPX: &str = "issue3637/regulatory_impact_nested_table_escape.hwpx";

fn temp(tag: &str, ext: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "rhwp-nested-cell-{tag}-{}-{}.{ext}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ))
}

fn run(args: &[&str]) -> Output {
    Command::new(rhwp_bin()).args(args).output().unwrap()
}

fn tables(path: &str) -> Vec<TableGrid> {
    let bytes = std::fs::read(path).unwrap();
    let doc = HwpDocument::from_bytes(&bytes).unwrap();
    extract_tables(doc.document())
}

fn cell(grid: &TableGrid, row: u16, col: u16) -> &GridCell {
    grid.cells
        .iter()
        .find(|c| c.row == row && c.col == col)
        .expect("칸")
}

fn top(path: &str, index: usize) -> TableGrid {
    tables(path)
        .into_iter()
        .find(|g| g.index == index && g.container_path.is_empty())
        .expect("최상위 표")
}

#[test]
fn set_cell_writes_only_the_addressed_inner_table() {
    let src = sample(HWP5);
    let before = top(&src, 0);
    // 안쪽 표 번호는 칸마다 0부터 다시 매겨진다 — 번호만으로는 두 표를 가를 수 없다.
    assert_eq!(cell(&before, 16, 14).nested[0].index, 0);
    assert_eq!(cell(&before, 17, 14).nested[0].index, 0);
    assert_eq!(cell(&cell(&before, 16, 14).nested[0], 1, 0).text, "O");

    let out = temp("set", "hwp");
    let output = run(&[
        "edit",
        "set-cell",
        &src,
        "--table",
        "0/16,14/0",
        "--row",
        "1",
        "--col",
        "0",
        "--text",
        "이상없음",
        "-o",
        out.to_str().unwrap(),
        "--json",
        "--verify",
    ]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let envelope: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(envelope["table"], "0/16,14/0");
    assert_eq!(envelope["oldText"], "O");
    assert_eq!(envelope["verify"]["identical"], true);

    let after = top(out.to_str().unwrap(), 0);
    assert_eq!(cell(&cell(&after, 16, 14).nested[0], 1, 0).text, "이상없음");
    assert_eq!(
        cell(&cell(&after, 17, 14).nested[0], 1, 0).text,
        cell(&cell(&before, 17, 14).nested[0], 1, 0).text
    );
    assert_eq!(cell(&after, 16, 14).text, cell(&before, 16, 14).text);
    let _ = std::fs::remove_file(&out);
}

#[test]
fn paragraph_commands_edit_inner_cell_and_survive_resave() {
    let src = sample(HWPX);
    let inner = |path: &str| {
        let grid = top(path, 4);
        cell(&cell(&grid, 6, 2).nested[0], 0, 0).text.clone()
    };
    assert_eq!(inner(&src), "유 형");
    let step = |cmd: &str, input: &str, out: &Path, extra: &[&str]| {
        let mut args = vec![
            "edit",
            cmd,
            input,
            "--table",
            "4/6,2/0",
            "--row",
            "0",
            "--col",
            "0",
            "-o",
            out.to_str().unwrap(),
        ];
        args.extend_from_slice(extra);
        let output = run(&args);
        assert_eq!(output.status.code(), Some(0), "{cmd}: {output:?}");
    };

    let inserted = temp("ins", "hwpx");
    step("insert-text-in-cell", &src, &inserted, &["--text", "[가]"]);
    assert_eq!(inner(inserted.to_str().unwrap()), "[가]유 형");

    let split = temp("split", "hwpx");
    step(
        "split-paragraph-in-cell",
        inserted.to_str().unwrap(),
        &split,
        &["--offset", "4"],
    );
    assert_eq!(inner(split.to_str().unwrap()), "[가]유\n 형");

    let merged = temp("merge", "hwp");
    step(
        "merge-paragraph-in-cell",
        split.to_str().unwrap(),
        &merged,
        &["--cell-para", "1"],
    );
    assert_eq!(inner(merged.to_str().unwrap()), "[가]유 형");

    let deleted = temp("del", "hwp");
    step(
        "delete-text-in-cell",
        merged.to_str().unwrap(),
        &deleted,
        &["--count", "3"],
    );
    assert_eq!(inner(deleted.to_str().unwrap()), "유 형");

    let unrelated = |path: &str| {
        tables(path)
            .into_iter()
            .filter(|g| g.index != 4)
            .map(|g| serde_json::to_string(&g).unwrap())
            .collect::<Vec<_>>()
    };
    assert_eq!(unrelated(deleted.to_str().unwrap()), unrelated(&src));
    for p in [inserted, split, merged, deleted] {
        let _ = std::fs::remove_file(p);
    }
}

#[test]
fn deeper_address_reaches_table_inside_inner_table() {
    let src = sample(HWPX);
    let out = temp("deep", "hwpx");
    let output = run(&[
        "edit",
        "set-cell",
        &src,
        "--table",
        "28/17,1/0/0,0/2",
        "--row",
        "0",
        "--col",
        "0",
        "--text",
        "단위",
        "-o",
        out.to_str().unwrap(),
    ]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let deep = |path: &str| {
        let grid = top(path, 28);
        let middle = &cell(&grid, 17, 1).nested[0];
        cell(middle, 0, 0)
            .nested
            .iter()
            .map(|t| cell(t, 0, 0).text.clone())
            .collect::<Vec<_>>()
    };
    let mut expected = deep(&src);
    expected[2] = "단위".into();
    assert_eq!(deep(out.to_str().unwrap()), expected);
    let _ = std::fs::remove_file(&out);
}

#[test]
fn bad_addresses_fail_without_output() {
    let src = sample(HWP5);
    let cases: [(&str, i32); 4] = [
        ("0/16,14", 2),
        ("0/16;14/0", 2),
        ("0/16,15/0", 2),
        ("0/16,14/1", 1),
    ];
    for (address, code) in cases {
        let out = temp("bad", "hwp");
        let output = run(&[
            "edit",
            "set-cell",
            &src,
            "--table",
            address,
            "--row",
            "0",
            "--col",
            "0",
            "--text",
            "x",
            "-o",
            out.to_str().unwrap(),
        ]);
        assert_eq!(output.status.code(), Some(code), "{address}: {output:?}");
        assert!(!out.exists(), "{address}");
    }

    let out = temp("dry", "hwp");
    let output = run(&[
        "edit",
        "set-cell",
        &src,
        "--table",
        "0/16,14/0",
        "--row",
        "1",
        "--col",
        "0",
        "--text",
        "x",
        "-o",
        out.to_str().unwrap(),
        "--dry-run",
    ]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(!out.exists());
}
