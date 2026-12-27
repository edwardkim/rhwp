//! SVG 호환 및 direct PDF 출력 어댑터.

#[cfg(not(target_arch = "wasm32"))]
use std::fs;
#[cfg(not(target_arch = "wasm32"))]
use std::path::Path;

#[cfg(not(target_arch = "wasm32"))]
use rhwp::provenance;
#[cfg(not(target_arch = "wasm32"))]
use rhwp::schema_registry::ENVELOPE_SCHEMA_VERSION;

#[cfg(not(target_arch = "wasm32"))]
use super::allows_implicit_sibling_resources;
#[cfg(not(target_arch = "wasm32"))]
use crate::load_document;
use crate::{EXIT_RUNTIME, EXIT_USAGE};

#[cfg(not(target_arch = "wasm32"))]
struct PdfExportArgs<'a> {
    file_path: &'a str,
    output_file: String,
    target_page: Option<u32>,
    pdf_backend: rhwp::renderer::pdf::PdfBackend,
    pdf_options: rhwp::renderer::pdf::PdfExportOptions,
    direct_pdf_options: rhwp::renderer::pdf::DirectPdfExportOptions,
    render_profile: Option<rhwp::paint::RenderProfile>,
    hangul2024_compat: bool,
    json_mode: bool,
    preflight: bool,
    font_observation: Option<bool>,
}

