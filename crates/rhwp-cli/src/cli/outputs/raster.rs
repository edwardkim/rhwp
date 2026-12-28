//! native-skia 기반 PNG 출력 어댑터.

#[cfg(feature = "native-skia")]
use std::fs;
#[cfg(feature = "native-skia")]
use std::path::Path;

#[cfg(feature = "native-skia")]
use super::allows_implicit_sibling_resources;
#[cfg(feature = "native-skia")]
use crate::load_document_core;
use crate::{EXIT_OK, EXIT_RUNTIME, EXIT_USAGE};

#[cfg(not(feature = "native-skia"))]
pub(crate) fn export_png(_args: &[String]) -> i32 {
    eprintln!("오류: export-png 명령은 native-skia feature 가 활성화되어야 합니다.");
    eprintln!("       cargo build --release --features native-skia");
    // [#2707] 기능이 아예 빌드되지 않은 바이너리다. 0으로 끝내면 스크립트가 성공으로 읽는다.
    EXIT_USAGE
}

#[cfg(feature = "native-skia")]
struct PngExportArgs<'a> {
    file_path: &'a str,
    output_dir: String,
    target_pages: Vec<u32>,
    font_paths: Vec<std::path::PathBuf>,
    scale: Option<f64>,
    max_dimension: Option<i32>,
    vlm_target: Option<rhwp::document_core::queries::rendering::VlmTarget>,
    dpi: Option<f64>,
    render_profile: rhwp::paint::RenderProfile,
    hangul2024_compat: bool,
    print_png_rgb555: bool,
    print_png_full_color: bool,
    print_bmp_full_color: bool,
    print_jpeg_full_color: bool,
    json: bool,
    metadata_only: bool,
    render_tree_output: Option<String>,
}

