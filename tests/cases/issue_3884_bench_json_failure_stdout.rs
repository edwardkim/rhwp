//! [#3884 G1] `bench` 실패 경로 stdout 0바이트 계약.
//!
//! `capabilities.jsonContract.failure` 는 단건 실패 시 stdout 0바이트를 선언한다.
//! `bench <문서> --json` 이 사람용 배너·표를 stdout 에 흘리며 exit 1 이 되던 구멍이
//! 그 대표 증상이다. #10231 이후 성공하면 JSON 한 줄만 내고, 실패하면 stdout은 비어야 한다.
#![cfg(not(target_arch = "wasm32"))]

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const SAMPLE: &str = "samples/field-01.hwp";

fn rhwp_bin() -> String {
    std::env::var("CARGO_BIN_EXE_rhwp").unwrap_or_else(|_| env!("CARGO_BIN_EXE_rhwp").to_string())
}

fn sample() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE)
}

fn run(args: &[&str]) -> Output {
    Command::new(rhwp_bin())
        .args(args)
        .output()
        .expect("rhwp 실행")
}

fn describe(args: &[&str], out: &Output) -> String {
    format!(
        "args={args:?}\nexit={:?}\nstdout={}\nstderr={}",
        out.status.code(),
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

#[test]
fn bench_json_on_missing_file_keeps_stdout_empty() {
    let args = ["bench", "no-such-file-3884.hwp", "--json"];
    let out = run(&args);
    assert_eq!(out.status.code(), Some(1), "{}", describe(&args, &out));
    assert!(
        out.stdout.is_empty(),
        "bench --json 실패 경로 stdout 은 0바이트여야 한다: {}",
        describe(&args, &out)
    );
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        !err.is_empty(),
        "사람용 전말은 stderr 로 나가야 한다: {}",
        describe(&args, &out)
    );
}

#[test]
fn bench_missing_file_keeps_stdout_empty() {
    let args = ["bench", "no-such-file-3884.hwp"];
    let out = run(&args);
    assert_eq!(out.status.code(), Some(1), "{}", describe(&args, &out));
    assert!(
        out.stdout.is_empty(),
        "전건 실패인데 stdout 이 비지 않았다: {}",
        describe(&args, &out)
    );
    assert!(
        !out.stderr.is_empty(),
        "실패 사유는 stderr 로 나가야 한다: {}",
        describe(&args, &out)
    );
}

#[test]
fn bench_partial_failure_keeps_stdout_empty() {
    let s = sample();
    let args = [
        "bench",
        s.to_str().unwrap(),
        "no-such-file-3884.hwp",
        "-n",
        "1",
    ];
    let out = run(&args);
    assert_eq!(out.status.code(), Some(1), "{}", describe(&args, &out));
    assert!(
        out.stdout.is_empty(),
        "일부만 실패해도 stdout 은 비어야 한다: {}",
        describe(&args, &out)
    );
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("no-such-file-3884.hwp"),
        "실패한 경로는 stderr 가 말해야 한다: {}",
        describe(&args, &out)
    );
}

#[test]
fn bench_json_flag_does_not_leak_human_table() {
    let s = sample();
    let tsv = std::env::temp_dir().join(format!("rhwp-bench-{}.tsv", std::process::id()));
    let args = [
        "bench",
        s.to_str().unwrap(),
        "--json",
        "-n",
        "0",
        "--tsv",
        tsv.to_str().unwrap(),
    ];
    let out = run(&args);
    assert_eq!(out.status.code(), Some(0), "{}", describe(&args, &out));
    let table = std::fs::read_to_string(&tsv).unwrap();
    std::fs::remove_file(&tsv).unwrap();
    assert_eq!(table.lines().count(), 2);
    assert_eq!(
        table.lines().next().unwrap(),
        "file\tsize_kb\tpages\tout_kb\tparse_ms\tlayout_ms\trender_ms\tserialize_ms\ttotal_ms"
    );
    assert_eq!(out.stdout.iter().filter(|&&b| b == b'\n').count(), 1);
    let doc: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(doc["schemaVersion"], "1.0");
    assert_eq!(doc["iterations"], 1);
    assert_eq!(doc["warmups"], 1);
    assert_eq!(doc["metric"], "median");
    assert_eq!(doc["unit"], "ms");
    assert_eq!(doc["nativeSkia"], cfg!(feature = "native-skia"));
    assert_eq!(doc["samples"].as_array().unwrap().len(), 1);
    let row = &doc["samples"][0];
    assert_eq!(row["source"], s.to_str().unwrap());
    assert_eq!(row["inputBytes"], s.metadata().unwrap().len());
    assert!(row["hwpxBytes"].as_u64().unwrap() > 0);
    assert!(row["pageCount"].as_u64().unwrap() > 0);
    let times = row["timings"].as_object().unwrap();
    assert_eq!(times.len(), 11);
    let reasons = row["unavailable"].as_object().unwrap();
    for name in [
        "parse",
        "layout",
        "render",
        "serialize",
        "total",
        "layerTree",
        "layerJson",
        "skiaRaster",
        "directPdf",
        "hitTest",
        "insertText",
    ] {
        assert_eq!(times[name].is_null(), reasons.contains_key(name));
        if let Some(ms) = times[name].as_f64() {
            assert!(ms.is_finite() && ms >= 0.0);
        } else {
            assert!(["skiaRaster", "directPdf", "hitTest", "insertText"].contains(&name));
            assert!(reasons[name]["kind"].is_string());
        }
    }
    if !cfg!(feature = "native-skia") {
        for name in ["skiaRaster", "directPdf"] {
            assert_eq!(reasons[name]["kind"], "nativeSkiaDisabled");
        }
    }
}

#[test]
fn bench_json_partial_or_tsv_failure_never_prints_a_success_envelope() {
    let s = sample();
    let path = s.to_str().unwrap();
    for tail in [vec!["no-such-file-3884.hwp"], vec!["--tsv", "."]] {
        let mut args = vec!["bench", path, "--json", "-n", "1"];
        args.extend(tail);
        let out = run(&args);
        assert_eq!(out.status.code(), Some(1), "{}", describe(&args, &out));
        assert!(out.stdout.is_empty());
        assert!(!out.stderr.is_empty());
    }
}

#[test]
fn bench_success_still_prints_the_table() {
    let s = sample();
    let args = ["bench", s.to_str().unwrap(), "-n", "1"];
    let out = run(&args);
    assert_eq!(out.status.code(), Some(0), "{}", describe(&args, &out));
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.contains("=== bench:"),
        "성공하면 배너+표가 그대로 나와야 한다: {}",
        describe(&args, &out)
    );
}
