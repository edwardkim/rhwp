//! 관계형 검사. 2026-12-26에 윤고딕의 빈칸 옵션과 비공백 글자의 전진을 구분했다.
//! 직전 파일 커밋 08fa53556a25b9bef7b349a8e12295280c359ebe (2026-12-23T16:00:27+00:00).
//! 관계형. 갱신 2026-12-23T10:29:02+09:00. 직전 변경 dc1096c887f62e50dc4c634da7171b99f2f17b81 (2026-12-23T01:35:32+09:00).
//! 표기용 ID로 원본 CFF를 고른 합성 문서에서 한컴바탕 대체 선언의 유무가 전진을 바꾸지 않는지 대조한다.
//! 이 조합의 독립 인쇄본은 없어 절대 폭은 단언하지 않는다.
//! 관계형. 갱신 2026-12-23T01:28:00+09:00. 직전 변경 21fbc6b2c30d3a1ad0f0fbc782ea2ed2650f2f06 (2026-12-23T00:36:40+09:00).
//! 윤명조320을 표시용으로만 치환한 합성 문서에서도 선언한 한컴바탕의 기호 전진이 유지되는지 대조한다.
//! 관계형. 갱신 2026-12-20T13:42:31+09:00. 직전 변경 00625741c377ab5e4868f952576c269fa3e41ff9 (2026-12-20T10:32:28+09:00).
//! 합성한 문서 슬롯에서 조회 이름 유무에 따라 선택한 프로그램의 폭이 달라지지 않는지 확인한다.
//! 관계형. 갱신 2026-12-20T10:25:01+09:00. 직전 변경 ee8131da9e183e8c9141e301f54f5ae50f5d3bdd (2026-12-20T09:59:09+09:00).
//! 표기용 ID로 직접 선택한 CFF 프로그램에서 기본 영문 이름의 유무만 다른 두 합성 문서의 전진을 비교한다.
//! 이 조합의 독립 인쇄본은 없어 실제 글꼴 바이트의 진위나 절대 폭을 단언하지 않는다.
//! 관계형. 주석 갱신 2026-12-20T09:34:55+09:00. 직전 파일 변경 b613b1f7a6f6edc94133d9d22827a4fa2bae15c1 (2026-12-20T08:56:22+09:00).
//! #8480 한컴 2024 Print의 65·72·74쪽 제목과 121·123쪽 꼬리말, #2809 한컴 2020 Print의
//! 첫 쪽에서 같은 기본 영문 이름의 윤고딕 320·330은 원본이 없을 때 한컴바탕으로 진행한다.
//! #2809 원본은 samples/issues/2809/jubo_20260104.hwp, 정본은 pdf/issue-2809-jubo_20260104-2020.pdf이다.
//! 별도 프로그램 선택과 글꼴 이름 불일치를 합성해 공급 우선순위를 확인한다. 합성 입력의 독립 출력은 없다.
//! 관계형. 주석 갱신 2026-12-20T08:53:30+09:00. 직전 변경 6ad165df94f8e9be74b4e0155f651bde19e80f80 (2026-12-20T08:39:46+09:00).
//! 같은 인쇄본 47·72·74쪽의 윤고딕310 하이픈 36개는 한글·영문 묶음 모두 한컴바탕 전진이다.
//! 표시 치환과 실제 프로그램 선택을 구별하는 합성 입력도 공개 글자별 결정 추적으로 대조한다.
//! 관계형. 윤명조320의 일반체에서 인쇄로 확인한 기호만 선언된 한컴바탕의 전진과 대조한다.
//! 주석 갱신 2026-12-20T08:39:10+09:00. 직전 변경 c73a3a50bdad13c6ec8079b53506fc62e4995313 (2026-12-20T06:57:20+09:00).
//! 같은 Print 10·20·22·40쪽의 F3 CID 19/738/736은 각각 ※, ∼, ‧이고
//! hmtx는 780/1024, 1024/1024, 178/1024 em이다. 절대 좌표는 고정하지 않는다.
//! 주석을 2026-12-20T06:20:37+09:00에 갱신했다. 최초 추가는 552aef1ff2e (2026-12-20T06:04:04+09:00)이다.
//! saved/blank2010.hwp에서 글꼴과 본문을 합성해 공급자·전진 관계만 검사한다.
//! 원본 문서의 Native·fresh WASM 실루엣은 별도로 확인한다.
//! 독립 대조 근거는 samples/issue8480/prism-1351000-202000035.hwp와
//! pdf/issue8480/prism-1351000-202000035-2024.pdf의 9·10·21·44·51·56·71쪽이다.
//! PDFium으로 확인한 15개 모두 Haansoft Batang의 1.68pt 전진을 쓴다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::{
    model::style::{Font, SubstFont},
    renderer::font_environment::FontEnvironment,
    DocumentCore,
};
use serde_json::Value;