#[cfg(feature = "native-skia")]
fn parse_export_png_args<'a>(args: &'a [String]) -> Result<PngExportArgs<'a>, i32> {
    use rhwp::document_core::queries::rendering::VlmTarget;

    // [#3359] 위치 인자 파싱은 export-structure/export-text(#3349) 규약과 동일.
    let mut file_path: Option<&str> = None;
    let mut output_dir = "output".to_string();
    let mut target_pages: Vec<u32> = Vec::new();
    let mut font_paths: Vec<std::path::PathBuf> = Vec::new();
    let mut scale: Option<f64> = None;
    let mut max_dimension: Option<i32> = None;
    let mut vlm_target: Option<VlmTarget> = None;
    let mut dpi: Option<f64> = None;
    // 기본 PNG는 Studio Canvas와 같은 screen 레이어 트리를 재생한다. 인쇄용
    // 고품질 출력은 명시적인 `--profile high-quality`로 선택한다.
    let mut render_profile = rhwp::paint::RenderProfile::Screen;
    let mut hangul2024_compat = false;
    let mut print_png_rgb555 = false;
    let mut print_png_full_color = false;
    let mut print_bmp_full_color = false;
    let mut print_jpeg_full_color = false;
    let mut json = false;
    let mut metadata_only = false;
    let mut render_tree_output = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--print-bmp-full-color" => {
                print_bmp_full_color = true;
                i += 1;
            }
            "--print-jpeg-full-color" => {
                print_jpeg_full_color = true;
                i += 1;
            }
            "--print-png-rgb555" => {
                print_png_rgb555 = true;
                i += 1;
            }
            "--print-png-full-color" => {
                print_png_full_color = true;
                i += 1;
            }
            "--render-tree-output" => {
                let Some(directory) = args.get(i + 1) else {
                    eprintln!("오류: --render-tree-output 뒤에 폴더 경로가 필요합니다.");
                    return Err(EXIT_USAGE);
                };
                render_tree_output = Some(directory.clone());
                i += 2;
            }
            "--metadata-only" => {
                metadata_only = true;
                json = true;
                i += 1;
            }
            "--json" => {
                json = true;
                i += 1;
            }
            "--output" | "-o" => {
                if i + 1 < args.len() {
                    output_dir = args[i + 1].clone();
                    i += 2;
                } else {
                    eprintln!("오류: --output 뒤에 폴더 경로가 필요합니다.");
                    return Err(EXIT_USAGE);
                }
            }
            "--compat" => {
                if i + 1 >= args.len() {
                    eprintln!("오류: --compat 뒤에 2022 또는 2024 가 필요합니다.");
                    return Err(EXIT_USAGE);
                }
                match crate::cli::parse_compat_generation(args[i + 1].as_str()) {
                    Some(enabled) => hangul2024_compat = enabled,
                    None => {
                        eprintln!(
                            "오류: --compat 값이 올바르지 않습니다(2022|2024): {}",
                            args[i + 1]
                        );
                        return Err(EXIT_USAGE);
                    }
                }
                i += 2;
            }
            "--page" | "-p" => {
                if i + 1 < args.len() {
                    match args[i + 1].parse::<u32>() {
                        Ok(n) if !target_pages.contains(&n) => target_pages.push(n),
                        Ok(_) => {
                            eprintln!("오류: 중복 페이지 번호입니다.");
                            return Err(EXIT_USAGE);
                        }
                        Err(_) => {
                            eprintln!("오류: 페이지 번호가 올바르지 않습니다.");
                            return Err(EXIT_USAGE);
                        }
                    }
                    i += 2;
                } else {
                    eprintln!("오류: --page 뒤에 페이지 번호가 필요합니다.");
                    return Err(EXIT_USAGE);
                }
            }
            "--profile" => {
                if i + 1 < args.len() {
                    let Some(profile) = rhwp::paint::RenderProfile::parse(&args[i + 1]) else {
                        eprintln!(
                            "오류: --profile 값이 올바르지 않습니다 (screen|print|high-quality|fast-preview)."
                        );
                        return Err(EXIT_USAGE);
                    };
                    render_profile = profile;
                    i += 2;
                } else {
                    eprintln!("오류: --profile 뒤에 프로필 이름이 필요합니다.");
                    return Err(EXIT_USAGE);
                }
            }
            "--font-path" => {
                if i + 1 < args.len() {
                    font_paths.push(std::path::PathBuf::from(&args[i + 1]));
                    i += 2;
                } else {
                    eprintln!("오류: --font-path 뒤에 경로가 필요합니다.");
                    return Err(EXIT_USAGE);
                }
            }
            "--scale" => {
                if i + 1 < args.len() {
                    match args[i + 1].parse::<f64>() {
                        Ok(s) if s.is_finite() && s > 0.0 => scale = Some(s),
                        _ => {
                            eprintln!("오류: --scale 값이 올바르지 않습니다 (양수 실수 필요).");
                            return Err(EXIT_USAGE);
                        }
                    }
                    i += 2;
                } else {
                    eprintln!("오류: --scale 뒤에 배율 값이 필요합니다.");
                    return Err(EXIT_USAGE);
                }
            }
            "--max-dimension" => {
                if i + 1 < args.len() {
                    match args[i + 1].parse::<i32>() {
                        Ok(n) if n > 0 => max_dimension = Some(n),
                        _ => {
                            eprintln!(
                                "오류: --max-dimension 값이 올바르지 않습니다 (양수 정수 필요)."
                            );
                            return Err(EXIT_USAGE);
                        }
                    }
                    i += 2;
                } else {
                    eprintln!("오류: --max-dimension 뒤에 픽셀 값이 필요합니다.");
                    return Err(EXIT_USAGE);
                }
            }
            "--dpi" => {
                if i + 1 < args.len() {
                    match args[i + 1].parse::<f64>() {
                        Ok(d) if d.is_finite() && d > 0.0 => dpi = Some(d),
                        _ => {
                            eprintln!("오류: --dpi 값이 올바르지 않습니다 (양수 실수 필요).");
                            return Err(EXIT_USAGE);
                        }
                    }
                    i += 2;
                } else {
                    eprintln!("오류: --dpi 뒤에 DPI 값이 필요합니다.");
                    return Err(EXIT_USAGE);
                }
            }
            "--vlm-target" => {
                if i + 1 < args.len() {
                    match VlmTarget::from_str(&args[i + 1]) {
                        Some(t) => vlm_target = Some(t),
                        None => {
                            eprintln!(
                                "오류: --vlm-target 값이 올바르지 않습니다 (지원: {}).",
                                VlmTarget::all_names()
                            );
                            return Err(EXIT_USAGE);
                        }
                    }
                    i += 2;
                } else {
                    eprintln!("오류: --vlm-target 뒤에 프리셋 이름이 필요합니다.");
                    return Err(EXIT_USAGE);
                }
            }
            other if other.starts_with('-') => {
                eprintln!("알 수 없는 옵션: {other}");
                return Err(EXIT_USAGE);
            }
            other => {
                if file_path.replace(other).is_some() {
                    eprintln!("오류: 입력 파일은 하나만 지정할 수 있습니다: {other}");
                    return Err(EXIT_USAGE);
                }
                i += 1;
            }
        }
    }

    let Some(file_path) = file_path else {
        eprintln!("오류: HWP 파일 경로를 지정해주세요.");
        eprintln!("사용법: rhwp export-png <파일.hwp> [옵션] (rhwp --help 참조)");
        return Err(EXIT_USAGE);
    };

    if print_png_rgb555 && render_profile != rhwp::paint::RenderProfile::Print {
        eprintln!("오류: --print-png-rgb555는 --profile print와 함께 사용합니다.");
        return Err(EXIT_USAGE);
    }
    if print_png_full_color
        && (print_png_rgb555 || render_profile != rhwp::paint::RenderProfile::Print)
    {
        eprintln!(
            "오류: --print-png-full-color는 --profile print에서 단독 PNG 색상 정책으로 사용합니다."
        );
        return Err(EXIT_USAGE);
    }

    if print_bmp_full_color && render_profile != rhwp::paint::RenderProfile::Print {
        eprintln!("오류: --print-bmp-full-color는 --profile print와 함께 사용합니다.");
        return Err(EXIT_USAGE);
    }
    if print_jpeg_full_color && render_profile != rhwp::paint::RenderProfile::Print {
        eprintln!("오류: --print-jpeg-full-color는 --profile print와 함께 사용합니다.");
        return Err(EXIT_USAGE);
    }

    Ok(PngExportArgs {
        file_path,
        output_dir,
        target_pages,
        font_paths,
        scale,
        max_dimension,
        vlm_target,
        dpi,
        render_profile,
        hangul2024_compat,
        print_png_rgb555,
        print_png_full_color,
        print_bmp_full_color,
        print_jpeg_full_color,
        json,
        metadata_only,
        render_tree_output,
    })
}

