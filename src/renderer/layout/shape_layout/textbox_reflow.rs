//! 변환된 글상자의 무효화된 줄 구분은 공통 문단 재조판으로 결정한다.

use crate::model::paragraph::Paragraph;
use crate::renderer::composer::{reflow_line_segs, ParagraphBox};
use crate::renderer::style_resolver::ResolvedStyleSet;

pub(super) fn in_frame(
    paragraph: &mut Paragraph,
    available_width: f64,
    styles: &ResolvedStyleSet,
    dpi: f64,
) {
    let style = styles.para_styles.get(paragraph.para_shape_id as usize);
    let paragraph_box = ParagraphBox::content_for_style(available_width, style, dpi);
    if !paragraph_box.is_usable() {
        return;
    }
    // 호출자는 행렬·높이 변화로 저장 구분을 무효화한 경로다. 가로 키가
    // 같다는 이유로 그 구분을 다시 수용하지 않는다. 줄 합침의 별도 px 여유
    // 없이 공통 채움의 실제 글자 폭과 문단 여백으로 다시 구성한다.
    reflow_line_segs(paragraph, paragraph_box, styles, dpi);
}

// 줄 수가 그대로인 경우 현재 안쪽 폭에서 계산한 글줄 경계만 반영한다.
// 저장 줄의 세로 기준선과 안 여백을 함께 바꾸면 글상자와 부모의 높이가 어긋난다.
pub(super) fn refold_preserving_row_geometry(
    paragraph: &mut Paragraph,
    available_width: f64,
    styles: &ResolvedStyleSet,
    dpi: f64,
) {
    let mut folded = paragraph.clone();
    in_frame(&mut folded, available_width, styles, dpi);
    if folded.line_segs.len() == paragraph.line_segs.len() {
        for (line, resolved) in paragraph.line_segs.iter_mut().zip(folded.line_segs) {
            line.text_start = resolved.text_start;
        }
    }
}

// 한컴 2020 Print는 구형 제목 글꼴의 마침표 채움이 넘칠 때 실제 쪽 번호를
// 다음 줄로 보낸다. 글상자 전체의 정렬 기준과 문단 사이에 저장된 간격을 보존한다.
pub(super) fn refold_print_leaders(
    source: &[Paragraph],
    width: f64,
    styles: &ResolvedStyleSet,
    dpi: f64,
) -> Option<Vec<Paragraph>> {
    use crate::renderer::composer::paragraph_flow_end;
    let is_leader = |p: &Paragraph| {
        let Some((title, number)) = p.text.rsplit_once("....") else {
            return false;
        };
        title.chars().any(char::is_alphabetic)
            && number
                .trim()
                .trim_start_matches('.')
                .trim()
                .parse::<u32>()
                .is_ok()
    };
    if width <= 0.0
        || !source.iter().any(is_leader)
        || source.iter().any(|p| {
            p.line_segs.len() != 1
                || !p.controls.is_empty()
                || p.stored_text_partition_is_dirty()
                || p.cell_format_vpos_dirty
                || p.text.contains(['\r', '\n', '\t'])
        })
    {
        return None;
    }
    let mut result = source.to_vec();
    let mut delta = 0i32;
    let mut changed = false;
    for (original, revised) in source.iter().zip(&mut result) {
        if is_leader(original) {
            let composed =
                crate::renderer::composer::compose_paragraph_in_context(original, styles);
            let row = composed.lines.first()?;
            if row.runs.iter().any(|run| {
                run.text.contains("....")
                    && super::super::text_measurement::is_headline_print_face(
                        &run.text_style(styles).font_family,
                    )
            }) {
                in_frame(revised, width, styles, dpi);
                if revised.line_segs.len() > 1 {
                    changed = true;
                } else {
                    revised.clone_from(original);
                }
            }
        }
        let mut y = original.line_segs[0].vertical_pos.checked_add(delta)?;
        for seg in &mut revised.line_segs {
            seg.vertical_pos = y;
            y = y
                .checked_add(seg.line_height)?
                .checked_add(seg.line_spacing)?;
        }
        delta = y.checked_sub(paragraph_flow_end(original)?)?;
    }
    changed.then_some(result)
}