fn styled_document(
    primary: &str,
    fallback: Option<&str>,
    bold: bool,
    italic: bool,
    kind: u8,
    sub_kind: u8,
) -> DocumentCore {
    let mut core = DocumentCore::from_bytes(include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/saved/blank2010.hwp"
    )))
    .unwrap();
    let mut doc = core.document().clone();
    for f in doc.doc_info.font_faces.iter_mut().flatten() {
        *f = Font {
            name: primary.into(),
            alt_type: kind,
            alt_name: fallback.map(str::to_owned),
            subst_font: fallback.map(|face| SubstFont {
                face: face.into(),
                font_type: sub_kind,
                ..Default::default()
            }),
            ..Default::default()
        };
    }
    for st in &mut doc.doc_info.char_shapes {
        st.bold = bold;
        st.italic = italic;
    }
    core.set_document(doc);
    core.set_hangul2024_compat(true);
    core
}

fn trace(core: &mut DocumentCore, text: &str) -> Value {
    core.insert_text_native(0, 0, 0, text).unwrap();
    serde_json::from_str(&core.get_font_decision_trace_native(0, "{}").unwrap()).unwrap()
}

fn glyph<'a>(trace: &'a Value, ch: &str) -> &'a Value {
    &trace["records"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["source"]["character"] == ch)
        .unwrap()["layoutMetric"]
}

#[test]
fn declared_hancom_batang_owns_verified_regular_symbols() {
    let verified = Some("한컴바탕");
    let original = "-윤명조320";
    let metric_trace = |primary: &str, fallback: Option<&str>, bold, italic, kind, sub_kind| {
        let mut core = styled_document(primary, fallback, bold, italic, kind, sub_kind);
        trace(&mut core, "․※∼‧ 1종")
    };
    let trace = metric_trace(original, verified, false, false, 1, 1);
    let reference = metric_trace("Haansoft Batang", None, false, false, 1, 1);
    let symbols = ["․", "※", "∼", "‧"];
    for negative in [
        metric_trace(original, None, false, false, 1, 1),
        metric_trace(original, Some("Arial"), false, false, 1, 1),
        metric_trace("Any Unknown", verified, false, false, 1, 1),
        metric_trace(original, verified, true, false, 1, 1),
        metric_trace(original, verified, false, true, 1, 1),
        metric_trace(original, verified, false, false, 2, 1),
        metric_trace(original, verified, false, false, 0, 1),
        metric_trace(original, verified, false, false, 1, 2),
        metric_trace(original, verified, false, false, 1, 0),
        metric_trace("-윤명조320,한컴바탕", None, false, false, 1, 1),
    ] {
        for ch in symbols {
            let other = glyph(&negative, ch);
            assert_ne!(other["widthSource"], "metricGlyphFallback", "{ch}: {other}");
        }
    }
    // 원본 폭을 보존하는 표시용 치환은 선언한 대체 프로그램의 전진을 바꾸지 않는다.
    let displayed = {
        let mut core = styled_document(original, verified, false, false, 1, 1);
        core.set_font_environment(Some(FontEnvironment::from_json(
            r#"{"id":"display","preserveSourceMetrics":true,"substitutions":{"-윤명조320":"NotoSerifKR-Regular"}}"#,
        ).unwrap())).unwrap();
        self::trace(&mut core, "․※∼‧ 1종")
    };
    for trace in [&trace, &displayed] {
        for ch in symbols {
            let actual = glyph(trace, ch);
            assert_eq!(
                actual["widthSource"], "metricGlyphFallback",
                "{ch}: {actual}"
            );
            assert_eq!(actual["aliasResolvedFace"], "Haansoft Batang", "{ch}");
            assert_eq!(
                actual["baseAdvanceHwpunit"],
                glyph(&reference, ch)["baseAdvanceHwpunit"],
                "{ch}"
            );
        }
    }
}

