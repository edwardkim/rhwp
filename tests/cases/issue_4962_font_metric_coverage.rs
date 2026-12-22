//! 관계형·고정형: 글꼴 메트릭 coverage 집계의 수량·출처와 입력 불변성을 검사한다.
//! 주석은 2026-12-22T11:26:27+09:00에 갱신했다. 직전 커밋은 ac284bc8972ae2a1d1860d5aac6842e3cd60aed0 (2026-12-04T00:18:51+09:00)이다.
//! 합성 문서와 samples/task-001.hwp의 분석 API 계약이다. 출력 전후 동일성만 비교하며 시각 일치율을 판정하지 않는다.
//! 근거: mydocs/tech/README.md 및 #4962 coverage 분석 API의 검사 본문.
use rhwp::document_core::DocumentCore;
use std::collections::BTreeMap;

fn coverage(core: &DocumentCore) -> (String, serde_json::Value) {
    let raw = core
        .get_font_metric_coverage_analysis_native("{}")
        .expect("font metric coverage aggregate");
    let value = serde_json::from_str(&raw).expect("font metric coverage JSON");
    (raw, value)
}

fn count(value: &serde_json::Value, pointer: &str) -> u64 {
    value
        .pointer(pointer)
        .and_then(serde_json::Value::as_u64)
        .unwrap_or_else(|| panic!("missing count at {pointer}"))
}

fn assert_reconciled(value: &serde_json::Value) {
    let layout = count(value, "/counts/layoutCharacters");
    let coverage = count(value, "/counts/coverageCharacters");
    let not_applicable = count(value, "/counts/notApplicableCharacters");
    let excluded = count(value, "/counts/excludedCharacters");
    assert_eq!(layout, coverage + not_applicable + excluded);
    assert_eq!(count(value, "/counts/truncatedCharacters"), 0);

    let expected_categories = [
        "measured-overlay",
        "identity-alias-hit",
        "metric-surrogate",
        "exact-hit",
        "char-miss",
        "face-miss",
        "heuristic",
    ];
    let categories = value["categories"].as_object().expect("categories");
    assert_eq!(categories.len(), expected_categories.len());
    let category_sum: u64 = expected_categories
        .iter()
        .map(|category| {
            categories[*category]
                .as_u64()
                .unwrap_or_else(|| panic!("missing category {category}"))
        })
        .sum();
    assert_eq!(category_sum, coverage);

    assert_eq!(
        layout,
        count(value, "/joins/joined")
            + count(value, "/joins/layoutOnly")
            + count(value, "/joins/excluded")
    );
    assert_eq!(count(value, "/documents/attempted"), 1);
    assert_eq!(count(value, "/documents/success"), 1);
    for status in [
        "cancelled",
        "drm",
        "empty",
        "encrypted",
        "parser",
        "resource-limit",
        "unsupported",
    ] {
        assert_eq!(count(value, &format!("/documents/failures/{status}")), 0);
    }
    assert_eq!(count(value, "/backends/requested"), 0);
    for status in ["complete", "failed", "notObserved", "unsupported"] {
        assert_eq!(count(value, &format!("/backends/{status}")), 0);
    }

    let legacy_chars: u64 = value["legacyUsage"]
        .as_array()
        .expect("legacy usage")
        .iter()
        .map(|row| row["charCount"].as_u64().expect("legacy charCount"))
        .sum();
    let decision_chars: u64 = value["decisionUsage"]
        .as_array()
        .expect("decision usage")
        .iter()
        .map(|row| row["charCount"].as_u64().expect("decision charCount"))
        .sum();
    assert_eq!(legacy_chars, count(value, "/joins/joined"));
    assert_eq!(decision_chars, legacy_chars);
}

