//! 관계형: 저장 줄보다 많은 줄로 그려진 본문 문단의 선택 사각형을 그려진 줄과 대조한다.
//! 주석 갱신: 2026-12-25 17:45 KST(새 파일).
//! 합성 문서의 저장 줄을 첫 줄 하나만 남겨 HWPX 로 저장하고 다시 연다. 사각형 수와 줄 순서만
//! 비교하고 절대 좌표는 고정하지 않는다. 실제 문서 쪽의 시각 출력을 검증하지 않으므로 raw
//! 일치율을 적지 않는다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::wasm_api::HwpDocument;
use serde_json::Value;

const SENTENCE: &str = "가나다라 마바사아 자차카타 파하 ";

fn document(paragraphs: &[&str]) -> HwpDocument {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().unwrap();
    for (index, text) in paragraphs.iter().enumerate() {
        if index > 0 {
            let end = paragraphs[index - 1].chars().count();
            doc.split_paragraph_native(0, index - 1, end, None).unwrap();
        }
        doc.insert_text_native(0, index, 0, text).unwrap();
    }
    doc
}

/// 다른 프로그램이 저장한 HWPX 처럼 문단마다 첫 저장 줄만 남기고 다시 연다.
fn reopened_with_one_stored_line(doc: &HwpDocument) -> HwpDocument {
    let mut source = doc.document().clone();
    for paragraph in &mut source.sections[0].paragraphs {
        paragraph.line_segs.truncate(1);
    }
    let bytes = rhwp::serializer::hwpx::serialize_hwpx(&source).unwrap();
    let reopened = HwpDocument::from_bytes(&bytes).unwrap();
    for paragraph in &reopened.document().sections[0].paragraphs {
        assert_eq!(paragraph.line_segs.len(), 1, "저장 줄은 하나로 남아야 한다");
    }
    reopened
}

fn rects(doc: &HwpDocument, from: (u32, u32), to: (u32, u32)) -> Vec<(u64, f64, f64, f64)> {
    let raw = doc
        .get_selection_rects(0, from.0, from.1, to.0, to.1)
        .unwrap();
    let rects: Value = serde_json::from_str(&raw).unwrap();
    rects
        .as_array()
        .unwrap()
        .iter()
        .map(|rect| {
            (
                rect["pageIndex"].as_u64().unwrap(),
                rect["x"].as_f64().unwrap(),
                rect["y"].as_f64().unwrap(),
                rect["width"].as_f64().unwrap(),
            )
        })
        .collect()
}

#[test]
fn every_rendered_line_of_a_one_line_record_paragraph_is_selected() {
    let text = SENTENCE.repeat(14);
    let end = text.chars().count() as u32;
    let full = document(&[&text]);
    let expected = rects(&full, (0, 0), (0, end));
    assert!(expected.len() >= 4, "여러 줄 문단이어야 한다: {expected:?}");

    let doc = reopened_with_one_stored_line(&full);
    assert_eq!(rects(&doc, (0, 0), (0, end)), expected);
}

#[test]
fn a_selection_inside_one_rendered_line_stays_on_that_line() {
    let text = SENTENCE.repeat(14);
    let end = text.chars().count() as u32;
    let full = document(&[&text]);
    let doc = reopened_with_one_stored_line(&full);
    let lines = rects(&doc, (0, 0), (0, end));

    // 둘째 줄 한가운데를 고르면 둘째 줄에만 사각형 하나가 생긴다.
    let middle = full.document().sections[0].paragraphs[0].line_segs[1].text_start + 5;
    let picked = rects(&doc, (0, middle), (0, middle + 4));
    assert_eq!(picked, rects(&full, (0, middle), (0, middle + 4)));
    assert_eq!(picked.len(), 1);
    assert_eq!(picked[0].2, lines[1].2);
}

#[test]
fn a_long_selection_covers_every_line_of_each_paragraph_across_pages() {
    let text = SENTENCE.repeat(40);
    let end = text.chars().count() as u32;
    let full = document(&[text.as_str(); 8]);
    let expected = rects(&full, (0, 0), (7, end));
    assert!(expected.last().unwrap().0 > 0, "쪽을 넘어야 한다");

    // 저장 줄이 하나뿐이면 쪽이 나뉘는 자리가 달라질 수 있어 쪽과 y 를 직접 비교하지 않는다.
    // 줄마다 사각형 하나가 같은 폭으로, 쪽 안에서 위에서 아래로 놓이는지를 본다.
    let doc = reopened_with_one_stored_line(&full);
    let actual = rects(&doc, (0, 0), (7, end));
    let spans = |rects: &[(u64, f64, f64, f64)]| -> Vec<(f64, f64)> {
        rects.iter().map(|rect| (rect.1, rect.3)).collect()
    };
    assert_eq!(spans(&actual), spans(&expected));
    for pair in actual.windows(2) {
        assert!(
            pair[1].0 > pair[0].0 || (pair[1].0 == pair[0].0 && pair[1].2 > pair[0].2),
            "그려진 순서대로 한 번씩 칠해야 한다: {pair:?}"
        );
    }
}

#[test]
fn paragraphs_with_every_stored_line_keep_their_rectangles() {
    let text = SENTENCE.repeat(14);
    let end = text.chars().count() as u32;
    let full = document(&[&text, "짧은 문단"]);
    let bytes = full.export_hwpx_native().unwrap();
    let reopened = HwpDocument::from_bytes(&bytes).unwrap();
    assert!(
        reopened.document().sections[0].paragraphs[0]
            .line_segs
            .len()
            > 1
    );
    assert_eq!(
        rects(&reopened, (0, 0), (1, 5)),
        rects(&full, (0, 0), (1, 5))
    );
    assert_eq!(rects(&reopened, (0, 0), (0, end)).len(), {
        reopened.document().sections[0].paragraphs[0]
            .line_segs
            .len()
    });
}
