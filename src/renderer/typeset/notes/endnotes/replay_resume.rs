//! [#10177] 미주 단 재생을 앞 재생에서 이어 갈 수 있는지 판정한다.
//!
//! 재생은 단의 항목 목록 전체를 다시 놓는다. 목록은 이미 단에 놓인 항목 뒤에 이번에 재어 볼
//! 후보를 붙인 것이고, 이어지는 재생은 놓인 항목이 하나 늘거나 후보만 바뀐다. 그래서 재생마다
//! 놓인 항목의 끝에서 [`LOOKAHEAD_ITEMS`]번째 항목 직전까지 놓은 상태를 남겨 두면 다음 재생은
//! 거기서부터 놓으면 된다. 잉크 범위 재생에서는 한 줄짜리 미주 내부 문단도 앞에서 확인하는
//! 항목에 포함한다. 그 후보가 그대로 방출된 경우에만 다음 재생이 한 항목을 더 건너뛴다.
//!
//! 재생은 두 가지다. 단 바닥 재생([`ReplayInputs::of`])은 조판 중인 단과 쪽을 그대로 놓고,
//! 잉크 범위 재생([`ReplayInputs::of_extent`])은 그 단의 문단만 번호를 다시 매겨 놓는다.
//! 두 재생의 입력은 서로 바꿔 쓸 수 없으므로 남겨 둔 상태도 따로 보관한다.
//!
//! 이어 가는 조건은 「남겨 둔 상태를 만든 입력」과 「이번 입력」을 비교해 정한다.
//! 남겨 둔 자리 앞의 항목들을 앞부분, 앞부분의 문단과 그 다음 문단, 그리고 남겨 둔 자리부터
//! [`LOOKAHEAD_ITEMS`]개 항목의 문단까지를 앞부분이 읽는 문단이라고 하면,
//! - 항목 목록은 앞부분과 그 뒤 [`LOOKAHEAD_ITEMS`]개까지 같아야 한다.
//! - 문단마다 든 입력(미주 소유자, 재생 자리의 판, 표 측정, 어울림 기준, 글자처럼 놓인 개체의
//!   자리)은 앞부분이 읽는 문단의 것이 같아야 한다.
//! - 그 밖의 입력(단의 나머지 필드, 쪽, 단 영역, 조판 설정)은 전부 같아야 한다.
//!
//! 이 조건은 「앞 항목의 배치가 뒤로 [`LOOKAHEAD_ITEMS`]개 항목, 문단 하나까지만 읽는다」는
//! 것에 기대고, 이것은 `build_single_column` 의 구조가 보장하는 성질이 아니다. 그래서
//! 검증 모드([`crate::diagnostics::replay_resume`])를 둔다. 검증 모드에서는 이어 간 재생마다
//! 처음부터 놓는 재생을 한 번 더 돌려 결과를 비트 단위로 비교한다.

use crate::renderer::height_measurer::{MeasuredCell, MeasuredTable};
use crate::renderer::layout::{ColumnRestore, ColumnResumePoint, EndnoteColumnPlacements};
use crate::renderer::page_layout::LayoutRect;
use crate::renderer::pagination::{ColumnContent, EndnoteParaSource, PageContent, PageItem};
use crate::renderer::typeset::page_item_para_index;
use std::collections::{HashMap, VecDeque};
use std::fmt::Write;

/// 앞 항목의 배치가 읽는 뒤 항목의 수. 남겨 두는 자리는 놓인 항목의 끝에서 이만큼 앞이다.
pub(super) const LOOKAHEAD_ITEMS: usize = 2;

/// 보관하는 상태의 수. 단 바닥 재생은 서로 다른 표 측정을 든 호출자들이 같은 단을 번갈아
/// 재생하므로, 호출자마다 자기 입력으로 남긴 상태가 하나씩 있어야 이어 간다.
const KEPT_POINTS: usize = 4;

