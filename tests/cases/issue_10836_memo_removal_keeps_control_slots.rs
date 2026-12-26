//! 관계형·고정형 검사(고정형은 표본의 쪽수 1 = 기준 PDF 뿐). [#10836] 메모가 달린 글자를 모두 지워 메모를 뗄 때, 같은 문단 뒤쪽 컨트롤의 글자 자리가 그대로 남는다.
//! 주석 갱신 2026-12-26 17:05 KST, 새 파일.
//!
//! 글자가 모두 지워진 메모는 `remove_memo_field_in_para` 로 뗀다. 문단에 글자 겹치기가 있으면 원시 자리를
//! 셀 수 없어(`raw_slot_gaps`) `drop_memo_control_fallback` 으로 넘어가는데, 이 길은 메모를 뺀 **뒤**
//! `control_text_positions()` 로 자리를 세어 `rebuild_char_offsets` 에 넘겼다. 그때는 메모가 쓰던 빈 슬롯이
//! 다음 컨트롤의 것으로 세어져 글자 겹치기(와 그 앞의 각주)가 메모 시작 자리로 옮겨졌다.
//! `rebuild_char_offsets` 는 편집 전 자리를 받는 계약이다. 외부 문서 붙여넣기가 메모 필드를 떼는
//! `drop_memo_fields` 도 같은 순서로 세고 있었다.
//!
//! 기대값은 구현과 독립인 대조군에서 온다: 메모만 넣지 않고 같은 편집을 한 문단. 메모는 글자를 지우면
//! 사라지므로 두 문단의 글·컨트롤 자리·원시 좌표, HWPX·HWP 로 저장·재저장한 결과, 그린 쪽이 같아야 한다.
//! 절대 좌표 기대값은 쓰지 않는다.
//!
//! 시각 근거의 입력: `samples/issue10836/memo_removed_footnote_overlap.hwpx`·`.hwp` — 둘째 검사의 편집
//! (메모 + 각주 + 글자 겹치기 문단에서 메모의 글자 "나다" 삭제)을 수정 후 빌드로 저장한 문서. 마지막 검사가
//! 두 파일이 그 편집의 결과와 같은지 확인한다.
//! 독립 기준: `pdf/issue10836/memo_removed_footnote_overlap-{hwpx,hwp}-{2020,2024}.pdf`
//! (한/글 2020 11.0.0.9172·2024 13.0.0.4225 Print → Hancom PDF, 각 1쪽). 네 인쇄본 모두 글이
//! `가라` · 각주 번호 `1)` · `마` · 동그라미 안의 `가` · `바` 순서다.
//!
//! 측정: 2026-12-26, `scripts/visual_sweep.py --silhouette-only --dpi 96` 의 색상 경계 보정 전 2px 실루엣
//! 일치율(`silhouette_raw_match_percent`). 네 조합(HWPX·HWP × 2020·2024) 모두 1쪽(전체 1쪽, 기준 PDF 와 같음)이
//! Native 100.00% / fresh WASM 100.00%, 전쪽 최저 Native 100.00% / fresh WASM 100.00%.
//! 증거: `mydocs/pr/assets/issue_10836/`.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::paragraph::Paragraph;

const MEMO: &str = r#"{"author":"a","text":"m"}"#;
const OVERLAP: &str = r#"{"text":"가","shape":1}"#;

/// 한 문단짜리 새 문서. `memo` 면 [1, 3) 글자에 메모를 단다.
fn core_with(text: &str, memo: bool) -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, text).unwrap();
    if memo {
        core.insert_memo_json_native(0, 0, 1, 3, MEMO).unwrap();
    }
    core
}

fn para(core: &DocumentCore) -> &Paragraph {
    &core.document().sections[0].paragraphs[0]
}

fn kinds(para: &Paragraph) -> Vec<&'static str> {
    para.controls
        .iter()
        .map(|control| match control {
            Control::Field(_) => "field",
            Control::Footnote(_) => "footnote",
            Control::CharOverlap(_) => "overlap",
            _ => "other",
        })
        .collect()
}

/// 글 안에 넣은 컨트롤(메모·각주·글자 겹치기)의 종류와 글자 자리. 새 문서 첫 문단 머리의
/// 구역·단 정의는 뺀다.
fn placed(para: &Paragraph) -> Vec<(&'static str, usize)> {
    kinds(para)
        .into_iter()
        .zip(para.control_text_positions())
        .filter(|(kind, _)| *kind != "other")
        .collect()
}

