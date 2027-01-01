//! 관계형: 공통 글꼴 목록의 그림 문자 face는 본문 후보와 generic 뒤에 있고, Native도 플랫폼 기본 글꼴을
//! 그림 문자 face보다 먼저 써서 숫자·문자 기호가 그림 문자 face로 그려지지 않는다. 그림 표시가 기본인
//! 문자는 generic 뒤의 그림 문자 face를 계속 쓴다.
//! 주석 갱신: 2026-12-23T18:02:42+09:00. 신규 파일이며 직전 파일 커밋은 없다(기준 커밋 975ee0837).
//! 입력: 저장소의 공개 D2Coding과 Noto Sans Symbols2. 뒤 글꼴의 `name` 표만 바꿔 그림 문자 family로 등록한다.
//! 설치 글꼴에 의존하지 않도록 격리한 fontconfig에서 실행한다. 기본 family를 이름으로 정한 설정과
//! 정하지 않아 플랫폼 기본 글꼴이 없는 설정을 모두 검사한다. 선택한 face와 paint만 검사하며
//! 실물 페이지의 px 위치나 한컴 Print 일치율은 주장하지 않는다.
use rhwp::renderer::{canvas_font_family_chain, generic_fallback, render_font_family_chain};

const EMOJI_FAMILIES: [&str; 3] = ["Segoe UI Emoji", "Noto Emoji", "Noto Color Emoji"];

fn members(chain: &str) -> Vec<String> {
    chain
        .split(',')
        .map(|family| family.trim().trim_matches(['\'', '"']).to_owned())
        .collect()
}

#[test]
fn shared_font_lists_reach_the_generic_text_font_before_emoji_fonts() {
    for (requested, generic) in [
        ("", "sans-serif"),
        ("돋움", "sans-serif"),
        ("맑은 고딕", "sans-serif"),
        ("KoPub돋움체 Light", "sans-serif"),
        ("함초롬바탕", "serif"),
        ("바탕체", "serif"),
        ("Times New Roman", "serif"),
        ("굴림체", "monospace"),
    ] {
        for chain in [
            generic_fallback(requested).to_owned(),
            render_font_family_chain(requested),
            canvas_font_family_chain(requested),
        ] {
            let families = members(&chain);
            // 이름 없는 Canvas 요청은 목록 없이 generic만 쓴다.
            if families == ["sans-serif"] {
                continue;
            }
            let expected: Vec<_> = std::iter::once(generic).chain(EMOJI_FAMILIES).collect();
            assert_eq!(
                families[families.len() - expected.len()..],
                expected,
                "{requested:?}: {chain}"
            );
            assert!(
                families[..families.len() - expected.len()]
                    .iter()
                    .all(|family| !expected.contains(&family.as_str())),
                "본문 후보 사이에 generic이나 그림 문자 face가 없어야 한다: {requested:?}: {chain}"
            );
        }
    }
}

/// 기울임 글자는 등록한 face를 직접 고른다. generic 뒤의 그림 문자 face는 그림 표시가 기본인
/// 문자만 공급하고, 숫자와 문자 기호는 문서 글꼴 목록에 남긴다.
#[test]
fn italic_text_uses_a_registered_emoji_font_behind_the_generic_only_for_emoji() {
    let symbols: &[u8] = include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/ttfs/opensource/NotoSansSymbols2-Regular.ttf"
    ));
    let face = ttf_parser::Face::parse(symbols, 0).unwrap();
    for (text, uses_emoji_font) in [("🌍", true), ("8", false), ("☎", false)] {
        assert!(text.chars().all(|ch| face.glyph_index(ch).is_some()));
        let mut core = rhwp::DocumentCore::new_empty();
        core.create_blank_document_native().unwrap();
        core.insert_text_native(0, 0, 0, text).unwrap();
        let font_id = core.find_or_create_font_id_native("RHWP Missing Text Font");
        core.apply_char_format_native(
            0,
            0,
            0,
            1,
            &format!(r#"{{"fontId":{font_id},"italic":true}}"#),
        )
        .unwrap();
        core.register_text_font_glyph_coverage_native("Noto Emoji", symbols, 0)
            .unwrap();
        let svg = core
            .render_page_svg_layer_with_profile_native(0, rhwp::paint::RenderProfile::Print)
            .unwrap();
        assert!(svg.contains(&format!(">{text}</text>")), "{text}: {svg}");
        assert_eq!(
            svg.contains("font-family=\"'noto emoji'\"")
                || svg.contains("font-family=\"&apos;noto emoji&apos;\""),
            uses_emoji_font,
            "{text}: {svg}"
        );
    }
}