/// 항목 목록의 표기. 항목마다 글을 따로 두지 않고 한 줄에 이어 적는다.
struct ItemList {
    text: String,
    /// 항목마다 `text` 에서 끝나는 자리.
    ends: Vec<usize>,
    /// 항목이 가리키는 문단.
    paras: Vec<Option<usize>>,
}

impl ItemList {
    fn of(items: &[PageItem]) -> Self {
        let mut list = ItemList {
            text: String::with_capacity(items.len() * 64),
            ends: Vec::with_capacity(items.len()),
            paras: Vec::with_capacity(items.len()),
        };
        for item in items {
            let _ = write!(list.text, "{item:?}");
            list.ends.push(list.text.len());
            list.paras.push(page_item_para_index(item));
        }
        list
    }

    fn len(&self) -> usize {
        self.ends.len()
    }

    /// 앞에서 `count` 개가 같은가.
    fn same_prefix(&self, other: &ItemList, count: usize) -> bool {
        let end = count.checked_sub(1).map_or(0, |last| self.ends[last]);
        self.ends[..count] == other.ends[..count]
            && self.text.as_bytes()[..end] == other.text.as_bytes()[..end]
    }

    fn last_para(&self, range: std::ops::Range<usize>) -> Option<usize> {
        self.paras[range].iter().flatten().copied().max()
    }
}

/// 값을 수열로 적는다. 길이가 바뀌는 것은 길이를 먼저 적으므로 같은 수열이면 같은 값이다.
/// 실수는 비트로 적는다.
struct Words(Vec<u64>);

impl Words {
    fn count(&mut self, value: usize) {
        self.0.push(value as u64);
    }

    fn flag(&mut self, value: bool) {
        self.0.push(u64::from(value));
    }

    fn real(&mut self, value: f64) {
        self.0.push(value.to_bits());
    }

    fn counts(&mut self, values: &[usize]) {
        self.count(values.len());
        self.0.extend(values.iter().map(|value| *value as u64));
    }

    fn reals(&mut self, values: &[f64]) {
        self.count(values.len());
        self.0.extend(values.iter().map(|value| value.to_bits()));
    }

    fn optional_reals(&mut self, values: Option<&[f64]>) {
        self.flag(values.is_some());
        if let Some(values) = values {
            self.reals(values);
        }
    }
}

/// 표 측정 하나를 수열로 적는다. 재생마다 모든 표 측정을 적으므로 글로 옮기지 않는다.
// 저장소는 `unused_variables` 를 허용한다. 여기서는 받은 필드를 적지 않으면 멈추게 한다.
#[deny(unused_variables)]
fn table_words(table: &MeasuredTable) -> Vec<u64> {
    // 필드를 더하면 여기서 컴파일이 멈춘다.
    let MeasuredTable {
        para_index,
        control_index,
        unwrapped_table_depth,
        total_height,
        row_heights,
        row_frame_heights,
        baseline_row_heights,
        baseline_declared_row_heights,
        fragment_block_frames,
        nested_row_trims,
        tail_band_continues,
        caption_height,
        cell_spacing,
        cumulative_heights,
        repeat_header,
        has_header_cells,
        cells,
        page_break,
        row_block_start,
        row_block_end,
    } = table;
    let mut words = Words(Vec::with_capacity(64 + cells.len() * 16));
    words.count(*para_index);
    words.count(*control_index);
    words.count(*unwrapped_table_depth);
    words.real(*total_height);
    words.reals(row_heights);
    words.optional_reals(row_frame_heights.as_deref());
    words.optional_reals(baseline_row_heights.as_deref());
    words.reals(baseline_declared_row_heights);
    words.count(fragment_block_frames.len());
    for (start, end) in fragment_block_frames {
        words.count(*start);
        words.count(*end);
    }
    words.count(nested_row_trims.len());
    for trim in nested_row_trims {
        let crate::renderer::pagination::NestedRowTrim {
            cell_index,
            para_index,
            child_row,
            trim,
        } = trim;
        words.count(*cell_index);
        words.count(*para_index);
        words.count(*child_row);
        words.real(*trim);
    }
    words.flag(*tail_band_continues);
    words.real(*caption_height);
    words.real(*cell_spacing);
    words.reals(cumulative_heights);
    words.flag(*repeat_header);
    words.flag(*has_header_cells);
    words.count(cells.len());
    for cell in cells {
        let MeasuredCell {
            row,
            col,
            row_span,
            padding_top,
            padding_bottom,
            content_width,
            line_heights,
            total_content_height,
            para_line_counts,
            has_nested_table,
            nested_split_row_count,
            deferrable_top_and_bottom_picture,
        } = cell;
        words.count(*row);
        words.count(*col);
        words.count(*row_span);
        words.real(*padding_top);
        words.real(*padding_bottom);
        words.real(*content_width);
        words.reals(line_heights);
        words.real(*total_content_height);
        words.counts(para_line_counts);
        words.flag(*has_nested_table);
        words.count(*nested_split_row_count);
        words.flag(*deferrable_top_and_bottom_picture);
    }
    words.count(*page_break as usize);
    words.counts(row_block_start);
    words.counts(row_block_end);
    words.0
}

