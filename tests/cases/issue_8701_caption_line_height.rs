//! 관계형. 글자처럼 취급하는 그림의 캡션이 여러 줄로 늘고 줄면 그림이 놓인 줄의 높이가 따라가는지,
//! 고친 문서와 저장하고 다시 연 문서의 줄이 같은지 검사한다.
//! 주석 갱신 2026-12-24T05:38:34+09:00.
//! 편집 API로 만든 합성 문서에서 줄과 개체의 앞뒤·포함 관계만 본다. 절대 좌표·쪽수를 고정하지
//! 않으므로 한컴 PDF 대비 Native·fresh WASM raw 시각 측정은 비해당이다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::image::Picture;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use serde_json::Value;

/// `앞 문단`, 캡션을 단 글자처럼 취급 그림, `뒤 문단`.
fn document() -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, "앞 문단").unwrap();
    core.split_paragraph_native(0, 0, 4, None).unwrap();
    core.split_paragraph_native(0, 1, 0, None).unwrap();
    core.insert_text_native(0, 2, 0, "뒤 문단").unwrap();
    let mut image = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(40, 30)
        .write_to(&mut image, image::ImageFormat::Png)
        .unwrap();
    let bytes = image.get_ref();
    let reply = core
        .insert_picture_native(
            0,
            1,
            0,
            &[],
            bytes,
            9000,
            6000,
            40,
            30,
            "png",
            "",
            None,
            None,
        )
        .unwrap();
    let reply: Value = serde_json::from_str(&reply).unwrap();
    let index = |name: &str| reply[name].as_u64().unwrap() as usize;
    core.set_picture_properties_native(
        0,
        index("paraIdx"),
        index("controlIdx"),
        r#"{"treatAsChar":true,"hasCaption":true}"#,
    )
    .unwrap();
    core
}

fn picture(core: &DocumentCore) -> (usize, usize, &Picture) {
    let paragraphs = core.document().sections[0].paragraphs.iter().enumerate();
    paragraphs
        .flat_map(|(paragraph, para)| {
            let controls = para.controls.iter().enumerate();
            controls.map(move |(control, item)| (paragraph, control, item))
        })
        .find_map(|(paragraph, control, item)| match item {
            Control::Picture(picture) => Some((paragraph, control, picture.as_ref())),
            _ => None,
        })
        .unwrap()
}

/// 문단마다 줄 높이의 합.
fn heights(core: &DocumentCore) -> Vec<i32> {
    let paragraphs = core.document().sections[0].paragraphs.iter();
    paragraphs
        .map(|para| para.line_segs.iter().map(|line| line.line_height).sum())
        .collect()
}

/// 그 글로 시작하는 줄의 위아래 끝.
fn drawn(core: &DocumentCore, text: &str) -> (f64, f64) {
    fn walk(node: &RenderNode, text: &str, found: &mut Vec<(f64, f64)>) {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            if run.text.contains(text) {
                found.push((node.bbox.y, node.bbox.y + node.bbox.height));
            }
        }
        for child in &node.children {
            walk(child, text, found);
        }
    }
    let mut found = Vec::new();
    walk(
        &core.build_page_render_tree(0).unwrap().root,
        text,
        &mut found,
    );
    let top = found
        .iter()
        .map(|line| line.0)
        .fold(f64::INFINITY, f64::min);
    let bottom = found.iter().map(|line| line.1).fold(0.0, f64::max);
    assert!(top < bottom, "{text}");
    (top, bottom)
}

fn check(core: &DocumentCore, stage: &str) {
    let (paragraph, _, picture) = picture(core);
    let caption = picture.caption.as_ref().unwrap();
    let caption_height: i32 = caption
        .paragraphs
        .iter()
        .flat_map(|para| &para.line_segs)
        .map(|line| line.line_height)
        .sum();
    let needed = picture.common.height as i32 + caption_height;
    let line = heights(core)[paragraph];
    assert!(line >= needed, "{stage}: {line} < {needed}");
    let (caption_top, caption_bottom) = drawn(core, "설명");
    let above = drawn(core, "앞 문단").1;
    let below = drawn(core, "뒤 문단").0;
    assert!(
        above <= caption_top + 1.0,
        "{stage}: {above} > {caption_top}"
    );
    assert!(
        caption_bottom <= below + 1.0,
        "{stage}: {caption_bottom} > {below}"
    );
}

#[test]
fn an_inline_picture_line_follows_its_caption() {
    let mut core = document();
    let (paragraph, control, _) = picture(&core);
    let short = heights(&core);
    let text = "설명을 길게 이어 쓴다. ".repeat(8);
    core.insert_text_in_cell_native(0, paragraph, control, 0, 0, 0, &text)
        .unwrap();
    check(&core, "캡션을 늘린 뒤");
    let long = heights(&core);
    assert!(long[paragraph] > short[paragraph]);
    let save = |core: &DocumentCore, format| match format {
        "HWP" => core.export_hwp_native().unwrap(),
        _ => core.export_hwpx_native().unwrap(),
    };
    for format in ["HWP", "HWPX"] {
        // 저장하고 다시 열기를 두 번 되풀이한다.
        let saved = DocumentCore::from_bytes(&save(&core, format)).unwrap();
        let saved = DocumentCore::from_bytes(&save(&saved, format)).unwrap();
        check(&saved, format);
        assert_eq!(heights(&saved), long, "{format}");
    }
    core.delete_text_in_cell_native(0, paragraph, control, 0, 0, 0, text.chars().count())
        .unwrap();
    assert_eq!(heights(&core), short);
}
