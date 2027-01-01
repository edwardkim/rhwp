//! 관계형·고정형 검사. 원본과 대체 글꼴의 슬래시 전진폭 및 슬래시 네 개의 굵기·자간 순서.
//! 재검증 2026-12-28T12:10:42+09:00. 직전 파일 커밋 7509ef5c85 (2026-12-23T15:58:01+00:00).
//! 통합본 2649a20412d에서 한컴 2020 Print와 비교했다. 2022 호환, PDFium 96 DPI,
//! 색 경계 보정 전 2px 실루엣의 전쪽 최저 일치율이다. 아래 단독 수정본과 구분한다.
//! apec-summary 1쪽 · Native 99.51962%, fresh WASM 99.51695%.
//! 일시/장소와 주최/주관 뒤의 본문 위치를 대조했다.
//! 원문 TSV와 비교 이미지:
//! https://github.com/seo-rii/rhwp/tree/bed32746ca11f13bb05b39e923869b5fcfd621c0/mydocs/pr/assets/issue_536/review-20261228/extra
//! 신축 대괄호 보정 뒤의 인쇄 대조는 #10962 본문에서 별도로 추적한다.
//!
//! 주석 갱신 2026-12-23T01:23:00+09:00. 직전 파일 커밋 2026-12-23T00:35:12+09:00 (24d1009ed935d89b82480f6d02114c800418a9f5).
//! 한양신명조로 바꾼 대조는 합성 입력이라 시각 측정이 없으며, 슬래시의 상대 전진만 비교한다.
//! 주석 갱신 2026-12-19T22:21:09+09:00. 직전 파일 커밋 2026-12-13T10:11:26+09:00 (c824e787283aa91606bedfdb9a1e6ceb9df18775).
//! 이전 단독 수정본의 측정 완료일(KST) Native 2026-12-13, fresh WASM 2026-12-13.
//! PDFium 96 DPI 인쇄 비교. 색상 경계 보정 전 2px 실루엣 raw (`silhouette_raw_match_percent`).
//! `apec-summary.hwpx` (`moe-asia-pacific-2026` 원본 4쪽 발췌), 한컴 2020 Print 기준, 2022 호환.
//! 1쪽 Native 99.41252% / fresh WASM 99.33786%.
//! 전 1쪽 최저 Native 99.41252% / fresh WASM 99.33786%.
//! 당시 근거 `c824e787283:mydocs/pr/assets/institution-096/metrics.json` 및 같은 폴더의 `native.tsv`, `wasm.tsv`, `images/apec-summary/`.
//! 시각 수치는 발췌본의 결과다. 글꼴 프로그램과 표시용 대체 조건을 바꾼 대조는 별도다.
//! 독립 한컴 2020 인쇄본의 영문 글꼴은 HCI Poppy로 선언되고 굴림으로 그려졌다.
//! 두 굵은 슬래시에서 뒤 한글 원점까지의 전진은 125칸 중 73칸(자간 -3%)과 76칸이다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::{
    renderer::{
        font_environment::FontEnvironment,
        layout::{EmbeddedTextMeasurer, TextMeasurer},
        render_tree::{RenderNode, RenderNodeType},
    },
    DocumentCore,
};

fn check_slashes(core: &DocumentCore, source_bold: bool) {
    let page: serde_json::Value =
        serde_json::from_str(&core.get_page_text_layout_native(0).unwrap()).unwrap();
    let mut styles = Vec::new();
    for run in page["runs"].as_array().unwrap() {
        let text = run["text"].as_str().unwrap();
        for (index, ch) in text.chars().enumerate() {
            if ch != '/' {
                continue;
            }
            let shape_id = run["charShapeId"].as_u64().unwrap() as usize;
            let info = &core.document().doc_info;
            let shape = &info.char_shapes[shape_id];
            let latin = &info.font_faces[1][shape.font_ids[1] as usize];
            assert_eq!(latin.name, "HCI Poppy");
            assert_eq!(latin.alt_type, 2);
            assert_eq!(run["bold"], shape.bold, "윤곽의 굵기는 유지된다");
            styles.push((shape.bold, shape.spacings[1]));

            // 원본 HFT의 굵은 슬래시는 151/512em이다. 대체 인쇄한 슬래시는
            // 같은 쪽의 보통 슬래시와 같은 605/1000em에 원본 자간을 적용한다.
            let em = if shape.bold && source_bold {
                151.0 / 512.0
            } else {
                605.0 / 1000.0
            };
            let size = run["fontSize"].as_f64().unwrap();
            let expected = size * (1.0 + f64::from(shape.spacings[1]) / 100.0) * em;
            let x = |i: usize| run["charX"][i].as_f64().unwrap();
            let advance = x(index + 1) - x(index);
            // charX는 각 경계를 소수 한 자리로 직렬화하고 조판은 장치 격자를 쓴다.
            assert!(
                (advance - expected).abs() < 0.16,
                "{text} 중 슬래시의 전진 {advance}, 기대값 {expected}"
            );
        }
    }
    assert_eq!(styles, [(true, -3), (true, -3), (true, 0), (false, 0)]);
}