/// 재생 자리에 놓은 문단: (자리, 문단의 전역 번호, 판). 판이 없는 문단은 `None`.
/// 단 바닥 재생은 자리가 전역 번호와 같고, 잉크 범위 재생은 단 안에서 매긴 번호다.
pub(super) type Slot = (usize, usize, Option<u64>);

/// 어울림 기준에서 기준 문단을 뺀 값: (글 시작, 글 너비, 줄 밴드의 위아래). 실수는 비트로 든다.
/// 재생마다 모든 어울림 기준을 비교하므로 글로 옮기지 않는다.
type WrapAnchorWords = (i32, i32, Option<(u64, u64)>, Option<i32>);

/// 키 순으로 늘어놓은 표. 재생마다 새로 만든 `HashMap` 은 내용이 같아도 도는 순서가 다르다.
fn in_key_order<K: Ord + Copy, V>(map: &HashMap<K, V>) -> Vec<(K, &V)> {
    let mut entries: Vec<(K, &V)> = map.iter().map(|(key, value)| (*key, value)).collect();
    entries.sort_unstable_by_key(|(key, _)| *key);
    entries
}

/// 재생 한 번의 입력 가운데 이어 하기 판정에 쓰는 것.
pub(super) struct ReplayInputs {
    /// 문단마다 든 입력을 뺀 나머지를 적은 글. 같은 글이면 같은 입력이다.
    context: String,
    items: ItemList,
    /// 미주 문단의 첫 전역 번호.
    source_base: usize,
    /// 재생 자리의 수. 재생이 받는 문단 목록의 길이다.
    slot_len: usize,
    /// 재생 자리에 놓은 문단을 자리 순으로 든다.
    slots: Vec<Slot>,
    /// 표 측정. (문단, 측정을 적은 수열) 을 목록 순서대로 든다.
    tables: Vec<(usize, Vec<u64>)>,
    /// 어울림 기준. (문단, 기준 문단, 나머지 값) 을 문단 순으로 든다.
    wrap_anchors: Vec<(usize, usize, WrapAnchorWords)>,
    /// 글자처럼 놓인 개체의 자리. ((문단, 컨트롤), 표기) 를 키 순으로 든다.
    inline_placements: Vec<((usize, usize), String)>,
}