fn assert_private_data_absent(value: &serde_json::Value) {
    const FORBIDDEN_KEYS: [&str; 13] = [
        "absolutePath",
        "blake3",
        "character",
        "codePoint",
        "documentHash",
        "fileName",
        "filename",
        "inputRoot",
        "path",
        "rawTrace",
        "records",
        "riskDocuments",
        "source",
    ];
    match value {
        serde_json::Value::Object(map) => {
            for (key, child) in map {
                assert!(
                    !FORBIDDEN_KEYS.contains(&key.as_str()),
                    "forbidden key: {key}"
                );
                assert_private_data_absent(child);
            }
        }
        serde_json::Value::Array(values) => {
            for child in values {
                assert_private_data_absent(child);
            }
        }
        serde_json::Value::String(text) => {
            assert!(!text.contains("/home/"), "home path leaked");
            assert!(!text.contains("/Users/"), "macOS home path leaked");
            assert!(!text.contains(":\\Users\\"), "Windows home path leaked");
        }
        _ => {}
    }
}

fn width_source_counts(value: &serde_json::Value) -> BTreeMap<String, u64> {
    let mut counts = BTreeMap::new();
    for row in value["decisionUsage"].as_array().expect("decision usage") {
        let source = row["widthSource"].as_str().expect("widthSource");
        *counts.entry(source.to_string()).or_default() +=
            row["charCount"].as_u64().expect("charCount");
    }
    counts
}

fn public_blank_with_font_text(font_name: &str, text: &str) -> DocumentCore {
    use rhwp::model::paragraph::{CharShapeRef, Paragraph};
    use rhwp::model::style::Font;

    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native()
        .expect("public blank template");
    let mut document = core.document().clone();
    assert!(document.doc_info.font_faces.len() >= 7);

    let mut font_ids = [0_u16; 7];
    for (language, faces) in document.doc_info.font_faces.iter_mut().take(7).enumerate() {
        font_ids[language] = u16::try_from(faces.len()).expect("font fixture id");
        faces.push(Font {
            name: font_name.to_string(),
            alt_type: 1,
            ..Default::default()
        });
    }
    let mut char_shape = document
        .doc_info
        .char_shapes
        .first()
        .cloned()
        .expect("blank char shape");
    char_shape.raw_data = None;
    char_shape.font_ids = font_ids;
    let char_shape_id =
        u32::try_from(document.doc_info.char_shapes.len()).expect("char shape fixture id");
    document.doc_info.char_shapes.push(char_shape);

    let mut paragraph = Paragraph::new_empty();
    paragraph.char_shapes = vec![CharShapeRef {
        start_pos: 0,
        char_shape_id,
    }];
    document.sections[0].paragraphs = vec![paragraph];
    core.set_document(document);
    core.insert_text_native(0, 0, 0, text)
        .expect("fixture text insertion");
    core
}

