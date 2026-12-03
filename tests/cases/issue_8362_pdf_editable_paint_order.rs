//! 관계형: 편집 우선 PDF 가져오기에서 본문 포함, 가리는 도형의 뒤쪽 소유, 흐름 본문과 글 앞 그림의 겹침을 검사한다.
//! 주석 갱신: 2026-12-04T02:24:56+09:00; 직전 파일 커밋: 2026-12-03T23:54:02+09:00 (ff6b3096bbd7121805d5d0443e3dbbec8b9078b2).
//! 실제 입력 samples/21_언어_기출_편집가능본-2010.pdf의 편집 우선 가져오기 저장본과 그 한/글 2024 Print(16쪽)를 비교했다.
//! 2026-12-04 측정 raw(96dpi, PDFium, compat 2024): 8쪽 Native 99.87% / fresh WASM 99.88%, 11쪽 Native 99.85% / fresh WASM 99.86%;
//! 전16쪽 최저 Native 98.79% / fresh WASM 98.33%(둘 다 1쪽).
//! 근거: mydocs/pr/assets/issue_8362/first_boxed_word/README.md.
//! [#8362] PDF 편집 우선 가져오기는 본문 글자 그림 사이에 다른 그림이 끼고 겹치면 문단 전체를
//! 위치 고정 낱말 글상자로 남겼다. 그 줄들은 흐름에서 자리를 차지하지 않아 한/글이 다음 글을 그
//! 자리로 끌어올려 겹쳐 그렸다(시험지 9쪽 «마흐디» 상자 문항 위에 앞 문단이 겹침). 글자를 가리지
//! 않는 그림(테두리 선·채움 없는 상자)과, 겹친 글자가 모두 나중에 그려진 그림(낱말을 두른 상자)은
//! 순서를 바꿔도 화면이 같으므로 본문은 흐름 문단이 되고, 가리는 그림은 본문 아래(글 뒤)로 간다.
#![cfg(feature = "pdf-import")]

use rhwp::model::control::Control;
use rhwp::model::shape::TextWrap;
use rhwp::model::style::FillType;
use rhwp::parser::pdf::{PdfImportLayout, PdfImportOptions};
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

fn import_editable() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/21_언어_기출_편집가능본-2010.pdf");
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
    let core = import_editable();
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
    let core = import_editable();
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

/// 글상자 밖 흐름 본문 글자 run 과, 글 앞으로 배치된 그림의 경계를 모은다.
fn body_runs_and_front_pictures(
    node: &RenderNode,
    runs: &mut Vec<(String, Frame)>,
    pictures: &mut Vec<Frame>,
) {
    let b = &node.bbox;
    let frame = (b.x, b.y, b.width, b.height);
    match &node.node_type {
        RenderNodeType::TextRun(run)
            if run.cell_context.is_none() && !run.text.trim().is_empty() =>
        {
            runs.push((run.text.clone(), frame));
        }
        RenderNodeType::Image(image) if image.text_wrap == Some(TextWrap::InFrontOfText) => {
            pictures.push(frame);
        }
        _ => {}
    }
    for child in &node.children {
        body_runs_and_front_pictures(child, runs, pictures);
    }
}

#[test]
fn front_pictures_do_not_cover_flow_body_words() {
    // 문단 첫 낱말을 두른 상자 그림은 그 문단의 모든 글자보다 먼저 그려진다. 글 앞에 남으면
    // 흐름으로 옮긴 낱말을 덮는다(8쪽 15번 <보기> 첫 줄 «푸코»).
    let core = import_editable();
    let mut checked = 0;
    let mut covered = Vec::new();
    for page in 0..core.page_count() {
        let tree = core.build_page_render_tree(page).unwrap();
        let (mut runs, mut pictures) = (Vec::new(), Vec::new());
        body_runs_and_front_pictures(&tree.root, &mut runs, &mut pictures);
        checked += runs.len();
        for (text, (x, y, w, h)) in &runs {
            let (cx, cy) = (x + w / 2., y + h / 2.);
            if pictures
                .iter()
                .any(|(px, py, pw, ph)| cx > *px && cx < px + pw && cy > *py && cy < py + ph)
            {
                covered.push((page + 1, text.clone()));
            }
        }
    }
    assert!(checked > 0, "흐름 본문 글자가 있어야 한다");
    assert!(
        covered.is_empty(),
        "글 앞 그림이 덮은 흐름 본문(쪽, 글자): {covered:?}"
    );
}
