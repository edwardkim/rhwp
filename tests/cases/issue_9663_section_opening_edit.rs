//! 관계형. 수식 앞의 한 줄 입력과 줄 넘김을 전체 조판에 대조한다.
//! 주석 갱신 2026-12-30T11:55:04+09:00. 직전 파일 커밋 2026-12-30T11:40:51+09:00 (0d4169ac00c6cd7be06c300281c4740f7e61cc08).
//! 기존의 전쪽 대조 수치는 아래와 같다. 근거는 mydocs/tech/investigations/oldest4_20261230/9663.md에 있다.
//!
//! 검사 유형: 관계형. 미주 수식의 높이와 첫 편집의 배치 및 저장 결과를 대조한다.
//! 주석 갱신 2026-12-29T23:11:36+09:00. 직전 파일 커밋 2026-12-27T15:35:17+09:00 (44165f93fb1a9c6cfb4ff2f7a8a663493f8f1c2e).
//! 2026-12-29 원본과 한컴 Print를 96 DPI, PDFium, 2px 이웃 raw 실루엣으로 비교했다. Native / fresh WASM 순이다.
//! 9월 교육 HWP 전 23쪽 최저 7쪽 98.18% / 98.12%. 1쪽 99.67% / 99.68%, 20쪽 98.51% / 98.54%, 21쪽 99.28% / 99.29%, 22쪽 99.78% / 99.74%.
//! 9월 교육 HWPX 전 23쪽 최저 7쪽 98.34% / 98.28%. 1쪽 99.67% / 99.68%, 20쪽 98.52% / 98.55%, 21쪽 99.29% / 99.30%, 22쪽 99.78% / 99.74%.
//! 11월 실전 HWP 전 21쪽 최저 18쪽 98.97% / 98.97%. 1쪽 99.67% / 99.66%.
//! 근거는 `mydocs/pr/assets/integration_11130_11146_20261229/9663/equation-before-after.tsv`와 `mydocs/tech/investigations/integration_11130_11146_20261229/9663.md`에 있다.
//!
//! #9663·#10385. 미주와 수식이 있는 첫 줄의 편집과 전체 조판을 대조한다.
//! 공개 교육 문서 두 종의 편집 후 페이지 경계·SVG·저장 결과를 같은 엔진에서 비교한다.
//! 입력 전후가 다른 편집 문서이므로 원본 인쇄본을 편집 결과의 기준으로 쓰지 않는다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::diagnostics::perf_counters::{
    thread_column_items_laid_out, thread_endnote_extent_replay_items_skipped,
    thread_endnote_replay_items_skipped, WorkCounters,
};
use rhwp::diagnostics::replay_resume::{set_thread_mode, Mode};
use rhwp::DocumentCore;

