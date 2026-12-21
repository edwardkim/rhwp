//! 관계형 회귀. 문서 #1266에서 중복 쪽 번호를 접은 뒤에도 지정한 칸의 값으로 편집 검증이 통과한다.
//! 주석 갱신 2026-12-22T01:33:21+09:00 (새 파일).
//! #8306의 samples/issue6465/press_release_footer_logos.hwpx를 재사용한다.
//! CLI 종료 코드, 검증 결과와 재개방한 표 내용을 검사하며 화면 좌표나 렌더링은 판정하지 않는다.

use std::process::Command;

#[test]
fn set_cell_verifies_the_reopened_value_after_collapsing_page_numbers() {
    let bin =
        std::env::var_os("CARGO_BIN_EXE_rhwp").unwrap_or_else(|| env!("CARGO_BIN_EXE_rhwp").into());
    let input = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue6465/press_release_footer_logos.hwpx");
    let out = std::env::temp_dir().join(format!(
        "rhwp-set-cell-{}-{}.hwpx",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let result = Command::new(&bin)
        .args(["edit", "set-cell"])
        .arg(input)
        .args([
            "--table",
            "0",
            "--row",
            "0",
            "--col",
            "0",
            "--text",
            "가상신청인",
            "--verify",
            "--json",
            "-o",
        ])
        .arg(&out)
        .output()
        .unwrap();
    let read = Command::new(&bin)
        .arg("export-tables")
        .arg(&out)
        .arg("--json")
        .output()
        .unwrap();
    std::fs::remove_file(&out).unwrap();
    assert!(read.status.success());
    let tables: serde_json::Value = serde_json::from_slice(&read.stdout).unwrap();
    let cell = &tables["tables"][0]["cells"][0];
    assert_eq!(cell["text"], "가상신청인");
    let report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert!(result.status.success(), "{report}");
    assert_eq!(
        report["verify"],
        serde_json::json!({"identical":true,"diffCount":0})
    );
}