#[cfg(feature = "native-skia")]
fn png_font_environment_metadata(
    mut metadata: serde_json::Value,
    core: &rhwp::DocumentCore,
    source_data: &[u8],
    supply: &super::OutputFontSupply,
    observed: Option<&rhwp::renderer::skia::NativeFontFallbackReport>,
    render_complete: bool,
) -> serde_json::Value {
    if let Some(report) = &supply.report {
        metadata["nativeFontSupply"] = report.clone();
    }
    if let Some(observed) = observed {
        let metadata_only = metadata["metadataOnly"].as_bool() == Some(true);
        if !metadata["nativeFontSupply"].is_object() {
            metadata["nativeFontSupply"] = serde_json::json!({});
        }
        let report = &mut metadata["nativeFontSupply"];
        let mut local = serde_json::json!(observed);
        if metadata_only {
            local["state"] = "notRendered".into();
        } else if !render_complete {
            local["state"] = "partial".into();
        }
        report["localFallbacks"] = local;
        // Output metadata only: never feed observed choices back into the
        // supply mappings that own layout and paint selection.
        let mut generic: std::collections::BTreeSet<String> = report["genericFallbacks"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|value| value.as_str().map(str::to_owned))
            .collect();
        generic.extend(
            observed
                .records
                .iter()
                .map(|record| record.requested.clone()),
        );
        report["genericFallbacks"] = serde_json::json!(generic);
    }
    if let Some(environment) = core.resolved_font_environment() {
        metadata["fontEnvironment"] = serde_json::json!(environment);
    }
    if !core.observed_font_fallbacks().is_empty() {
        use sha2::{Digest, Sha256};
        metadata["observedFontFallbacks"] = serde_json::json!(core.observed_font_fallbacks());
        metadata["declaredFontEnvironment"] = serde_json::json!(core.font_environment());
        let source_sha256: String = Sha256::digest(source_data)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        metadata["sourceSha256"] = serde_json::json!(source_sha256);
    }
    metadata
}