fn verify_opening_edit(bytes: &[u8], first_edit_changes_profile: bool) {
    let mut edited = DocumentCore::from_bytes(bytes).unwrap();
    let mut full = DocumentCore::from_bytes(bytes).unwrap();
    for (step, text) in [
        "가",
        "나",
        "다",
        "길어진 문단을 다시 조판하는 검증 입력입니다",
    ]
    .into_iter()
    .enumerate()
    {
        let first_hwp = step == 0 && first_edit_changes_profile;
        // 첫 HWP 입력에서만 저장 줄 계약이 바뀐다. 실제로 놓은 항목 수는
        // 같은 입력을 미주 재개 없이 전부 놓은 대조군과 비교한다.
        if first_hwp {
            set_thread_mode(Some(Mode::On));
        }
        let items_before = thread_column_items_laid_out();
        let bottom_before = thread_endnote_replay_items_skipped();
        let extent_before = thread_endnote_extent_replay_items_skipped();
        let before = WorkCounters::current();
        edited.insert_text_native(0, 0, 1 + step, text).unwrap();
        let work = WorkCounters::current().since(before).typeset_paragraphs;
        if first_hwp || step == 3 {
            assert!(work > 0, "편집 정책이나 줄 경계가 바뀌면 재조판해야 한다");
        } else {
            assert_eq!(work, 0, "줄과 미주 소유가 같은 경우 쪽을 재사용한다");
        }
        if first_hwp {
            set_thread_mode(Some(Mode::Off));
        }
        let full_before = thread_column_items_laid_out();
        full.begin_batch_native().unwrap();
        full.insert_text_native(0, 0, 1 + step, text).unwrap();
        full.end_batch_native().unwrap();
        if first_hwp {
            set_thread_mode(None);
            let placed = full_before - items_before;
            let skipped = thread_endnote_replay_items_skipped() - bottom_before;
            let extent = thread_endnote_extent_replay_items_skipped() - extent_before;
            let whole = thread_column_items_laid_out() - full_before;
            assert_eq!(placed + skipped + extent, whole);
            // #10177의 잉크 재생 절감 기준을 첫 편집에도 적용한다.
            assert!(
                extent * 4 > whole,
                "첫 입력에서 잉크 범위 재생으로 전체 항목의 4분의 1을 넘게 건너뛰어야 한다: {extent}/{whole}"
            );
        }
        assert_eq!(edited.page_count(), full.page_count());
        assert_eq!(
            edited.dump_page_items_json(None),
            full.dump_page_items_json(None)
        );
        for page in 0..edited.page_count() {
            assert_eq!(
                edited.render_page_svg_native(page).unwrap(),
                full.render_page_svg_native(page).unwrap(),
                "편집 {step}, {}쪽",
                page + 1
            );
        }
        let saved = edited.export_hwpx_native().unwrap();
        assert_eq!(saved, full.export_hwpx_native().unwrap());
        let reopened = DocumentCore::from_bytes(&saved).unwrap();
        assert_eq!(
            reopened.document().sections[0].paragraphs[0].text,
            edited.document().sections[0].paragraphs[0].text
        );
    }
}

#[test]
fn first_hwp_edit_changes_stored_layout_policy() {
    verify_opening_edit(
        include_bytes!("../../samples/3-09월_교육_통합_2024-격자기준쪽.hwp"),
        true,
    );
}

#[test]
fn hwpx_opening_line_reuses_page_ownership_until_wrap() {
    verify_opening_edit(
        include_bytes!("../../samples/3-09월_교육_통합_2024-구분선아래20구분선위20.hwpx"),
        false,
    );
}

#[test]
fn typing_before_existing_text_does_not_replay_unchanged_endnotes() {
    use rhwp::diagnostics::perf_counters::{
        thread_endnote_extent_replay_paragraphs_placed, thread_endnote_replay_paragraphs_placed,
    };

    let bytes = include_bytes!("../../samples/3-11월_실전_통합_2022.hwp");
    let mut edited = DocumentCore::from_bytes(bytes).unwrap();
    let mut full = DocumentCore::from_bytes(bytes).unwrap();
    let placed = || {
        thread_endnote_replay_paragraphs_placed() + thread_endnote_extent_replay_paragraphs_placed()
    };
    let before = placed();
    // 원본 첫 자리는 미주·수식과 맞닿는다. 첫 입력은 편집 정책도 바꾼다.
    edited.insert_text_native(0, 0, 0, "가").unwrap();
    assert!(placed() > before);
    full.insert_text_native(0, 0, 0, "가").unwrap();

    let before = placed();
    edited.insert_text_native(0, 0, 0, "나").unwrap();
    assert_eq!(
        placed(),
        before,
        "같은 한 줄의 앞쪽 입력은 미주를 다시 놓지 않는다"
    );
    full.begin_batch_native().unwrap();
    full.insert_text_native(0, 0, 0, "나").unwrap();
    full.end_batch_native().unwrap();
    assert!(
        placed() > before,
        "전체 조판 대조군은 미주를 다시 놓아야 한다"
    );
    assert_eq!(edited.page_count(), full.page_count());
    assert_eq!(
        edited.dump_page_items_json(None),
        full.dump_page_items_json(None)
    );
    for page in 0..edited.page_count() {
        assert!(
            edited.render_page_svg_native(page).unwrap()
                == full.render_page_svg_native(page).unwrap(),
            "{}쪽의 배치가 전체 조판과 다르다",
            page + 1
        );
    }
    assert!(
        edited.export_hwpx_native().unwrap() == full.export_hwpx_native().unwrap(),
        "전체 조판 대조군과 저장본이 다르다"
    );
}

