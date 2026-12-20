//! 표 옆에 흡수할 문단/접두 줄과 저장 좌표 끝점의 읽기 전용 계산.
//! 포맷·예산 판정·밴드 종료·쪽 전환은 호출자가 기존 순서대로 수행한다.
use super::wrap_match::{stored_rows_flank_anchor_table, WrapBand};
use crate::model::paragraph::Paragraph;
use crate::renderer::hwpunit_to_px;
use crate::renderer::pagination::WrapAroundPara;
use crate::renderer::typeset::is_synthetic_line_seg;

/// 상태 적용 전 확정된 기록과 저장 좌표계의 상대 끝점.
pub(in crate::renderer::typeset) struct WrapAbsorption {
    pub source_offset_px: Option<f64>,
    /// 표 host 보다 앞 좌표로 저장된(다음 쪽으로 되감긴) 옆 문단의 쪽 기준 저장 끝(px).
    /// 이어진 조각 옆 띠에 놓이며, 다음 본문은 그 끝 아래에서 시작한다.
    pub continuation_page_bottom_px: Option<f64>,
    pub paragraph: WrapAroundPara,
}

/// 매칭된 표 anchor의 전체 문단 흡수 후보. 빈 문단도 표 옆 차선에서 자기 저장 줄을
/// 차지하므로 같은 저장 끝점으로 밴드를 늘린다.
pub(in crate::renderer::typeset) fn whole_paragraph(
    para: &Paragraph,
    paragraphs: &[Paragraph],
    para_idx: usize,
    is_empty_para: bool,
    band: WrapBand,
    preserve_stored_rows: bool,
    spacing_after_px: f64,
    dpi: f64,
) -> Option<WrapAbsorption> {
    let last_seg_match = para
        .line_segs
        .last()
        .map(|s| s.column_start == band.cs && s.segment_width as i32 == band.sw)
        .unwrap_or(false);
    if last_seg_match || is_empty_para {
        let source_offset_to_text_bottom = source_offset_to_bottom(paragraphs, para, band, dpi);
        let end_line = if preserve_stored_rows
            && !is_empty_para
            && para.controls.is_empty()
            && !para.cell_format_vpos_dirty
            && stored_rows_flank_anchor_table(para, paragraphs, band)
        {
            para.line_segs.len()
        } else {
            usize::MAX
        };
        let continuation_page_bottom_px = preserve_stored_rows
            .then(|| continuation_page_bottom(paragraphs, para, band, spacing_after_px, dpi))
            .flatten();
        return Some(WrapAbsorption {
            source_offset_px: source_offset_to_text_bottom,
            continuation_page_bottom_px,
            paragraph: WrapAroundPara {
                para_index: para_idx,
                table_para_index: band.anchor_para,
                has_text: !is_empty_para,
                start_line: 0,
                end_line,
            },
        });
    }
    None
}

/// 전폭 꼬리 fit이 확인된 뒤에만 호출한다. 끝 줄은 배타 인덱스다.
pub(in crate::renderer::typeset) fn prefix(
    para: &Paragraph,
    paragraphs: &[Paragraph],
    para_idx: usize,
    wrap_prefix_len: usize,
    band: WrapBand,
    dpi: f64,
) -> WrapAbsorption {
    let source_offset_to_prefix_bottom = paragraphs.get(band.anchor_para).and_then(|anchor| {
        let anchor_top = anchor
            .line_segs
            .iter()
            .find(|seg| !is_synthetic_line_seg(seg))?
            .vertical_pos;
        let prefix_bottom = para
            .line_segs
            .iter()
            .take(wrap_prefix_len)
            .filter(|seg| !is_synthetic_line_seg(seg))
            .map(|seg| {
                seg.vertical_pos
                    .saturating_add(seg.line_height)
                    .saturating_add(seg.line_spacing)
            })
            .max()?;
        (prefix_bottom > anchor_top).then(|| hwpunit_to_px(prefix_bottom - anchor_top, dpi))
    });
    WrapAbsorption {
        source_offset_px: source_offset_to_prefix_bottom,
        continuation_page_bottom_px: None,
        paragraph: WrapAroundPara {
            para_index: para_idx,
            table_para_index: band.anchor_para,
            has_text: true,
            start_line: 0,
            end_line: wrap_prefix_len,
        },
    }
}

/// 흡수 문단의 원본 저장 줄 끝을 표 host 원점에서 잰 거리(px). 빈 문단도 차선의 줄을 차지한다.
fn source_offset_to_bottom(
    paragraphs: &[Paragraph],
    para: &Paragraph,
    band: WrapBand,
    dpi: f64,
) -> Option<f64> {
    let anchor_top = paragraphs
        .get(band.anchor_para)?
        .line_segs
        .iter()
        .find(|seg| !is_synthetic_line_seg(seg))?
        .vertical_pos;
    let text_bottom = para
        .line_segs
        .iter()
        .filter(|seg| !is_synthetic_line_seg(seg))
        .map(|seg| {
            seg.vertical_pos
                .saturating_add(seg.line_height)
                .saturating_add(seg.line_spacing)
        })
        .max()?;
    (text_bottom > anchor_top).then(|| hwpunit_to_px(text_bottom - anchor_top, dpi))
}

/// 옆 문단의 저장 줄이 모두 표 host 의 저장 위끝보다 앞이면, 한/글이 쪽을 넘기며 vpos 를
/// 되감은 뒤 이어진 조각 옆 띠에 놓은 문단이다(07362 47쪽: host vpos 40264, 옆 빈 문단
/// 0·3872·9212). 그 쪽 기준 저장 끝(줄 + 줄간격 + 아래 간격)을 돌려준다.
fn continuation_page_bottom(
    paragraphs: &[Paragraph],
    para: &Paragraph,
    band: WrapBand,
    spacing_after_px: f64,
    dpi: f64,
) -> Option<f64> {
    if para.stored_text_partition_is_dirty()
        || para.cell_format_vpos_dirty
        || para.line_segs.is_empty()
        || para.line_segs.iter().any(is_synthetic_line_seg)
        || para
            .line_segs
            .windows(2)
            .any(|pair| pair[1].vertical_pos < pair[0].vertical_pos)
    {
        return None;
    }
    let anchor_top = paragraphs
        .get(band.anchor_para)?
        .line_segs
        .iter()
        .find(|seg| !is_synthetic_line_seg(seg))?
        .vertical_pos;
    let bottom = para
        .line_segs
        .iter()
        .map(|seg| {
            seg.vertical_pos
                .saturating_add(seg.line_height)
                .saturating_add(seg.line_spacing.max(0))
        })
        .max()?;
    (bottom <= anchor_top).then(|| hwpunit_to_px(bottom, dpi) + spacing_after_px.max(0.0))
}