#[cfg(feature = "native-skia")]
pub(crate) fn export_png(args: &[String]) -> i32 {
    use rhwp::document_core::queries::rendering::PngExportOptions;

    let (mut filtered_args, font_environment) = match super::font_environment_args(args) {
        Ok(options) => options,
        Err(code) => return code,
    };
    let print_job_context = match super::print_job_context_arg(&mut filtered_args) {
        Ok(context) => context,
        Err(code) => return code,
    };
    let PngExportArgs {
        file_path,
        output_dir,
        target_pages,
        mut font_paths,
        scale,
        max_dimension,
        vlm_target,
        dpi,
        render_profile,
        hangul2024_compat,
        print_png_rgb555,
        print_png_full_color,
        print_bmp_full_color,
        print_jpeg_full_color,
        json,
        metadata_only,
        render_tree_output,
    } = match parse_export_png_args(&filtered_args) {
        Ok(options) => options,
        Err(code) => return code,
    };
    if print_job_context.is_some() && render_profile != rhwp::paint::RenderProfile::Print {
        eprintln!("오류: --print-job-context는 --profile print와 함께 사용합니다.");
        return EXIT_USAGE;
    }

    let data = match fs::read(file_path) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("오류: 파일을 읽을 수 없습니다 - {}: {}", file_path, e);
            return EXIT_RUNTIME;
        }
    };

    let mut core = match load_document_core(&data) {
        Ok(c) => c,
        Err(e) => return e.report(),
    };

    if hangul2024_compat {
        core.set_hangul2024_compat(true);
    }
    if print_png_full_color {
        core.set_print_png_full_color(true);
    } else {
        core.set_print_png_rgb555(print_png_rgb555);
    }
    core.set_print_bmp_full_color(print_bmp_full_color);
    core.set_print_jpeg_full_color(print_jpeg_full_color);
    core.set_print_job_context(print_job_context);
    // 실제 공급 글꼴은 SVG/PDF와 같은 환경에서 측정·쪽수·paint에 사용한다.
    // Skia에만 font_paths를 넘기면 원본 HFT 호환 폭으로 조판한 뒤 TrueType
    // 글리프를 그려, 전각 작은따옴표의 잉크가 뒤 글자와 겹칠 수 있다.
    let font_supply =
        match super::apply_font_environment(&mut core, font_environment, &mut font_paths) {
            Ok(supply) => supply,
            Err(e) => {
                eprintln!("오류: PNG 글꼴 환경을 적용할 수 없습니다: {e}");
                return EXIT_RUNTIME;
            }
        };
    let png_options = PngExportOptions {
        scale,
        max_dimension,
        vlm_target,
        dpi,
        font_paths: font_paths.clone(),
    };

    // [#3302] 외부 연결 그림(HWP3 pic_type=0 등)의 같은 디렉터리 자동 적재 — export-svg
    // 의 #741 규칙과 동일. 누락 시 skia 렌더가 회색 placeholder 를 그린다 (SO-SUEOP 1쪽 실측).
    if allows_implicit_sibling_resources(rhwp::parser::detect_format(&data)) {
        if let Some(parent) = Path::new(file_path).parent() {
            let _loaded = core.populate_external_images_from_dir(parent);
        }
    }

    let has_options = png_options.scale.is_some()
        || png_options.max_dimension.is_some()
        || png_options.vlm_target.is_some()
        || png_options.dpi.is_some()
        || render_profile != rhwp::paint::RenderProfile::Screen;
    let exporter = if has_options || !font_paths.is_empty() {
        rhwp::document_core::queries::png_export::NativePngExporter::new(
            render_profile,
            png_options,
        )
    } else {
        rhwp::document_core::queries::png_export::NativePngExporter::system_defaults()
    }
    .with_font_fallback_reporting(json);

    if let Err(error) = exporter.prepare_document(&mut core) {
        eprintln!("오류: 실제 PUA 글꼴 공급 실패: {error}");
        return EXIT_RUNTIME;
    }

    let page_count = core.page_count();
    if !json {
        println!("문서 로드 완료: {} ({}페이지)", file_path, page_count);
    }

    let output_path = Path::new(&output_dir);
    if !output_path.exists() {
        if let Err(e) = fs::create_dir_all(output_path) {
            eprintln!(
                "오류: 출력 폴더를 생성할 수 없습니다 - {}: {}",
                output_dir, e
            );
            return EXIT_RUNTIME;
        }
    }

    if target_pages.iter().any(|&page| page >= page_count as u32) {
        eprintln!("오류: 페이지 번호가 범위를 벗어났습니다 (전체 {page_count}쪽).");
        return EXIT_USAGE;
    }
    let pages: Vec<u32> = if target_pages.is_empty() {
        (0..page_count as u32).collect()
    } else {
        target_pages
    };
    if metadata_only {
        println!(
            "{}",
            rhwp::provenance::marked(
                png_font_environment_metadata(
                    serde_json::json!({
                        "schemaVersion": rhwp::schema_registry::ENVELOPE_SCHEMA_VERSION,
                        "tool": "export-png",
                        "backend": "native-skia",
                        "source": file_path,
                        "pageCount": page_count,
                        "renderedCount": 0,
                        "metadataOnly": true,
                        "pages": [],
                    }),
                    &core,
                    &data,
                    &font_supply,
                    exporter.font_fallback_report().as_ref(),
                    false,
                ),
                "export-png"
            )
        );
        return EXIT_OK;
    }

    let file_stem = Path::new(file_path)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("page");
    if let Some(directory) = &render_tree_output {
        if let Err(error) = fs::create_dir_all(directory) {
            eprintln!("오류: render tree 출력 폴더 생성 실패: {error}");
            return EXIT_RUNTIME;
        }
    }

    let total_pages = pages.len();
    let mut success = 0;
    let mut total_bytes = 0usize;
    let mut exported_pages = Vec::new();

    for page_num in &pages {
        let result = exporter.render_page(&core, *page_num);
        match result {
            Ok(png_bytes) => {
                let png_filename = if total_pages == 1 {
                    super::output_file_name(&file_stem, ".png")
                } else {
                    super::output_file_name(&file_stem, &format!("_{:03}.png", page_num + 1))
                };
                let png_path = output_path.join(&png_filename);
                if let Err(e) = fs::write(&png_path, &png_bytes) {
                    eprintln!("오류: 페이지 {} PNG 저장 실패 - {}", page_num + 1, e);
                    continue;
                }
                let tree_path = if let Some(directory) = &render_tree_output {
                    let path =
                        Path::new(directory).join(format!("render_tree_{:03}.json", page_num + 1));
                    let result = core
                        .build_page_render_tree(*page_num)
                        .map(|tree| tree.root.to_json())
                        .map_err(|error| error.to_string())
                        .and_then(|tree| fs::write(&path, tree).map_err(|error| error.to_string()));
                    if let Err(error) = result {
                        eprintln!(
                            "오류: 페이지 {} render tree 저장 실패: {error}",
                            page_num + 1
                        );
                        continue;
                    }
                    Some(path)
                } else {
                    None
                };
                if !json {
                    println!("  → {} ({} bytes)", png_path.display(), png_bytes.len());
                }
                exported_pages.push(serde_json::json!({
                    "page": page_num,
                    "path": png_path,
                    "bytes": png_bytes.len(),
                    "renderTreePath": tree_path,
                }));
                total_bytes += png_bytes.len();
                success += 1;
            }
            Err(e) => {
                eprintln!("오류: 페이지 {} 렌더링 실패 - {:?}", page_num + 1, e);
            }
        }
    }

    if json {
        let profile = match render_profile {
            rhwp::paint::RenderProfile::Screen => "screen",
            rhwp::paint::RenderProfile::Print => "print",
            rhwp::paint::RenderProfile::HighQuality => "high-quality",
            rhwp::paint::RenderProfile::FastPreview => "fast-preview",
        };
        println!(
            "{}",
            rhwp::provenance::marked(
                png_font_environment_metadata(
                    serde_json::json!({
                        "schemaVersion": rhwp::schema_registry::ENVELOPE_SCHEMA_VERSION,
                        "tool": "export-png",
                        "source": file_path,
                        "backend": "native-skia",
                        "comparisonProfile": profile,
                        "layoutGeneration": if hangul2024_compat { "2024" } else { "2022" },
                        "printPngRgb555": print_png_rgb555,
                        "printPngFullColor": print_png_full_color,
                        "printBmpFullColor": print_bmp_full_color,
                        "printJpegFullColor": print_jpeg_full_color,
                        "outputDir": output_dir,
                        "pageCount": page_count,
                        "renderedCount": success,
                        "pages": exported_pages,
                    }),
                    &core,
                    &data,
                    &font_supply,
                    exporter.font_fallback_report().as_ref(),
                    success == total_pages,
                ),
                "export-png"
            )
        );
    } else {
        println!(
            "내보내기 완료: {}개 PNG 파일 → {}/ ({:.1} MB)",
            success,
            output_dir,
            total_bytes as f64 / 1024.0 / 1024.0
        );
    }

    // [#2707] 성공 수 집계는 이미 정확했지만 종료 코드가 항상 0이었다.
    if success == total_pages {
        EXIT_OK
    } else {
        EXIT_RUNTIME
    }
}

