//! 떠 있는 표의 양옆 자리에 글줄을 나눠 채운다.
//!
//! 한 물리 줄은 표가 막지 않는 자리들을 왼쪽부터 채우고, 그 자리들은 높이와 기준선을 함께 쓴다.
//! 줄이 높아지면 막히는 자리가 달라지므로, 정해진 높이로 자리를 다시 나누고 처음부터 채운다.

use std::collections::BTreeMap;

use super::{
    alignment, finish_row_metrics, paragraph_row_horizontal, row_advance, Atom, InlineFlowBox,
    InlineFlowContent, InlineFlowPlan, InlineFlowRow, RowEnding, RowMetrics,
};
use crate::model::style::Alignment;
use crate::renderer::{
    hwpunit_to_px,
    layout_frame::{FrameExclusion, LayoutFrame},
    px_to_hwpunit,
    style_resolver::ResolvedParaStyle,
};

pub(super) struct LaneInput<'a> {
    pub atoms: &'a [Atom],
    pub chars: &'a [char],
    /// 낱말의 첫 글자 위치와 낱말 전체의 크기.
    pub words: &'a BTreeMap<usize, RowMetrics>,
    pub exclusions: &'a [FrameExclusion],
    pub horizontal: std::ops::Range<f64>,
    pub style: &'a ResolvedParaStyle,
    pub mark_font_size: Option<f64>,
    pub dpi: f64,
}

/// 한 물리 줄의 자리 하나에 놓일 상자들.
struct Lane {
    left: f64,
    width: f64,
    atoms: std::ops::Range<usize>,
}

struct FilledRow {
    lanes: Vec<Lane>,
    next: usize,
    metrics: RowMetrics,
    forced: bool,
}

impl LaneInput<'_> {
    fn atom(&self, index: usize) -> Option<&InlineFlowBox> {
        match self.atoms.get(index)? {
            Atom::Box(item) | Atom::Break(item) => Some(item),
            Atom::Float(_) => None,
        }
    }

    fn is_space(&self, item: &InlineFlowBox) -> bool {
        matches!(&item.content, InlineFlowContent::Text { range, .. }
            if !range.is_empty() && self.chars[range.clone()].iter().all(|ch| *ch == ' '))
    }

    /// 넘친 공백 가운데 줄 끝에 걸 수. 앞이 글자나 글자처럼 취급한 개체면 둘, 공백이면 하나이고,
    /// 나머지는 다음 자리에서 이어진다. 문단 끝의 공백은 모두 건다.
    fn hanging_spaces(&self, index: usize) -> usize {
        let paragraph_tail = self.atoms[index..].iter().all(|atom| match atom {
            Atom::Box(item) => self.is_space(item),
            _ => false,
        });
        if paragraph_tail {
            return self.atoms.len() - index;
        }
        let after_flow = index
            .checked_sub(1)
            .and_then(|previous| self.atom(previous))
            .is_some_and(|previous| match &previous.content {
                InlineFlowContent::Text { range, .. } => {
                    !range.is_empty() && !self.is_space(previous)
                }
                InlineFlowContent::Table { .. } | InlineFlowContent::Picture { .. } => true,
                _ => false,
            });
        1 + usize::from(after_flow)
    }

    /// `index`에서 시작하는, 나눌 수 없는 묶음의 크기.
    fn unit(&self, item: &InlineFlowBox, widest: f64) -> RowMetrics {
        if let InlineFlowContent::Text { range, .. } = &item.content {
            if let Some(word) = self.words.get(&range.start) {
                if word.width <= widest + 0.02 {
                    return *word;
                }
            }
        }
        RowMetrics::default().with(item)
    }

    fn fill(&self, start: usize, lanes: &[std::ops::Range<i32>], widest: f64) -> FilledRow {
        let mut filled = FilledRow {
            lanes: Vec::new(),
            next: start,
            metrics: RowMetrics::default(),
            forced: false,
        };
        for lane in lanes {
            let left = hwpunit_to_px(lane.start, self.dpi);
            let width = hwpunit_to_px(lane.end - lane.start, self.dpi);
            let first = filled.next;
            let mut used = 0.0;
            // 아직 자리에 넣지 않은 낱말의 남은 끝. 낱말은 첫 글자에서 한 번만 폭을 확인한다.
            let mut word_end = first;
            let mut hanging = None;
            while let Some(atom) = self.atoms.get(filled.next) {
                let Some(item) = self.atom(filled.next) else {
                    break;
                };
                if matches!(atom, Atom::Break(_)) {
                    filled.metrics = filled.metrics.combined(RowMetrics::default().with(item));
                    filled.next += 1;
                    filled.forced = true;
                    break;
                }
                let overflows = |extra: f64| extra > 0.0 && used + extra > width + 0.02;
                if filled.next >= word_end {
                    let unit = self.unit(item, widest);
                    // 줄 끝을 넘는 공백은 그 자리의 끝에 건다.
                    if self.is_space(item) {
                        if overflows(item.width) {
                            let left =
                                hanging.get_or_insert_with(|| self.hanging_spaces(filled.next));
                            if *left == 0 {
                                break;
                            }
                            *left -= 1;
                        } else {
                            used += item.width;
                        }
                        filled.metrics = filled.metrics.combined(RowMetrics::default().with(item));
                        filled.next += 1;
                        continue;
                    }
                    if overflows(unit.width) {
                        break;
                    }
                    let mut word = 0.0;
                    word_end = filled.next;
                    while word + 0.001 < unit.width {
                        let Some(part) = self.atom(word_end) else {
                            break;
                        };
                        word += part.width;
                        word_end += 1;
                    }
                }
                used += item.width;
                filled.metrics = filled.metrics.combined(RowMetrics::default().with(item));
                filled.next += 1;
            }
            filled.lanes.push(Lane {
                left,
                width,
                atoms: first..filled.next,
            });
            if filled.forced || filled.next >= self.atoms.len() {
                break;
            }
        }
        filled
    }

    fn carve<S: crate::storage::Storage>(
        &self,
        horizontal: &std::ops::Range<f64>,
        top: f64,
        height: f64,
        minimum: Option<f64>,
        storage: &S,
    ) -> Result<(Vec<std::ops::Range<i32>>, f64), S::Error> {
        let mut frame = LayoutFrame::new(
            px_to_hwpunit(horizontal.start, self.dpi)..px_to_hwpunit(horizontal.end, self.dpi),
            px_to_hwpunit(top, self.dpi),
            storage.collect(self.exclusions.iter().cloned())?,
        );
        if let Some(minimum) = minimum {
            frame.minimum_width = px_to_hwpunit(minimum, self.dpi)
                .max(1)
                .min(frame.horizontal.end - frame.horizontal.start);
        }
        let height = px_to_hwpunit(height, self.dpi).max(1);
        let lanes = storage.collect(frame.try_carve(height, storage)?.iter().cloned())?;
        Ok((lanes, hwpunit_to_px(frame.top, self.dpi).max(top)))
    }
}

