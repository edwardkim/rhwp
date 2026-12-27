//! 표만 든 host 줄의 저장 높이로 낡은 글자처럼 취급(TAC) 표 높이를 고친다 (#10886).
//!
//! 한/글은 칸 내용이 칸 선언보다 커지면 행을 키워 그리고, 그 줄의 LineSeg 높이에 실제
//! 표 높이(바깥 위·아래 여백 포함)를 저장한다. 그런데 개체 높이(`hp:sz`)는 예전 값으로
//! 남을 수 있다. 측정은 TAC 표의 행 합이 선언을 넘으면 선언으로 비례 축소하므로, 낡은
//! 선언이 한/글이 그린 행을 모두 누른다.
//!
//! ```text
//!   결재문서 36395808 2쪽 내역서 9×8 표   sz 25080   host 줄 lh 26214 − 여백 282 = 25932
//!   내용으로 잰 행 합 약 25936          한컴 2020 Print 표 높이 345px(= 25932HU)
//! ```
//!
//! 저장 줄은 한/글 조판의 기록이고, 내용으로 잰 행 합은 그와 독립인 측정이다. 두 값이
//! 맞을 때만 그 줄이 증언하는 높이를 표 높이로 쓴다. 줄이 다른 글자나 개체를 함께 담으면
//! 줄 높이가 표 높이를 뜻하지 않으므로 쓰지 않는다.
use crate::document_core::DocumentCore;
use crate::model::control::Control;
use crate::model::paragraph::{LineSeg, Paragraph};
use crate::model::table::Table;
use crate::renderer::height_measurer::HeightMeasurer;
use crate::renderer::layout::control_line_seg_index;
use crate::renderer::px_to_hwpunit;
use crate::renderer::style_resolver::ResolvedStyleSet;

/// 저장 좌표와 개체 상자는 같은 HWPUNIT 격자에 있다. 반올림 한 눈금은 차이가 아니다.
const SAME_HEIGHT_HU: i64 = 2;

impl DocumentCore {
    pub(super) fn refresh_tac_heights_from_host_line(&mut self) {
        let profile = self.effective_layout_profile();
        if profile.session_edited() || profile.hwp3_layout() {
            return;
        }
        let measurer = self.table_content_measurer();
        let dpi = self.dpi;
        for section in &mut self.document.sections {
            for para in &mut section.paragraphs {
                let Some(height) = host_line_table_height(para, &measurer, &self.styles, dpi)
                else {
                    continue;
                };
                if let Some(Control::Table(table)) = para.controls.first_mut() {
                    table.sync_ctrl_height(height);
                }
            }
        }
    }
}

/// 표 하나만 든 줄이 낡은 선언보다 큰 표 높이를 증언하면 그 높이를 돌려준다.
fn host_line_table_height(
    para: &Paragraph,
    measurer: &HeightMeasurer,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<u32> {
    let [Control::Table(table)] = para.controls.as_slice() else {
        return None;
    };
    if !table.common.treat_as_char || table.common.size_protect || table.common.height == 0 {
        return None;
    }
    let row = control_line_seg_index(para, 0)?;
    let seg = para.line_segs.get(row)?;
    // 한/글 2020 도 bit 31 을 세운 줄을 저장한다. 원본 줄 부재를 뜻하는 것은 자리 표지 조합뿐이다.
    if seg.tag & LineSeg::TAG_MISSING_LINESEG_PLACEHOLDER
        == LineSeg::TAG_MISSING_LINESEG_PLACEHOLDER
        || seg.line_height <= 0
        || line_owns_visible_text(para, row)
    {
        return None;
    }
    let outer = i64::from(table.outer_margin_top) + i64::from(table.outer_margin_bottom);
    let witnessed = i64::from(seg.line_height) - outer;
    if witnessed <= i64::from(table.common.height) + SAME_HEIGHT_HU {
        return None;
    }
    let content = content_rows_height(table, measurer, styles, dpi)?;
    // 측정은 px 로 이뤄지므로 1px 안의 차이는 같은 행 합이다.
    let tolerance = i64::from(px_to_hwpunit(1.0, dpi)).max(SAME_HEIGHT_HU);
    ((content - witnessed).abs() <= tolerance)
        .then(|| u32::try_from(witnessed).ok())
        .flatten()
}

/// 선언 높이 없이 칸 선언과 내용만으로 잰 표 높이(HWPUNIT).
fn content_rows_height(
    table: &Table,
    measurer: &HeightMeasurer,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<i64> {
    let mut unbounded = table.clone();
    unbounded.common.height = 0;
    let measured = measurer.measure_table(&unbounded, 0, 0, styles);
    let rows = px_to_hwpunit(*measured.cumulative_heights.last()?, dpi);
    Some(i64::from(rows) + i64::from(table.outer_cell_spacing_hu()))
}

/// 줄 `row` 가 공백·개체 표지가 아닌 글자를 담는가.
fn line_owns_visible_text(para: &Paragraph, row: usize) -> bool {
    let start = para.line_seg_text_start(row);
    let end = if row + 1 < para.line_segs.len() {
        para.line_seg_text_start(row + 1)
    } else {
        u32::MAX
    };
    para.text.chars().enumerate().any(|(i, c)| {
        let pos = para.char_offsets.get(i).copied().unwrap_or(i as u32);
        pos >= start && pos < end && !c.is_whitespace() && c != '\u{FFFC}' && c > '\u{001F}'
    })
}
