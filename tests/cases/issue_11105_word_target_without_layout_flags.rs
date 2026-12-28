//! 검사 유형: 고정형. 호환 대상이 MS 워드여도 레이아웃 호환 플래그가 0인 HWP는 빈 앵커 줄도 한/글 규칙을
//! 따르는지 본다(#11105). 기대값은 한글 2024가 같은 파일을 인쇄한 글줄 사이 거리다.
//! 주석 갱신 2026-12-29T06:50:00+09:00. 새 파일.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::parser::tags;
use rhwp::wasm_api::HwpDocument;

fn sample(name: &str) -> Vec<u8> {
    let path = format!("{}/samples/issue8582/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(path).unwrap()
}

/// 저장 줄이 없고 레이아웃 호환 플래그가 모두 0인 HWP로 바꾼다.
fn hwp_without_layout_flags(name: &str) -> HwpDocument {
    let mut doc = rhwp::parser::parse_document(&sample(name)).unwrap();
    for section in &mut doc.sections {
        for para in &mut section.paragraphs {
            para.line_segs.clear();
        }
    }
    for record in &mut doc.doc_info.extra_records {
        if record.tag_id == tags::HWPTAG_COMPATIBLE_DOCUMENT {
            record.data = 2u32.to_le_bytes().to_vec();
        }
        if record.tag_id == tags::HWPTAG_LAYOUT_COMPATIBILITY {
            record.data = vec![0; 20];
        }
    }
    HwpDocument::from_bytes(&rhwp::serializer::serialize_document(&doc).unwrap()).unwrap()
}

/// 1쪽에서 `word`로 시작하는 글의 위쪽(px)을 차례로 모은다.
fn tops(doc: &HwpDocument, word: &str) -> Vec<f64> {
    let layout: serde_json::Value =
        serde_json::from_str(&doc.get_page_text_layout_native(0).unwrap()).unwrap();
    layout["runs"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|run| run["text"].as_str().unwrap().trim().starts_with(word))
        .map(|run| run["y"].as_f64().unwrap())
        .collect()
}

fn assert_near(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() < 1.5,
        "{what}: {actual:.1}px, 한글 2024 {expected}px"
    );
}

/// 표를 두 번 넣어도 표마다 빈 줄이 더 들어가지 않는다. 한글 2024 인쇄는 1쪽이다.
#[test]
fn inserted_tables_do_not_add_a_blank_line_each() {
    let mut doc = HwpDocument::from_bytes(&sample("word_real_layout_hwp5c.hwp")).unwrap();
    doc.create_table_native(0, 1, 2, 2, 2).unwrap();
    doc.create_table_native(0, 1, 1, 2, 2).unwrap();
    let saved = [
        ("HWP", doc.export_hwp_with_adapter_snapshot().unwrap()),
        ("HWPX", doc.export_hwpx_native().unwrap()),
    ];
    let mut screens = vec![("편집 화면", doc)];
    for (kind, bytes) in saved {
        screens.push((kind, HwpDocument::from_bytes(&bytes).unwrap()));
    }
    for (kind, doc) in &screens {
        assert_eq!(doc.page_count(), 1, "{kind} 쪽수");
        let (first, second) = (tops(doc, "합")[0], tops(doc, "성")[0]);
        assert_near(second - first, 121.0, kind);
    }
}

/// 원래 들어 있던 자리 차지 표도 뒤 글과의 사이에 빈 줄이 없다.
#[test]
fn text_follows_a_table_without_a_blank_line() {
    let doc = hwp_without_layout_flags("word_table_anchor_line.hwpx");
    let after = tops(&doc, "AFTER");
    assert_eq!(after.len(), 3);
    for (top, expected) in after.iter().zip([172.0, 205.0, 238.0]) {
        assert_near(*top, expected, "표 뒤 글");
    }
}

/// 자리 차지 직선의 띠에 걸리는 줄도 한/글 문서와 같은 규칙으로 밀린다.
#[test]
fn line_band_pushes_lines_like_a_hangul_document() {
    let doc = hwp_without_layout_flags("word_band.hwpx");
    for (offset, expected) in [(2374, 77.0), (600, 73.0), (0, 73.0)] {
        let span =
            tops(&doc, &format!("AFTER{offset}"))[0] - tops(&doc, &format!("BAND{offset}"))[0];
        assert_near(span, expected, &format!("오프셋 {offset}"));
    }
}
