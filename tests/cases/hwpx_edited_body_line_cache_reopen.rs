//! 관계형: 본문 문단을 고친 HWPX를 다시 열면 본문과 원본 저장 줄의 출처 및 쪽 소속이 보존된다.
//! 주석 갱신: 2026-12-07T16:12:58+09:00 (직전 변경: 2026-11-24T16:10:55+09:00 `51ea0410e92aa5515a47c5f6d139a8a2a553f24a`).
//!
//! 2026-12-07에 글자 입력·삭제 후 두 차례 저장한 문단 24·112의 HWPX를 한컴 2024 Print와 비교했다.
//! Visual Sweep 96 DPI, 조판 2024, 보정 전 2px 실루엣 기준으로 각 입력은 24쪽이며
//! 전쪽 최저는 Native 98.92%, fresh WASM 98.89%다.
//! 쪽별 근거는 `mydocs/pr/assets/pr9995/final/edited-body-reopen.tsv`에 있다.
//!
//! HWPX에서 연 문서는 원본 줄의 세로 위치를 스냅샷으로 지닌다(#5847). 유효한 저장 쪽에서는
//! 렌더에 같은 위치를 사용하고, 다시 조판한 쪽에서는 렌더 좌표가 달라질 수 있다.
//! 편집한 문단을 재저장할 때는 이웃 문단과 같은 저장 좌표계가 보존되어야 한다(#9377).
//! 따라서 원본 줄은 HWPX 파싱값과 대조하고, 편집·재열기 뒤 문단별 쪽 소속과 줄 출처를 비교한다.

#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::parser::hwpx::parse_hwpx;

const SAMPLE: &str = "samples/HWP5-nopassword-123456.hwpx";

fn pages(core: &DocumentCore) -> Vec<String> {
    (0..core.document().sections[0].paragraphs.len())
        .map(|para| {
            core.get_page_of_position_native(0, para)
                .expect("본문 문단의 쪽 소속")
        })
        .collect()
}

#[test]
fn edited_body_paragraph_keeps_page_ownership_after_hwpx_reopen() {
    let bytes = std::fs::read(SAMPLE).expect("샘플을 읽는다");
    // 저장 위치가 보존되는 문단과 새 쪽의 세로 위치가 다시 시작하는 문단을 편집한다.
    for paragraph in [24, 112] {
        assert_page_ownership_after_edit(&bytes, paragraph);
    }
}

fn assert_page_ownership_after_edit(bytes: &[u8], paragraph: usize) {
    let mut core = DocumentCore::from_bytes(bytes).expect("샘플을 연다");
    let para = &core.document().sections[0].paragraphs[paragraph];
    let source = para
        .source_line_seg_vertical_pos
        .as_ref()
        .expect("원본 줄 위치 스냅샷이 있는 문단");
    let parsed = parse_hwpx(bytes).expect("원본 HWPX 저장 줄을 읽는다");
    let stored_lines = &parsed.sections[0].paragraphs[paragraph].line_segs;
    assert!(
        source
            .iter()
            .copied()
            .eq(stored_lines.iter().map(|line| line.vertical_pos)),
        "문단 {paragraph}의 스냅샷은 파일의 저장 줄 위치를 보존한다"
    );
    if paragraph == 112 {
        // 원본의 문단 110·111에는 저장 줄이 없다. 직전 유효한 줄은 문단 109에 있다.
        let preceding = &core.document().sections[0].paragraphs[..paragraph];
        assert!(preceding
            .last()
            .unwrap()
            .source_line_seg_vertical_pos
            .is_none());
        let previous_stored = preceding
            .iter()
            .rev()
            .find_map(|p| p.source_line_seg_vertical_pos.as_ref()?.last())
            .expect("앞 문단 중 마지막 저장 줄");
        assert!(
            source[0] < *previous_stored,
            "쪽 경계에서 저장 세로 위치가 다시 시작한다"
        );
    }
    let offset = usize::from(!para.text.is_empty());
    let untouched = pages(&core);

    // 글자 하나를 넣었다 지운다. 글은 그대로이고 문단만 다시 조판한 줄을 갖는다.
    core.insert_text_native(0, paragraph, offset, "가")
        .expect("글자를 넣는다");
    core.delete_text_native(0, paragraph, offset, 1)
        .expect("글자를 지운다");
    let edited = pages(&core);
    assert_eq!(edited, untouched, "글이 같으면 편집 세션의 쪽 소속도 같다");

    let reopened = DocumentCore::from_bytes(&core.export_hwpx_native().expect("HWPX 로 저장한다"))
        .expect("저장본을 다시 연다");
    assert_eq!(pages(&reopened), edited, "다시 연 저장본의 쪽 소속");

    // 다시 연 문서를 한 번 더 저장해 열어도 같다.
    let resaved = DocumentCore::from_bytes(&reopened.export_hwpx_native().expect("다시 저장한다"))
        .expect("다시 저장한 문서를 연다");
    assert_eq!(pages(&resaved), edited, "다시 저장한 문서의 쪽 소속");

    // 파일에 실린 줄 위치는 원본 좌표계다. 고친 문단은 줄 위치를 싣지 않거나(다시 계산)
    // 원본과 같은 값을 싣고, 고치지 않은 문단은 원본 값을 그대로 지닌다.
    let original = DocumentCore::from_bytes(bytes).expect("샘플을 다시 연다");
    assert_eq!(
        original.document().sections[0].paragraphs.len(),
        reopened.document().sections[0].paragraphs.len()
    );
    for (index, (before, after)) in original.document().sections[0]
        .paragraphs
        .iter()
        .zip(&reopened.document().sections[0].paragraphs)
        .enumerate()
    {
        assert_eq!(before.text, after.text, "문단 {index}의 본문");
        let stored = after.source_line_seg_vertical_pos.as_ref();
        if index == paragraph {
            assert!(
                stored.is_none() || stored == before.source_line_seg_vertical_pos.as_ref(),
                "고친 문단이 렌더 좌표를 파일에 실었다: {stored:?}"
            );
        } else {
            assert_eq!(
                stored,
                before.source_line_seg_vertical_pos.as_ref(),
                "문단 {index} 의 원본 줄 위치"
            );
        }
    }
}