fn check_display_substitution(core: &mut DocumentCore, source_bold: bool) {
    core.set_font_environment(None).unwrap();
    check_slashes(core, source_bold);
    let env = FontEnvironment::from_json(
        r#"{
            "id":"poppy-print-display",
            "preserveSourceMetrics":true,
            "substitutions":{
                "휴먼명조":"NotoSansKR-Regular",
                "HCI Poppy":"NotoSerifKRExtraLight-Regular"
            },
            "glyphFallbacks":{"NotoSansKR-Regular":["HCR Batang"]}
        }"#,
    )
    .unwrap();
    core.set_font_environment(Some(env)).unwrap();
    check_slashes(core, source_bold);
    core.set_font_environment(None).unwrap();
}

#[test]
fn substitute_print_uses_the_regular_poppy_slash_with_substituted_human_myeongjo() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/institution-rendering/apec-summary.hwpx");
    let mut core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    core.set_hangul2024_compat(false);
    check_display_substitution(&mut core, false);

    // 지역교육 안내문 한컴 2020 Print의 한글 슬롯은 HFT로 기록됐다.
    // 실제 인쇄는 같은 굴림 대체이며 125칸 중 76칸을 전진한다.
    let mut source = core.document().clone();
    for face in &mut source.doc_info.font_faces[0] {
        if face.name == "휴먼명조" && face.alt_type == 1 {
            face.alt_type = 2;
        }
    }
    core.set_document(source);
    check_display_substitution(&mut core, false);

    // 실제 원본 HFT 프로그램을 지정한 경우까지 보통 폭으로 바꾸지 않는다.
    let mut original = core.document().clone();
    for face in &mut original.doc_info.font_faces[0] {
        if face.name == "휴먼명조" && face.alt_type == 2 {
            face.native_program = Some(rhwp::model::style::NativeFontProgram::HumanMyeongJo);
        }
    }
    core.set_document(original);
    check_display_substitution(&mut core, true);
}

/// 줄 배분을 빼고 굵은 슬래시의 글자 모양과 자체 전진만 읽는다.
fn bold_slash_advances(core: &DocumentCore) -> Vec<(Option<u32>, f64)> {
    let tree = core.build_page_render_tree(0).unwrap();
    let mut stack: Vec<&RenderNode> = vec![&tree.root];
    let mut advances = Vec::new();
    while let Some(node) = stack.pop() {
        stack.extend(node.children.iter().rev());
        let RenderNodeType::TextRun(run) = &node.node_type else {
            continue;
        };
        if !run.style.bold || !run.text.contains('/') {
            continue;
        }
        let mut style = run.style.clone();
        style.extra_char_spacing = 0.0;
        let advance = EmbeddedTextMeasurer.compute_char_positions("/", &style)[1];
        advances.push((run.char_shape_id, advance));
    }
    advances
}

/// 한양신명조 HFT는 원본 프로그램을 지정하지 않아도 HFT 메트릭 이름을 가진다.
/// 그 선언만으로 대체 인쇄의 슬래시 전진이 원본 HCI Poppy 폭으로 바뀌지 않는다.
#[test]
fn declared_hanyang_myeongjo_keeps_the_substitute_poppy_slash() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/institution-rendering/apec-summary.hwpx");
    let mut core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    core.set_hangul2024_compat(false);
    let substitute = bold_slash_advances(&core);
    assert!(!substitute.is_empty(), "굵은 HCI Poppy 슬래시");

    let mut source = core.document().clone();
    for face in &mut source.doc_info.font_faces[0] {
        if face.name == "휴먼명조" {
            face.name = "한양신명조".into();
            face.alt_type = 2;
        }
    }
    core.set_document(source);
    assert_eq!(bold_slash_advances(&core), substitute);
}
