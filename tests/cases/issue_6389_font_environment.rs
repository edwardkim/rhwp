//! 명시적 폰트 환경 선언의 유효성과 편집 batch 경계를 검증한다.
//! KoPub 미설치 환경의 대체 출력·폭·재조판 회귀는 작업지시자 요청으로 제거했다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::{renderer::font_environment::FontEnvironment, DocumentCore};
use serde_json::json;

fn environment() -> FontEnvironment {
    FontEnvironment::from_json(
        r#"{"id":"explicit-substitution","substitutions":{"원본글꼴":"대체글꼴"}}"#,
    )
    .unwrap()
}

#[test]
fn issue_6389_environment_rejects_invalid_declarations_and_active_batches() {
    for invalid in [
        json!({"id":"", "substitutions":{}}),
        json!({"id":"x", "substitutions":{"원본글꼴":""}}),
        json!({"id":"x", "substitutions":{"원본글꼴":"대체글꼴,serif"}}),
        json!({"id":"x", "substitutions":{" 원본글꼴":"대체글꼴"}}),
        json!({"id":"x", "substitutions":{}, "typo":true}),
        json!({"id":"x", "substitutions":{}, "glyphFallbacks":{"휴먼명조":[]}}),
        json!({"id":"x", "substitutions":{}, "glyphFallbacks":{"휴먼명조":["HCR Batang,serif"]}}),
        json!({"id":"x", "substitutions":{}, "glyphFallbacks":{"휴먼명조":["휴먼명조"]}}),
        json!({"id":"x", "substitutions":{}, "glyphFallbacks":{"휴먼명조":["HCR Batang", "HCR Batang"]}}),
    ] {
        assert!(FontEnvironment::from_json(&invalid.to_string()).is_err());
    }
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.begin_batch_native().unwrap();
    assert!(core.set_font_environment(Some(environment())).is_err());
    assert!(core.font_environment().is_none());
}

#[test]
fn same_family_print_slots_keep_independent_advance_policies() {
    // #9817, 한컴 2020 Print 339쪽: 'VI.'는 굴림이 원본 전진을 보존해
    // 그리며, 기호 슬롯 '‧'는 한컴바탕의 178/1024em으로 전진한다.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let path = root.join("samples/issue9817/06542_seongnam_management_evaluation.hwp");
    let mut core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    let declaration = std::fs::read_to_string(root.join(
        "mydocs/pr/assets/issues-oldest-batch12-20261221/9817/seongnam-management-2020-print-font-environment.json",
    )).unwrap();
    let scoped: serde_json::Value = serde_json::from_str(&declaration).unwrap();
    let mut preserved = scoped.clone();
    preserved["documentSubstitutions"][1]
        .as_object_mut()
        .unwrap()
        .remove("preserveSourceMetrics");
    let advances = |core: &DocumentCore| {
        let trace: serde_json::Value = serde_json::from_str(
            &core
                .get_font_decision_trace_native(338, r#"{"maxCharacters":200}"#)
                .unwrap(),
        )
        .unwrap();
        let records = trace["records"].as_array().unwrap();
        let advance = |character: char| {
            let record = records
                .iter()
                .find(|record| record["source"]["codePoint"] == u32::from(character))
                .unwrap();
            record["layoutMetric"]["baseAdvanceHwpunit"]
                .as_f64()
                .unwrap()
        };
        (advance('V'), advance('‧'))
    };
    core.set_font_environment(Some(
        FontEnvironment::from_json(&preserved.to_string()).unwrap(),
    ))
    .unwrap();
    let original = advances(&core);
    core.set_font_environment(Some(FontEnvironment::from_json(&declaration).unwrap()))
        .unwrap();
    let changed = advances(&core);
    assert_eq!(original.0, changed.0, "영문 원본 전진을 보존한다");
    assert!(
        (changed.1 - 2000.0 * 178.0 / 1024.0).abs() <= 1.0,
        "기호 공급 전진: {changed:?}"
    );
    assert!(
        original.1 > changed.1,
        "구형 원본 반각 전진과 공급 전진을 구분한다"
    );
}