#[cfg(all(test, feature = "native-skia"))]
mod tests {
    use super::*;
    use rhwp::document_core::queries::rendering::PngExportOptions;
    use rhwp::renderer::font_environment::FontEnvironment;
    use rhwp::{paint::RenderProfile, DocumentCore};

    #[test]
    fn export_png_preserves_the_callers_explicit_font_environment() {
        let directory = std::env::temp_dir().join(format!(
            "rhwp-png-caller-environment-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&directory).unwrap();
        struct OwnedDirectory(std::path::PathBuf);
        impl Drop for OwnedDirectory {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }
        let _cleanup = OwnedDirectory(directory.clone());
        let mut document = DocumentCore::new_empty();
        document.create_blank_document_native().unwrap();
        document
            .insert_text_native(0, 0, 0, "가나다MiWiilMW123")
            .unwrap();
        let bytes = document.export_hwp_native().unwrap();
        let input = directory.join("caller-environment.hwp");
        fs::write(&input, &bytes).unwrap();
        let environment = r#"{"id":"explicit-png-caller","substitutions":{"함초롬바탕":"Noto Sans KR","함초롬돋움":"Noto Sans KR"},"trueTypeFaces":["Noto Sans KR"]}"#;
        let environment_path = directory.join("environment.json");
        fs::write(&environment_path, environment).unwrap();
        let fonts = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../ttfs/opensource");
        let options = PngExportOptions {
            scale: Some(1.0),
            font_paths: vec![fonts.clone()],
            ..Default::default()
        };
        let mut expected_document = DocumentCore::from_bytes(&bytes).unwrap();
        let default_png = expected_document
            .render_page_png_native_with_profile_and_export_options(
                0,
                RenderProfile::Print,
                &options,
            )
            .unwrap();
        expected_document
            .set_font_environment(Some(FontEnvironment::from_json(environment).unwrap()))
            .unwrap();
        let expected_png = expected_document
            .render_page_png_native_with_profile_and_export_options(
                0,
                RenderProfile::Print,
                &options,
            )
            .unwrap();
        assert!(
            default_png != expected_png,
            "대조군: 명시한 환경이 출력에 영향을 준다"
        );
        let output = directory.join("cli");
        let args = vec![
            input.to_str().unwrap().into(),
            "--font-environment".into(),
            environment_path.to_str().unwrap().into(),
            "--font-path".into(),
            fonts.to_str().unwrap().into(),
            "--profile".into(),
            "print".into(),
            "--scale".into(),
            "1".into(),
            "--json".into(),
            "-o".into(),
            output.to_str().unwrap().into(),
        ];
        assert_eq!(export_png(&args), EXIT_OK);
        let actual_png = fs::read(output.join("caller-environment.png")).unwrap();
        assert!(
            actual_png == expected_png,
            "CLI는 호출자가 선택한 환경을 Core와 동일하게 적용하며 자동 탐색으로 덮어쓰지 않는다"
        );
    }
}