/// 모든 글자와 표를 차례로 자리에 놓아 `plan`의 행을 만든다. 놓을 수 없으면 없다.
pub(super) fn place_with_storage<S: crate::storage::Storage>(
    input: &LaneInput<'_>,
    plan: &mut InlineFlowPlan,
    storage: &S,
) -> Result<Option<()>, S::Error> {
    let mut index = 0;
    while index < input.atoms.len() {
        let horizontal =
            paragraph_row_horizontal(&input.horizontal, input.style, plan.rows.is_empty());
        let widest = horizontal.end - horizontal.start;
        let Some(first) = input.atom(index) else {
            return Ok(None);
        };
        if widest.is_nan() || widest <= 0.0 {
            return Ok(None);
        }
        let mut height = finish_row_metrics(
            RowMetrics::default().with(first),
            plan.fallback_font_size,
            input.style,
            input.dpi,
        );
        let mut minimum = None;
        let (filled, y, metrics) = loop {
            let total = height.baseline + height.descent;
            let (lanes, y) =
                input.carve(&horizontal, plan.next_row_top, total, minimum, storage)?;
            let filled = input.fill(index, &lanes, widest);
            if filled.next == index {
                // 어느 자리에도 들어가지 않으면, 들어갈 만큼 넓은 자리가 나올 때까지 내려간다.
                // 줄 전체보다 넓은 개체는 줄 하나를 차지한다.
                let width = input.unit(first, widest).width.min(widest);
                if minimum.is_none() {
                    minimum = Some(width);
                    continue;
                }
                let mut metrics = RowMetrics::default().with(first);
                metrics =
                    finish_row_metrics(metrics, plan.fallback_font_size, input.style, input.dpi);
                let lane = lanes.first().cloned();
                let Some(lane) = lane else {
                    return Ok(None);
                };
                break (
                    FilledRow {
                        lanes: vec![Lane {
                            left: hwpunit_to_px(lane.start, input.dpi),
                            width: hwpunit_to_px(lane.end - lane.start, input.dpi),
                            atoms: index..index + 1,
                        }],
                        next: index + 1,
                        metrics,
                        forced: false,
                    },
                    y,
                    metrics,
                );
            }
            let metrics = finish_row_metrics(
                filled.metrics,
                plan.fallback_font_size,
                input.style,
                input.dpi,
            );
            if metrics.baseline + metrics.descent <= total + 0.02 {
                break (filled, y, metrics);
            }
            height = metrics;
        };
        plan.carved |= y > plan.next_row_top + 0.02
            || filled.lanes.len() > 1
            || filled.lanes.iter().any(|lane| {
                lane.left > horizontal.start + 0.02
                    || lane.left + lane.width < horizontal.end - 0.02
            });
        let last_row = filled.next >= input.atoms.len();
        let first_box = plan.boxes.len();
        let (mut row_left, mut row_right) = (f64::INFINITY, f64::NEG_INFINITY);
        let lane_count = filled.lanes.len();
        for (lane_index, lane) in filled.lanes.iter().enumerate() {
            let mut boxes = Vec::new();
            for position in lane.atoms.clone() {
                let Some(item) = input.atom(position) else {
                    return Ok(None);
                };
                storage.push(&mut boxes, crate::storage::try_clone(item, storage)?)?;
            }
            let last_lane = lane_index + 1 == lane_count;
            let ending = if last_lane && last_row {
                RowEnding::ParagraphEnd {
                    chars: input.chars,
                    trailing_spaces: alignment::paragraph_end_aligned_trailing_spaces(
                        &boxes,
                        input.chars,
                        input.style.alignment,
                        |_| false,
                    ),
                    mark_font_size: input.mark_font_size,
                }
            } else if last_lane && filled.forced {
                RowEnding::Forced(input.chars)
            } else {
                RowEnding::Soft(input.chars)
            };
            // 정렬 폭에서는 자리 끝의 공백을 뺀다.
            let trailing = match ending {
                RowEnding::ParagraphEnd {
                    trailing_spaces, ..
                } => trailing_spaces,
                _ => boxes
                    .iter()
                    .rev()
                    .take_while(|item| {
                        input.is_space(item)
                            || matches!(&item.content, InlineFlowContent::Text { range, .. }
                                if range.is_empty())
                    })
                    .count(),
            };
            let total: f64 = boxes.iter().map(|item| item.width).sum();
            let tail: f64 = boxes
                .iter()
                .rev()
                .take(trailing)
                .map(|item| item.width)
                .sum();
            let spare = (lane.width - (total - tail)).max(0.0);
            let gaps = alignment::gaps_with_storage(
                &boxes,
                ending,
                input.style.alignment,
                spare,
                storage,
            )?;
            let mut x = lane.left
                + match input.style.alignment {
                    Alignment::Right => spare,
                    Alignment::Center => spare / 2.0,
                    _ => 0.0,
                };
            if boxes.is_empty() {
                continue;
            }
            row_left = row_left.min(x);
            for (mut item, gap) in boxes.into_iter().zip(gaps) {
                item.x = x;
                item.y = if matches!(
                    item.content,
                    InlineFlowContent::FloatingTable { .. }
                        | InlineFlowContent::FloatingShape { .. }
                ) {
                    y
                } else {
                    y + metrics.baseline - item.alignment_baseline()
                };
                // 자리 끝을 넘겨 건 공백은 폭을 갖지 않는다.
                if input.is_space(&item) && x + item.width > lane.left + lane.width + 0.02 {
                    item.width = 0.0;
                }
                let advance = item.width + gap;
                if matches!(item.content, InlineFlowContent::Text { .. }) {
                    item.width = advance;
                }
                x += advance;
                storage.push(&mut plan.boxes, item)?;
            }
            row_right = row_right.max(x);
        }
        let height = metrics.baseline + metrics.descent;
        let advance = row_advance(
            &plan.boxes[first_box..],
            plan.boxes.len() - first_box,
            if last_row { input.mark_font_size } else { None },
            plan.fallback_font_size,
            input.style,
            input.dpi,
        );
        storage.push(
            &mut plan.rows,
            InlineFlowRow {
                boxes: first_box..plan.boxes.len(),
                x: row_left,
                y,
                width: (row_right - row_left).max(0.0),
                height,
                baseline: metrics.baseline,
            },
        )?;
        plan.next_row_top = y + height + advance;
        plan.end = plan.end.max(y + height);
        index = filled.next;
    }
    Ok(Some(()))
}