fn trace_width_source_counts(core: &DocumentCore) -> BTreeMap<String, u64> {
    let trace: serde_json::Value = serde_json::from_str(
        &core
            .get_font_decision_trace_native(0, r#"{"maxCharacters":4096}"#)
            .expect("W2 fixture trace"),
    )
    .expect("W2 fixture trace JSON");
    assert_eq!(trace["status"], "complete");
    let mut counts = BTreeMap::new();
    for record in trace["records"].as_array().expect("trace records") {
        let source = record["layoutMetric"]["widthSource"]
            .as_str()
            .expect("trace widthSource");
        *counts.entry(source.to_string()).or_default() += 1;
    }
    counts
}

#[test]
fn mixed_program_metrics_keep_each_decisions_font_names_without_mutating_output() {
    // Ж 는 #8315 이후 함초롬바탕 기호 슬롯 hmtx 보충표로 실제 측정된다. 결측 쪽은
    // 아래 W3 표와 같이 미할당 U+0378 로 만들어 앞으로의 폭 표 보충과 무관하게 둔다.
    let core = public_blank_with_font_text("함초롬바탕", "\u{0378}😀\u{0378}");
    let model = format!("{:?}", core.document());
    let hwp = core.export_hwp_native().unwrap();
    let hwpx = core.export_hwpx_native().unwrap();
    let svg = core.render_page_svg_native(0).unwrap();
    let trace: serde_json::Value = serde_json::from_str(
        &core
            .get_font_decision_trace_native(0, r#"{"maxCharacters":100}"#)
            .unwrap(),
    )
    .unwrap();
    let (_, aggregate) = coverage(&core);
    assert_reconciled(&aggregate);
    assert_private_data_absent(&aggregate);
    assert_eq!(count(&aggregate, "/categories/char-miss"), 2);
    assert_eq!(count(&aggregate, "/categories/exact-hit"), 1);
    let mut expected = BTreeMap::new();
    for record in trace["records"].as_array().unwrap() {
        assert_eq!(record["source"]["status"], "complete");
        let metric = &record["layoutMetric"];
        let key = (
            metric["requestedFace"].as_str().unwrap().to_owned(),
            metric["aliasResolvedFace"].as_str().unwrap().to_owned(),
            metric["metricEntry"].as_u64().unwrap(),
            metric["widthSource"].as_str().unwrap().to_owned(),
            metric["characterMatch"].as_str().unwrap().to_owned(),
        );
        *expected.entry(key).or_insert(0_u64) += 1;
    }
    assert_eq!(
        expected.len(),
        2,
        "실제로 다른 두 프로그램을 소비하는 같은 언어 구간"
    );
    let actual: BTreeMap<_, _> = aggregate["decisionUsage"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            assert_eq!(row["font"], "함초롬바탕", "원문 선언 face는 유지한다");
            (
                (
                    row["metricRequestedFace"].as_str().unwrap().to_owned(),
                    row["metricResolvedFace"].as_str().unwrap().to_owned(),
                    row["metricEntry"].as_u64().unwrap(),
                    row["widthSource"].as_str().unwrap().to_owned(),
                    row["characterMatch"].as_str().unwrap().to_owned(),
                ),
                row["charCount"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        actual, expected,
        "문자별 실제 entry·이름·출처·수량의 W2/W3 대조"
    );
    assert_eq!(format!("{:?}", core.document()), model);
    assert_eq!(core.export_hwp_native().unwrap(), hwp);
    assert_eq!(core.export_hwpx_native().unwrap(), hwpx);
    assert_eq!(core.render_page_svg_native(0).unwrap(), svg);
}

#[test]
fn public_fixture_aggregate_is_deterministic_reconciled_and_private() {
    let core = DocumentCore::from_bytes(include_bytes!("../../samples/task-001.hwp"))
        .expect("public fixture parses");
    let (first_raw, first) = coverage(&core);
    let (second_raw, second) = coverage(&core);
    assert_eq!(first_raw, second_raw);
    assert_eq!(first, second);
    assert_eq!(first["schemaVersion"], 1);
    assert_eq!(first["kind"], "font-metric-coverage-aggregate");
    assert_eq!(first["status"], "complete");
    assert_eq!(first["format"], "hwp");
    assert_reconciled(&first);
    assert_private_data_absent(&first);

    for field in ["legacyProjectionHash", "aggregateHash"] {
        assert_eq!(first[field]["algorithm"], "sha256");
        let digest = first[field]["value"].as_str().expect("SHA-256 digest");
        assert_eq!(digest.len(), 64);
        assert!(digest.bytes().all(|byte| byte.is_ascii_hexdigit()));
    }
    assert_eq!(first["categories"]["identity-alias-hit"], 0);
}

#[test]
fn collector_has_no_w2_page_character_limit() {
    let mut core = DocumentCore::from_bytes(include_bytes!("../../samples/task-001.hwp"))
        .expect("public fixture parses");
    let inserted = "가".repeat(5_000);
    core.insert_text_native(0, 0, 0, &inserted)
        .expect("long paragraph insertion");
    let (_, value) = coverage(&core);
    assert_reconciled(&value);
    assert!(count(&value, "/counts/layoutCharacters") >= 5_000);
    assert_eq!(count(&value, "/counts/truncatedCharacters"), 0);
}

#[test]
fn coverage_query_does_not_mutate_existing_w2_trace() {
    let core = DocumentCore::from_bytes(include_bytes!("../../samples/task-001.hwp"))
        .expect("public fixture parses");
    let before = core
        .get_font_decision_trace_native(0, r#"{"maxCharacters":64}"#)
        .expect("W2 trace before coverage");
    let _ = coverage(&core);
    let after = core
        .get_font_decision_trace_native(0, r#"{"maxCharacters":64}"#)
        .expect("W2 trace after coverage");
    assert_eq!(before, after);
}

#[test]
fn resource_budgets_and_cancellation_fail_without_partial_success() {
    use std::sync::{atomic::AtomicBool, Arc};

    let core = DocumentCore::from_bytes(include_bytes!("../../samples/task-001.hwp"))
        .expect("public fixture parses");
    for options in [
        r#"{"maxWorkUnits":1}"#,
        r#"{"maxAggregateRows":1}"#,
        r#"{"maxOutputBytes":1024}"#,
    ] {
        let error = core
            .get_font_metric_coverage_analysis_native(options)
            .expect_err("resource policy must stop the whole document");
        let message = error.to_string();
        assert!(message.contains("[RESOURCE_LIMIT_EXCEEDED]"), "{message}");
        assert!(!message.contains("\"status\":\"complete\""), "{message}");
    }

    let cancelled = Arc::new(AtomicBool::new(true));
    let error = core
        .get_font_metric_coverage_analysis_with_cancel_native("{}", &cancelled)
        .expect_err("pre-cancelled analysis must not start");
    assert!(error.to_string().contains("[ANALYSIS_CANCELLED]"));

    assert!(core
        .get_font_metric_coverage_analysis_native(r#"{"unknown":1}"#)
        .is_err());
    assert!(core
        .get_font_metric_coverage_analysis_native(r#"{"maxWorkUnits":0}"#)
        .is_err());
    assert!(core
        .get_font_metric_coverage_analysis_native(r#"{"maxNestingDepth":0}"#)
        .is_err());
}

#[test]
fn many_char_shape_boundaries_use_a_linear_merge_walk() {
    use rhwp::model::paragraph::CharShapeRef;

    let mut core = DocumentCore::from_bytes(include_bytes!("../../samples/task-001.hwp"))
        .expect("public fixture parses");
    let inserted = "가".repeat(10_000);
    core.insert_text_native(0, 0, 0, &inserted)
        .expect("adversarial paragraph insertion");
    let mut document = core.document().clone();
    let paragraph = &mut document.sections[0].paragraphs[0];
    paragraph.char_shapes = (0..10_000)
        .map(|start_pos| CharShapeRef {
            start_pos,
            char_shape_id: 0,
        })
        .collect();
    core.set_document(document);

    let raw = core
        .get_font_metric_coverage_analysis_native(
            r#"{"maxWorkUnits":100000,"deadlineMillis":10000}"#,
        )
        .expect("linear walker remains inside deterministic work budget");
    let value: serde_json::Value = serde_json::from_str(&raw).expect("aggregate JSON");
    assert!(count(&value, "/counts/layoutCharacters") >= 10_000);
    assert_reconciled(&value);
}

#[test]
fn public_blank_derived_documents_reach_every_current_positive_category() {
    let cases = [
        ("함초롬바탕", "가", "exact-hit", "embeddedMetric", false),
        (
            "문체부 바탕체",
            "A",
            "exact-hit",
            "metricGlyphFallback",
            false,
        ),
        ("MBatang", "A", "exact-hit", "metricGlyphFallback", false),
        // 실제 cmap 결측 뒤 확인된 대체 face에서 측정한 폭도 coverage 집계에 포함한다.
        // 같은 경로의 U+2024는 개인정보 문서 전 66쪽 Native/fresh WASM에서 검증했다.
        (
            "휴먼명조",
            "\u{2024}",
            "exact-hit",
            "declaredGlyphFallbackMetric",
            true,
        ),
        (
            "KoPub돋움체 Light",
            "가",
            "measured-overlay",
            "kopubTable",
            false,
        ),
        ("본한글", "가", "metric-surrogate", "embeddedMetric", false),
        // 이모지는 설치된 대체 글꼴에서 정상 측정될 수 있다. 미할당 U+0378로
        // 실제 cmap 결측을 만들고, 출력 모양이 아닌 coverage 집계 계약을 검사한다.
        (
            "함초롬바탕",
            "\u{0378}",
            "char-miss",
            "heuristicHalfwidth",
            false,
        ),
        (
            "W3 Missing Face",
            "A",
            "face-miss",
            "heuristicHalfwidth",
            false,
        ),
        // 같은 반각 가운뎃점도 W2에서 메트릭 항목이 있으면 문자 결측, 없으면 글꼴 결측이다.
        (
            "MBatang",
            "\u{FF65}",
            "char-miss",
            "heuristicHalfwidthForm",
            false,
        ),
        (
            "W3 Missing Face",
            "\u{FF65}",
            "face-miss",
            "heuristicHalfwidthForm",
            false,
        ),
        (
            "W3 Missing Face",
            "ㆍ",
            "heuristic",
            "areaDotFallback",
            false,
        ),
    ];
    for (font, text, category, width_source, explicit_glyph_fallback) in cases {
        let mut core = public_blank_with_font_text(font, text);
        if explicit_glyph_fallback {
            // 양성 집계 입력도 실물 66쪽 수용과 같은 명시 공급 계약을 선언한다.
            // 기본 paint 공급을 자연 전진 선택으로 오인하지 않는다.
            core.set_font_environment(Some(
                rhwp::renderer::font_environment::FontEnvironment::from_json(
                    r#"{"id":"coverage-declared-glyph-provider","substitutions":{},"glyphFallbacks":{"휴먼명조":["Haansoft Batang"]}}"#,
                ).unwrap(),
            )).unwrap();
        }
        let (_, value) = coverage(&core);
        assert_reconciled(&value);
        assert_private_data_absent(&value);
        assert_eq!(
            count(&value, &format!("/categories/{category}")),
            1,
            "{category}"
        );
        assert_eq!(
            width_source_counts(&value),
            BTreeMap::from([(width_source.to_string(), 1)]),
            "{category}"
        );
        assert_eq!(
            trace_width_source_counts(&core),
            width_source_counts(&value),
            "W2/W3 decision equivalence: {category}"
        );
        assert_eq!(count(&value, "/categories/identity-alias-hit"), 0);
    }
}

#[test]
fn public_blank_derived_document_keeps_all_non_applicable_width_sources_out_of_coverage() {
    let text = "\u{1100}\u{1161}\u{11AB}\u{FFFC}\u{F081C}\u{2007}\t";
    let core = public_blank_with_font_text("함초롬바탕", text);
    let (_, value) = coverage(&core);
    assert_reconciled(&value);
    assert_private_data_absent(&value);
    // [#7017] `U+F081C` 는 더 이상 `notApplicable`(`hwpPuaFiller`) 이 아니다.
    //
    // 한/글은 이 글자를 반각 점선(`┈`)으로 **그리고 폭을 준다** — 렌더러도
    // `hancom_pua` 표를 따라 그렇게 그렸는데 측정만 0 이었다. 0폭 규칙이 그 문서
    // (`samples/복학원서.hwp`)의 한/글 2020 정본과 5.15px 어긋남이 확인돼 걷혔고,
    // 이제 다른 `hancom_pua` 괘선 조각과 같이 폴백 0.5em(`heuristicHalfwidth`)으로
    // 측정된다. 즉 **실제로 재는 글자**이므로 coverage 대장에 들어가는 것이 맞다.
    //
    //   coverage 1 → 2 · notApplicable 6 → 5 · hwpPuaFiller → heuristicHalfwidth
    assert_eq!(count(&value, "/counts/layoutCharacters"), 7);
    assert_eq!(count(&value, "/counts/coverageCharacters"), 2);
    assert_eq!(count(&value, "/counts/notApplicableCharacters"), 5);

    let expected = BTreeMap::from([
        ("clusterContinuation".to_string(), 2),
        ("literalFigureSpace".to_string(), 1),
        ("canonicalHangulMetric".to_string(), 1),
        ("heuristicHalfwidth".to_string(), 1),
        ("inlineObjectPlaceholder".to_string(), 1),
        ("tabAdvance".to_string(), 1),
    ]);
    assert_eq!(width_source_counts(&value), expected);
    assert_eq!(trace_width_source_counts(&core), expected);
}
