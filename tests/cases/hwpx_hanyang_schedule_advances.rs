//! 관계형 검사. 세 보도자료의 일정과 원문 숫자 순서 및 굵기별 전진폭 비교.
//! 재검증 2026-12-28T12:10:42+09:00. 직전 파일 커밋 a19473aa33 (2026-12-23T16:00:40+00:00).
//! 통합본 2649a20412d에서 한컴 2020 Print와 비교했다. 2022 호환, PDFium 96 DPI,
//! 색 경계 보정 전 2px 실루엣의 전쪽 최저 일치율이다. 아래 단독 수정본과 구분한다.
//! nics-young-farmers-2026 3쪽 · Native 98.88906%, fresh WASM 98.85077%.
//! nias-dairy-farm-visit-2025 3쪽 · Native 99.43327%, fresh WASM 99.46573%.
//! nias-flood-response-2025 3쪽 · Native 99.09326%, fresh WASM 99.00639%.
//! 세 문서의 일정을 확인했다. 전각 물결표가 인쇄본보다 아래에 놓이는 경우가 남는다.
//! 원문 TSV와 비교 이미지:
//! https://github.com/seo-rii/rhwp/tree/bed32746ca11f13bb05b39e923869b5fcfd621c0/mydocs/pr/assets/issue_536/review-20261228/extra
//! 신축 대괄호 보정 뒤의 인쇄 대조는 #10962 본문에서 별도로 추적한다.
//!
//! 주석 갱신 2026-12-23T01:28:00+09:00. 직전 파일 커밋 2026-12-23T00:37:35+09:00 (b9481b382c8b0501f8ac2e5efe8a66d36b86e0ce).
//! 한글 슬롯의 글꼴만 바꾼 대조는 합성 입력이라 시각 측정이 없으며, 같은 글자의 전진만 비교한다.
//! 주석 갱신 2026-12-19T22:21:08+09:00. 직전 파일 커밋 2026-12-13T05:21:49+09:00 (8316fc463ee4ba92084a78c8b033cc7f47ca5860).
//! 이전 단독 수정본의 측정 완료일(KST) Native 2026-12-12, fresh WASM 2026-12-13.
//! PDFium 96 DPI 인쇄 비교. 색상 경계 보정 전 2px 실루엣 raw (`silhouette_raw_match_percent`).
//! `nics-young-farmers-2026.hwpx`, 한컴 2020 Print 기준, 2022 호환.
//! 3쪽 Native 98.87663% / fresh WASM 99.31462%.
//! 전 3쪽 최저 Native 98.87663% / fresh WASM 99.31462%.
//! 당시 근거 `8316fc463ee:mydocs/pr/assets/institution-084/metrics.json` 및 같은 폴더의 `native.tsv`, `wasm.tsv`, `images/nics-young-farmers-2026/`.
//! `nias-dairy-farm-visit-2025.hwpx`, 한컴 2020 Print 기준, 2022 호환.
//! 3쪽 Native 99.42777% / fresh WASM 99.72814%.
//! 전 3쪽 최저 Native 99.42777% / fresh WASM 99.72814%.
//! 당시 근거 `8316fc463ee:mydocs/pr/assets/institution-084/metrics.json` 및 같은 폴더의 `native.tsv`, `wasm.tsv`, `images/nias-dairy-farm-visit-2025/`.
//! `nias-flood-response-2025.hwpx`, 한컴 2020 Print 기준, 2022 호환.
//! 3쪽 Native 99.07812% / fresh WASM 99.26394%.
//! 전 3쪽 최저 Native 99.07812% / fresh WASM 99.26394%.
//! 당시 근거 `8316fc463ee:mydocs/pr/assets/institution-084/metrics.json` 및 같은 폴더의 `native.tsv`, `wasm.tsv`, `images/nias-flood-response-2025/`.
//! 관계형 검사. 농업 보도자료의 날짜·시각과 같은 문단의 한글 전진을 구별한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::{
    model::style::Font,
    renderer::{
        layout::{EmbeddedTextMeasurer, TextMeasurer},
        render_tree::{RenderNode, RenderNodeType},
        TextStyle,
    },
    DocumentCore,
};

