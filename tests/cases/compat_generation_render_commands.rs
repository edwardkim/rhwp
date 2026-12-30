//! 관계형 — 같은 문서의 기본·2022·2024 렌더 폭을 서로 비교한다. 절대 좌표는 고정하지 않는다.
//! 주석 갱신 2026-12-31 01:54 KST. 직전 파일 변경은 2026-12-28T08:26:39+09:00의 6e079f39b5이다.
//! 입력 `samples/issue9217/research-task-order-toc-shadow.hwp` 10쪽, 96 DPI 보정 전 2px 실루엣은
//! Native 100.00% / fresh WASM 100.00%, 전체 14쪽 최저 97.73% / 97.86%(7쪽, 글꼴 예외)다.
//! 측정일 2026-12-16, 근거는 `issue_10359_halfwidth_square_symbol_slot` 첫머리와
//! `mydocs/pr/assets/issue_10345/`에 있다.
//!
//! 조판 세대 플래그 `--compat` 가 렌더 명령에서도 닿는지 확인한다.
//!
//! #5524 는 축(`hangul2024_layout`)과 `dump-pages --compat` 만 넣었다. 시각·PDF 대조는
//! `export-svg`/`export-pdf` 로 하는데 거기서는 세대를 고를 수 없어, 한글 오라클을 2024 로
//! 띄워 놓고도 rhwp 는 2022 로만 그릴 수 있었다. 이 시험은 렌더 경로가 플래그를 실제로
//! 받고 조판이 바뀌는 것까지 본다 — 선언만 있고 안 먹는 거짓 계약을 막는다.
//!
//! 축이 이분인 근거(2018·2020·2022 는 같은 엔진)는
//! `mydocs/report/hangul_version_oracle_r1_20260807.md` 8절이다.
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;
use std::process::Command;

fn rhwp_bin() -> String {
    test_cli!("rhwp").to_owned()
}

fn sample() -> String {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue5524_hangul2024_compat_letterhead.hwp")
        .to_string_lossy()
        .into_owned()
}

fn run(args: &[&str]) -> std::process::Output {
    Command::new(rhwp_bin())
        .args(args)
        .output()
        .expect("rhwp 실행")
}

/// 10쪽 첫 `￭` 글머리 조각의 폭과 글자 크기(px). `export-render-tree` 가 파일로 낸 결과를 읽는다.
fn square_bullet(compat: Option<&str>) -> (f64, f64) {
    fn find(node: &serde_json::Value) -> Option<(f64, f64)> {
        if node["text"].as_str().is_some_and(|text| text.contains('￭')) {
            return Some((node["bbox"]["w"].as_f64()?, node["bbox"]["h"].as_f64()?));
        }
        node["children"].as_array()?.iter().find_map(find)
    }
    let sample = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue9217/research-task-order-toc-shadow.hwp")
        .to_string_lossy()
        .into_owned();
    let output_dir = std::env::temp_dir().join(format!(
        "rhwp-compat-bullet-{}-{}",
        std::process::id(),
        compat.unwrap_or("default")
    ));
    let output = output_dir.to_string_lossy().into_owned();
    let mut args = vec!["export-render-tree", &sample, "-p", "9", "-o", &output];
    if let Some(compat) = compat {
        args.extend(["--compat", compat]);
    }
    let out = run(&args);
    assert!(
        out.status.success(),
        "종료코드 {:?}: {}",
        out.status.code(),
        String::from_utf8_lossy(&out.stderr)
    );
    let file = std::fs::read_dir(&output_dir)
        .expect("렌더 트리 폴더")
        .next()
        .expect("렌더 트리 파일")
        .expect("폴더 항목")
        .path();
    let tree: serde_json::Value =
        serde_json::from_slice(&std::fs::read(file).expect("렌더 트리 읽기")).expect("JSON");
    let _ = std::fs::remove_dir_all(&output_dir);
    find(&tree).expect("10쪽 ￭ 글머리")
}

/// 같은 문서를 한글 2020 과 2024 로 각각 인쇄하면 `￭` 가 2024 에서만 반 칸 더 넓다
/// (`issue_10359_halfwidth_square_symbol_slot` 의 인쇄본 근거). 종전에는 레터헤드 문서의 쪽 나눔이
/// 갈리는지를 봤으나, 그 차이는 한글 2024 13.0.0.564 에만 있고 13.0.0.4225 는 2020 과 같다.
#[test]
fn compat_2024_changes_the_render_and_2022_is_the_default() {
    let default = square_bullet(None);
    let explicit_2022 = square_bullet(Some("2022"));
    let (compat_2024, size) = square_bullet(Some("2024"));

    assert_eq!(
        default, explicit_2022,
        "기본값은 2022 계열이다 — 플래그를 명시해도 같아야 한다"
    );
    assert!(
        (compat_2024 - default.0 - size / 2.0).abs() < 0.2,
        "2024 의 ￭ 는 반 칸 더 넓다: {} → {compat_2024}, 글자 {size}",
        default.0
    );
}

#[test]
fn render_commands_accept_the_compat_flag() {
    let sample = sample();
    // 렌더 명령마다 플래그를 실제로 받는지 본다. EXIT_USAGE(2)면 선언만 있고 안 받는 것이다.
    for command in ["export-svg", "export-pdf", "export-render-tree"] {
        let output_dir = std::env::temp_dir().join(format!(
            "rhwp-compat-{command}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let output = output_dir.to_string_lossy().into_owned();
        let out = run(&[command, &sample, "-o", &output, "--compat", "2024"]);
        assert_ne!(
            out.status.code(),
            Some(2),
            "{command} 가 --compat 를 받지 않는다: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let _ = std::fs::remove_dir_all(&output_dir);
        let _ = std::fs::remove_file(&output_dir);
    }
}

#[test]
fn compat_rejects_generations_that_are_not_a_separate_engine() {
    let sample = sample();
    // 2018·2020 은 2022 와 같은 엔진이라 별도 세대로 받지 않는다 (3자 대조 실측).
    for value in ["2018", "2020", "2026", ""] {
        let out = run(&["dump-pages", &sample, "--json", "--compat", value]);
        assert_eq!(
            out.status.code(),
            Some(2),
            "--compat {value} 를 받아들이면 안 된다"
        );
    }
    // 값 자체가 없으면 사용법 오류다.
    let out = run(&["dump-pages", &sample, "--json", "--compat"]);
    assert_eq!(out.status.code(), Some(2));
}
