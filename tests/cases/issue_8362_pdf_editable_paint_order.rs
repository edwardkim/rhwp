//! 관계형: 편집 우선 PDF의 낱말 채움과 투명 테두리의 그리기 층, 기존 그림의 순서를 확인한다.
//! 주석 갱신: 2026-12-05T10:42:13+09:00. 직전 파일 변경은 2026-12-05T10:13:52+09:00 (`1bd116970cd3e639f11df0398555ede72ef26ea1`).
//! 측정 2026-12-05, 제품 소스 `5ca497dbfe35`, Print/compat 2024/96 DPI에서 2px raw 실루엣을 비교했다.
//! 시험지 입력 `samples/21_언어_기출_편집가능본-2010.pdf`의 편집 저장본과 독립 한컴 2024 Print는 16쪽이다.
//! Native/WASM 8쪽 99.87%/99.86%, 11쪽 99.85%/99.84%, 전쪽 최저 99.37%/99.35%다.
//! 너비 대조 입력 `samples/issue7688/reference/widths-2020.pdf`의 1쪽은 독립 한컴 2024 Print에서
//! Native/WASM 모두 100.00%, 같은 원본 2020 PDF에서는 99.96%/99.95%다.
//! 근거는 `mydocs/pr/assets/issue_8362/integration/`의 전쪽 TSV와 확대 대조다.
//! 낱말은 흐름 본문으로 남고 채움은 아래에, 래스터 테두리는 원래 글앞 층에 둔다.
#![cfg(feature = "pdf-import")]

use rhwp::model::control::Control;
use rhwp::model::shape::{CommonObjAttr, TextWrap};
use rhwp::model::style::FillType;
use rhwp::parser::pdf::{PdfImportLayout, PdfImportOptions};
use rhwp::renderer::render_tree::{ImageNode, RenderNode, RenderNodeType};
use rhwp::DocumentCore;

const EXAM: &str = "samples/21_언어_기출_편집가능본-2010.pdf";

fn import_editable(source: &str) -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(source);
    let options = PdfImportOptions {
        layout: PdfImportLayout::Editable,
        ..PdfImportOptions::default()
    };
    DocumentCore::from_pdf_bytes(&std::fs::read(path).unwrap(), &options).unwrap()
}