#[test]
fn yoon_gothic_latin_slot_preserves_hyphen_advance_across_display_fonts() {
    let text = "한-글 F-14";
    let mut direct = styled_document("Haansoft Batang", None, false, false, 1, 1);
    let reference = trace(&mut direct, text);
    let advances = |trace: &Value| {
        trace["records"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|run| run["source"]["character"] == "-")
            .map(|run| {
                let m = &run["layoutMetric"];
                (
                    m["aliasResolvedFace"].as_str().unwrap().to_owned(),
                    m["finalAdvanceHwpunit"].as_i64().unwrap(),
                )
            })
            .collect::<Vec<_>>()
    };
    let expected = advances(&reference);
    assert_eq!(expected.len(), 2);
    let source = "-윤고딕310";
    let declared = Some("한컴바탕");
    for env in [
        None,
        Some(
            r#"{"id":"display","preserveSourceMetrics":true,"substitutions":{"-윤고딕310":"NotoSansKR-Regular"}}"#,
        ),
    ] {
        let mut core = styled_document(source, declared, false, false, 1, 1);
        if let Some(spec) = env {
            core.set_font_environment(Some(FontEnvironment::from_json(spec).unwrap()))
                .unwrap();
        }
        assert_eq!(advances(&trace(&mut core, text)), expected);
    }
    let mut selected = styled_document(source, declared, false, false, 1, 1);
    selected.set_font_environment(Some(FontEnvironment::from_json(
        r#"{"id":"selected","preserveSourceMetrics":true,"substitutions":{"-윤고딕310":"Arial"},"trueTypeFaces":["Arial"]}"#
    ).unwrap())).unwrap();
    let mut embedded = styled_document(source, declared, false, false, 1, 1);
    let mut doc = embedded.document().clone();
    for face in &mut doc.doc_info.font_faces[1] {
        face.is_embedded = true;
    }
    embedded.set_document(doc);
    for mut other in [
        selected,
        embedded,
        styled_document(source, None, false, false, 1, 1),
        styled_document(source, declared, true, false, 1, 1),
        styled_document(source, declared, false, true, 1, 1),
        styled_document(source, declared, false, false, 2, 1),
    ] {
        let unrelated = advances(&trace(&mut other, text));
        assert_eq!(unrelated.len(), expected.len());
        assert_ne!(unrelated, expected);
    }
}

/// 원본 CFF를 고르면 그 폭을 쓰고, 화면용 웹폰트를 고르면 선언한 한컴바탕의 폭을 유지한다.
#[test]
fn selected_source_cff_keeps_its_advance_over_the_declared_substitute() {
    let measure = |mut core: DocumentCore| {
        let metrics = trace(&mut core, "표-3 F2");
        ["-", "3", "F", "2"].map(|ch| glyph(&metrics, ch)["finalAdvanceHwpunit"].as_i64().unwrap())
    };
    let expected = measure(styled_document("Haansoft Batang", None, false, false, 1, 1));
    for source in ["산돌명조 L", "-윤고딕310"] {
        let with_program = |declared: Option<&str>, query: &str| {
            let mut core = styled_document(source, declared, false, false, 1, 1);
            let config = serde_json::json!({
                "id": "catalog", "preserveSourceMetrics": true,
                "substitutions": { source: query },
                "selectedPrograms": { source: {
                    "query": query, "family": query, "programId": "font-catalog",
                    "openTypeCff": true
                } },
            });
            core.set_font_environment(Some(
                FontEnvironment::from_json(&config.to_string()).unwrap(),
            ))
            .unwrap();
            measure(core)
        };
        let declared = Some("한컴바탕");
        let original = with_program(declared, source);
        assert_ne!(original, expected, "{source}");
        assert_eq!(original, with_program(None, source), "{source}");
        assert_eq!(
            with_program(declared, "Pretendard-Regular"),
            expected,
            "{source}"
        );
    }
}

