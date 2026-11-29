//! Native 글꼴 공급의 스타일 계약. 한컴 문서 배치나 픽셀 golden이 아니다.
//! 같은 OFL family의 독립적인 400/700 프로그램으로 같은 디렉터리의 파일 순서에 무관한
//! 실제 glyph 출력을 비교한다. 정확한 좌표나 현재 구현의 점수는 기대값으로 쓰지 않는다.
#![cfg(all(not(target_arch = "wasm32"), feature = "native-skia"))]

use rhwp::paint::{LayerNode, PageLayerTree, PaintOp, RenderProfile};
use rhwp::renderer::layer_renderer::LayerRasterRenderer;
use rhwp::renderer::render_tree::{BoundingBox, TextRunNode};
use rhwp::renderer::skia::SkiaLayerRenderer;
use rhwp::renderer::TextStyle;
use std::path::{Path, PathBuf};

struct FontDir(PathBuf);
impl FontDir {
    fn new(label: &str, bytes: &[u8]) -> Self {
        Self::with_faces(label, &[("face.ttf", bytes)])
    }
    fn with_faces(label: &str, faces: &[(&str, &[u8])]) -> Self {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir =
            std::env::temp_dir().join(format!("rhwp-style-{}-{stamp}-{label}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        for (name, bytes) in faces {
            std::fs::write(dir.join(name), bytes).unwrap();
        }
        Self(dir)
    }
}
impl Drop for FontDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
const FAMILY: &str = "RHWP Supplied Style Contract";

fn text_op(bbox: BoundingBox, text: &str, style: TextStyle) -> PaintOp {
    let run = TextRunNode {
        text: text.into(),
        style,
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
        baseline: 28.0,
        field_marker: Default::default(),
        layout_positions: None,
        display_text: None,
    };
    PaintOp::text_run(bbox, run)
}

fn tree(bold: bool, profile: RenderProfile) -> PageLayerTree {
    let bbox = BoundingBox::new(10.0, 10.0, 200.0, 40.0);
    let op = text_op(
        bbox,
        "AW 총투자",
        TextStyle {
            font_family: FAMILY.into(),
            font_size: 24.0,
            bold,
            shade_color: 0x00FF_FFFF,
            ..Default::default()
        },
    );
    PageLayerTree::with_profile(240.0, 80.0, LayerNode::leaf(bbox, None, vec![op]), profile)
}
fn pixels(tree: &PageLayerTree, paths: &[&Path]) -> image::RgbaImage {
    let dirs: Vec<_> = paths.iter().map(|p| p.to_path_buf()).collect();
    let png = SkiaLayerRenderer::new()
        .with_font_paths(&dirs)
        .render_png(tree)
        .unwrap();
    image::load_from_memory(&png).unwrap().to_rgba8()
}
#[test]
fn supplied_family_matches_style_within_the_first_directory() {
    const REGULAR: &[u8] =
        include_bytes!("../fixtures/native_font_styles/RHWPSuppliedStyle-Regular.ttf");
    const BOLD: &[u8] = include_bytes!("../fixtures/native_font_styles/RHWPSuppliedStyle-Bold.ttf");
    let regular = FontDir::new("regular", REGULAR);
    let heavy = FontDir::new("bold", BOLD);
    let mixed = [
        FontDir::with_faces("bold-first", &[("a.ttf", BOLD), ("b.ttf", REGULAR)]),
        FontDir::with_faces("regular-first", &[("a.ttf", REGULAR), ("b.ttf", BOLD)]),
    ];
    assert_eq!(
        ttf_parser::Face::parse(REGULAR, 0)
            .unwrap()
            .weight()
            .to_number(),
        400
    );
    assert_eq!(
        ttf_parser::Face::parse(BOLD, 0)
            .unwrap()
            .weight()
            .to_number(),
        700
    );
    for profile in [RenderProfile::Screen, RenderProfile::Print] {
        for bold in [false, true] {
            let tree = tree(bold, profile);
            let reference = pixels(&tree, &[if bold { &heavy.0 } else { &regular.0 }]);
            let other = pixels(&tree, &[if bold { &regular.0 } else { &heavy.0 }]);
            assert!(reference != other, "독립 프로그램의 윤곽이 실제로 다르다");
            for folder in &mixed {
                assert!(pixels(&tree, &[&folder.0]) == reference,
                    "같은 디렉터리의 400/700 공급은 파일 순서와 관계없이 요청한 프로그램을 선택한다");
            }
            for (first, second) in [(&regular.0, &heavy.0), (&heavy.0, &regular.0)] {
                assert!(
                    pixels(&tree, &[first, second]) == pixels(&tree, &[first]),
                    "별도 경로에서는 먼저 지정한 family 공급의 우선순위를 보존한다"
                );
            }
        }
    }
}

#[test]
fn repeated_text_runs_keep_independent_style_and_shaping_choices() {
    const WIDTH: u32 = 320;
    const ROW: u32 = 64;
    let mut inputs = vec![
        ("AW 총투자", FAMILY, false, false),
        ("AW 총투자", FAMILY, true, false),
        (
            "AW 총투자",
            "missing face, RHWP Supplied Style Contract",
            false,
            true,
        ),
        ("Aعربي 가가 e\u{0301}", FAMILY, false, true),
        ("AW 총투자", FAMILY, false, false),
    ];
    // Exercise a full replay cache and a family declaration larger than its key budget.
    let missing: Vec<_> = (0..17)
        .map(|i| format!("Missing RHWP {i}, {FAMILY}"))
        .chain([format!("{}, {FAMILY}", "x".repeat(1025))])
        .collect();
    inputs.extend(
        missing
            .iter()
            .map(|family| ("AW", family.as_str(), false, true)),
    );
    inputs.push(inputs[0]);
    let font_data = [
        include_bytes!("../fixtures/native_font_styles/RHWPSuppliedStyle-Regular.ttf").to_vec(),
        include_bytes!("../fixtures/native_font_styles/RHWPSuppliedStyle-Bold.ttf").to_vec(),
    ];
    let renderer = SkiaLayerRenderer::new()
        .try_with_font_data(&font_data)
        .unwrap();
    let reported = SkiaLayerRenderer::new()
        .try_with_font_data(&font_data)
        .unwrap()
        .with_font_fallback_reporting(true);

    for profile in [RenderProfile::Screen, RenderProfile::Print] {
        let render = |engine: &SkiaLayerRenderer, rows: &[(&str, &str, bool, bool)]| {
            let height = ROW * rows.len() as u32;
            let bounds = BoundingBox::new(0.0, 0.0, f64::from(WIDTH), f64::from(height));
            let ops = rows
                .iter()
                .enumerate()
                .map(|(i, &(text, family, bold, explicit))| {
                    let pos = BoundingBox::new(10.0, 10.0 + i as f64 * f64::from(ROW), 280.0, 40.0);
                    text_op(
                        pos,
                        text,
                        TextStyle {
                            font_family: family.into(),
                            font_size: 24.0,
                            bold,
                            fixed_glyph_advances: explicit,
                            glyph_fallback_advance_explicit: explicit,
                            source_font_is_ttf: explicit,
                            shade_color: 0x00FF_FFFF,
                            ..Default::default()
                        },
                    )
                })
                .collect();
            let page = PageLayerTree::with_profile(
                f64::from(WIDTH),
                f64::from(height),
                LayerNode::leaf(bounds, None, ops),
                profile,
            );
            image::load_from_memory(&engine.render_png(&page).unwrap())
                .unwrap()
                .to_rgba8()
        };
        let page = render(&renderer, &inputs);
        for (i, input) in inputs.iter().enumerate() {
            // One run with observations enabled exercises full font and shaping preparation.
            let expected = render(&reported, std::slice::from_ref(input));
            assert!(expected
                .pixels()
                .any(|pixel| pixel[0] < 128 && pixel[3] > 128));
            let row = image::imageops::crop_imm(&page, 0, i as u32 * ROW, WIDTH, ROW).to_image();
            assert!(row == expected, "row {i}, {profile:?}");
        }
    }
}

#[cfg(target_os = "linux")]
#[test]
fn system_ttc_reopen_preserves_regular_and_italic_members() {
    const FAMILY: &str = "RHWP Host Fixture";
    const COLLECTION: &[u8] = include_bytes!("../fixtures/fonts/RHWPHostFixture.ttc");
    const CHILD: &str = "RHWP_TTC_FONTCONFIG_CHILD";
    if std::env::var_os(CHILD).is_none() {
        // Fontconfig and the Skia manager read the process configuration once.
        let directory = FontDir::with_faces(
            "system-ttc",
            &[
                ("host.ttc", COLLECTION),
                ("fonts.conf", br#"<?xml version="1.0"?><fontconfig><dir prefix="relative">.</dir><cachedir prefix="relative">cache</cachedir></fontconfig>"#),
            ],
        );
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .arg("system_ttc_reopen_preserves_regular_and_italic_members")
            .arg("--nocapture")
            .env(CHILD, "1")
            .env("FONTCONFIG_FILE", directory.0.join("fonts.conf"))
            .status()
            .unwrap();
        assert!(status.success());
        return;
    }

    let manager = skia_safe::FontMgr::default();
    let system = SkiaLayerRenderer::new();
    let mut frames = Vec::new();
    for (italic, standalone) in [
        (
            false,
            include_bytes!("../fixtures/fonts/RHWPHostFixture-Regular.ttf").as_slice(),
        ),
        (
            true,
            include_bytes!("../fixtures/fonts/RHWPHostFixture-Italic.ttf").as_slice(),
        ),
    ] {
        let bbox = BoundingBox::new(10.0, 10.0, 200.0, 40.0);
        let op = text_op(
            bbox,
            "A가",
            TextStyle {
                font_family: FAMILY.into(),
                font_size: 28.0,
                italic,
                shade_color: 0x00FF_FFFF,
                ..Default::default()
            },
        );
        let page = PageLayerTree::with_profile(
            240.0,
            80.0,
            LayerNode::leaf(bbox, None, vec![op]),
            RenderProfile::Print,
        );
        let expected = SkiaLayerRenderer::new()
            .try_with_font_data(&[standalone.to_vec()])
            .unwrap();
        let frame = system.render_png(&page).unwrap();
        assert!(
            frame == expected.render_png(&page).unwrap(),
            "italic={italic}"
        );
        let style = if italic {
            skia_safe::FontStyle::italic()
        } else {
            skia_safe::FontStyle::normal()
        };
        let chosen = manager.match_family_style(FAMILY, style).unwrap();
        assert_eq!(chosen.family_name(), FAMILY);
        let (program, index) = chosen.to_font_bytes().unwrap();
        assert_eq!(program.as_slice(), COLLECTION);
        assert_eq!(index, u32::from(italic));
        frames.push(frame);
    }
    assert!(frames[0] != frames[1]);
}
