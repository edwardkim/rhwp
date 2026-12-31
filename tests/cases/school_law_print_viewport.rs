//! 관계형·고정형. HWP 재열기 전후의 인쇄 좌표와 채운 표 전후의 인쇄 프레임 선택을 검사한다.
//! 주석 갱신 2027-01-01T07:38:15+09:00. 직전 파일 변경 2026-12-31T23:45:30+09:00 (67ff6bb114a29d2416b3668f4c766391bd94ee87).
//! 같은 맑은 고딕 TrueType을 영문 이름으로 골라도 hwpx_sample2의 2024 호환에서 단색 채움 뒤의 처리만 달라진다.
//! 한컴 2020의 학교 발췌본과 한컴 2024의 hwpx_sample2를 구분한다.
//! 2027-01-01 측정. 코드 b12004b3cbbeb83d65af6c0225e48e3c6b4c4131.
//! 보정 전 진단용. WASM에 구형 차트 라이브러리가 혼입됐다. 두 수식 회귀 파일의 일곱 대조 입력에는 해당 OOXML 차트가 없다. 실측을 갱신하기 전에는 최종 증거로 사용하지 않는다.
//! 한컴 Print, PDFium 96 dpi, 2px 이웃 raw 실루엣. Native / WASM 순이다.
//! school-software-law 전 1쪽 최저 100.00%(1쪽) / 99.74%(1쪽). 1쪽 100.00% / 99.74%.
//! hwpx_sample2-hwpx 전 29쪽 최저 99.19%(3쪽) / 99.19%(3쪽). 1쪽 99.84% / 99.84%, 14쪽 100.00% / 100.00%, 27쪽 100.00% / 100.00%.
//! 원본과 인쇄본, 측정 근거는 mydocs/pr/assets/open_20261231/measurements21.md에 기록했다.
//!
//! 이전 검사와 측정 기록
//! 관계형 검사. HWP로 저장해 다시 연 문서의 인쇄 좌표를 원본 HWPX와 비교한다.
//! 주석 갱신 2026-12-31T23:44:33+09:00. 직전 파일 커밋 2026-12-31T23:26:03+09:00 (da4d91f9b3a1b1d40493e1d904c3ae3b67a489c9).
//! 재검증 2026-12-28T12:10:42+09:00. 직전 파일 커밋 ffa5314aaf (2026-12-23T15:58:04+00:00).
//! 통합본 2649a20412d에서 한컴 2020 Print와 비교했다. 2022 호환, PDFium 96 DPI,
//! 색 경계 보정 전 2px 실루엣의 전쪽 최저 일치율이다. 아래 단독 수정본과 구분한다.
//! school-software-law 1쪽 · Native 99.95228%, fresh WASM 99.95871%.
//! 저장 전 HWPX의 원본 인쇄 대조이며 편집본의 판정과 구분한다.
//! 원문 TSV와 비교 이미지:
//! https://github.com/seo-rii/rhwp/tree/bed32746ca11f13bb05b39e923869b5fcfd621c0/mydocs/pr/assets/issue_536/review-20261228/extra
//! 신축 대괄호 보정 뒤의 인쇄 대조는 #10962 본문에서 별도로 추적한다.
//!
//! 저장본의 독립 인쇄 결과는 없다. 같은 원본의 저장 전후 관계만 단언한다.
//! 관계형 검사. 화면과 인쇄의 논리 원점·기준선 및 용지 크기로 계산한 배율 비교.
//! 이전 단독 수정본의 측정 완료일(KST) Native 2026-12-13, fresh WASM 2026-12-13.
//! PDFium 96 DPI 인쇄 비교. 색상 경계 보정 전 2px 실루엣 raw (`silhouette_raw_match_percent`).
//! `school-software-law.hwpx` (`moe-school-software-brief-2025` 원본 5쪽 발췌), 한컴 2020 Print 기준, 2022 호환.
//! 1쪽 Native 99.95228% / fresh WASM 99.86028%.
//! 전 1쪽 최저 Native 99.95228% / fresh WASM 99.86028%.
//! 당시 근거 `21e5d05ac58:mydocs/pr/assets/institution-097/metrics.json` 및 같은 폴더의 `native.tsv`, `wasm.tsv`, `images/school-software-law/`.
//! 시각 수치는 발췌본의 결과다. 화면과 인쇄의 용지 변환은 표시 글꼴을 바꿔서도 대조한다.
//! 한컴 2020 Print의 선정 기준 발췌. 원본 TTF와 표시 대체 프로그램의 좌표를 구분한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::{
    paint::{LayerAffineTransform, LayerNode, LayerNodeKind, PaintOp, RenderProfile},
    renderer::font_environment::FontEnvironment,
    DocumentCore,
};

fn sample(
    node: &LayerNode,
    needle: &str,
) -> Option<(f64, f64, bool, Option<LayerAffineTransform>)> {
    match &node.kind {
        LayerNodeKind::Group { children, .. } => children.iter().find_map(|n| sample(n, needle)),
        LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
            sample(child, needle)
        }
        LayerNodeKind::Leaf { ops } => ops.iter().find_map(|op| match op {
            PaintOp::TextRun {
                run,
                bbox,
                paint_transform,
                ..
            } if run.text.contains(needle) => Some((
                bbox.x,
                bbox.y + run.baseline,
                run.style.bold,
                *paint_transform,
            )),
            _ => None,
        }),
    }
}