#[test]
fn grouped_radical_in_endnote_reserves_one_superscript_band() {
    use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

    fn height(node: &RenderNode, script: &str) -> Option<f64> {
        if matches!(&node.node_type, RenderNodeType::Equation(eq) if eq.script == script) {
            return Some(node.bbox.height);
        }
        node.children.iter().find_map(|child| height(child, script))
    }

    let doc = DocumentCore::from_bytes(include_bytes!(
        "../../samples/3-09월_교육_통합_2024-격자기준쪽.hwp"
    ))
    .unwrap();
    let frame = |page: u32, script| {
        let tree = doc.build_page_render_tree(page - 1).unwrap();
        height(&tree.root, script).expect("미주의 수식 원문과 쪽 소속을 보존해야 한다")
    };
    // 같은 크기의 윗줄 두 항을 각각 제곱한 경우와 두 번째 제곱이 글꼴 그룹에
    // 붙은 경우의 위첨자는 같은 띠를 차지한다. 아래첨자가 든 식은 더 높다.
    let grouped = frame(20, "=sqrt { rm {bar { AF prime}}^2 -{bar { AF}}}^2 }");
    let separate = frame(21, "= sqrt {rm {bar{CE}} ^{2} - {bar{CC prime }} ^{2}}");
    let indexed = frame(
        22,
        "= sqrt {rm {bar{O _{1} C}} ^{2} - {bar{O _{1} H _{1}}} ^{2}}",
    );
    assert_eq!(grouped, separate);
    assert!(indexed > grouped);
}

// 두 번째 문단은 일반 본문, 글자처럼 취급한 수식 셋과 탭으로 구성된다.
// 첫 HWP 편집으로 보존 정책이 달라지면 전체 조판해야 한다.
#[test]
fn repeated_text_before_inline_equations_retains_only_an_unchanged_line() {
    for bytes in [
        include_bytes!("../../samples/3-09월_교육_통합_2024-격자기준쪽.hwp").as_slice(),
        include_bytes!("../../samples/3-09월_교육_통합_2024-구분선아래20구분선위20.hwpx")
            .as_slice(),
    ] {
        let mut edited = DocumentCore::from_bytes(bytes).unwrap();
        let mut full = DocumentCore::from_bytes(bytes).unwrap();
        for (step, text) in ["가", "나", &"다".repeat(80)].into_iter().enumerate() {
            let before = WorkCounters::current();
            edited.insert_text_native(0, 1, step + 1, text).unwrap();
            let work = WorkCounters::current().since(before).typeset_paragraphs;
            if step == 1 {
                assert_eq!(work, 0, "두 번째 입력에서 줄과 소유가 같다");
            } else if step == 2 || !bytes.starts_with(b"PK") {
                assert!(work > 0, "정책 변경 또는 줄 넘김 후 다시 조판해야 한다");
            }
            full.begin_batch_native().unwrap();
            full.insert_text_native(0, 1, step + 1, text).unwrap();
            full.end_batch_native().unwrap();
            assert_eq!(
                edited.dump_page_items_json(None),
                full.dump_page_items_json(None)
            );
            for page in 0..edited.page_count() {
                assert_eq!(
                    edited.render_page_svg_native(page).unwrap(),
                    full.render_page_svg_native(page).unwrap(),
                    "단계 {step}, 쪽 {}",
                    page + 1
                );
            }
            assert_eq!(
                edited.export_hwp_native().unwrap(),
                full.export_hwp_native().unwrap()
            );
            assert_eq!(
                edited.export_hwpx_native().unwrap(),
                full.export_hwpx_native().unwrap()
            );
        }
    }
}
