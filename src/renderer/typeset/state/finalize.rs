//! 확정 페이지의 빈 꼬리·머리말·꼬리말·쪽 번호를 마무리한다.
use crate::renderer::typeset::paragraph::stored_line_overflows_body;
use crate::renderer::typeset::{
    is_synthetic_line_seg, stored_vpos_top_collision, ColumnBreakType, Control, HeaderFooterApply,
    HeaderFooterRef, PageContent, PageItem, Paragraph,
};
/// 저장 줄이 앞 문단보다 위에서 시작하고 자기 줄 상자 안쪽(앞 간격만 지난 자리)에
/// 놓이면, 한/글이 이 문단을 새 쪽의 첫 줄로 조판했다는 저장 증거다. 쪽 안에서
/// 앞 문단 뒤의 줄은 앞 문단보다 아래에 놓이므로 되감긴 작은 vpos 는 쪽 경계 말고는
/// 생기지 않는다. vpos 가 0 인 값은 생성 HWPX 가 흔히 남기므로 증거로 쓰지 않는다.
fn stored_page_top_restart(prev: &Paragraph, curr: &Paragraph) -> bool {
    use crate::model::paragraph::LineSeg;
    let real = |ls: &&LineSeg| {
        ls.tag & LineSeg::TAG_FIRST_SEGMENT != 0 && ls.segment_width > 0 && ls.line_height > 0
    };
    // 앞 문단이 표 호스트이면 저장 줄의 폭이 0 이다. 위치만 쓰므로 폭은 보지 않는다.
    let (Some(prev_first), Some(curr_first)) = (
        prev.line_segs.iter().find(|ls| !is_synthetic_line_seg(ls)),
        curr.line_segs.iter().find(real),
    ) else {
        return false;
    };
    curr_first.vertical_pos > 0
        && curr_first.vertical_pos < curr_first.line_height
        && curr_first.vertical_pos < prev_first.vertical_pos
}

/// 표 조각이 끝난 자리 아래에 빈 문단의 줄 상자가 들지 않는다. 한/글은 이 문단을 새 쪽 첫 줄에
/// 두고 그 쪽을 인쇄한다. 줄 상자만 견주고 줄간격은 넣지 않으며, 표를 담은 빈 문단의 줄은 표
/// 아래에 자리를 차지하지 않는다(한/글 2020 합성 표 인쇄: 줄 상자 1000HU 는 남은 자리 1010HU 에는
/// 들고 990HU 에는 들지 않아 빈 쪽이 는다. 한 쪽 표와 쪽을 나눈 표가 같다).
///
/// 저장 줄이 쪽 첫 줄로 되감기지 않고 본문 안에서 끝나면 한/글이 그 줄을 표와 같은 쪽에 둔
/// 기록이므로 빈 쪽을 남기지 않는다(한/글 2020: 문서 #576 319쪽 — 줄 69379+1100HU, 본문 71717HU).
fn line_misses_room_below_table(para: &Paragraph, table_page: &PageContent) -> bool {
    let layout = &table_page.layout;
    let Some(column) = table_page.column_contents.last() else {
        return false;
    };
    para.line_segs
        .iter()
        .find(|line| !is_synthetic_line_seg(line) && line.line_height > 0)
        .is_some_and(|line| {
            let line_height = crate::renderer::hwpunit_to_px(line.line_height, layout.dpi);
            let stored_top = crate::renderer::hwpunit_to_px(line.vertical_pos, layout.dpi);
            if line.vertical_pos > 0 && stored_top + line_height <= layout.body_area.height {
                return false;
            }
            column.zone_y_offset + column.used_height + line_height > layout.body_area.height
        })
}

