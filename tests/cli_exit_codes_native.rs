//! [#4132] native-skia `export-png` CLI 종료 코드 계약.
//!
//! 파일 전체를 native-skia로 게이트해 Native Skia job·classifier의 파일 게이트
//! 규약이 이 target의 배선을 자동으로 강제한다.
#![cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]

#[macro_use]
#[path = "support/test_cli.rs"]
mod test_cli;

#[path = "support/cli_exit_code_support.rs"]
mod cli_exit_code_support;

use cli_exit_code_support::{assert_code, unique_temp_path};
use std::path::Path;

struct OutputDirectory(std::path::PathBuf);

impl Drop for OutputDirectory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn export_png_follows_the_same_contract() {
    let missing = unique_temp_path("missing-png.hwp");
    let missing = missing.to_str().expect("utf-8 경로").to_string();
    let out_dir = unique_temp_path("png-out");
    let out_dir = out_dir.to_str().expect("utf-8 경로").to_string();

    assert_code(&["export-png"], 2);
    assert_code(&["export-png", &missing, "-o", &out_dir], 1);
}

#[test]
fn png_json_metadata_and_render_preserve_feature_and_provenance_contracts() {
    // 출력 품질·좌표의 baseline 검사가 아닌 CLI 봉투·공급 feature 계약이다.
    // 같은 입력의 Native/fresh WASM 전쪽 증거는 PR #7903의 vpos-hwp TSV에 있다.
    let sample = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/table-vpos-01.hwp");
    let sample = sample.to_str().expect("UTF-8 입력 경로");
    let capabilities: serde_json::Value =
        serde_json::from_slice(&assert_code(&["capabilities"], 0).stdout).unwrap();
    let png = capabilities["commands"]
        .as_array()
        .unwrap()
        .iter()
        .find(|command| command["name"] == "export-png")
        .unwrap();
    assert_eq!(png["available"], true);
    assert_eq!(png["requiresFeature"], "native-skia");

    let manifest: serde_json::Value =
        serde_json::from_slice(&assert_code(&["capabilities", "--mcp"], 0).stdout).unwrap();
    let png_tool = manifest["tools"]
        .as_array()
        .unwrap()
        .iter()
        .find(|tool| tool["name"] == "hwp_export_png")
        .unwrap();
    assert_eq!(png_tool["available"], png["available"]);
    assert_eq!(png_tool["requiresFeature"], png["requiresFeature"]);

    for metadata_only in [true, false] {
        let folder = OutputDirectory(unique_temp_path("png-provenance"));
        let output = folder.0.to_str().expect("UTF-8 출력 경로");
        let mut args = vec![
            "export-png",
            sample,
            "--json",
            "--profile",
            "print",
            "-p",
            "0",
            "-o",
            output,
        ];
        if metadata_only {
            args.push("--metadata-only");
        }
        let result = assert_code(&args, 0);
        let envelope: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
        // #3787의 실제 값 표지 계약: #8565가 추가한 글꼴 보고에는 문서의
        // 글꼴명·대체 이름도 실린다. 엔진 집계만인 이전 빈 목록으로 고정하지 않는다.
        // MAP 구현을 재인용하지 않고 이 CLI의 공개된 네 보고 필드를 검증한다.
        let document_font_fields = [
            "nativeFontSupply",
            "fontEnvironment",
            "observedFontFallbacks",
            "declaredFontEnvironment",
        ];
        let expected_fields: Vec<_> = document_font_fields
            .into_iter()
            .filter(|field| {
                envelope.get(*field).is_some_and(|value| match value {
                    serde_json::Value::Null => false,
                    serde_json::Value::Object(value) => !value.is_empty(),
                    serde_json::Value::Array(value) => !value.is_empty(),
                    _ => panic!("글꼴 보고는 객체나 배열이어야 함: {field}"),
                })
            })
            .collect();
        assert!(!expected_fields.is_empty(), "문서 글꼴 보고가 있어야 함");
        assert_eq!(envelope["untrustedContent"], true);
        let fields = envelope["untrustedFields"].as_array().unwrap();
        let actual: std::collections::BTreeSet<_> =
            fields.iter().map(|field| field.as_str().unwrap()).collect();
        assert_eq!(actual.len(), fields.len(), "출처 경로가 중복되면 안 됨");
        assert_eq!(
            actual,
            expected_fields
                .into_iter()
                .collect::<std::collections::BTreeSet<_>>()
        );
        assert_eq!(envelope["schemaVersion"], "1.0");
        assert_eq!(envelope["backend"], "native-skia");
        assert!(envelope["pageCount"].as_u64().unwrap() > 0);
        if metadata_only {
            assert_eq!(envelope["metadataOnly"], true);
            assert_eq!(envelope["renderedCount"], 0);
            assert_eq!(envelope["pages"], serde_json::json!([]));
        } else {
            assert_eq!(envelope["renderedCount"], 1);
            assert_eq!(envelope["comparisonProfile"], "print");
            let pages = envelope["pages"].as_array().unwrap();
            assert_eq!(pages.len(), 1);
            assert_eq!(pages[0]["page"], 0);
            assert!(Path::new(pages[0]["path"].as_str().unwrap()).is_file());
        }
    }
}

