//! 관계형·고정형: [Issue #8302] 형식을 오가는 왕복 저장이 원래 계보를 뒤집지 않는다.
//! 주석 갱신: 2026-12-27T19:28:31+09:00. 직전 파일 커밋: 2026-11-19T03:00:33+09:00 (dc5f347ae87f5156247ea14d40ab2b61209b6fc8).
//!
//! rhwp 는 HWP5 → HWPX 산출에 `META-INF/rhwp-hwp5-origin`, HWPX → HWP 산출에
//! `/RhwpHwpxOrigin` 을 남겨 다시 열 때의 조판 호환 계약을 고른다. 종전에는 저장
//! 경로가 **지금 형식**만 보고 반대 계보 표식을 새로 붙였다.
//!
//! - HWP5 → HWPX → HWP: HWP5 계보 문서가 `hwpx_lineage` 로 다시 열려 2912735 가
//!   원본·한컴 Print PDF(`pdf/2912735_court_report_form-2020.pdf`) 2쪽에서 1쪽이 됐다.
//! - HWPX → HWP → HWPX: HWPX 계보 문서가 HWP5-origin HWPX 로 다시 열렸다.
//!   worklife_balance_index_156607916 은 원본·한컴 Print PDF
//!   (`pdf/planet-review-20260917/worklife_balance_index_156607916-2020.pdf`) 6쪽에서
//!   7쪽이 됐다(HWPX → HWP 한 단계의 저장 줄 계약은 #8310).
//! - 국립국어원 업무계획 4쪽의 한양신명조 U+2027과 다음 글자 위치는 같은 저장 제품
//!   계보 안에서 비교한다. 2010 요약을 가진 대조본도 원래 기호 폭을 유지해야 한다.

use rhwp::document_core::DocumentCore;
use rhwp::model::document::{HWP5_ORIGIN_HWPX_MARKER_PATH, HWPX_ORIGIN_STREAM_PATH};

fn load(path: &str) -> DocumentCore {
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("{path} 읽기 실패: {e}"));
    DocumentCore::from_bytes(&bytes).unwrap_or_else(|e| panic!("{path} 파싱 실패: {e}"))
}

/// 쪽마다 본문 글 — 쪽 소속·순서·누락·중복을 함께 본다.
fn page_texts(core: &DocumentCore) -> Vec<String> {
    (0..core.page_count() as usize)
        .map(|page| core.page_text(page).expect("쪽 글"))
        .collect()
}

fn has_hwpx_lineage_marker(core: &DocumentCore) -> bool {
    core.document()
        .extra_streams
        .iter()
        .any(|(path, _)| path == HWPX_ORIGIN_STREAM_PATH)
}

fn has_hwp5_origin_marker(core: &DocumentCore) -> bool {
    core.document()
        .hwpx_aux_entry(HWP5_ORIGIN_HWPX_MARKER_PATH)
        .is_some()
}

fn reopen_as_hwpx(core: &DocumentCore) -> DocumentCore {
    DocumentCore::from_bytes(&core.export_hwpx_native().expect("HWPX 저장"))
        .expect("HWPX 다시 열기")
}

fn reopen_as_hwp(core: &DocumentCore) -> DocumentCore {
    DocumentCore::from_bytes(&core.export_hwp_with_adapter().expect("HWP 저장"))
        .expect("HWP 다시 열기")
}

/// HWP5 원본을 HWPX 로 저장한 뒤 그 HWPX 를 다시 HWP 로 저장해도 HWP5 계보로 열린다.
#[test]
fn hwp5_roundtrip_through_hwpx_keeps_hwp5_lineage_and_pages() {
    let original = load("samples/issue6034/2912735_court_report_form.hwp");
    assert_eq!(
        original.page_count(),
        2,
        "원본은 한컴 Print PDF 와 같은 2쪽"
    );

    let hwpx = reopen_as_hwpx(&original);
    assert!(has_hwp5_origin_marker(&hwpx));

    let roundtrip = reopen_as_hwp(&hwpx);
    assert!(
        !has_hwpx_lineage_marker(&roundtrip),
        "HWP5 계보 문서에 HWPX 계보 표식이 붙으면 안 된다"
    );
    assert!(!roundtrip.document().provenance.hwpx_lineage);
    assert_eq!(
        page_texts(&roundtrip),
        page_texts(&original),
        "왕복본의 쪽 수·쪽별 본문이 원본과 같아야 한다"
    );
}

/// 한컴 HWPX 를 HWP 로 저장한 뒤 그 HWP 를 다시 HWPX 로 저장해도 HWPX 계보로 열린다.
#[test]
fn hwpx_roundtrip_through_hwp_keeps_hwpx_lineage_and_pages() {
    let original = load("samples/issue6145/worklife_balance_index_156607916.hwpx");
    assert_eq!(
        original.page_count(),
        6,
        "원본은 한컴 Print PDF 와 같은 6쪽"
    );

    let hwp = reopen_as_hwp(&original);
    assert!(
        has_hwpx_lineage_marker(&hwp) && hwp.document().provenance.hwpx_lineage,
        "표식 없는 한컴 HWPX 에서 만든 HWP 는 HWPX 계보로 열린다"
    );

    let roundtrip = reopen_as_hwpx(&hwp);
    assert!(
        !has_hwp5_origin_marker(&roundtrip),
        "HWPX 계보 문서에 HWP5-origin 표식이 붙으면 안 된다"
    );
    assert_eq!(
        page_texts(&roundtrip),
        page_texts(&original),
        "왕복본의 쪽 수·쪽별 본문이 원본과 같아야 한다"
    );
}