#[test]
fn malgun_hwpx_print_keeps_the_original_paper_frame_with_display_substitution() {
    let mut core = DocumentCore::from_bytes(include_bytes!(
        "../fixtures/institution-rendering/school-software-law.hwpx"
    ))
    .unwrap();
    core.set_hangul2024_compat(false);
    let display = FontEnvironment::from_json(
        r#"{"id":"display-only","substitutions":{"맑은 고딕":"HCR Dotum"},"preserveSourceMetrics":true}"#,
    ).unwrap();
    for env in [None, Some(display)] {
        core.set_font_environment(env).unwrap();
        let screen = core
            .build_page_layer_tree_with_profile(0, RenderProfile::Screen)
            .unwrap();
        let print = core
            .build_page_layer_tree_with_profile(0, RenderProfile::Print)
            .unwrap();
        // 한컴 PDF의 CTM은 용지의 정수 pt 크기를 600 dpi 정수 장치 폭과 높이에 맞춘다.
        // 본문 좌표를 고정하지 않고 실제 가로·세로 용지 크기에서 양축 비율을 구한다.
        let scale = |logical: f64, physical: f64| {
            physical * (600.0 / 96.0) / (logical * (600.0 / 96.0)).round()
        };
        for (needle, bold) in [("교육부장관", true), ("전자적", false)] {
            let (x, y, _, frame) = sample(&screen.root, needle).unwrap();
            assert!(frame.is_none());
            let (px, py, weight, frame) = sample(&print.root, needle).unwrap();
            assert_eq!(
                (x, y, bold),
                (px, py, weight),
                "논리 원점과 기준선은 유지한다"
            );
            let m = frame.expect("대체 글꼴도 원본 텍스트의 인쇄 좌표를 쓴다");
            assert!((m.a - scale(screen.page_width, print.page_width)).abs() < 1e-9);
            assert!((m.d - scale(screen.page_height, print.page_height)).abs() < 1e-9);
            assert!(m.d * py + m.f < py);
        }
    }

    // 원본 메트릭 보존을 해제한 명시적 프로그램은 기존 자연 좌표를 유지한다.
    core.set_font_environment(Some(FontEnvironment::from_json(
        r#"{"id":"natural","substitutions":{"맑은 고딕":"HCR Dotum"},"trueTypeFaces":["HCR Dotum"],"preserveSourceMetrics":false}"#,
    ).unwrap())).unwrap();
    let print = core
        .build_page_layer_tree_with_profile(0, RenderProfile::Print)
        .unwrap();
    assert!(sample(&print.root, "전자적").unwrap().3.is_none());
}

/// HWPX를 HWP로 저장해 다시 열어도 맑은 고딕의 인쇄 좌표는 원본과 같아야 한다.
#[test]
fn malgun_print_frame_survives_saving_the_hwpx_as_hwp() {
    let source: &[u8] =
        include_bytes!("../fixtures/institution-rendering/school-software-law.hwpx");
    let saved = DocumentCore::from_bytes(source)
        .unwrap()
        .export_hwp_with_adapter()
        .unwrap();
    let frames = |bytes: &[u8], env: Option<&str>| {
        let mut core = DocumentCore::from_bytes(bytes).unwrap();
        core.set_hangul2024_compat(false);
        core.set_font_environment(env.map(|spec| FontEnvironment::from_json(spec).unwrap()))
            .unwrap();
        let print = core
            .build_page_layer_tree_with_profile(0, RenderProfile::Print)
            .unwrap();
        ["교육부장관", "전자적"].map(|needle| {
            sample(&print.root, needle)
                .unwrap()
                .3
                .map(|m| (m.a, m.b, m.c, m.d, m.e, m.f))
        })
    };
    let display = r#"{"id":"display-only","substitutions":{"맑은 고딕":"HCR Dotum"},"preserveSourceMetrics":true}"#;
    for env in [None, Some(display)] {
        let original = frames(source, env);
        assert!(original.iter().all(Option::is_some));
        assert_eq!(frames(&saved, env), original);
    }
}

/// 2024 인쇄에서 단색으로 칠한 표가 나오면 맑은 고딕도 반올림된 좌표를 따른다.
/// 앞쪽 표와 뒤쪽 표, 두 호환 모드를 같은 원본과 같은 글꼴 조건으로 비교한다.
#[test]
fn malgun_print_follows_rounded_device_coordinates_after_fill_in_2024() {
    let mut core = DocumentCore::from_bytes(
        &std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/samples/hwpx_sample2.hwpx"
        ))
        .unwrap(),
    )
    .unwrap();
    // Native와 WASM 자동 공급은 문서의 한글 이름을 같은 프로그램의
    // 영문 family로 정규화한다. 별도 공급이 없는 경우와 함께 검사한다.
    let supplied = FontEnvironment::from_json(
        r#"{
            "id": "declared-program-malgun",
            "preserveSourceMetrics": true,
            "substitutions": {"맑은 고딕": "Malgun Gothic"},
            "trueTypeFaces": ["Malgun Gothic"],
            "selectedPrograms": {
                "맑은 고딕": {
                    "query": "맑은 고딕", "family": "Malgun Gothic",
                    "programId": "sweep-0086c19e81d293a542e7d75564c645fb58070cc850aefebf8fa1c397858e510c",
                    "trueType": true, "openTypeCff": false
                }
            }
        }"#,
    )
    .unwrap();
    for env in [None, Some(supplied)] {
        core.set_font_environment(env).unwrap();
        for modern in [false, true] {
            core.set_hangul2024_compat(modern);
            for (page, needle) in [(0, "건설위치"), (26, "상시근로소득")] {
                let print = core
                    .build_page_layer_tree_with_profile(page, RenderProfile::Print)
                    .unwrap();
                let (_, _, _, frame) = sample(&print.root, needle).unwrap();
                assert_eq!(frame.is_some(), !modern || page == 0, "{modern} {needle}");
            }
        }
    }
}
