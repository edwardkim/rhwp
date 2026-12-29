//! 검사 유형: 관계형. 미주 잉크 범위 재생의 이어 하기 판정이 입력 하나만 달라도 거절하는지 검사한다.
//! 주석 갱신 2026-12-14T12:13:12+09:00. 직전 파일 커밋 2026-12-13T20:03:57+09:00 (bac19fa6bf4f16efed85d259e4623fe7ff45e528).
//! 검사 입력은 판정에 직접 적어 넣는 재생 입력과 `src/renderer/typeset/notes` 의 소스다.
//! 이 검사에는 실물 문서 원본과 래스터 측정값이 없다.
//!
//! [#10177] 남겨 둔 상태에서 이어 가도 되는지는 「상태를 만든 입력」과 「이번 입력」을 비교해
//! 정한다. 그 가운데 재생 자리의 전역 문단 번호와 판은 문서를 조판해서는 따로 어긋나게 할 수
//! 없다. 판 번호를 프로세스 전체에서 한 번만 발급하므로 전역 번호가 다르면 판도 다르고, 판이
//! 바뀌는 문단은 남겨 둔 상태가 읽는 범위 밖에 있다. 그래서 문서로 만든 회귀는 이 비교를
//! 빼도 통과한다. 여기서는 판정에 입력을 직접 넣어 조건마다 하나만 바꾼 짝을 견준다.
//! 어울림 기준은 재생마다 모두 비교하므로 글로 옮기지 않고 값으로 견준다. 그 값이 하나라도
//! 빠지지 않는지도 여기서 본다.
//!
//! 시작 높이와 구역은 판정이 아니라 호출자가 적어 넣는 값이고, 보관소를 비우는 것도 호출자의
//! 일이다. 둘은 소스를 읽어 고정한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::renderer::page_layout::LayoutRect;
use rhwp::renderer::pagination::{EndnoteParaSource, PageItem, WrapAnchorRef};
use rhwp::renderer::typeset::{extent_replay_verdict, ExtentReplayProbe};
use std::path::PathBuf;

/// 남겨 둔 자리. 앞부분은 항목 하나이고, 판정은 그 뒤 두 항목까지 본다.
const AT: usize = 1;

fn source(note_para_index: usize) -> EndnoteParaSource {
    EndnoteParaSource {
        section_index: 0,
        para_index: 7,
        control_index: 0,
        cell_path: Vec::new(),
        note_para_index,
        tail_leading_consumed_hu: 0,
    }
}

/// 단에 문단 넷을 놓은 재생. 자리 1부터 4까지에 전역 번호 100부터 103까지, 판 11부터 14까지.
fn replay() -> ExtentReplayProbe {
    ExtentReplayProbe {
        items: (1..=4)
            .map(|para_index| PageItem::FullParagraph { para_index })
            .collect(),
        col_area: LayoutRect {
            x: 10.0,
            y: 20.0,
            width: 300.0,
            height: 900.0,
        },
        settings: "(0, 0)".to_string(),
        source_base: 1,
        slots: (1..=4)
            .map(|slot| (slot, 99 + slot, Some(10 + slot as u64)))
            .collect(),
        sources: (0..4).map(source).collect(),
        wrap_anchors: vec![(2, wrap_anchor(1))],
    }
}

/// `anchor_para_index` 문단의 그림 옆으로 흐르는 문단의 어울림 기준.
fn wrap_anchor(anchor_para_index: usize) -> WrapAnchorRef {
    WrapAnchorRef {
        anchor_para_index,
        anchor_cs: 1200,
        anchor_sw: 30000,
        band_y_range: Some((4.0, 60.0)),
        host_line_start: None,
    }
}

fn verdict(change: impl FnOnce(&mut ExtentReplayProbe)) -> Result<(), &'static str> {
    let mut next = replay();
    change(&mut next);
    extent_replay_verdict(AT, &replay(), &next)
}

#[test]
fn the_same_inputs_continue() {
    assert_eq!(verdict(|_| {}), Ok(()));
}