#[cfg(not(target_arch = "wasm32"))]
fn parse_export_pdf_args<'a>(args: &'a [String]) -> Result<PdfExportArgs<'a>, i32> {
    // [#3359] 위치 인자 파싱은 export-structure/export-text(#3349) 규약과 동일.
    let mut file_path: Option<&str> = None;
    let mut output_file = String::new();
    let mut target_page: Option<u32> = None;
    let mut pdf_backend = rhwp::renderer::pdf::PdfBackend::default();
    let mut pdf_options = rhwp::renderer::pdf::PdfExportOptions::default();
    let mut direct_pdf_options = rhwp::renderer::pdf::DirectPdfExportOptions::default();
    let mut render_profile: Option<rhwp::paint::RenderProfile> = None;
    let mut compatibility_only_options = Vec::new();
    let mut direct_only_options = Vec::new();
    // [#3596] --json: 산출물 매니페스트를 stdout 순수 JSON 으로. 렌더 동작 무변경.
    let mut preflight = false;
    let mut font_observation = None;
    let mut json_mode = false;
    let mut hangul2024_compat = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--font-observation" => {
                compatibility_only_options.push("--font-observation");
                font_observation = match args.get(i + 1).map(String::as_str) {
                    Some("prepare") => Some(true),
                    Some("final") => Some(false),
                    _ => {
                        eprintln!("오류: --font-observation 값은 prepare 또는 final입니다.");
                        return Err(EXIT_USAGE);
                    }
                };
                i += 2;
            }
            "--preflight" => {
                preflight = true;
                i += 1;
            }
            "--json" => {
                json_mode = true;
                i += 1;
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
            "--output" | "-o" => {
                if i + 1 < args.len() {
                    output_file = args[i + 1].clone();
                    i += 2;
                } else {
                    eprintln!("오류: --output 뒤에 파일 경로가 필요합니다.");
                    return Err(EXIT_USAGE);
                }
            }
            "--page" | "-p" => {
                if i + 1 < args.len() {
                    match args[i + 1].parse::<u32>() {
                        Ok(n) => target_page = Some(n),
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
                    render_profile = rhwp::paint::RenderProfile::parse(&args[i + 1]);
                    if render_profile.is_none() {
                        eprintln!(
                            "오류: --profile 값이 올바르지 않습니다 (screen|print|high-quality|fast-preview)."
                        );
                        return Err(EXIT_USAGE);
                    }
                    i += 2;
                } else {
                    eprintln!("오류: --profile 뒤에 프로필 이름이 필요합니다.");
                    return Err(EXIT_USAGE);
                }
            }
            "--backend" => {
                if i + 1 < args.len() {
                    let Some(backend) = rhwp::renderer::pdf::PdfBackend::parse(&args[i + 1]) else {
                        eprintln!("오류: --backend 값이 올바르지 않습니다 (svg|direct).");
                        return Err(EXIT_USAGE);
                    };
                    pdf_backend = backend;
                    i += 2;
                } else {
                    eprintln!("오류: --backend 뒤에 backend 이름이 필요합니다.");
                    return Err(EXIT_USAGE);
                }
            }
            arg if arg.starts_with("--backend=") => {
                let Some(backend) =
                    rhwp::renderer::pdf::PdfBackend::parse(arg.trim_start_matches("--backend="))
                else {
                    eprintln!("오류: --backend 값이 올바르지 않습니다 (svg|direct).");
                    return Err(EXIT_USAGE);
                };
                pdf_backend = backend;
                i += 1;
            }
            "--raster-dpi" => {
                if i + 1 < args.len() {
                    let Ok(raster_dpi) = args[i + 1].parse::<f32>() else {
                        eprintln!("오류: --raster-dpi 값은 양수여야 합니다.");
                        return Err(EXIT_USAGE);
                    };
                    if !raster_dpi.is_finite() || raster_dpi <= 0.0 {
                        eprintln!("오류: --raster-dpi 값은 양수여야 합니다.");
                        return Err(EXIT_USAGE);
                    }
                    direct_pdf_options.raster_dpi = raster_dpi;
                    direct_only_options.push("--raster-dpi");
                    i += 2;
                } else {
                    eprintln!("오류: --raster-dpi 뒤에 DPI 값이 필요합니다.");
                    return Err(EXIT_USAGE);
                }
            }
            arg if arg.starts_with("--raster-dpi=") => {
                let Ok(raster_dpi) = arg.trim_start_matches("--raster-dpi=").parse::<f32>() else {
                    eprintln!("오류: --raster-dpi 값은 양수여야 합니다.");
                    return Err(EXIT_USAGE);
                };
                if !raster_dpi.is_finite() || raster_dpi <= 0.0 {
                    eprintln!("오류: --raster-dpi 값은 양수여야 합니다.");
                    return Err(EXIT_USAGE);
                }
                direct_pdf_options.raster_dpi = raster_dpi;
                direct_only_options.push("--raster-dpi");
                i += 1;
            }
            "--tagged" => {
                direct_pdf_options.tagged_content = true;
                direct_only_options.push("--tagged");
                i += 1;
            }
            "--pdf-ua" => {
                direct_pdf_options.pdf_ua = true;
                direct_only_options.push("--pdf-ua");
                i += 1;
            }
            "--title" => {
                let Some(title) = args.get(i + 1).filter(|value| !value.trim().is_empty()) else {
                    eprintln!("오류: --title 뒤에 문서 제목이 필요합니다.");
                    return Err(EXIT_USAGE);
                };
                direct_pdf_options.title = Some(title.clone());
                direct_only_options.push("--title");
                i += 2;
            }
            "--lang" => {
                let Some(language) = args.get(i + 1).filter(|value| is_language_tag(value)) else {
                    eprintln!("오류: --lang 뒤에 ko-KR 같은 언어 태그가 필요합니다.");
                    return Err(EXIT_USAGE);
                };
                direct_pdf_options.language = Some(language.clone());
                direct_only_options.push("--lang");
                i += 2;
            }
            "--font-path" => {
                if i + 1 < args.len() {
                    pdf_options
                        .font_paths
                        .push(std::path::PathBuf::from(&args[i + 1]));
                    i += 2;
                } else {
                    eprintln!("오류: --font-path 뒤에 경로가 필요합니다.");
                    return Err(EXIT_USAGE);
                }
            }
            "--fallback-serif" => {
                compatibility_only_options.push("--fallback-serif");
                if i + 1 < args.len() {
                    pdf_options.fallback_serif = args[i + 1].clone();
                    i += 2;
                } else {
                    eprintln!("오류: --fallback-serif 뒤에 폰트 family가 필요합니다.");
                    return Err(EXIT_USAGE);
                }
            }
            arg if arg.starts_with("--fallback-serif=") => {
                compatibility_only_options.push("--fallback-serif");
                pdf_options.fallback_serif =
                    arg.trim_start_matches("--fallback-serif=").to_string();
                i += 1;
            }
            "--fallback-sans" | "--fallback-sans-serif" => {
                compatibility_only_options.push("--fallback-sans");
                if i + 1 < args.len() {
                    pdf_options.fallback_sans = args[i + 1].clone();
                    i += 2;
                } else {
                    eprintln!("오류: --fallback-sans 뒤에 폰트 family가 필요합니다.");
                    return Err(EXIT_USAGE);
                }
            }
            arg if arg.starts_with("--fallback-sans=")
                || arg.starts_with("--fallback-sans-serif=") =>
            {
                compatibility_only_options.push("--fallback-sans");
                pdf_options.fallback_sans = arg
                    .strip_prefix("--fallback-sans=")
                    .or_else(|| arg.strip_prefix("--fallback-sans-serif="))
                    .unwrap_or_default()
                    .to_string();
                i += 1;
            }
            "--fallback-mono" | "--fallback-monospace" => {
                compatibility_only_options.push("--fallback-mono");
                if i + 1 < args.len() {
                    pdf_options.fallback_mono = args[i + 1].clone();
                    i += 2;
                } else {
                    eprintln!("오류: --fallback-mono 뒤에 폰트 family가 필요합니다.");
                    return Err(EXIT_USAGE);
                }
            }
            arg if arg.starts_with("--fallback-mono=")
                || arg.starts_with("--fallback-monospace=") =>
            {
                compatibility_only_options.push("--fallback-mono");
                pdf_options.fallback_mono = arg
                    .strip_prefix("--fallback-mono=")
                    .or_else(|| arg.strip_prefix("--fallback-monospace="))
                    .unwrap_or_default()
                    .to_string();
                i += 1;
            }
            // [Task #2264] 텍스트를 PDF 폰트로 임베드하지 않고 path 로 변환한다.
            // 폰트 서브셋 경로를 건너뛰어 메모리를 크게 줄이는 대신,
            // PDF 의 텍스트 선택·검색 기능을 잃는다 (시각적 출력은 동일).
            "--text-as-paths" => {
                compatibility_only_options.push("--text-as-paths");
                pdf_options.embed_text = false;
                i += 1;
            }
            "--equation-font" | "--equation-font-family" => {
                compatibility_only_options.push("--equation-font");
                if i + 1 < args.len() {
                    pdf_options.equation_font = Some(args[i + 1].clone());
                    i += 2;
                } else {
                    eprintln!("오류: --equation-font 뒤에 폰트 family가 필요합니다.");
                    return Err(EXIT_USAGE);
                }
            }
            arg if arg.starts_with("--equation-font=")
                || arg.starts_with("--equation-font-family=") =>
            {
                compatibility_only_options.push("--equation-font");
                pdf_options.equation_font = Some(
                    arg.strip_prefix("--equation-font=")
                        .or_else(|| arg.strip_prefix("--equation-font-family="))
                        .unwrap_or_default()
                        .to_string(),
                );
                i += 1;
            }
            other if other.starts_with('-') => {
                eprintln!("알 수 없는 옵션: {other}");
                print_export_pdf_usage();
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
        eprintln!("오류: 문서 파일 경로를 지정해주세요.");
        print_export_pdf_usage();
        return Err(EXIT_USAGE);
    };

    compatibility_only_options.sort_unstable();
    compatibility_only_options.dedup();
    if pdf_backend == rhwp::renderer::pdf::PdfBackend::DirectLayer
        && !compatibility_only_options.is_empty()
    {
        eprintln!(
            "오류: direct PDF backend는 다음 SVG 호환 옵션을 지원하지 않습니다: {}",
            compatibility_only_options.join(", ")
        );
        return Err(EXIT_USAGE);
    }
    if let (rhwp::renderer::pdf::PdfBackend::CompatibilitySvg, Some(option)) =
        (pdf_backend, direct_only_options.first())
    {
        eprintln!("오류: {option}는 direct PDF backend에서만 사용할 수 있습니다.");
        return Err(EXIT_USAGE);
    }

    if font_observation.is_some()
        && (!json_mode
            || !pdf_options.embed_text
            || (font_observation == Some(true) && !output_file.is_empty()))
    {
        eprintln!("오류: 글꼴 관측에는 --json과 텍스트 임베딩이 필요하며 prepare는 출력 파일을 받지 않습니다.");
        return Err(EXIT_USAGE);
    }

    // 기본 출력 파일명
    if preflight
        && (pdf_backend != rhwp::renderer::pdf::PdfBackend::DirectLayer || !output_file.is_empty())
    {
        eprintln!(
            "오류: --preflight는 --backend direct에서 사용하며 출력 파일을 지정할 수 없습니다."
        );
        return Err(EXIT_USAGE);
    }
    if output_file.is_empty() {
        let stem = Path::new(file_path)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("output");
        output_file = format!("output/{}", super::output_file_name(stem, ".pdf"));
    }

    Ok(PdfExportArgs {
        file_path,
        output_file,
        target_page,
        pdf_backend,
        pdf_options,
        direct_pdf_options,
        render_profile,
        hangul2024_compat,
        json_mode,
        preflight,
        font_observation,
    })
}

pub(crate) fn export_pdf(args: &[String]) -> i32 {
    let (filtered_args, font_environment) = match super::font_environment_args(args) {
        Ok(options) => options,
        Err(code) => return code,
    };
    let args = filtered_args.as_slice();
    if args.first().is_some_and(|a| a == "--help" || a == "-h") {
        print_export_pdf_usage();
        return 0;
    }

    #[cfg(target_arch = "wasm32")]
    {
        eprintln!("오류: PDF 내보내기는 native 빌드에서만 지원됩니다.");
        return 1;
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        let PdfExportArgs {
            file_path,
            output_file,
            target_page,
            pdf_backend,
            mut pdf_options,
            // PDF raster feature 빌드가 아래에서 font_paths 를 대입한다 — 기본
            // 빌드에서만 미사용 mut 로 보이는 자리다 (CI Canvas visual diff 잡 기준).
            mut direct_pdf_options,
            render_profile,
            hangul2024_compat,
            json_mode,
            preflight,
            font_observation,
        } = match parse_export_pdf_args(args) {
            Ok(options) => options,
            Err(code) => return code,
        };

        let data = match fs::read(file_path) {
            Ok(d) => d,
            Err(e) => {
                eprintln!("오류: 파일을 읽을 수 없습니다 - {}: {}", file_path, e);
                return 1;
            }
        };

        let mut doc = match load_document(&data) {
            Ok(d) => d,
            Err(e) => return e.report(),
        };
        // 쪽수를 읽기 전에 세션 조판 세대를 확정해야 재페이지네이션이 한 번으로 끝난다.
        if hangul2024_compat {
            doc.set_hangul2024_compat(true);
        }

        let font_supply = match super::apply_font_environment(
            &mut doc,
            font_environment,
            &mut pdf_options.font_paths,
        ) {
            Ok(supply) => supply,
            Err(e) => {
                eprintln!("오류: 폰트 환경 적용 실패: {e}");
                return EXIT_RUNTIME;
            }
        };

        // [#3302] 외부 연결 그림 같은 디렉터리 자동 적재 — export-svg/export-png 와 동일 규칙.
        if allows_implicit_sibling_resources(rhwp::parser::detect_format(&data)) {
            if let Some(parent) = Path::new(file_path).parent() {
                let _loaded = doc.populate_external_images_from_dir(parent);
            }
        }

        // PNG와 동일한 실제 글꼴로 문단 폭을 확정한 뒤 페이지를 열거한다.
        #[cfg(feature = "native-skia")]
        {
            let options = rhwp::document_core::queries::rendering::PngExportOptions {
                font_paths: pdf_options.font_paths.clone(),
                ..Default::default()
            };
            let exporter = rhwp::document_core::queries::png_export::NativePngExporter::new(
                render_profile.unwrap_or(rhwp::paint::RenderProfile::Print),
                options,
            );
            if let Err(error) = exporter.prepare_document(&mut doc) {
                eprintln!("오류: PDF 글꼴 환경 적용 실패: {error}");
                return EXIT_RUNTIME;
            }
        }

        #[cfg(not(feature = "native-skia"))]
        if let Err(error) = doc.prepare_pdf_custom_fonts(&pdf_options.font_paths) {
            eprintln!("오류: PDF 글꼴 환경 적용 실패: {error}");
            return EXIT_RUNTIME;
        }

        let page_count = doc.page_count();
        if !json_mode {
            println!("문서 로드 완료: {} ({}페이지)", file_path, page_count);
        }
        if page_count == 0 {
            eprintln!("오류: PDF로 내보낼 페이지가 없습니다.");
            return 1;
        }

        // 페이지 범위 결정
        let pages: Vec<u32> = match target_page {
            Some(p) => {
                if p >= page_count {
                    eprintln!(
                        "오류: 페이지 번호가 범위를 벗어났습니다 (0~{})",
                        page_count - 1
                    );
                    return 2;
                }
                vec![p]
            }
            None => (0..page_count).collect(),
        };

        if preflight {
            #[cfg(feature = "native-skia")]
            {
                return report_direct_preflight(
                    &doc,
                    &pages,
                    render_profile.unwrap_or(rhwp::paint::RenderProfile::Print),
                    &direct_pdf_options,
                    json_mode,
                );
            }
            #[cfg(not(feature = "native-skia"))]
            {
                eprintln!("오류: direct PDF preflight에는 native-skia 빌드가 필요합니다.");
                return EXIT_RUNTIME;
            }
        }

        if let Some(prepare) = font_observation {
            let profile = render_profile.unwrap_or(rhwp::paint::RenderProfile::Print);
            let (bytes, observation) =
                match doc.observe_pdf_fonts_native(&pages, profile, &pdf_options, prepare) {
                    Ok(result) => result,
                    Err(e) => {
                        eprintln!("오류: PDF 글꼴 관측 실패 - {e}");
                        return EXIT_RUNTIME;
                    }
                };
            if let Some(bytes) = bytes {
                if let Some(parent) = Path::new(&output_file).parent() {
                    if let Err(e) = fs::create_dir_all(parent) {
                        eprintln!("오류: 출력 디렉토리 생성 실패 - {e}");
                        return EXIT_RUNTIME;
                    }
                }
                if let Err(e) = fs::write(&output_file, bytes) {
                    eprintln!("오류: PDF 저장 실패 - {e}");
                    return EXIT_RUNTIME;
                }
            }
            println!(
                "{}",
                provenance::marked(
                    serde_json::json!({
                        "schemaVersion": ENVELOPE_SCHEMA_VERSION,
                        "source": file_path,
                        "format": "pdf",
                        "backend": "svg",
                        "output": (!prepare).then_some(output_file),
                        "fontObservation": observation,
                    }),
                    "export-pdf"
                )
            );
            return 0;
        }

        // 출력 디렉토리 생성
        if let Some(parent) = Path::new(&output_file).parent() {
            if !parent.exists() {
                if let Err(e) = fs::create_dir_all(parent) {
                    eprintln!("오류: 출력 디렉토리를 만들 수 없습니다 - {}", e);
                    return 1;
                }
            }
        }

        let svg_page_report;
        let pdf_result = match pdf_backend {
            rhwp::renderer::pdf::PdfBackend::CompatibilitySvg => {
                match doc.render_pages_pdf_native_with_report(
                    &pages,
                    render_profile.unwrap_or(rhwp::paint::RenderProfile::Print),
                    &pdf_options,
                ) {
                    Ok(export) => {
                        svg_page_report = Some(export.pages);
                        Ok(export.bytes)
                    }
                    Err(error) => {
                        svg_page_report = None;
                        Err(error)
                    }
                }
            }
            rhwp::renderer::pdf::PdfBackend::DirectLayer => {
                svg_page_report = None;
                #[cfg(feature = "native-skia")]
                {
                    direct_pdf_options.font_paths = pdf_options.font_paths.clone();
                    match doc.render_pages_pdf_direct_native_with_diagnostics(
                        &pages,
                        render_profile.unwrap_or(rhwp::paint::RenderProfile::Print),
                        &direct_pdf_options,
                    ) {
                        Ok(bytes) => Ok(bytes),
                        Err(failure) => {
                            if json_mode {
                                eprintln!("{}", serde_json::json!({"pdfDiagnostic": failure}));
                            } else {
                                eprintln!("오류: PDF 변환 실패 - {failure}");
                            }
                            return EXIT_RUNTIME;
                        }
                    }
                }
                #[cfg(not(feature = "native-skia"))]
                {
                    Err(rhwp::error::HwpError::RenderError(
                        "direct PDF backend requires a build with the native-skia feature"
                            .to_string(),
                    ))
                }
            }
        };
        let pdf_bytes = match pdf_result {
            Ok(bytes) => bytes,
            Err(e) => {
                eprintln!("오류: PDF 변환 실패 - {}", e);
                return 1;
            }
        };
        if let Err(e) = fs::write(&output_file, &pdf_bytes) {
            eprintln!("오류: PDF 저장 실패 - {}", e);
            return 1;
        }
        let rendered_count = svg_page_report.as_ref().map_or(pages.len(), |outcomes| {
            outcomes
                .iter()
                .filter(|page| page.output_index.is_some())
                .count()
        });
        let partial = rendered_count != pages.len();
        if json_mode {
            let page_results: Vec<_> = if let Some(outcomes) = svg_page_report {
                outcomes
                    .into_iter()
                    .map(|outcome| {
                        serde_json::json!({
                            "sourcePage": pages[outcome.request_index],
                            "outputPage": outcome.output_index,
                            "status": outcome.status,
                        })
                    })
                    .collect()
            } else {
                pages
                    .iter()
                    .enumerate()
                    .map(|(output_index, source_page)| {
                        serde_json::json!({
                            "sourcePage": source_page,
                            "outputPage": output_index,
                            "status": "rendered",
                        })
                    })
                    .collect()
            };
            let backend_name = match pdf_backend {
                rhwp::renderer::pdf::PdfBackend::CompatibilitySvg => "svg",
                rhwp::renderer::pdf::PdfBackend::DirectLayer => "direct",
            };
            println!(
                "{}",
                provenance::marked(
                    serde_json::json!({
                        "schemaVersion": ENVELOPE_SCHEMA_VERSION,
                        "source": file_path,
                        "format": "pdf",
                        "backend": backend_name,
                        "output": output_file,
                        "bytes": pdf_bytes.len(),
                        "pageCount": page_count,
                        "requestedCount": pages.len(),
                        "renderedCount": rendered_count,
                        "exportStatus": if partial { "partial" } else { "complete" },
                        "pageResults": page_results,
                        "nativeFontSupply": font_supply.report,
                        "fontEnvironment": doc.font_environment(),
                    }),
                    "export-pdf",
                )
            );
        } else {
            println!(
                "  → {} ({}KB, {}페이지)",
                output_file,
                pdf_bytes.len() / 1024,
                rendered_count,
            );
            if pdf_backend == rhwp::renderer::pdf::PdfBackend::DirectLayer {
                println!("PDF backend: direct");
            }
            if !partial {
                println!("PDF 내보내기 완료");
            }
        }
        if partial {
            eprintln!(
                "경고: 요청한 {}쪽 중 {rendered_count}쪽만 내보냈습니다. 부분 PDF는 {output_file}에 저장했습니다.",
                pages.len(),
            );
            EXIT_RUNTIME
        } else {
            0
        }
    }
}

/// `--preflight`가 문제를 찾지 못한 채 작업 상한에서 멈춰 지원 여부를 판정하지 못했다.
#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
const EXIT_PREFLIGHT_INCOMPLETE: i32 = 5;

#[cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]
fn report_direct_preflight(
    doc: &rhwp::DocumentCore,
    pages: &[u32],
    profile: rhwp::paint::RenderProfile,
    options: &rhwp::renderer::pdf::DirectPdfExportOptions,
    json_mode: bool,
) -> i32 {
    use rhwp::renderer::pdf::{
        preflight_direct_pdf_pages, DirectPdfPreflightLimit, DirectPdfPreflightLimits,
    };
    let report = match preflight_direct_pdf_pages(
        pages.len(),
        options,
        // 내보내기는 작업 수를 제한하지 않는다. 라이브러리 기본값에서 멈추면 내보낼 수 있는
        // 긴 보고서가 거부로 보이므로 허용된 최댓값까지 검사한다.
        DirectPdfPreflightLimits {
            max_work_items: 1_000_000,
            ..Default::default()
        },
        |index| doc.build_page_layer_tree_for_direct_pdf(pages[index], profile),
    ) {
        Ok(report) => report,
        Err(error) => {
            eprintln!("오류: layer tree 생성 실패 - {error}");
            return EXIT_RUNTIME;
        }
    };
    let limit = report.limit_reached.map(|limit| match limit {
        DirectPdfPreflightLimit::Issues => "issues",
        DirectPdfPreflightLimit::WorkItems => "workItems",
    });
    let incomplete = report.truncated && report.issues.is_empty();
    if json_mode {
        let issues: Vec<_> = report.issues.iter().map(|issue| {
            let at = issue.location;
            serde_json::json!({
                "sourcePage": at.page_index.map(|index| pages[index]), "selectionIndex": at.page_index,
                "nodeIndex": at.node_index, "opIndex": at.op_index, "operation": at.operation,
                "reason": issue.reason, "message": issue.message,
            })
        }).collect();
        println!(
            "{}",
            provenance::marked(
                serde_json::json!({
                    "schemaVersion": ENVELOPE_SCHEMA_VERSION, "backend": "direct", "mode": "preflight",
                    "admitted": report.is_admitted(), "issues": issues, "truncated": report.truncated,
                    "limitReached": limit, "workItemsChecked": report.work_items_checked,
                    "limits": {"maxIssues": report.limits.max_issues, "maxWorkItems": report.limits.max_work_items},
                }),
                "export-pdf"
            )
        );
    } else {
        for issue in &report.issues {
            match issue.location.page_index {
                Some(index) => println!(
                    "원본 쪽 {} (선택 순번 {}): {}",
                    pages[index],
                    index + 1,
                    issue.message
                ),
                None => println!("{}", issue.message),
            }
        }
        println!(
            "Direct PDF 정적 검사: 문제 {}건, 검사 항목 {}개",
            report.issues.len(),
            report.work_items_checked
        );
        if let Some(limit) = limit {
            println!("검사 한도 도달: {limit}");
        }
        if incomplete {
            println!("판정 미완료: 검사한 범위에는 문제가 없습니다.");
            println!("내보내기에는 이 한도가 없습니다. 쪽마다 확인하려면 -p를 사용하십시오.");
        }
    }
    if report.is_admitted() {
        0
    } else if incomplete {
        EXIT_PREFLIGHT_INCOMPLETE
    } else {
        EXIT_RUNTIME
    }
}

/// BCP 47의 모양만 확인한다. 등록된 언어인지는 보지 않는다.
#[cfg(not(target_arch = "wasm32"))]
fn is_language_tag(value: &str) -> bool {
    value.len() <= 35
        && value.split('-').enumerate().all(|(index, part)| {
            (if index == 0 { 2..=8 } else { 1..=8 }).contains(&part.len())
                && part
                    .chars()
                    .all(|c| c.is_ascii_alphabetic() || (index > 0 && c.is_ascii_digit()))
        })
}

fn print_export_pdf_usage() {
    eprintln!("사용법: rhwp export-pdf <파일.hwp|파일.hwpx|파일.hml> [옵션]");
    eprintln!("  -o, --output <파일>       출력 PDF 파일");
    eprintln!("  -p, --page <번호>        특정 페이지만 내보내기 (0부터 시작)");
    eprintln!("      --json               산출물 매니페스트를 stdout 에 JSON 으로 출력");
    eprintln!("      --preflight          direct PDF 정적 검사만 수행 (--json 지원)");
    eprintln!("      --backend <svg|direct> PDF backend (기본값: svg)");
    eprintln!(
        "                            배치한 그림은 --raster-dpi와 관계없이 원본 화소로 싣습니다."
    );
    eprintln!(
        "      --profile <프로필>   layer 출력 프로필 (screen|print|high-quality|fast-preview)"
    );
    eprintln!("      --raster-dpi <DPI>    direct backend fallback raster DPI (기본값: 144)");
    eprintln!("      --tagged              direct backend에 구조 태그와 읽기 순서 포함");
    eprintln!("      --pdf-ua              태그를 붙이고 PDF/UA-1로 표시 (조건이 빠지면 실패)");
    eprintln!("      --title <제목>        direct backend 문서 제목");
    eprintln!("      --lang <언어>         direct backend 문서 언어 (예: ko-KR)");
    eprintln!("      --font-environment <json>  명시적 조판/출력 폰트 환경");
    eprintln!("      --compat 2022|2024    목표 한글 조판 세대 (기본: 2022 — 2018·2020 포함)");
    eprintln!("      --font-path <경로>   폰트 파일 탐색 경로 (여러 번 지정 가능)");
    eprintln!("      --fallback-serif <명>");
    eprintln!("      --fallback-sans <명>");
    eprintln!("      --fallback-mono <명>");
    eprintln!("      --equation-font <명>");
    eprintln!("  direct backend는 native-skia feature로 빌드한 native CLI가 필요합니다.");
    eprintln!("  참고: <...>는 자리표시자이며, 실제 입력에는 꺾쇠괄호를 쓰지 않습니다.");
    eprintln!("        공백 없는 값: --font-path ./ttfs");
    eprintln!(
        "        공백 포함 값은 큰따옴표 권장: --font-path \"./My Fonts\", --fallback-sans \"Apple SD Gothic Neo\""
    );
    eprintln!("        작은따옴표는 zsh/bash/PowerShell에서 literal 값이 필요할 때만 사용합니다.");
}