#[test]
fn direct_pdf_preflight_reports_without_writing_a_pdf() {
    let sample = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/samples/issue7688/arrow-controls/control-1.hwpx"
    );
    let args = [
        "export-pdf",
        sample,
        "--backend",
        "direct",
        "--preflight",
        "--json",
    ];
    let result = assert_code(&args, 0);
    let report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(report["mode"], "preflight");
    assert_eq!(report["admitted"], true);
    assert_eq!(report["issues"].as_array().unwrap().len(), 0);
    assert!(report["workItemsChecked"].as_u64().unwrap() > 0);
    assert_code(&["export-pdf", sample, "--preflight"], 2);
    let output = unique_temp_path("preflight").join("out.pdf");
    let mut with_output = args.to_vec();
    with_output.extend(["-o", output.to_str().unwrap()]);
    assert_code(&with_output, 2);
    assert!(!output.parent().unwrap().exists());
}

/// 모든 쪽에 되풀이되는 머리말을 글자마다 모양이 다른 런 600개로 채운다. 런 하나가 레이어와
/// 글자·밑줄·취소선·강조점 연산을 만들므로 적은 쪽으로 검사 항목을 늘릴 수 있다.
fn long_document(pages: usize) -> Vec<u8> {
    use rhwp::model::control::Control;
    use rhwp::model::document::Section;
    use rhwp::model::header_footer::Header;
    use rhwp::model::page::PageDef;
    use rhwp::model::paragraph::{CharShapeRef, ColumnBreakType, Paragraph};
    use rhwp::model::style::UnderlineType;

    let mut core = rhwp::DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    let mut document = core.document().clone();
    let shapes = &mut document.doc_info.char_shapes;
    let first = shapes.len() as u32;
    for bold in [false, true] {
        let mut shape = shapes[0].clone();
        shape.raw_data = None;
        shape.base_size = 100;
        shape.bold = bold;
        shape.underline_type = UnderlineType::Bottom;
        shape.strikethrough = true;
        shape.strike_shape = 1;
        shape.emphasis_dot = 1;
        shapes.push(shape);
    }
    let paragraph = |runs: u32| Paragraph {
        text: "a".repeat(runs as usize),
        char_count: runs + 1,
        char_offsets: (0..runs).collect(),
        char_shapes: (0..runs)
            .map(|index| CharShapeRef {
                start_pos: index,
                char_shape_id: first + index % 2,
            })
            .collect(),
        has_para_text: true,
        ..Default::default()
    };
    let mut section = Section::default();
    section.section_def.page_def = PageDef::a4_default();
    section.paragraphs = vec![paragraph(1); pages];
    for paragraph in &mut section.paragraphs[1..] {
        paragraph.column_type = ColumnBreakType::Page;
    }
    section.paragraphs[0]
        .controls
        .push(Control::Header(Box::new(Header {
            paragraphs: vec![paragraph(600)],
            ..Default::default()
        })));
    document.sections = vec![section];
    core.set_document(document);
    core.export_hwpx_native().unwrap()
}

#[test]
fn direct_pdf_preflight_tells_an_unfinished_check_from_an_unsupported_document() {
    let preflight = |sample: &Path, code: i32| -> serde_json::Value {
        let sample = sample.to_str().unwrap();
        let args = [
            "export-pdf",
            sample,
            "--backend=direct",
            "--preflight",
            "--json",
        ];
        serde_json::from_slice(&assert_code(&args, code).stdout).unwrap()
    };
    let folder = OutputDirectory(unique_temp_path("preflight-limit"));
    std::fs::create_dir_all(&folder.0).unwrap();
    let generated = |pages: usize| {
        let path = folder.0.join(format!("{pages}.hwpx"));
        std::fs::write(&path, long_document(pages)).unwrap();
        path
    };

    // 라이브러리의 기본 상한 10만을 넘는 긴 문서도 끝까지 검사하고 통과시킨다.
    let report = preflight(&generated(40), 0);
    assert_eq!(report["admitted"], true);
    assert_eq!(report["truncated"], false);
    assert!(report["workItemsChecked"].as_u64().unwrap() > 100_000);

    // 문제를 찾지 못한 채 100만에서 멈춘 검사는 지원하지 않는 문서와 다른 코드로 끝난다.
    let report = preflight(&generated(340), 5);
    assert_eq!(report["admitted"], false);
    assert_eq!(report["truncated"], true);
    assert_eq!(report["limitReached"], "workItems");
    assert_eq!(report["workItemsChecked"], 1_000_000);
    assert_eq!(report["issues"], serde_json::json!([]));

    let unsupported = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue8160/wmf-size-dx-independent.hwpx");
    let report = preflight(&unsupported, 1);
    assert_eq!(report["truncated"], false);
    assert!(!report["issues"].as_array().unwrap().is_empty());
}