#[test]
fn another_paragraph_in_a_read_slot_is_refused_by_its_global_index_alone() {
    // 자리와 판은 그대로 두고 전역 번호만 바꾼다. 앞부분이 읽는 자리는 1부터 3까지다.
    for slot in 0..3 {
        assert_eq!(
            verdict(|next| next.slots[slot].1 += 50),
            Err("놓은 문단이나 판이 다르다"),
            "자리 {}의 전역 번호가 다르면 이어 가지 않아야 한다",
            slot + 1
        );
    }
}

#[test]
fn a_rewritten_paragraph_in_a_read_slot_is_refused_by_its_version_alone() {
    // 자리와 전역 번호는 그대로 두고 판만 바꾼다.
    for slot in 0..3 {
        assert_eq!(
            verdict(|next| next.slots[slot].2 = Some(900)),
            Err("놓은 문단이나 판이 다르다"),
            "자리 {}의 판이 다르면 이어 가지 않아야 한다",
            slot + 1
        );
    }
}

#[test]
fn a_read_slot_without_a_version_is_refused_even_when_both_sides_agree() {
    let mut kept = replay();
    kept.slots[1].2 = None;
    let mut next = replay();
    next.slots[1].2 = None;
    assert_eq!(
        extent_replay_verdict(AT, &kept, &next),
        Err("판이 없는 문단이 있다")
    );
}

#[test]
fn a_slot_past_the_read_range_does_not_matter() {
    // 자리 4는 남겨 둔 자리에서 두 항목 뒤보다 더 뒤다. 다음 재생에서 후보가 바뀌는 자리다.
    assert_eq!(
        verdict(|next| {
            next.slots[3] = (4, 555, Some(900));
            next.items[3] = PageItem::PartialParagraph {
                para_index: 4,
                start_line: 0,
                end_line: 1,
            };
        }),
        Ok(())
    );
}

#[test]
fn another_note_owner_in_the_read_range_is_refused() {
    assert_eq!(
        verdict(|next| next.sources[1].note_para_index = 40),
        Err("미주 소유자가 다르다")
    );
    assert_eq!(
        verdict(|next| next.sources[1].tail_leading_consumed_hu = 300),
        Err("미주 소유자가 다르다")
    );
}

#[test]
fn another_wrap_anchor_in_the_read_range_is_refused_by_any_of_its_values() {
    // 자리 2의 문단이 자리 1의 문단을 기준으로 삼는다. 값은 글로 옮기지 않고 그대로 견준다.
    let changes: [(&str, fn(&mut WrapAnchorRef)); 5] = [
        ("기준 문단", |anchor| anchor.anchor_para_index = 3),
        ("글 시작", |anchor| anchor.anchor_cs += 1),
        ("글 너비", |anchor| anchor.anchor_sw -= 1),
        ("줄 밴드의 아래", |anchor| {
            anchor.band_y_range = Some((4.0, 60.5))
        }),
        ("줄 밴드", |anchor| anchor.band_y_range = None),
    ];
    for (name, change) in changes {
        assert_eq!(
            verdict(|next| change(&mut next.wrap_anchors[0].1)),
            Err("어울림 기준이 다르다"),
            "어울림 기준에서 {name} 값이 다르면 이어 가지 않아야 한다"
        );
    }
    assert_eq!(
        verdict(|next| next.wrap_anchors.clear()),
        Err("어울림 기준이 다르다")
    );
    // 읽는 범위 밖의 문단이 범위 밖의 문단을 기준으로 삼는 것은 판정에 들지 않는다.
    assert_eq!(
        verdict(|next| next.wrap_anchors.push((4, wrap_anchor(4)))),
        Ok(())
    );
}

#[test]
fn any_input_outside_the_paragraphs_is_refused() {
    // 호출자는 시작 높이와 구역을 `settings` 에 적는다(아래 소스 검사).
    assert_eq!(
        verdict(|next| next.settings = "(4607182418800017408, 0)".to_string()),
        Err("문단 밖의 입력이 다르다")
    );
    assert_eq!(
        verdict(|next| next.settings = "(0, 1)".to_string()),
        Err("문단 밖의 입력이 다르다")
    );
    assert_eq!(
        verdict(|next| next.col_area.height -= 1.0),
        Err("문단 밖의 입력이 다르다")
    );
    assert_eq!(
        verdict(|next| next.source_base = 2),
        Err("문단 밖의 입력이 다르다")
    );
}

