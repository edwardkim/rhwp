//! 관계형: 기호 슬롯 한양신명조(HFT) 글머리표 `•` 의 전진과 글자 크기·인쇄 공급자의 관계.
//! 주석 갱신: 2026-12-09T19:20:00+09:00 (새 파일).
//! 2026-12-09 측정(96 DPI, `--compat 2024`, `silhouette_raw_match_percent`, 한컴 글꼴이 없는
//! Linux 호스트의 저장소 웹폰트 공급)의 Native / fresh WASM raw(%).
//!
//! mode4 최종보고서(`samples/issue8481/1051000-201000050_mode4_final_report.hwp`, 기준
//! `pdf/issue8481/1051000-201000050_mode4_final_report-2024.pdf`, 인쇄 환경
//! `mydocs/pr/assets/issue_10127/mode4-hwp2024-print-environment.json` 선언):
//! 329쪽 99.11/99.13, 358쪽 99.72/99.74. 전 431쪽 최저는 Native 347쪽 98.05, fresh WASM
//! 347쪽 98.11.
//!
//! 2024work(`pdf/middle-text-insertion/2024work-middle-edited.hwpx`, 기준
//! `pdf/middle-text-insertion/2024work-middle-edited-2024.pdf`, 환경 선언 없음):
//! 25쪽 98.96/99.01. 전 26쪽 최저는 Native 7쪽 98.02, fresh WASM 19쪽 98.05.
//!
//! 근거: mydocs/pr/assets/issue_10127/README.md.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::font_environment::FontEnvironment;
use serde_json::Value;

const MODE4: &str = "samples/issue8481/1051000-201000050_mode4_final_report.hwp";
const WORK2024: &str = "pdf/middle-text-insertion/2024work-middle-edited.hwpx";

/// mode4 기준 PDF 의 인쇄 환경: `HCI Poppy` 가 없어 영문 슬롯의 한양신명조·HCI Poppy 를
/// 굴림이 공급했다(기준 PDF 의 `HCI Poppy` 글꼴 객체는 굴림 글리프다, #10081).
/// 공급 프로그램 자체는 필요하지 않다: 선언만으로 조판 폭이 정해진다.
const MODE4_PRINT_ENVIRONMENT: &str = r#"{
  "id": "mode4-hwp2024-print-latin-gulim",
  "preserveSourceMetrics": true,
  "substitutions": {"굴림": "Gulim"},
  "trueTypeFaces": ["Gulim"],
  "documentSubstitutions": [
    {"languageSlot": 1, "fontId": 13, "source": "한양신명조", "target": "Gulim", "query": "Gulim", "programId": "pdf-embedded-hci-poppy-gulim"},
    {"languageSlot": 1, "fontId": 18, "source": "HCI Poppy", "target": "Gulim", "query": "Gulim", "programId": "pdf-embedded-hci-poppy-gulim"}
  ]
}"#;

fn open(sample: &str) -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(sample);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    let mut core =
        DocumentCore::from_bytes(&bytes).unwrap_or_else(|e| panic!("parse {sample}: {e:?}"));
    // 두 기준 PDF 는 모두 한/글 2024 Print 다.
    core.set_hangul2024_compat(true);
    core
}