// 저장소는 `unused_variables` 를 허용한다. 여기서는 구조 분해로 받은 필드를 적지 않으면
// 멈추게 한다.
#[deny(unused_variables)]
impl ReplayInputs {
    /// `column` 은 항목 목록과 `used_height` 를 빼고 전부 적는다. `used_height` 는 조판 뒤의
    /// 진단과 편집만 읽고 단 조판은 읽지 않는다
    /// (`tests/cases/issue_10177_column_resume_contract.rs` 가 고정한다).
    /// `settings` 는 호출자가 재생마다 엔진에 주는 나머지 값이다.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn of(
        column: &ColumnContent,
        page: &PageContent,
        col_area: &LayoutRect,
        tables: &[MeasuredTable],
        settings: &dyn std::fmt::Debug,
        source_base: usize,
        slot_len: usize,
        slots: Vec<Slot>,
    ) -> Self {
        // 필드를 더하면 여기서 컴파일이 멈춘다.
        let ColumnContent {
            paragraph_origins,
            computed_paragraphs,
            host_compositions,
            stored_paragraph_flow_ends,
            stored_column_top_spacings,
            paragraph_float_placements,
            float_pushed_line_spacings,
            page_band_flow_starts,
            inline_flow_plans,
            inline_placements,
            column_index,
            start_height,
            endnote_flow,
            items,
            zone_layout,
            zone_y_offset,
            wrap_around_paras,
            used_height: _,
            wrap_anchors,
            overlay_continuations,
            overlay_cuts,
        } = column;
        let mut context = String::with_capacity(4096);
        let _ = write!(
            context,
            "{column_index:?}|{start_height:?}|{endnote_flow:?}|{zone_layout:?}|{zone_y_offset:?}|\
             {wrap_around_paras:?}|{overlay_continuations:?}|{overlay_cuts:?}|\
             {paragraph_origins:?}|{computed_paragraphs:?}|{host_compositions:?}|\
             {stored_paragraph_flow_ends:?}|{stored_column_top_spacings:?}|\
             {paragraph_float_placements:?}|{float_pushed_line_spacings:?}|\
             {page_band_flow_starts:?}|{inline_flow_plans:?}|\
             {page:?}|{col_area:?}|{settings:?}"
        );
        ReplayInputs {
            context,
            items: ItemList::of(items),
            source_base,
            slot_len,
            slots: Self::slots_in_order(slots),
            tables: tables
                .iter()
                .map(|table| (table.para_index, table_words(table)))
                .collect(),
            wrap_anchors: Self::wrap_anchors_in_order(wrap_anchors),
            inline_placements: Self::inline_placements_in_order(inline_placements),
        }
    }

    /// 잉크 범위 재생의 입력. 배치 엔진은 단과 쪽을 `items`, `placements`, `col_area` 와
    /// 호출자가 주는 나머지 값(`settings`)만으로 만든다
    /// (`LayoutEngine::measure_endnote_column_extent`). 표 측정은 주지 않는다.
    pub(super) fn of_extent(
        items: &[PageItem],
        placements: &EndnoteColumnPlacements,
        col_area: &LayoutRect,
        settings: &dyn std::fmt::Debug,
        source_base: usize,
        slot_len: usize,
        slots: Vec<Slot>,
    ) -> Self {
        // 필드를 더하면 여기서 컴파일이 멈춘다.
        let EndnoteColumnPlacements {
            host_compositions,
            stored_paragraph_flow_ends,
            stored_column_top_spacings,
            wrap_anchors,
            inline_placements,
            inline_flow_plans,
            paragraph_float_placements,
            float_pushed_line_spacings,
            page_band_flow_starts,
        } = placements;
        let mut context = String::with_capacity(1024);
        let _ = write!(
            context,
            "{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{col_area:?}|{settings:?}",
            in_key_order(host_compositions),
            in_key_order(stored_paragraph_flow_ends),
            in_key_order(stored_column_top_spacings),
            in_key_order(inline_flow_plans),
            in_key_order(paragraph_float_placements),
            in_key_order(float_pushed_line_spacings),
            in_key_order(page_band_flow_starts),
        );
        ReplayInputs {
            context,
            items: ItemList::of(items),
            source_base,
            slot_len,
            slots: Self::slots_in_order(slots),
            tables: Vec::new(),
            wrap_anchors: Self::wrap_anchors_in_order(wrap_anchors),
            inline_placements: Self::inline_placements_in_order(inline_placements),
        }
    }

    fn slots_in_order(mut slots: Vec<Slot>) -> Vec<Slot> {
        slots.sort_unstable();
        slots
    }

    fn wrap_anchors_in_order(
        wrap_anchors: &HashMap<usize, crate::renderer::pagination::WrapAnchorRef>,
    ) -> Vec<(usize, usize, WrapAnchorWords)> {
        let mut wrap_anchors: Vec<(usize, usize, WrapAnchorWords)> = wrap_anchors
            .iter()
            .map(|(para, anchor)| {
                // 필드를 더하면 여기서 컴파일이 멈춘다.
                let crate::renderer::pagination::WrapAnchorRef {
                    anchor_para_index,
                    anchor_cs,
                    anchor_sw,
                    band_y_range,
                    host_line_start,
                } = anchor;
                let band = band_y_range.map(|(top, bottom)| (top.to_bits(), bottom.to_bits()));
                (
                    *para,
                    *anchor_para_index,
                    (*anchor_cs, *anchor_sw, band, *host_line_start),
                )
            })
            .collect();
        wrap_anchors.sort_unstable();
        wrap_anchors
    }

    fn inline_placements_in_order(
        inline_placements: &HashMap<
            (usize, usize),
            crate::renderer::float_placement::InlineBoxPlacement,
        >,
    ) -> Vec<((usize, usize), String)> {
        let mut inline_placements: Vec<((usize, usize), String)> = inline_placements
            .iter()
            .map(|(key, placement)| (*key, format!("{placement:?}")))
            .collect();
        inline_placements.sort_unstable();
        inline_placements
    }
}