#[test]
fn a_different_item_in_the_window_is_refused_and_a_short_list_cannot_continue() {
    assert_eq!(
        verdict(|next| {
            next.items[2] = PageItem::PartialParagraph {
                para_index: 3,
                start_line: 0,
                end_line: 2,
            }
        }),
        Err("앞 항목이 다르다")
    );
    assert_eq!(
        verdict(|next| next.items.truncate(2)),
        Err("항목이 모자란다")
    );
}

fn read(path: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(path);
    std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("read {path:?}: {error}"))
}

/// 주석을 뺀 소스에서 공백을 지운다.
fn code(source: &str) -> String {
    source
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .flat_map(|line| line.chars())
        .filter(|c| !c.is_whitespace())
        .collect()
}

#[test]
fn the_extent_replay_writes_the_start_height_and_the_section_into_its_settings() {
    let source = code(&read(
        "src/renderer/typeset/notes/endnotes/stored_ink_fit.inc.rs",
    ));
    let call = source
        .find("ReplayInputs::of_extent(")
        .expect("잉크 범위 재생의 입력을 만드는 호출을 찾는다");
    let end = source[call..]
        .find("source_base,")
        .expect("settings 인자의 끝을 찾는다")
        + call;
    assert!(
        source[call..end].contains("(st.current_start_height.to_bits(),st.section_index)"),
        "잉크 범위 재생의 settings 는 단의 시작 높이와 구역을 적어야 한다"
    );
}

#[test]
fn a_section_empties_both_resume_stores_before_it_typesets_its_endnotes() {
    let source = code(&read("src/renderer/typeset/notes/endnotes.rs"));
    let begin = source
        .find("st.begin_endnote_paragraphs(")
        .expect("구역의 미주 문단을 받기 시작하는 자리를 찾는다");
    let block = source[..begin]
        .rfind("if!st.endnotes.is_empty(){")
        .expect("구역의 미주 조판을 시작하는 분기를 찾는다");
    for store in [
        "self.endnote_replay_resume.take();",
        "self.endnote_extent_replay_resume.take();",
    ] {
        assert!(
            source[block..begin].contains(store),
            "구역의 미주 조판을 시작할 때 `{store}` 로 보관소를 비워야 한다"
        );
    }
}

#[test]
fn accepted_single_line_candidate_must_still_match_when_the_column_grows() {
    let kept = replay();
    // 앞의 두 항목까지 놓은 상태라면 세 번째와 마지막 후보도 같은지 확인한다.
    let at = kept.items.len() - 2;
    let mut grown = replay();
    grown.items.push(PageItem::FullParagraph { para_index: 5 });
    grown.slots.push((5, 104, Some(15)));
    grown.sources.push(source(4));
    assert_eq!(extent_replay_verdict(at, &kept, &grown), Ok(()));

    grown.col_area.width -= 1.0;
    assert!(extent_replay_verdict(at, &kept, &grown).is_err());
    grown.col_area.width = kept.col_area.width;
    grown.slots[3].2 = Some(16);
    assert!(extent_replay_verdict(at, &kept, &grown).is_err());
    grown.slots[3].2 = kept.slots[3].2;
    grown.sources[3].control_index += 1;
    assert_eq!(
        extent_replay_verdict(at, &kept, &grown),
        Err("미주 소유자가 다르다")
    );
    grown.sources[3].control_index = kept.sources[3].control_index;
    assert_eq!(extent_replay_verdict(at, &kept, &grown), Ok(()));
    grown.items[3] = PageItem::PartialParagraph {
        para_index: 4,
        start_line: 0,
        end_line: 1,
    };
    assert!(extent_replay_verdict(at, &kept, &grown).is_err());
}