/// 반례: native HWP5 를 HWPX 로 저장하면 여전히 HWP5-origin 표식을 붙인다.
#[test]
fn native_hwp5_export_still_marks_hwp5_origin() {
    let original = load("samples/issue6034/2912735_court_report_form.hwp");
    assert!(!original.document().provenance.hwpx_lineage);
    assert!(has_hwp5_origin_marker(&reopen_as_hwpx(&original)));
}

fn summary_version(core: &DocumentCore) -> Option<String> {
    rhwp::parser::hwp_summary::last_saved_with(&core.document().extra_streams).map(|v| v.version)
}

/// 이전에는 마지막 HWP에서만 합성 요약의 2010 버전으로 반각 전진을 적용했다.
/// 반대로 실제 2010 요약이 있는 HWP도 중간 HWPX에서 서식의 2020 버전으로 바뀌지 않아야 한다.
#[test]
fn hwp5_roundtrip_preserves_modern_and_legacy_point_advances() {
    fn points(core: &DocumentCore) -> Vec<(f64, f64, f64)> {
        let layout: serde_json::Value =
            serde_json::from_str(&core.get_page_text_layout_native(3).unwrap()).unwrap();
        layout["runs"]
            .as_array()
            .unwrap()
            .windows(2)
            .filter(|pair| pair[0]["text"].as_str().unwrap().contains('\u{2027}'))
            .map(|pair| {
                (
                    pair[0]["x"].as_f64().unwrap(),
                    pair[0]["w"].as_f64().unwrap(),
                    pair[1]["x"].as_f64().unwrap(),
                )
            })
            .collect()
    }
    let original = load("samples/2022년 국립국어원 업무계획.hwp");
    let form = load("samples/form-01.hwp");
    assert_eq!(summary_version(&form).as_deref(), Some("8.0.0.466"));
    assert_eq!(
        summary_version(&reopen_as_hwp(&form)),
        summary_version(&form)
    );
    let mut doc = original.document().clone();
    let (path, data) = form
        .document()
        .extra_streams
        .iter()
        .find(|(p, _)| p.ends_with("HwpSummaryInformation"))
        .unwrap();
    doc.extra_streams
        .iter_mut()
        .find(|(p, _)| p == path)
        .unwrap()
        .1
        .clone_from(data);
    let legacy = DocumentCore::from_bytes(&rhwp::serializer::serialize_hwp(&doc).unwrap()).unwrap();
    assert_ne!(points(&original), points(&legacy));
    for source in [&original, &legacy] {
        let expected = points(source);
        assert!(!expected.is_empty());
        let version = summary_version(source).unwrap();
        let hwpx = reopen_as_hwpx(source);
        let saved =
            rhwp::parser::hwp_summary::hwpx_last_saved_with(&hwpx.document().hwpx_aux_entries)
                .unwrap();
        assert_eq!(saved.version, version);
        assert_eq!(points(&hwpx), expected, "HWPX {version}");
        let back = reopen_as_hwp(&hwpx);
        assert_eq!(points(&back), expected, "HWP {version}");
        assert_eq!(summary_version(&back), Some(version));
    }
}

/// HWP5 원본 표식이 없는 HWPX에서도 합성 요약에는 version.xml의 네 숫자만 전한다.
/// 제목 편집으로 속성 집합을 다시 써도 유지하고, 모르는 버전은 추정하거나 자르지 않는다.
#[test]
fn hwpx_summary_keeps_recorded_version_after_title_edit() {
    let source = load("samples/hwpx/form-01.hwpx");
    assert!(!has_hwp5_origin_marker(&source));
    for (raw, expected) in [
        ("13, 0, 1, 123 WIN64LE", Some("13.0.1.123")),
        ("9, 1, 1, 5656", Some("9.1.1.5656")),
        ("unknown", None),
        ("1234567890, 1234567890, 1234567890, 1234567890", None),
    ] {
        let mut doc = source.document().clone();
        let (_, xml) = doc
            .hwpx_aux_entries
            .iter_mut()
            .find(|(p, _)| p == "version.xml")
            .unwrap();
        *xml = format!(r#"<HCFVersion appVersion="{raw}"/>"#).into_bytes();
        let mut hwpx =
            DocumentCore::from_bytes(&rhwp::serializer::serialize_hwpx(&doc).unwrap()).unwrap();
        hwpx.set_document_summary_json(r#"{"title":"제목 교체"}"#)
            .unwrap();
        let back = reopen_as_hwp(&hwpx);
        assert!(has_hwpx_lineage_marker(&back));
        assert_eq!(back.document_summary().title.as_deref(), Some("제목 교체"));
        assert_eq!(summary_version(&back).as_deref(), expected, "{raw}");
        let roundtrip = reopen_as_hwpx(&back);
        let saved =
            rhwp::parser::hwp_summary::hwpx_last_saved_with(&roundtrip.document().hwpx_aux_entries);
        assert_eq!(
            saved.as_ref().map(|v| v.version.as_str()),
            expected,
            "{raw}"
        );
    }
}