fn check_schedule(name: &str) {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/institution-rendering")
        .join(format!("{name}.hwpx"));
    let mut core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    core.set_hangul2024_compat(false);
    let (index, source) = core.document().sections[0]
        .paragraphs
        .iter()
        .enumerate()
        .find(|(_, p)| {
            let compact: String = p.text.split_whitespace().collect();
            compact.contains("일시:") && compact.chars().any(|ch| ch.is_ascii_digit())
        })
        .expect("첨부 일정의 일시 문단");
    let tree = core.build_page_render_tree(2).unwrap();
    let mut stack: Vec<&RenderNode> = vec![&tree.root];
    let mut digits = String::new();
    let mut hangul = 0;
    let mut punctuation = 0;
    while let Some(node) = stack.pop() {
        stack.extend(node.children.iter().rev());
        let RenderNodeType::TextRun(run) = &node.node_type else {
            continue;
        };
        if run.section_index != Some(0)
            || run.para_index != Some(index)
            || run.cell_context.is_some()
        {
            continue;
        }
        let mut plain = run.style.clone();
        plain.bold = false;
        let regular = EmbeddedTextMeasurer.compute_char_positions(&run.text, &plain);
        let bold = EmbeddedTextMeasurer.compute_char_positions(&run.text, &run.style);
        for (i, ch) in run.text.chars().enumerate() {
            let korean = matches!(ch, '일' | '시');
            if ch.is_ascii_digit() {
                digits.push(ch);
            } else if korean {
                hangul += 1;
            } else if matches!(ch, '(' | ')' | ',' | '.' | ':' | '’' | '∼' | '～' | '□') {
                punctuation += 1;
            } else {
                continue;
            }
            assert!(
                run.style.bold && run.style.source_font_is_hft,
                "{name} {ch}"
            );
            let difference = (bold[i + 1] - bold[i]) - (regular[i + 1] - regular[i]);
            // 날짜·시각의 대체 글리프는 보통 굵기의 폭을 유지한다.
            // 같은 문단의 Type3 한글에는 기존 0.05em 전진이 남는다.
            let expected = if korean {
                run.style.font_size * 0.05
            } else {
                0.0
            };
            assert!(
                (difference - expected).abs() < 0.1,
                "{name} {ch} 굵기 차이 {difference}"
            );
        }
    }
    let expected: String = source.text.chars().filter(char::is_ascii_digit).collect();
    assert!(!expected.is_empty() && punctuation > 0);
    assert_eq!(digits, expected, "{name} 3쪽 날짜와 시각의 순서·누락·중복");
    assert_eq!(hangul, 2, "{name} 일시 제목의 두 글자");
}

#[test]
fn synthetic_bold_does_not_widen_dates_or_times_in_hanyang_hwpx() {
    for name in [
        "nics-young-farmers-2026",
        "nias-dairy-farm-visit-2025",
        "nias-flood-response-2025",
    ] {
        check_schedule(name);
    }
}

/// 글머리의 `가.`처럼 한글 슬롯으로 재는 문자열도 ASCII 구두점은 영문 슬롯의 글꼴로 잰다.
/// 한글 슬롯이 다른 글꼴이어도 영문 슬롯이 한양신명조이면 보통 굵기의 전진을 유지해야 한다.
#[test]
fn hangul_slot_punctuation_follows_the_latin_slot_fallback_ink() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/institution-rendering/nias-dairy-farm-visit-2025.hwpx");
    let mut core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    let mut document = core.document().clone();
    let info = &mut document.doc_info;
    let other = info.font_faces[0].len() as u16;
    let (hangul_faces, latin_faces) = info.font_faces.split_at_mut(1);
    for shape in info.char_shapes.iter_mut().filter(|shape| shape.bold) {
        let latin = &latin_faces[0][shape.font_ids[1] as usize];
        if latin.name == "한양신명조" && latin.alt_type == 2 {
            shape.font_ids[0] = other;
        }
    }
    hangul_faces[0].push(Font {
        name: "휴먼명조".into(),
        alt_type: 2,
        ..Default::default()
    });
    core.set_document(document);
    core.set_hangul2024_compat(false);

    let mut hangul_style: Option<TextStyle> = None;
    for page in 0..core.page_count() {
        let tree = core.build_page_render_tree(page).unwrap();
        let mut stack: Vec<&RenderNode> = vec![&tree.root];
        while let Some(node) = stack.pop() {
            stack.extend(node.children.iter());
            let RenderNodeType::TextRun(run) = &node.node_type else {
                continue;
            };
            let latin_owner = run.style.ascii_punct_latin.as_deref();
            if run.style.bold
                && run.style.metric_font_family.as_deref() != Some("한양신명조 (HFT)")
                && latin_owner.is_some_and(|latin| {
                    latin.metric_font_family.as_deref() == Some("한양신명조 (HFT)")
                })
            {
                hangul_style = Some(run.style.clone());
            }
        }
    }
    let mut bold = hangul_style.expect("한글 슬롯만 다른 굵은 한양신명조");
    bold.extra_char_spacing = 0.0;
    bold.extra_word_spacing = 0.0;
    let mut plain = bold.clone();
    plain.bold = false;
    for ch in ["(", ")", ",", ".", ":"] {
        let width = |style: &TextStyle| EmbeddedTextMeasurer.compute_char_positions(ch, style)[1];
        let difference = width(&bold) - width(&plain);
        assert!(difference.abs() < 0.1, "{ch} 굵기 차이 {difference}");
    }
}