#[test]
fn missing_yoon_gothic_print_metrics_require_the_matching_legacy_name() {
    let measure = |mut core: DocumentCore| {
        let metrics = trace(&mut core, "표-3 F2");
        ["-", "3", "F", "2"].map(|ch| glyph(&metrics, ch)["finalAdvanceHwpunit"].as_i64().unwrap())
    };
    let expected = measure(styled_document("Haansoft Batang", None, false, false, 1, 1));
    for (source, default) in [("-윤고딕320", "YDIYGO320"), ("-윤고딕330", "YDIYGO330")] {
        let sample = |bold, italic, edit: fn(&mut Font)| {
            let mut core = styled_document(source, None, bold, italic, 1, 1);
            let mut doc = core.document().clone();
            for font in doc.doc_info.font_faces.iter_mut().flatten() {
                font.default_name = Some(default.into());
                edit(font);
            }
            core.set_document(doc);
            core
        };
        let regular = || sample(false, false, |_| {});
        let with_supply = |target: Option<&str>, installed: Option<&str>| {
            let mut core = regular();
            let mut env = serde_json::json!({
                "id": "fallback",
                "preserveSourceMetrics": true,
                "substitutions": {},
            });
            if let Some(face) = target {
                env["substitutions"][source] = face.into();
            }
            if let Some(face) = installed {
                env["trueTypeFaces"] = serde_json::json!([face]);
            }
            core.set_font_environment(Some(FontEnvironment::from_json(&env.to_string()).unwrap()))
                .unwrap();
            core
        };
        // 카탈로그의 표기 ID는 해시가 아니어도 유효한 프로그램 선택이다.
        let with_cff = |mut core: DocumentCore| {
            let programs = serde_json::json!([{
                "query": source, "family": source, "programId": "yoon-catalog",
                "openTypeCff": true
            }]);
            let supply = FontEnvironment::from_available_programs(
                &core.document().doc_info,
                &programs.to_string(),
            )
            .unwrap();
            let recorded = serde_json::to_value(supply.as_ref().unwrap()).unwrap();
            assert_eq!(recorded["selectedPrograms"][source]["query"], source);
            core.set_font_environment(supply).unwrap();
            measure(core)
        };
        assert_eq!(
            with_cff(regular()),
            with_cff(sample(false, false, |f| f.default_name = None)),
            "{source} CFF",
        );
        // 이전 문서 슬롯에는 programId만 있고 조회 이름은 없을 수 있다.
        let with_slot = |mut core: DocumentCore, with_query: bool| {
            let entries: Vec<_> = (0..core.document().doc_info.font_faces[1].len())
                .map(|id| {
                    let mut entry = serde_json::json!({
                        "languageSlot": 1, "fontId": id, "source": source,
                        "target": "Pretendard-Regular", "programId": "latin-catalog"
                    });
                    if with_query {
                        entry["query"] = "Pretendard-Regular".into();
                    }
                    entry
                })
                .collect();
            let config = serde_json::json!({
                "id": "latin-slot", "preserveSourceMetrics": true,
                "substitutions": {}, "documentSubstitutions": entries
            });
            core.set_font_environment(Some(
                FontEnvironment::from_json(&config.to_string()).unwrap(),
            ))
            .unwrap();
            measure(core)
        };
        let scoped = with_slot(regular(), true);
        assert_ne!(scoped, expected, "{source}");
        assert_eq!(with_slot(regular(), false), scoped, "{source}");
        // 빈칸 옵션을 켜도 하이픈·숫자·영문의 전진은 바뀌지 않는다.
        let with_font_space = |mut core: DocumentCore| {
            let mut doc = core.document().clone();
            for shape in &mut doc.doc_info.char_shapes {
                shape.use_font_space = true;
            }
            core.set_document(doc);
            core
        };
        assert_eq!(measure(with_font_space(regular())), expected, "{source}");
        // 공백 자체의 전진은 기존 글꼴별 빈칸 계산을 따른다.
        let space_advance = |core| {
            let evidence = trace(&mut with_font_space(core), "A B");
            glyph(&evidence, " ")["finalAdvanceHwpunit"]
                .as_i64()
                .unwrap()
        };
        assert_eq!(
            space_advance(regular()),
            space_advance(sample(false, false, |f| f.default_name = None)),
            "{source} useFontSpace",
        );
        assert_eq!(measure(regular()), expected, "{source}");
        assert_eq!(
            measure(with_supply(Some("NotoSansKR-Regular"), None)),
            expected,
            "{source}"
        );
        for other in [
            sample(false, false, |f| f.default_name = None),
            sample(false, false, |f| f.default_name = Some("YDIYGO310".into())),
            sample(false, false, |f| f.alt_type = 2),
            sample(false, false, |f| f.is_embedded = true),
            sample(false, false, |f| f.alt_name = Some("함초롬바탕".into())),
            sample(false, false, |f| {
                f.subst_font = Some(SubstFont {
                    face: "함초롬바탕".into(),
                    font_type: 1,
                    ..Default::default()
                });
            }),
            sample(true, false, |_| {}),
            sample(false, true, |_| {}),
            with_supply(Some("Arial"), Some("Arial")),
            with_supply(Some(source), Some(source)),
            with_supply(None, Some(source)),
            with_supply(None, Some(default)),
        ] {
            assert_ne!(measure(other), expected, "{source}");
        }
    }
}