fn flow_text(core: &DocumentCore) -> String {
    core.document()
        .sections
        .iter()
        .flat_map(|s| &s.paragraphs)
        .map(|p| p.text.as_str())
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn boxed_word_paragraphs_join_the_flow() {
    // 낱말을 두른 상자가 낀 문단들은 흐름 본문 문단이어야 한다 — 위치 고정 글상자로 남으면
    // 한/글이 그 자리에 다음 글을 겹쳐 그린다.
    let core = import_editable(EXAM);
    let text = flow_text(&core);
    for probe in [
        "에 대한 이해로 가장 적절한 것은",
        "는 ‘정치적인 것’의 활성화를 제기하였다",
    ] {
        assert!(
            text.contains(probe),
            "흐름 본문 문단에 «{probe}» 가 있어야 한다"
        );
    }
}

#[test]
fn only_occluding_paints_move_behind_the_body() {
    // 글 뒤로 보낸 그림은 본문 글자를 가릴 수 있는 그림(채움 있음)뿐이고, 낱말 상자 채움이
    // 흐름 본문 위(글 앞)에 남아 낱말을 덮지 않는다.
    let core = import_editable(EXAM);
    let mut behind = 0;
    for paragraph in core.document().sections.iter().flat_map(|s| &s.paragraphs) {
        for control in &paragraph.controls {
            let Control::Shape(shape) = control else {
                continue;
            };
            if shape.common().text_wrap != TextWrap::BehindText {
                continue;
            }
            let drawing = shape.drawing().expect("글 뒤 도형의 그리기 속성");
            assert!(
                drawing.fill.fill_type != FillType::None || drawing.shadow_type != 0,
                "글 뒤로 보낸 도형은 가리는 그림이어야 한다"
            );
            behind += 1;
        }
    }
    assert!(behind > 0, "본문 아래로 보낸 낱말 상자 {behind}개");
}

type Frame = (f64, f64, f64, f64);

fn body_runs_and_front_pictures<'a>(
    node: &'a RenderNode,
    runs: &mut Vec<(&'a str, Frame)>,
    pictures: &mut Vec<(&'a ImageNode, Frame)>,
) {
    let b = &node.bbox;
    let frame = (b.x, b.y, b.width, b.height);
    match &node.node_type {
        RenderNodeType::TextRun(run)
            if run.cell_context.is_none() && !run.text.trim().is_empty() =>
        {
            runs.push((&run.text, frame));
        }
        RenderNodeType::Image(image) if image.text_wrap == Some(TextWrap::InFrontOfText) => {
            pictures.push((image, frame));
        }
        _ => {}
    }
    for child in &node.children {
        body_runs_and_front_pictures(child, runs, pictures);
    }
}

fn paper_bounds(common: &CommonObjAttr) -> (i64, i64, i64, i64) {
    let left = i64::from(common.horizontal_offset as i32);
    let top = i64::from(common.vertical_offset as i32);
    (
        left,
        top,
        left + i64::from(common.width),
        top + i64::from(common.height),
    )
}

#[test]
fn boxed_words_keep_their_fill_and_transparent_outline_layers() {
    let core = import_editable(EXAM);
    for (page, expected) in [(7, "푸코"), (10, "배너지와뒤플로")] {
        let tree = core.build_page_render_tree(page).unwrap();
        let (mut runs, mut pictures) = (Vec::new(), Vec::new());
        body_runs_and_front_pictures(&tree.root, &mut runs, &mut pictures);
        let (outline, centers) = pictures
            .iter()
            .find_map(|&(outline, (x, y, w, h))| {
                let matches: Vec<_> = runs
                    .iter()
                    .filter_map(|&(text, (tx, ty, tw, th))| {
                        let cx = (tx + tw / 2. - x) / w;
                        let cy = (ty + th / 2. - y) / h;
                        (cx > 0. && cx < 1. && cy > 0. && cy < 1.).then_some((text, cx, cy))
                    })
                    .collect();
                let body_word: String = matches.iter().map(|&(text, _, _)| text).collect();
                (body_word == expected).then_some((outline, matches))
            })
            .unwrap_or_else(|| panic!("{}쪽의 {expected}와 글앞 테두리", page + 1));

        if let Some(crop) = outline.crop {
            let (width, height) = outline.original_size_hu.expect("테두리 원본 크기");
            assert_eq!(
                crop,
                (0, 0, width as i32, height as i32),
                "테두리의 전체 그림을 표시한다"
            );
        }
        let pixels = image::load_from_memory(outline.data.as_deref().expect("테두리 그림"))
            .unwrap()
            .into_rgba8();
        assert!(
            pixels.pixels().any(|pixel| pixel.0[3] > 0),
            "테두리의 색이 남는다"
        );
        for (text, x, y) in centers {
            let sample = pixels.get_pixel(
                (x * f64::from(pixels.width())) as u32,
                (y * f64::from(pixels.height())) as u32,
            );
            assert_eq!(
                sample.0[3], 0,
                "{expected}의 {text} 가운데에서 앞쪽 테두리는 투명하다"
            );
        }

        let controls = &core.document().sections[outline.section_index.unwrap()].paragraphs
            [outline.para_index.unwrap()]
        .controls;
        let Control::Picture(picture) = &controls[outline.control_index.unwrap()] else {
            panic!("{expected}의 테두리는 그림으로 저장한다");
        };
        let (pl, pt, pr, pb) = paper_bounds(&picture.common);
        assert!(
            controls.iter().any(|control| {
                let Control::Shape(shape) = control else {
                    return false;
                };
                let common = shape.common();
                let (sl, st, sr, sb) = paper_bounds(common);
                common.text_wrap == TextWrap::BehindText
                    && common.z_order < picture.common.z_order
                    && pl <= sl
                    && pt <= st
                    && sr <= pr
                    && sb <= pb
                    && shape
                        .drawing()
                        .is_some_and(|drawing| drawing.fill.fill_type != FillType::None)
            }),
            "{expected}의 채움 도형은 테두리 안과 본문 뒤에 남는다"
        );
    }
}

#[test]
fn existing_paints_beside_flow_keep_their_layer_order() {
    let imported = import_editable("samples/issue7688/reference/widths-2020.pdf");
    let candidate = DocumentCore::from_bytes(&imported.export_hwp_native().unwrap()).unwrap();
    let known = DocumentCore::from_bytes(include_bytes!(
        "../../mydocs/pr/assets/issue_8406/inputs/widths-editable.hwp"
    ))
    .unwrap();
    let paint_layers = |core: &DocumentCore| -> Vec<_> {
        core.document()
            .sections
            .iter()
            .flat_map(|section| &section.paragraphs)
            .flat_map(|paragraph| &paragraph.controls)
            .filter_map(|control| {
                let common = match control {
                    Control::Shape(shape) => shape.common(),
                    Control::Picture(picture) => &picture.common,
                    _ => return None,
                };
                Some((common.z_order, common.text_wrap))
            })
            .collect()
    };
    assert_eq!(
        paint_layers(&candidate),
        paint_layers(&known),
        "본문 옆 도형과 그림의 원래 층을 보존한다"
    );
}
