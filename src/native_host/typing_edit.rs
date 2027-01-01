//! 낱말 단위 이동과 지우기, 덮어쓰기, 글 속에 넣는 탭·줄 바꿈·빈칸.

use serde::{Deserialize, Serialize};
use unicode_segmentation::UnicodeSegmentation;

use crate::document_core::native_interaction::{NativeTextPosition, NativeTextSelection};

use super::commands::scalar_len;
use super::editor::{NativeEditOutcome, NativeEditor};
use super::NativeHostError;

/// 글자판으로 넣지만 일반 글자는 아닌 것.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum NativeTextControl {
    Tab,
    /// 문단을 나누지 않는 줄 바꿈.
    LineBreak,
    /// 묶음 빈칸. 이 자리에서는 줄이 나뉘지 않는다.
    NonBreakingSpace,
    /// 고정폭 빈칸. 양쪽 정렬에서도 너비가 늘지 않는다.
    FixedWidthSpace,
}

impl NativeTextControl {
    fn text(self) -> &'static str {
        match self {
            Self::Tab => "\t",
            Self::LineBreak => "\n",
            Self::NonBreakingSpace => "\u{00a0}",
            Self::FixedWidthSpace => "\u{2007}",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CharClass {
    Space,
    Hangul,
    Letter,
    Digit,
    Punctuation,
}

/// Studio의 낱말 경계와 같은 묶음이다. 한글과 영문과 숫자가 이어지면 그 사이도 경계다.
fn class(ch: char) -> CharClass {
    match ch {
        ch if ch.is_whitespace() || ch.is_control() => CharClass::Space,
        '\u{ac00}'..='\u{d7ff}' | '\u{3131}'..='\u{318e}' | '\u{1100}'..='\u{11ff}' => {
            CharClass::Hangul
        }
        ch if ch.is_numeric() => CharClass::Digit,
        ch if ch.is_alphabetic() => CharClass::Letter,
        _ => CharClass::Punctuation,
    }
}

/// `offset`에서 한 낱말 앞이나 뒤의 글자 위치. 앞으로 갈 때는 낱말 뒤 빈칸까지 지난다.
/// 결합 문자와 그림 문자는 첫 글자의 묶음을 따라가므로 문자소 가운데에서 멈추지 않는다.
fn word_boundary(text: &str, offset: u32, forward: bool) -> u32 {
    let mut clusters = Vec::new();
    let mut at = 0u32;
    for cluster in text.graphemes(true) {
        let end = at + cluster.chars().count() as u32;
        if if forward { end > offset } else { at < offset } {
            clusters.push((at, end, class(cluster.chars().next().unwrap_or(' '))));
        }
        at = end;
    }
    if forward {
        let Some(&(_, _, first)) = clusters.first() else {
            return at;
        };
        let mut rest = clusters
            .iter()
            .skip_while(|cluster| cluster.2 == first)
            .skip_while(|cluster| cluster.2 == CharClass::Space);
        rest.next().map_or(at, |cluster| cluster.0)
    } else {
        let mut rest = clusters
            .iter()
            .rev()
            .skip_while(|cluster| cluster.2 == CharClass::Space)
            .peekable();
        let Some(&&(_, _, word)) = rest.peek() else {
            return 0;
        };
        rest.take_while(|cluster| cluster.2 == word)
            .last()
            .map_or(0, |cluster| cluster.0)
    }
}

impl NativeEditor {
    pub(super) fn insert_text_control(
        &mut self,
        revision: u64,
        control: NativeTextControl,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        let selection = self.selection().clone();
        self.replace_range_with_controls(revision, &selection, control.text())
    }

    /// 문서의 처음이나 끝. 머리말·꼬리말과 주석은 그 글의 처음이나 끝이다. 선택을 늘릴 때는
    /// 선택할 수 있는 범위인 지금 구역이나 칸을 벗어나지 않는다.
    pub(super) fn document_edge(
        &self,
        end: bool,
        extend: bool,
    ) -> Result<NativeTextPosition, NativeHostError> {
        let core = self.session().document();
        let mut target = self.selection().focus.clone();
        target.inline_affinity = 0;
        if !target.cell_path.is_empty() && !extend && !core.native_is_story_text(&target) {
            target.cell_path.clear();
        }
        let last = |count: usize| {
            u32::try_from(count.saturating_sub(1)).map_err(|_| {
                NativeHostError::LimitExceeded("paragraph address range exhausted".into())
            })
        };
        if target.cell_path.is_empty() {
            let sections = &core.document().sections;
            if !extend {
                target.section = if end { last(sections.len())? } else { 0 };
            }
            target.paragraph = if end {
                last(sections[target.section as usize].paragraphs.len())?
            } else {
                0
            };
        } else {
            let paragraphs = core.native_text_container(&target)?.len();
            target.set_leaf_paragraph(if end { last(paragraphs)? } else { 0 });
        }
        if end {
            target.scalar_offset = scalar_len(&core.native_text_paragraph(&target)?.text)?;
            target.inline_affinity = core.native_inline_slots(&target)?;
        } else {
            target.scalar_offset = core.native_story_text_start(&target);
        }
        Ok(target)
    }

    /// 낱말 하나를 건너뛴 자리. 문단 끝에서는 이웃 문단으로 넘어간다. 글자처럼 다루는 개체는
    /// 낱말 하나로 친다.
    pub(super) fn word_target(
        &self,
        backward: bool,
        extend: bool,
    ) -> Result<NativeTextPosition, NativeHostError> {
        let core = self.session().document();
        let focus = &self.selection().focus;
        let text = core.native_text_paragraph(focus)?.text.as_str();
        let length = scalar_len(text)?;
        let slots = core.native_inline_slots(focus)?;
        let beside_object = if backward {
            focus.inline_affinity > 0
        } else {
            focus.inline_affinity < slots
        };
        let start = core.native_story_text_start(focus);
        if beside_object
            || (backward && focus.scalar_offset <= start)
            || (!backward && focus.scalar_offset == length)
        {
            return self.horizontal_target(backward, extend);
        }
        let mut target = focus.clone();
        target.scalar_offset = word_boundary(text, focus.scalar_offset, !backward).max(start);
        target.inline_affinity = 0;
        // 사이에 낀 개체를 지나치지 않고 그 앞이나 뒤에 선다.
        let (from, to) = if backward {
            (target.scalar_offset + 1, focus.scalar_offset)
        } else {
            (focus.scalar_offset + 1, target.scalar_offset)
        };
        let mut offsets: Vec<u32> = (from..to).collect();
        if backward {
            offsets.reverse();
        }
        for offset in offsets {
            let stop = NativeTextPosition {
                scalar_offset: offset,
                inline_affinity: 0,
                ..target.clone()
            };
            let slots = core.native_inline_slots(&stop)?;
            if slots > 0 {
                target = stop;
                break;
            }
        }
        if backward {
            target.inline_affinity = core.native_inline_slots(&target)?;
        }
        Ok(target)
    }

    pub(super) fn delete_word(
        &mut self,
        revision: u64,
        backward: bool,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        let selection = self.selection().clone();
        if selection.anchor != selection.focus {
            return self.replace_selection(revision, "");
        }
        let target = self.word_target(backward, false)?;
        if target == selection.focus || target.leaf_paragraph() != selection.focus.leaf_paragraph()
        {
            // 문단 경계는 Backspace·Delete와 같은 방식으로 합친다.
            return self.delete_grapheme(revision, backward);
        }
        self.replace_range(
            revision,
            &NativeTextSelection {
                anchor: selection.focus,
                focus: target,
            },
            "",
        )
    }

    /// 넣는 글자 수만큼 캐럿 뒤 글자를 바꾼다. 선택한 글이 있으면 선택만 바꾼다.
    pub(super) fn overwrite_text(
        &mut self,
        revision: u64,
        text: &str,
    ) -> Result<NativeEditOutcome, NativeHostError> {
        self.check_edit_ready(revision)?;
        let selection = self.overwritten_range(text.graphemes(true).count())?;
        self.replace_range(revision, &selection, text)
    }

    /// 캐럿 뒤에서 덮어쓸 범위. 문단 끝, 탭·줄 바꿈, 개체, 필드 경계에서 멈춘다.
    pub(super) fn overwritten_range(
        &self,
        count: usize,
    ) -> Result<NativeTextSelection, NativeHostError> {
        let selection = self.selection().clone();
        if selection.anchor != selection.focus {
            return Ok(selection);
        }
        let core = self.session().document();
        let start = &selection.focus;
        let paragraph = core.native_text_paragraph(start)?;
        let first = start.scalar_offset as usize;
        let mut end = start.clone();
        if start.inline_affinity < core.native_inline_slots(start)? {
            return Ok(selection);
        }
        let rest: String = paragraph.text.chars().skip(first).collect();
        for cluster in rest.graphemes(true).take(count) {
            if cluster.chars().any(char::is_control) {
                break;
            }
            let from = end.scalar_offset as usize;
            let to = from + cluster.chars().count();
            // 누름틀 안에서는 그 끝까지, 밖에서는 누름틀 앞까지만 덮어쓴다.
            if paragraph.field_ranges.iter().any(|field| {
                let inside = field.start_char_idx <= first && first < field.end_char_idx;
                if inside {
                    to > field.end_char_idx
                } else {
                    field.start_char_idx >= first && field.start_char_idx < to
                }
            }) {
                break;
            }
            end.scalar_offset = to as u32;
            end.inline_affinity = 0;
            if core.native_inline_slots(&end)? > 0 {
                break;
            }
        }
        Ok(NativeTextSelection {
            anchor: start.clone(),
            focus: end,
        })
    }
}