type Saved = (String, Vec<&'static str>, Vec<usize>);

fn snapshot(core: &DocumentCore) -> Saved {
    let para = para(core);
    (
        para.text.clone(),
        kinds(para),
        para.control_text_positions(),
    )
}

/// 저장 → 다시 열기 → 재저장 → 다시 열기. 두 번 모두의 글과 컨트롤 자리를 돌려준다.
fn saved_twice(core: &DocumentCore, hwpx: bool) -> [Saved; 2] {
    let save = |core: &DocumentCore| {
        if hwpx {
            core.export_hwpx_native().expect("HWPX 저장")
        } else {
            core.export_hwp_native().expect("HWP 저장")
        }
    };
    let first = DocumentCore::from_bytes(&save(core)).expect("저장본 다시 열기");
    let second = DocumentCore::from_bytes(&save(&first)).expect("재저장본 다시 열기");
    [snapshot(&first), snapshot(&second)]
}

/// 메모가 있는 문단과 없는 문단에 같은 편집을 한 뒤 견준다.
fn assert_same_as_without_memo(with_memo: &DocumentCore, without_memo: &DocumentCore, what: &str) {
    let (a, b) = (para(with_memo), para(without_memo));
    assert_eq!(a.text, b.text, "{what}: 글");
    assert_eq!(kinds(a), kinds(b), "{what}: 남은 컨트롤(메모는 사라진다)");
    assert_eq!(
        a.control_text_positions(),
        b.control_text_positions(),
        "{what}: 컨트롤의 글자 자리"
    );
    assert_eq!(a.char_offsets, b.char_offsets, "{what}: 글자의 원시 좌표");
    assert_eq!(a.char_count, b.char_count, "{what}: 원시 길이");
    assert!(a.field_ranges.is_empty(), "{what}: 메모 범위가 남지 않는다");
    for hwpx in [true, false] {
        let format = if hwpx { "HWPX" } else { "HWP" };
        let saved = saved_twice(with_memo, hwpx);
        assert_eq!(
            saved,
            saved_twice(without_memo, hwpx),
            "{what}: {format} 로 저장·재저장하고 다시 연 결과"
        );
        assert_eq!(
            saved,
            [snapshot(without_memo), snapshot(without_memo)],
            "{what}: {format} 저장본은 편집한 문단과 같다"
        );
    }
    assert_eq!(
        with_memo.render_page_svg_native(0).expect("쪽 그리기"),
        without_memo.render_page_svg_native(0).expect("쪽 그리기"),
        "{what}: 그린 쪽"
    );
}

#[test]
fn issue_10836_overlap_after_a_removed_memo_keeps_its_char_position() {
    let build = |memo: bool| {
        let mut core = core_with("가나다라마", memo);
        core.insert_char_overlap_native(0, 0, 4, OVERLAP).unwrap();
        core
    };
    let (mut with_memo, mut without_memo) = (build(true), build(false));
    assert_eq!(placed(para(&with_memo)), [("field", 1), ("overlap", 4)]);
    assert_eq!(placed(para(&without_memo)), [("overlap", 4)]);

    // "나다" 를 지운다: 메모의 글자가 모두 사라져 메모도 사라진다.
    with_memo.delete_text_native(0, 0, 1, 2).unwrap();
    without_memo.delete_text_native(0, 0, 1, 2).unwrap();

    assert_eq!(para(&without_memo).text, "가라마");
    assert_eq!(
        placed(para(&without_memo)),
        [("overlap", 2)],
        "대조군: 글자 겹치기는 `라` 뒤에 남는다"
    );
    assert_same_as_without_memo(&with_memo, &without_memo, "메모 + 글자 겹치기");
}

#[test]
fn issue_10836_footnote_and_overlap_after_a_removed_memo_keep_their_char_positions() {
    let build = |memo: bool| {
        let mut core = core_with("가나다라마바", memo);
        core.insert_footnote_native(0, 0, 4).unwrap();
        core.insert_char_overlap_native(0, 0, 5, OVERLAP).unwrap();
        core
    };
    let (mut with_memo, mut without_memo) = (build(true), build(false));
    assert_eq!(
        placed(para(&with_memo)),
        [("field", 1), ("footnote", 4), ("overlap", 5)]
    );

    with_memo.delete_text_native(0, 0, 1, 2).unwrap();
    without_memo.delete_text_native(0, 0, 1, 2).unwrap();

    assert_eq!(para(&without_memo).text, "가라마바");
    assert_eq!(
        placed(para(&without_memo)),
        [("footnote", 2), ("overlap", 3)],
        "대조군: 각주는 `라` 뒤, 글자 겹치기는 `마` 뒤에 남는다"
    );
    assert_same_as_without_memo(&with_memo, &without_memo, "메모 + 각주 + 글자 겹치기");
}

/// 글자 겹치기가 없으면 원시 자리를 셀 수 있어 보통 길로 메모를 뗀다. 그 길은 고치기 전에도 맞다.
#[test]
fn issue_10836_footnote_after_a_removed_memo_keeps_its_char_position_on_the_regular_path() {
    let build = |memo: bool| {
        let mut core = core_with("가나다라마", memo);
        core.insert_footnote_native(0, 0, 4).unwrap();
        core
    };
    let (mut with_memo, mut without_memo) = (build(true), build(false));

    with_memo.delete_text_native(0, 0, 1, 2).unwrap();
    without_memo.delete_text_native(0, 0, 1, 2).unwrap();

    assert_eq!(placed(para(&without_memo)), [("footnote", 2)]);
    assert_same_as_without_memo(&with_memo, &without_memo, "메모 + 각주");
}

/// 메모의 글자를 일부만 지우면 메모가 남는다. 뒤쪽 컨트롤은 지운 글자 수만큼만 당겨진다.
#[test]
fn issue_10836_shortened_memo_stays_and_later_controls_shift_by_the_deleted_chars() {
    let mut core = core_with("가나다라마", true);
    core.insert_char_overlap_native(0, 0, 4, OVERLAP).unwrap();

    core.delete_text_native(0, 0, 1, 1).unwrap();

    let para = para(&core);
    assert_eq!(para.text, "가다라마");
    assert_eq!(placed(para), [("field", 1), ("overlap", 3)]);
    assert_eq!(para.field_ranges.len(), 1);
    let range = &para.field_ranges[0];
    assert_eq!((range.start_char_idx, range.end_char_idx), (1, 2));
}

/// 외부 문서 붙여넣기는 메모 본문을 싣지 않아 메모 필드를 떼고 글자만 남긴다(`drop_memo_fields`).
/// 같은 문단의 뒤쪽 컨트롤은 메모가 없는 외부 문서를 붙였을 때와 같은 자리에 온다.
#[test]
fn issue_10836_foreign_paste_dropping_a_memo_keeps_later_control_positions() {
    let pasted = |memo: bool| {
        let mut source = core_with("가나다라마바", memo);
        source.insert_footnote_native(0, 0, 4).unwrap();
        source.insert_char_overlap_native(0, 0, 5, OVERLAP).unwrap();
        let foreign = DocumentCore::from_bytes(&source.export_hwpx_native().expect("HWPX 저장"))
            .expect("외부 문서 열기")
            .document()
            .clone();
        let mut target = DocumentCore::new_empty();
        target.create_blank_document_native().unwrap();
        target
            .paste_foreign_document_native(0, 0, 0, foreign)
            .expect("외부 문서 붙여넣기");
        target
    };
    let (with_memo, without_memo) = (pasted(true), pasted(false));

    let target = para(&without_memo);
    assert_eq!(target.text, "가나다라마바");
    assert_eq!(
        placed(target),
        [("footnote", 4), ("overlap", 5)],
        "대조군: 붙여 넣은 각주는 `라` 뒤, 글자 겹치기는 `마` 뒤에 온다"
    );
    assert_same_as_without_memo(&with_memo, &without_memo, "메모가 든 외부 문서 붙여넣기");
}

/// 시각 근거로 인쇄한 표본이 위 검사의 편집을 저장한 문서인지 묶는다(결함 검출용이 아니다).
#[test]
fn issue_10836_printed_samples_are_the_saved_result_of_the_tested_edit() {
    let mut edited = core_with("가나다라마바", true);
    edited.insert_footnote_native(0, 0, 4).unwrap();
    edited.insert_char_overlap_native(0, 0, 5, OVERLAP).unwrap();
    edited.delete_text_native(0, 0, 1, 2).unwrap();
    assert_eq!(para(&edited).text, "가라마바");
    assert_eq!(placed(para(&edited)), [("footnote", 2), ("overlap", 3)]);

    for name in [
        "memo_removed_footnote_overlap.hwpx",
        "memo_removed_footnote_overlap.hwp",
    ] {
        let path = format!("{}/samples/issue10836/{name}", env!("CARGO_MANIFEST_DIR"));
        let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
        let sample = DocumentCore::from_bytes(&bytes).expect("표본 열기");
        assert_eq!(snapshot(&sample), snapshot(&edited), "{name}");
        assert_eq!(sample.page_count(), 1, "{name}: 쪽수");
    }
}