#[cfg(all(target_os = "linux", feature = "native-skia"))]
mod native {
    use std::path::{Path, PathBuf};
    use std::process::Command;

    use rhwp::paint::{LayerNode, PageLayerTree, PaintOp};
    use rhwp::renderer::layer_renderer::RasterRenderOptions;
    use rhwp::renderer::native_webfonts::decode_font;
    use rhwp::renderer::render_tree::{BoundingBox, TextRunNode};
    use rhwp::renderer::skia::SkiaLayerRenderer;
    use rhwp::renderer::TextStyle;

    const INPUTS: &str = "RHWP_TEST_EMOJI_FALLBACK_INPUTS";
    const DEFAULT_SOURCE: &str = "RHWP_TEST_EMOJI_FALLBACK_DEFAULT_SOURCE";
    const DONE: &str = "RHWP_EMOJI_FALLBACK_PROBE_COMPLETE";
    /// 설치하지 않은 글꼴이다. 본문 후보가 모두 없는 환경을 만든다.
    const MISSING: &str = "RHWP Missing Text Font";
    const EMOJI: &str = "Noto Emoji";
    const TEXT: &str = "D2Coding";

    struct Scratch(PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// `name` 표만 바꿔 다른 family로 등록한다. 윤곽·cmap·전진폭은 그대로다.
    fn renamed(font: &[u8], family: &str) -> Vec<u8> {
        let value: Vec<u8> = family.encode_utf16().flat_map(u16::to_be_bytes).collect();
        let ids = [1u16, 4, 6];
        let mut name = Vec::new();
        for field in [0, ids.len() as u16, 6 + 12 * ids.len() as u16] {
            name.extend(field.to_be_bytes());
        }
        for id in ids {
            for field in [3, 1, 0x0409, id, value.len() as u16, 0] {
                name.extend(field.to_be_bytes());
            }
        }
        name.extend(value);
        let mut out = font.to_vec();
        out.resize(out.len().next_multiple_of(4), 0);
        let offset = out.len() as u32;
        out.extend(&name);
        let tables = usize::from(u16::from_be_bytes([font[4], font[5]]));
        let entry = (0..tables)
            .map(|index| 12 + 16 * index)
            .find(|&at| &font[at..at + 4] == b"name")
            .expect("name 표");
        out[entry + 8..entry + 12].copy_from_slice(&offset.to_be_bytes());
        out[entry + 12..entry + 16].copy_from_slice(&(name.len() as u32).to_be_bytes());
        out
    }

    fn prepare() -> Scratch {
        let root = std::env::temp_dir().join(format!("rhwp-emoji-fallback-{}", std::process::id()));
        for folder in ["installed", "supplied", "cache"] {
            std::fs::create_dir_all(root.join(folder)).expect("격리한 글꼴 폴더");
        }
        let text = decode_font(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/fonts/D2Coding-Regular.woff2"
        )))
        .unwrap();
        let symbols: &[u8] = include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/ttfs/opensource/NotoSansSymbols2-Regular.ttf"
        ));
        let text_face = ttf_parser::Face::parse(&text, 0).unwrap();
        let symbol_face = ttf_parser::Face::parse(symbols, 0).unwrap();
        for character in "835☎⚡".chars() {
            assert!(text_face.glyph_index(character).is_some());
            assert!(symbol_face.glyph_index(character).is_some());
        }
        std::fs::write(root.join("installed/text.ttf"), &text).unwrap();
        std::fs::write(root.join("supplied/emoji.ttf"), renamed(symbols, EMOJI)).unwrap();
        // fontconfig가 기본 family를 이름으로 정하면 Skia가 그 글꼴을 플랫폼 기본으로 돌려준다.
        let default_family = format!(
            "<match target=\"pattern\"><edit name=\"family\" mode=\"append_last\"><string>{TEXT}</string></edit></match>"
        );
        for (file, rule) in [
            ("named-default.conf", default_family.as_str()),
            ("no-default.conf", ""),
        ] {
            std::fs::write(
                root.join(file),
                format!(
                    "<?xml version=\"1.0\"?><!DOCTYPE fontconfig SYSTEM \"urn:fontconfig:fonts.dtd\"><fontconfig><dir>{0}/installed</dir><cachedir>{0}/cache</cachedir>{rule}</fontconfig>",
                    root.display()
                ),
            )
            .unwrap();
        }
        Scratch(root)
    }

    /// 픽셀과, 요청과 다른 face를 썼을 때 관측한 `(face, 공급 출처)`를 돌려준다.
    fn render(root: &Path, family: &str, text: &str) -> (Vec<u8>, Vec<(String, String)>) {
        let run = TextRunNode {
            text: text.into(),
            style: TextStyle {
                font_family: family.into(),
                font_size: 18.0,
                color: 0,
                ..Default::default()
            },
            char_shape_id: None,
            para_shape_id: None,
            section_index: None,
            para_index: None,
            char_start: None,
            cell_context: None,
            is_para_end: false,
            is_line_break_end: false,
            rotation: 0.0,
            is_vertical: false,
            char_overlap: None,
            border_fill_id: 0,
            baseline: 20.0,
            field_marker: Default::default(),
            layout_positions: None,
            display_text: None,
        };
        let bounds = BoundingBox::new(0.0, 0.0, 72.0, 32.0);
        let tree = PageLayerTree::new(
            72.0,
            32.0,
            LayerNode::leaf(
                bounds,
                None,
                vec![PaintOp::text_run(
                    BoundingBox::new(4.0, 4.0, 60.0, 24.0),
                    run,
                )],
            ),
        );
        let renderer = SkiaLayerRenderer::new()
            .with_font_paths(&[root.join("supplied")])
            .with_font_fallback_reporting(true);
        let pixels = renderer
            .render_pixels_with_options(&tree, RasterRenderOptions::default())
            .unwrap()
            .bytes;
        let report = renderer.font_fallback_report().unwrap();
        let selected = report
            .records
            .into_iter()
            .map(|record| (record.resolved, record.source.to_string()))
            .collect();
        (pixels, selected)
    }

    fn probe(root: &Path, default_source: &str) {
        let default_text = [(TEXT.to_owned(), default_source.to_owned())];
        let supplied_emoji = [(EMOJI.to_owned(), "custom".to_owned())];
        for (text, expected, reason) in [
            ("835", &default_text, "숫자는 문자 글꼴로 그린다"),
            (
                "☎",
                &default_text,
                "문자 표시가 기본인 기호도 문자 글꼴로 그린다",
            ),
            (
                "⚡",
                &supplied_emoji,
                "그림 표시가 기본인 문자는 그림 문자 face로 그린다",
            ),
        ] {
            assert_eq!(
                render(root, MISSING, text).1,
                expected,
                "{reason}: {text:?}"
            );
        }

        // U+F02B1은 네모 안에 숫자를 따로 그리는 경로다.
        for text in ["835", "\u{F02B1}"] {
            let (fallback, _) = render(root, MISSING, text);
            let (declared, declared_selection) = render(root, TEXT, text);
            assert!(declared_selection.is_empty());
            assert!(fallback != render(root, MISSING, " ").0, "잉크가 있다");
            assert!(
                fallback == declared,
                "대체한 숫자는 같은 문자 글꼴을 직접 지정한 paint와 같다: {text:?}"
            );
        }

        let (_, requested_emoji) = render(root, EMOJI, "835");
        assert!(
            requested_emoji.is_empty(),
            "문서가 직접 지정한 그림 문자 face는 요청한 순서에 남는다: {requested_emoji:?}"
        );
    }

    #[test]
    fn native_draws_digits_with_a_text_font_before_emoji_fonts() {
        if let Some(root) = std::env::var_os(INPUTS) {
            probe(Path::new(&root), &std::env::var(DEFAULT_SOURCE).unwrap());
            println!("{DONE}");
            return;
        }
        let scratch = prepare();
        // 기본 글꼴이 없으면 숫자를 가진 글꼴을 시스템 조회로 얻는다.
        for (config, source) in [("named-default", "legacy"), ("no-default", "system")] {
            let output = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", std::thread::current().name().unwrap()])
                .args(["--nocapture", "--test-threads=1"])
                .env(INPUTS, &scratch.0)
                .env(DEFAULT_SOURCE, source)
                .env("FONTCONFIG_FILE", scratch.0.join(format!("{config}.conf")))
                .env("FONTCONFIG_PATH", &scratch.0)
                .env_remove("RHWP_FONT_PATH")
                // 저장소의 번들 글꼴(`ttfs/`)이 본문 후보를 채우지 않게 한다.
                .current_dir(&scratch.0)
                .output()
                .unwrap();
            let stdout = String::from_utf8_lossy(&output.stdout);
            assert!(
                output.status.success() && stdout.contains(DONE),
                "{config}: {stdout}{}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
    }
}
