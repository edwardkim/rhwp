//! [#10231] 관계형 CLI 계약. 합성 HWPX의 단계별 실행 여부와 원본 보존을 확인한다.
//! 측정 시간의 크기나 조판 좌표, 픽셀을 판정 기준으로 쓰지 않는다.
#![cfg(not(target_arch = "wasm32"))]

use std::fs;
use std::process::{Command, Output};

use rhwp::DocumentCore;

fn blank() -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core
}

fn run(case: &str, core: &DocumentCore, args: &[&str]) -> Output {
    let bin = std::env::var("CARGO_BIN_EXE_rhwp")
        .unwrap_or_else(|_| env!("CARGO_BIN_EXE_rhwp").to_string());
    let path = std::env::temp_dir().join(format!("rhwp-10231-{case}-{}.hwpx", std::process::id()));
    let bytes = core.export_hwpx_native().unwrap();
    fs::write(&path, &bytes).unwrap();
    let output = Command::new(bin)
        .arg("bench")
        .arg(&path)
        .args(args)
        .output()
        .unwrap();
    let saved = fs::read(&path).unwrap();
    fs::remove_file(path).unwrap();
    assert!(saved == bytes, "벤치가 원본 파일을 변경했다");
    output
}

fn success(output: Output) -> String {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

fn stage<'a>(stdout: &'a str, name: &str) -> &'a str {
    stdout
        .lines()
        .find_map(|line| line.trim_start().strip_prefix(name).map(str::trim))
        .unwrap_or_else(|| panic!("누락된 단계 {name}: {stdout}"))
}

fn measured(stdout: &str, name: &str) {
    let ms: f64 = stage(stdout, name)
        .strip_suffix("ms")
        .unwrap()
        .parse()
        .unwrap();
    assert!(ms.is_finite() && ms >= 0.0, "{name}: {ms}");
}

#[test]
fn extra_stages_are_opt_in_and_keep_the_input_unchanged() {
    let mut core = blank();
    core.insert_text_native(0, 0, 0, "원문").unwrap();
    let ordinary = success(run("body", &core, &["-n", "1"]));
    assert!(ordinary.contains("serialize"));
    assert!(!ordinary.contains("layerTree"));

    let stdout = success(run("body", &core, &["--stages", "-n", "2"]));
    assert!(stdout.contains("serialize"));
    for name in ["layerTree", "layerJson", "hitTest", "insertText"] {
        measured(&stdout, name);
    }
    for name in ["skiaRaster", "directPdf"] {
        if cfg!(feature = "native-skia") {
            measured(&stdout, name);
        } else {
            assert_eq!(stage(&stdout, name), "미측정 (NativeSkiaDisabled)");
        }
    }
}

#[test]
fn inline_object_only_body_does_not_report_zero_cost_edits() {
    let mut core = blank();
    core.insert_equation_native(0, 0, 0, "x", 1000, 0).unwrap();
    let stdout = success(run("inline", &core, &["--stages", "-n", "1"]));
    measured(&stdout, "layerTree");
    for name in ["hitTest", "insertText"] {
        assert_eq!(stage(&stdout, name), "미측정 (NoBodyPosition)");
    }
}

#[test]
fn bench_skips_an_editable_inline_paragraph_and_measures_the_next_body_paragraph() {
    use rhwp::document_core::native_interaction::NativeTextPosition;

    let mut core = blank();
    core.insert_text_native(0, 0, 0, "수식").unwrap();
    core.insert_equation_native(0, 0, 0, "x", 1000, 0).unwrap();
    core.insert_paragraph_native(0, 1).unwrap();
    core.insert_text_native(0, 1, 0, "본문").unwrap();

    // 편집기는 첫 문단의 수식 앞을 허용한다. 벤치는 다음 일반 문단에서 시작한다.
    core.check_native_interaction_support(&NativeTextPosition {
        section: 0,
        paragraph: 0,
        scalar_offset: 0,
        cell_path: Vec::new(),
        inline_affinity: 0,
    })
    .unwrap();
    let stdout = success(run("mixed-inline", &core, &["--json", "-n", "1"]));
    let report: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    let sample = &report["samples"][0];
    assert_eq!(sample["position"]["paragraph"], 1);
    for name in ["hitTest", "insertText"] {
        assert!(sample["timings"][name].is_number(), "{sample}");
        assert!(sample["work"][0][name].is_object(), "{sample}");
    }
}

#[cfg(feature = "native-skia")]
#[test]
fn direct_pdf_preflight_rejection_reports_the_source_and_keeps_other_timings() {
    let mut core = blank();
    // 떠 있는 도형만 있는 빈 문단에는 캐럿 좌표가 없다. 실제 편집할 본문도 둔다.
    core.insert_text_native(0, 0, 0, "본문").unwrap();
    let made = core
        .create_shape_control_native(
            0,
            0,
            0,
            9000,
            6000,
            0,
            2000,
            false,
            "InFrontOfText",
            "rectangle",
            false,
            false,
            &[],
        )
        .unwrap();
    let shape: serde_json::Value = serde_json::from_str(&made).unwrap();
    core.set_shape_properties_native(
        0,
        shape["paraIdx"].as_u64().unwrap() as usize,
        shape["controlIdx"].as_u64().unwrap() as usize,
        // 평행 그림자는 일반 도형으로 분해된다. 원근 그림자(9)는 사전 검사에서 거절된다.
        r#"{"shadowType":9,"shadowOffsetX":200,"shadowOffsetY":200,"shadowColor":255}"#,
    )
    .unwrap();
    let stdout = success(run("shadow", &core, &["--stages", "-n", "1"]));
    measured(&stdout, "skiaRaster");
    let pdf = stage(&stdout, "directPdf");
    assert!(pdf.contains("DirectPdfPreflight"), "{pdf}");
    assert!(pdf.contains("source_page: Some(0)"), "{pdf}");
    assert!(pdf.contains("UnsupportedShapeShadow"), "{pdf}");
}

#[cfg(feature = "native-skia")]
#[test]
fn raster_error_is_a_runtime_failure_with_no_partial_output() {
    let mut core = blank();
    // HWPUNIT 기준 20,000px. Skia의 기본 한 변 상한(16,384px)을 넘는다.
    core.document_mut().sections[0].section_def.page_def.width = 1_500_000;
    let ordinary = success(run("oversize", &core, &["-n", "1"]));
    assert!(ordinary.contains("serialize"));
    let output = run("oversize", &core, &["--stages", "-n", "1"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    assert!(!output.stderr.is_empty());
}

#[test]
fn json_reports_per_iteration_work_only_for_measured_stages() {
    let mut core = blank();
    core.insert_text_native(0, 0, 0, "원문").unwrap();
    let json = success(run("work", &core, &["--json", "-n", "2"]));
    let doc: serde_json::Value = serde_json::from_str(&json).unwrap();
    let sample = &doc["samples"][0];
    let iterations = sample["work"].as_array().unwrap();
    assert_eq!(iterations.len(), 2);
    for work in iterations {
        let stages = work.as_object().unwrap();
        for name in [
            "layerTree",
            "layerJson",
            "skiaRaster",
            "directPdf",
            "hitTest",
            "insertText",
        ] {
            assert_eq!(
                stages.contains_key(name),
                sample["timings"][name].is_number()
            );
        }
        assert_eq!(work["layerTree"]["layerTreeBuilds"], 1);
        assert_eq!(work["layerJson"]["layerTreeBuilds"], 0);
        assert_eq!(work["hitTest"]["typesetParagraphs"], 0);
        assert_eq!(work["insertText"]["typesetParagraphs"], 1);
    }
}