fn same_source(a: &EndnoteParaSource, b: &EndnoteParaSource) -> bool {
    // 필드를 더하면 여기서 컴파일이 멈춘다. 앞의 넷은 `same_note` 가 본다.
    let EndnoteParaSource {
        section_index: _,
        para_index: _,
        control_index: _,
        cell_path: _,
        note_para_index,
        tail_leading_consumed_hu,
    } = a;
    a.same_note(b)
        && *note_para_index == b.note_para_index
        && *tail_leading_consumed_hu == b.tail_leading_consumed_hu
}

/// 남겨 둔 상태와 그 상태를 만든 입력.
struct Kept {
    inputs: ReplayInputs,
    sources: Vec<EndnoteParaSource>,
    point: ColumnResumePoint,
}

impl Kept {
    /// `next` 가 이 상태에서 이어 가도 되는가. 안 되면 까닭을 돌려준다.
    fn continues_into(
        &self,
        next: &ReplayInputs,
        next_sources: &[EndnoteParaSource],
    ) -> Result<(), &'static str> {
        Self::verdict(
            self.point.item_ordinal,
            &self.inputs,
            &self.sources,
            next,
            next_sources,
        )
    }

    /// `at` 번째 항목 직전에 남긴 상태(`kept`, `kept_sources`)에서 `next` 가 이어 가도 되는가.
    /// 남겨 둔 조판 상태는 읽지 않는다. 판정은 두 입력만으로 정한다.
    fn verdict(
        at: usize,
        kept: &ReplayInputs,
        kept_sources: &[EndnoteParaSource],
        next: &ReplayInputs,
        next_sources: &[EndnoteParaSource],
    ) -> Result<(), &'static str> {
        let window = at + LOOKAHEAD_ITEMS;
        if kept.items.len() < window || next.items.len() < window {
            return Err("항목이 모자란다");
        }
        if kept.context != next.context || kept.source_base != next.source_base {
            return Err("문단 밖의 입력이 다르다");
        }
        if !kept.items.same_prefix(&next.items, window) {
            return Err("앞 항목이 다르다");
        }
        // 앞부분이 읽는 문단의 끝: 앞부분의 문단 다음 문단과, 뒤 두 항목의 문단 가운데 큰 쪽.
        let Some(bound) = next
            .items
            .last_para(0..at)
            .map(|para| para + 1)
            .max(next.items.last_para(at..window))
        else {
            return Err("문단을 가리키는 항목이 없다");
        };
        // 문단 목록의 길이는 재생마다 늘어난다. 앞부분이 읽는 범위에서만 같으면 된다.
        if kept.slot_len.min(bound + 1) != next.slot_len.min(bound + 1) {
            return Err("문단 목록의 길이가 다르다");
        }
        let read_slots = |inputs: &ReplayInputs| -> usize {
            inputs.slots.partition_point(|(slot, _, _)| *slot <= bound)
        };
        let (before, after) = (
            &kept.slots[..read_slots(kept)],
            &next.slots[..read_slots(next)],
        );
        if before != after {
            return Err("놓은 문단이나 판이 다르다");
        }
        if before.iter().any(|(_, _, version)| version.is_none()) {
            return Err("판이 없는 문단이 있다");
        }
        let source_end = (bound + 1).saturating_sub(kept.source_base);
        let same_sources =
            (0..source_end).all(
                |index| match (kept_sources.get(index), next_sources.get(index)) {
                    (Some(a), Some(b)) => same_source(a, b),
                    (None, None) => true,
                    _ => false,
                },
            );
        if !same_sources {
            return Err("미주 소유자가 다르다");
        }
        // 표 측정은 놓는 항목의 문단으로 찾는다.
        let read_tables = |tables: &[(usize, Vec<u64>)], other: &[(usize, Vec<u64>)]| {
            tables
                .iter()
                .filter(|(para, _)| *para <= bound)
                .eq(other.iter().filter(|(para, _)| *para <= bound))
        };
        if !read_tables(&kept.tables, &next.tables) {
            return Err("표 측정이 다르다");
        }
        // 어울림 기준은 놓는 문단으로 찾거나, 「이 문단을 기준으로 삼는 문단이 있는가」를 묻는다.
        let read_anchors = |inputs: &ReplayInputs| -> (usize, Vec<usize>) {
            let end = inputs
                .wrap_anchors
                .partition_point(|(para, _, _)| *para <= bound);
            let mut anchored: Vec<usize> = inputs
                .wrap_anchors
                .iter()
                .map(|(_, anchor, _)| *anchor)
                .filter(|anchor| *anchor <= bound)
                .collect();
            anchored.sort_unstable();
            anchored.dedup();
            (end, anchored)
        };
        let ((kept_end, kept_anchored), (next_end, next_anchored)) =
            (read_anchors(kept), read_anchors(next));
        if kept.wrap_anchors[..kept_end] != next.wrap_anchors[..next_end]
            || kept_anchored != next_anchored
        {
            return Err("어울림 기준이 다르다");
        }
        // 글자처럼 놓인 개체의 자리는 놓는 문단과 그 앞 문단의 것을 읽는다.
        let read_placements = |inputs: &ReplayInputs| -> usize {
            inputs
                .inline_placements
                .partition_point(|((para, _), _)| *para <= bound)
        };
        if kept.inline_placements[..read_placements(kept)]
            != next.inline_placements[..read_placements(next)]
        {
            return Err("글자처럼 놓인 개체의 자리가 다르다");
        }
        Ok(())
    }
}