/// 1-기준 쪽의 기호 슬롯 한양신명조 `•` 글꼴 결정 기록.
fn bullets(core: &DocumentCore, page: u32) -> Vec<Value> {
    let trace: Value = serde_json::from_str(
        &core
            .get_font_decision_trace_native(page - 1, r#"{"maxCharacters":4096}"#)
            .expect("글꼴 결정 기록"),
    )
    .expect("JSON");
    trace["records"]
        .as_array()
        .expect("records")
        .iter()
        .filter(|record| {
            record["source"]["codePoint"] == 0x2022
                && record["document"]["face"] == "한양신명조"
                && record["document"]["languageSlot"] == 5
        })
        .cloned()
        .collect()
}

fn latin_face(core: &DocumentCore, record: &Value) -> String {
    let info = &core.document().doc_info;
    let shape = &info.char_shapes[record["source"]["charShapeId"].as_u64().unwrap() as usize];
    info.font_faces[1][shape.font_ids[1] as usize].name.clone()
}

/// 한컴 2024 Print(데스크톱) 25쪽: `•` 는 `Haansoft Batang` 으로 그리고 474/1024em 전진한다.
/// 인쇄 환경을 선언하지 않으면 이 계약을 쓴다. 표시 대체 글꼴이 `•` 를 가졌는지는 보지 않는다.
#[test]
fn undeclared_print_environment_uses_the_hancom_batang_bullet_advance() {
    let core = open(WORK2024);
    let shapes = &core.document().doc_info.char_shapes;
    let bullets = bullets(&core, 25);
    assert!(bullets.len() >= 4, "25쪽 글머리표 {}개", bullets.len());
    for record in &bullets {
        assert_eq!(latin_face(&core, record), "HCI Poppy");
        let em =
            f64::from(shapes[record["source"]["charShapeId"].as_u64().unwrap() as usize].base_size);
        let metric = &record["layoutMetric"];
        assert_eq!(metric["widthSource"], "metricGlyphFallback");
        assert_eq!(metric["aliasResolvedFace"], "Haansoft Batang");
        let advance = metric["baseAdvanceHwpunit"].as_f64().expect("전진");
        assert!(
            (advance - em * 474.0 / 1024.0).abs() <= 1.0,
            "• 전진 {advance} = 474/1024em({em})"
        );
    }
}

/// 같은 글자 모양(영문 HCI Poppy, 기호 한양신명조)이어도 영문 슬롯을 굴림이 공급한 인쇄
/// 환경의 한컴 2024 Print 는 그 굴림으로 `•` 를 그리고 원본 칸 1em 을 전진한다.
/// mode4 329쪽: 12pt 에서 `•` 원점 95.88pt → 공백 106.68pt → 첫 한글 112.08pt.
/// 358쪽(영문 슬롯도 한양신명조): 11pt 에서 `•` 원점 268.92pt → 첫 한글 279.96pt.
#[test]
fn latin_gulim_print_environment_keeps_the_one_em_bullet_cell() {
    let mut core = open(MODE4);
    core.set_font_environment(Some(
        FontEnvironment::from_json(MODE4_PRINT_ENVIRONMENT).expect("글꼴 환경"),
    ))
    .expect("글꼴 환경 적용");
    let shapes = &core.document().doc_info.char_shapes;
    for (page, latin, least) in [(329, "HCI Poppy", 8), (358, "한양신명조", 1)] {
        let bullets = bullets(&core, page);
        assert!(
            bullets.len() >= least,
            "{page}쪽 글머리표 {}개",
            bullets.len()
        );
        for record in &bullets {
            assert_eq!(latin_face(&core, record), latin, "{page}쪽 영문 슬롯");
            let em = f64::from(
                shapes[record["source"]["charShapeId"].as_u64().unwrap() as usize].base_size,
            );
            assert_eq!(
                record["layoutMetric"]["baseAdvanceHwpunit"].as_f64(),
                Some(em),
                "{page}쪽 • 전진 = 1em"
            );
        }
    }
}

/// 환경을 선언하지 않은 mode4 는 데스크톱 계약을 쓴다. 호스트의 표시 대체 글꼴에 따라
/// Native 와 fresh WASM 의 전진이 갈리지 않는다.
#[test]
fn undeclared_mode4_bullets_do_not_depend_on_the_display_substitute() {
    let core = open(MODE4);
    let bullets = bullets(&core, 329);
    assert!(bullets.len() >= 8, "329쪽 글머리표 {}개", bullets.len());
    for record in &bullets {
        assert_eq!(record["layoutMetric"]["widthSource"], "metricGlyphFallback");
        assert_eq!(
            record["layoutMetric"]["aliasResolvedFace"],
            "Haansoft Batang"
        );
    }
}
