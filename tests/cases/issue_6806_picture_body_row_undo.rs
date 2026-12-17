//! 관계형 — [#6806] 본문 그림의 크기 변경 Undo/Redo가 배제 띠와 저장 줄 출처를 복원한다.
//! 주석 갱신: 2026-12-18T04:03:18+09:00(검증 조건 갱신). 제품 소스 da886aa2e1.
//! 원본 4쪽 독립 한컴 2024 Print 기준 Native 99.47%, fresh WASM 99.48%.
//! 실제 Studio의 Undo/Redo 및 HWP/HWPX 재열기는 대조 상태와 픽셀 차이 0.
//! 관계형 검사 — 동일 입력의 각 저장 줄 및 출처, 재열기 결과의 동일성을 비교한다.
//! 동일 입력의 크기 변경 전후, 취소와 HWP/HWPX 재열기에서 원래 줄 소속을 비교한다.

#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;

const INPUT: &[u8] = include_bytes!("../../samples/3-09월_교육_통합_2023.hwp");
const TARGET: &str = r#"{"sec":0,"ppi":236,"ci":0}"#;
const RESIZED: &str = r#"{"width":11316,"height":5029}"#;

fn load() -> DocumentCore {
    DocumentCore::from_bytes(INPUT).unwrap()
}

fn assert_body_rows(actual: &DocumentCore, expected: &DocumentCore) {
    let actual = &actual.document().sections[0].paragraphs;
    let expected = &expected.document().sections[0].paragraphs;
    assert_eq!(actual.len(), expected.len());
    for (index, (actual, expected)) in actual.iter().zip(expected).enumerate() {
        assert_eq!(actual.line_segs, expected.line_segs, "문단 {index}의 저장 줄");
        assert_eq!(actual.source_line_seg_vertical_pos, expected.source_line_seg_vertical_pos, "문단 {index}의 원본 세로 축");
        assert_eq!(actual.layout_float_band, expected.layout_float_band, "문단 {index}의 띠 출처");
        assert_eq!(actual.rebuilt_source_line_frame, expected.rebuilt_source_line_frame, "문단 {index}의 저장 프레임 출처");
    }
}

#[test]
fn undo_redo_recovers_picture_band_source_rows_and_resave() {
    let mut control = load();
    control.set_picture_properties_native(0, 236, 0, "{}").unwrap();
    let mut expected_resized = load();
    expected_resized.set_picture_properties_native(0, 236, 0, RESIZED).unwrap();
    let mut candidate = load();
    let id = candidate.capture_picture_transform_native(TARGET).unwrap();
    candidate.set_picture_properties_native(0, 236, 0, RESIZED).unwrap();
    assert_ne!(candidate.document().sections[0].paragraphs[237].line_segs,
        control.document().sections[0].paragraphs[237].line_segs);
    assert_body_rows(&candidate, &expected_resized);
    candidate.seal_picture_transform_native(id).unwrap();
    for _ in 0..2 {
        candidate.swap_picture_transform_native(id).unwrap();
        assert_body_rows(&candidate, &control);
        candidate.swap_picture_transform_native(id).unwrap();
        assert_body_rows(&candidate, &expected_resized);
    }
    candidate.swap_picture_transform_native(id).unwrap();
    candidate.discard_picture_transform_native(id);
    assert_body_rows(&candidate, &control);
    let exports: [fn(&DocumentCore) -> Result<Vec<u8>, rhwp::error::HwpError>; 2] = [DocumentCore::export_hwp_native, DocumentCore::export_hwpx_native];
    for export in exports {
        let actual = DocumentCore::from_bytes(&export(&candidate).unwrap()).unwrap();
        let expected = DocumentCore::from_bytes(&export(&control).unwrap()).unwrap();
        assert_eq!(actual.page_count(), expected.page_count());
        assert_body_rows(&actual, &expected);
    }
}