/// 잉크 범위 재생 한 번의 입력을 회귀 테스트가 적는 모양. **rhwp 의 API 가 아니다.**
///
/// 판정은 조판 중에만 불리고, 문서 입력으로는 조건 하나만 어긋나는 경우를 만들 수 없는 것이
/// 있다(전역 문단 번호, 판). 그 조건을 따로 고정하려고 `tests/cases` 에 입구를 연다.
/// 입력은 조판이 쓰는 [`ReplayInputs::of_extent`] 로 만든다.
#[doc(hidden)]
pub struct ExtentReplayProbe {
    pub items: Vec<PageItem>,
    pub col_area: LayoutRect,
    /// 호출자가 재생마다 엔진에 주는 나머지 값의 표기.
    pub settings: String,
    pub source_base: usize,
    /// (자리, 문단의 전역 번호, 판).
    pub slots: Vec<(usize, usize, Option<u64>)>,
    pub sources: Vec<EndnoteParaSource>,
    /// (문단, 어울림 기준).
    pub wrap_anchors: Vec<(usize, crate::renderer::pagination::WrapAnchorRef)>,
}

impl ExtentReplayProbe {
    fn inputs(&self) -> ReplayInputs {
        let placements = EndnoteColumnPlacements {
            wrap_anchors: self.wrap_anchors.iter().cloned().collect(),
            ..Default::default()
        };
        ReplayInputs::of_extent(
            &self.items,
            &placements,
            &self.col_area,
            &self.settings,
            self.source_base,
            self.slots.len() + 1,
            self.slots.clone(),
        )
    }
}