/// 끝 페이지가 가시 내용이나 명시적인 쪽/구역 나누기 없이 빈 문단만 가진 경우
/// 제거한다.
///
/// HWPX는 편집 중 남은 빈 문단에도 저장 vpos를 보존한다. 마지막 표 조각이 앞
/// 쪽을 거의 채우면 그 vpos가 빈 문단을 새 물리 쪽으로 보낼 수 있지만, 한컴
/// 출력은 이를 새 빈 쪽으로 인쇄하지 않는다. 여기서 앞 쪽의 실내용/의도적인
/// 페이지 나누기와 가시 control은 절대 제거하지 않는다.
///
/// [#5907] 앞뒤 문단이 둘 다 stored vpos 0 을 주장해 열린 쪽도 보존한다 —
/// 넘침 잔재가 아니라 한/글이 저장한 쪽 경계 그 자체이므로, 한/글도 그 빈 쪽을
/// 인쇄한다 (`samples/p122.hwp` 3쪽, 정본 `pdf/p122-2022.pdf`).
///
/// 표 아래 남은 자리에 줄 상자가 들지 않는 빈 문단의 쪽도 보존한다
/// ([`line_misses_room_below_table`]).
///
/// 저장 줄이 본문 높이를 넘는 빈 문단의 쪽도 보존한다. 편집기는 Enter 로 만든
/// 문단의 vpos 를 쪽 경계에서 되감지 않고 이어 쓰므로, 저장 조판으로도 앞 쪽에
/// 들어가지 않는다 — 흐름이 넘쳐 연 정당한 쪽이다. 버리면 그 문단이 어느 쪽에도
/// 속하지 않아 캐럿이 갈 곳이 없다.
pub(super) fn discard_terminal_blank_only_page(
    pages: &mut Vec<PageContent>,
    paragraphs: &[Paragraph],
) {
    if pages.len() <= 1 {
        return;
    }
    let Some(last_page) = pages.last() else {
        return;
    };
    // #3637의 저장 표 꼬리 호환 처리는 표 바로 뒤의 종료 문단에만 적용한다.
    // 일반 본문 줄을 거친 반복 Enter의 새 쪽은 그 표의 꼬리가 아니다.
    let Some(PageItem::PartialTable {
        para_index: table_para,
        ..
    }) = pages
        .get(pages.len() - 2)
        .and_then(|page| page.column_contents.last())
        .and_then(|column| column.items.last())
    else {
        return;
    };
    let mut tail_items = last_page
        .column_contents
        .iter()
        .flat_map(|column| &column.items);
    let Some(PageItem::FullParagraph {
        para_index: tail_para,
    }) = tail_items.next()
    else {
        return;
    };
    if tail_items.next().is_some() || table_para.checked_add(1) != Some(*tail_para) {
        return;
    }
    let mut has_item = false;
    let blank_only = last_page.column_contents.iter().all(|column| {
        if !column.wrap_around_paras.is_empty() {
            return false;
        }
        column.items.iter().all(|item| {
            let PageItem::FullParagraph { para_index } = item else {
                return false;
            };
            has_item = true;
            let Some(para) = paragraphs.get(*para_index) else {
                return false;
            };
            let no_visible_text = para
                .text
                .chars()
                .all(|ch| ch.is_control() || ch.is_whitespace());
            let opened_by_stored_vpos_reset = *para_index > 0
                && paragraphs
                    .get(*para_index - 1)
                    .is_some_and(|prev| stored_vpos_top_collision(prev, para));
            let opened_by_stored_page_top = *para_index > 0
                && paragraphs
                    .get(*para_index - 1)
                    .is_some_and(|prev| stored_page_top_restart(prev, para));
            let stored_line_overflows_body = stored_line_overflows_body(
                para,
                last_page.layout.body_area.height,
                last_page.layout.dpi,
            );
            let misses_room_below_table = pages
                .get(pages.len() - 2)
                .is_some_and(|page| line_misses_room_below_table(para, page));
            no_visible_text
                && para.controls.is_empty()
                && !misses_room_below_table
                && !opened_by_stored_vpos_reset
                && !opened_by_stored_page_top
                && !stored_line_overflows_body
                && !matches!(
                    para.column_type,
                    ColumnBreakType::Page | ColumnBreakType::Section
                )
        })
    });
    if has_item && blank_only {
        pages.pop();
    }
}
/// 페이지 번호 + 머리말/꼬리말 최종 할당 (기존 Paginator::finalize_pages와 동일)
pub(in crate::renderer::typeset) fn finalize_pages(
    pages: &mut [PageContent],
    hf_entries: &[(usize, HeaderFooterRef, bool, HeaderFooterApply)],
    page_number_pos: &Option<crate::model::control::PageNumberPos>,
    paragraphs: &[Paragraph],
) {
    match finalize_pages_with_storage(
        pages,
        hf_entries,
        page_number_pos,
        paragraphs,
        &crate::storage::Unbounded,
    ) {
        Ok(()) => (),
        Err(never) => match never {},
    }
}
pub(in crate::renderer::typeset) fn finalize_pages_with_storage<S: crate::storage::Storage>(
    pages: &mut [PageContent],
    hf_entries: &[(usize, HeaderFooterRef, bool, HeaderFooterApply)],
    page_number_pos: &Option<crate::model::control::PageNumberPos>,
    paragraphs: &[Paragraph],
    storage: &S,
) -> Result<(), S::Error> {
    // 쪽번호: PageNumberAssigner 가 NewNumber 1회 적용 + 단조 증가를 보장 (Issue #353)
    // 머리말/꼬리말 선택은 engine.rs 와 같은 규칙을 쓴다 — 종류별로 누적하고 쪽 홀짝에
    // 더 구체적인 것을 고른다. 한 변수에 덮어쓰면 등장 순서가 구체성을 이긴다 (#3234).
    let mut active_hf = crate::renderer::pagination::ActiveHeaderFooter::default();
    let events = crate::renderer::page_number::PageControlEvents::collect_with_storage(
        pages, paragraphs, storage,
    )?;
    let mut assigner =
        crate::renderer::page_number::PageNumberAssigner::new_for_pages(&events.new_numbers, 1)
            .with_parity_adjusts(&events.parity_adjusts);

    // 떠 있는 개체만 다음 쪽으로 넘어간 host 문단의 머리말·꼬리말은 host 줄이 놓인 쪽부터
    // 적용된다. 쪽마다 다음 쪽 첫 항목을 보고 그 host 문단을 미리 찾아 둔다.
    let carried_hosts = crate::renderer::pagination::header_footer_carried_hosts_with_storage(
        pages, paragraphs, storage,
    )?;

    for (i, page) in pages.iter_mut().enumerate() {
        let page_num = assigner.assign_with_storage(page, storage)?;

        // 이 페이지에 속하는 머리말/꼬리말 갱신
        let page_last_para = page
            .column_contents
            .iter()
            .flat_map(|col| col.items.iter())
            .filter_map(|item| match item {
                PageItem::FullParagraph { para_index } => Some(*para_index),
                PageItem::PartialParagraph { para_index, .. } => Some(*para_index),
                PageItem::Table { para_index, .. } => Some(*para_index),
                PageItem::PartialTable { para_index, .. } => Some(*para_index),
                PageItem::Shape { para_index, .. } => Some(*para_index),
                PageItem::EndnoteSeparator { .. } => None,
            })
            .max()
            .max(carried_hosts[i]);

        if let Some(last_pi) = page_last_para {
            active_hf.accumulate_with_storage(hf_entries, last_pi, storage)?;
        }

        page.page_number = page_num;
        page.page_number_restarted = assigner.last_restarted();
        page.page_number_parity = assigner.last_parity();
        let (current_header, current_footer) = active_hf.active_with_storage(page_num, storage)?;
        page.active_header = current_header;
        page.active_footer = current_footer;
        if !events.positions.is_empty() {
            page.page_number_pos = events
                .active_position(i)
                .map(|value| crate::storage::try_clone(value, storage))
                .transpose()?;
        } else if !assigner.should_hide_page_number() {
            page.page_number_pos = crate::storage::try_clone(page_number_pos, storage)?;
        }

        // 한 컨트롤의 감추기는 소스 위치가 매핑된 한 쪽에만 적용한다.
        if let Some((_, hide)) = events.hides.iter().rev().find(|(target, _)| *target == i) {
            page.page_hide = Some(crate::storage::try_clone(hide, storage)?);
        }
    }
    Ok(())
}