/// `at` 번째 항목 직전에 `kept` 로 남긴 상태에서 `next` 가 이어 가도 되는가. 조판이 쓰는 판정을
/// 그대로 부른다. **rhwp 의 API 가 아니다**([`ExtentReplayProbe`]).
#[doc(hidden)]
pub fn extent_replay_verdict(
    at: usize,
    kept: &ExtentReplayProbe,
    next: &ExtentReplayProbe,
) -> Result<(), &'static str> {
    Kept::verdict(
        at,
        &kept.inputs(),
        &kept.sources,
        &next.inputs(),
        &next.sources,
    )
}

/// 앞 재생들이 남긴 상태.
#[derive(Default)]
pub(in crate::renderer::typeset) struct ReplayResume {
    kept: VecDeque<Kept>,
}

impl ReplayResume {
    /// 이번 입력이 이어 갈 수 있는 상태 가운데 가장 뒤의 것을 내준다.
    ///
    /// `capture_position` 은 이번 재생이 상태를 남길 자리다. 그 자리가 내줄 상태의 자리보다
    /// 뒤면 이번 재생이 새 상태를 남기고, 다음 재생은 그 새 상태에서 이어 간다. 그때는 내줄
    /// 상태를 보관에서 빼서 넘긴다. 받은 쪽은 복제하지 않고 그대로 쓴다. 자리가 같으면(후보만
    /// 바뀐 재생) 새 상태를 남기지 않으므로 보관한 채로 빌려준다.
    pub(super) fn resume_from(
        &mut self,
        next: &ReplayInputs,
        next_sources: &[EndnoteParaSource],
        capture_position: Option<usize>,
    ) -> Option<ColumnRestore<'_>> {
        let (index, at) = self
            .kept
            .iter()
            .enumerate()
            .filter(|(_, kept)| kept.continues_into(next, next_sources).is_ok())
            .map(|(index, kept)| (index, kept.point.item_ordinal))
            .max_by_key(|(_, at)| *at)?;
        if capture_position.is_some_and(|position| position > at) {
            self.kept
                .remove(index)
                .map(|kept| ColumnRestore::Taken(Box::new(kept.point)))
        } else {
            self.kept
                .get(index)
                .map(|kept| ColumnRestore::Shared(&kept.point))
        }
    }

    pub(super) fn store(
        &mut self,
        inputs: ReplayInputs,
        sources: Vec<EndnoteParaSource>,
        point: ColumnResumePoint,
    ) {
        if self.kept.len() == KEPT_POINTS {
            self.kept.pop_front();
        }
        self.kept.push_back(Kept {
            inputs,
            sources,
            point,
        });
    }

    /// 잉크 범위 재생은 한 단에서 놓인 항목이 늘어나는 순서로 불리므로 최신 상태만 남긴다.
    pub(super) fn store_only(
        &mut self,
        inputs: ReplayInputs,
        sources: Vec<EndnoteParaSource>,
        point: ColumnResumePoint,
    ) {
        self.kept.clear();
        self.kept.push_back(Kept {
            inputs,
            sources,
            point,
        });
    }
}

/// 이번 재생이 상태를 남길 자리. 앞부분이 없으면 남기지 않는다.
///
/// `stable_count` 는 다음 재생에서도 유지될 것으로 예상하는 항목 수다. 여러 조각을 차례로
/// 잴 때는 후보를 뺀 자리에 남겨 두어, 후보가 바뀌어도 그 상태에서 이어 간다.
pub(super) fn capture_position(stable_count: usize) -> Option<usize> {
    stable_count
        .checked_sub(LOOKAHEAD_ITEMS)
        .filter(|position| *position > 0)
}
