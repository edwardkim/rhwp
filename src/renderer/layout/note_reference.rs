//! 생성 번호의 원본 슬롯·전진 배열을 일반 문단과 control-only 표 호스트가 공유한다.

use super::text_measurement::resolved_to_text_style;
use super::*;

pub(super) struct Reference {
    pub number: u16,
    pub text: String,
    pub base_style: TextStyle,
    pub control_index: usize,
    pub width: f64,
    pub run: TextRunNode,
}

fn marker_styles(
    control: Option<&Control>,
    number: u16,
    styles: &ResolvedStyleSet,
    style_id: u32,
) -> (
    crate::renderer::note_marker::FormattedMarker,
    TextStyle,
    TextStyle,
) {
    let generated = paragraph_layout::note_marker_from_control(control, number);
    let base_style = resolved_to_text_style(styles, style_id, generated.language_index);
    let mut paint = base_style.clone();
    // 생성 번호의 글꼴 속성은 보존하고, 본문의 줄 채움·탭·장식은 가져오지 않는다.
    paint.font_size = FootnoteMarkerNode::font_size(base_style.font_size);
    // 생성 번호는 본문 자간을 상속하지 않는다. 원본 프로그램 전진과 표시
    // 글리프의 폭 차이는 아래 공통 positions가 담당하며 자간으로 중복 소비하지 않는다.
    paint.letter_spacing = 0.0;
    paint.font_position = None;
    // 주석 제어가 놓인 글자 모양이 위 첨자이면 한컴은 생성 번호에도 그 첨자를
    // 한 번 더 적용한다. mode4 최종보고서 2024 Print 311쪽 12pt 위 첨자 모양
    // (attr 0x8000)의 `70)`~`73)`은 숫자 높이 5.74px로, 번호 크기 0.75 × 첨자
    // 0.64 = 7.68px(숫자 높이 비 0.75, 같은 쪽 비첨자 제목 번호 0.77)와 맞고,
    // 기준선 상승 8.5px도 번호 0.21 × 16 + 첨자 0.44 × 12 = 8.64px와 맞는다.
    // 아래 첨자 모양의 번호는 독립 출력을 확보하지 않았으므로 종전처럼 해제한다.
    paint.superscript = base_style.superscript;
    paint.subscript = false;
    paint.extra_word_spacing = 0.0;
    paint.extra_char_spacing = 0.0;
    paint.extra_dash_advance = 0.0;
    paint.space_compression = None;
    paint.default_tab_width = 0.0;
    paint.tab_stops.clear();
    paint.inline_tabs.clear();
    paint.tab_leaders.clear();
    paint.auto_tab_right = false;
    paint.auto_left_tab_position = None;
    paint.right_tab_block_width_override = None;
    paint.available_width = 0.0;
    paint.line_x_offset = 0.0;
    paint.text_start_offset = 0.0;
    paint.text_paint = None;
    paint.underline = crate::model::style::UnderlineType::None;
    paint.strikethrough = false;
    paint.outline_type = 0;
    paint.shadow_type = 0;
    paint.continuous_shadow = None;
    paint.emboss = false;
    paint.engrave = false;
    paint.emphasis_dot = 0;
    paint.shade_color = u32::MAX;
    (generated, base_style, paint)
}

/// 줄 채움과 표시가 같은 장식 문자와 글꼴의 최종 전진을 소비한다.
pub(crate) fn note_reference_advance(
    control: &Control,
    number: u16,
    styles: &ResolvedStyleSet,
    style_id: u32,
) -> f64 {
    let (generated, _, paint) = marker_styles(Some(control), number, styles, style_id);
    compute_char_positions(&generated.text, &paint)
        .last()
        .copied()
        .unwrap_or(0.0)
}

/// 주석 참조 번호의 글자 모양은 제어 자체의 원시 주소에 걸린 모양이다.
/// 줄 채움(composer)과 같은 주소 해석을 써서, 앞 run의 모양이 제어 위치에서
/// 바뀌는 경우(본문 → 위 첨자 모양)에도 측정·paint가 같은 번호 크기를 쓴다.
pub(super) fn control_style_id(
    para: Option<&Paragraph>,
    control_index: usize,
    fallback: u32,
) -> u32 {
    para.and_then(|para| {
        let raw = *para.control_utf16_positions().get(control_index)?;
        (!para.char_shapes.is_empty())
            .then(|| crate::renderer::composer::find_active_char_shape(&para.char_shapes, raw))
    })
    .unwrap_or(fallback)
}

pub(super) fn reference(
    control: Option<&Control>,
    number: u16,
    styles: &ResolvedStyleSet,
    style_id: u32,
    control_index: usize,
) -> Reference {
    let (generated, base_style, paint) = marker_styles(control, number, styles, style_id);
    let positions = compute_char_positions(&generated.text, &paint);
    let width = positions.last().copied().unwrap_or(0.0);
    let run = TextRunNode {
        text: generated.text.clone(),
        style: paint,
        char_shape_id: Some(style_id),
        para_shape_id: None,
        section_index: None,
        para_index: None,
        char_start: None,
        cell_context: None,
        is_para_end: false,
        is_line_break_end: false,
        rotation: 0.0,
        is_vertical: false,
        char_overlap: None,
        border_fill_id: 0,
        baseline: 0.0,
        field_marker: FieldMarkerType::None,
        layout_positions: Some(positions),
        display_text: None,
    };
    Reference {
        number,
        text: generated.text,
        base_style,
        control_index,
        width,
        run,
    }
}

/// 빈 문단의 주석 제어들은 논리 칸이 달라도 같은 선두 접두부를 이룬다.
/// 실제 선두 방출과 빈 줄에서의 중복 제외가 같은 위치 해석을 사용한다.
fn leading_position(para: &Paragraph, logical: Option<usize>) -> Option<usize> {
    if para.text.is_empty() {
        Some(0)
    } else {
        logical
    }
}

pub(super) fn leading(
    para: &Paragraph,
    styles: &ResolvedStyleSet,
    line_start: usize,
) -> Vec<Reference> {
    let positions = para.control_text_positions();
    para.controls
        .iter()
        .enumerate()
        .filter_map(|(index, control)| {
            let number = match control {
                Control::Footnote(note) => note.number,
                Control::Endnote(note) => note.number,
                _ => return None,
            };
            let position = leading_position(para, positions.get(index).copied())?;
            if position != line_start {
                return None;
            }
            let style_id = para
                .char_shapes
                .first()
                .map_or(0, |shape| shape.char_shape_id);
            Some(reference(Some(control), number, styles, style_id, index))
        })
        .collect()
}

/// 가시 글자가 없는 저장 줄도 자기 주석 슬롯의 폭·paint를 소유한다.
/// 이미 선두 접두부로 그린 제어만 제외하고, 스타일은 제어의 원시 주소에서 고른다.
pub(super) fn empty_line(
    para: Option<&Paragraph>,
    styles: &ResolvedStyleSet,
    positions: &[(usize, u16, usize)],
    leading_prefix_start: Option<usize>,
) -> Vec<Reference> {
    let Some(para) = para else {
        return Vec::new();
    };
    let logical_positions = para.control_text_positions();
    let raw_positions = para.control_utf16_positions();
    positions
        .iter()
        .filter_map(|&(_, number, index)| {
            if leading_prefix_start.is_some_and(|start| {
                leading_position(para, logical_positions.get(index).copied()) == Some(start)
            }) {
                return None;
            }
            let control = para.controls.get(index)?;
            if !matches!(control, Control::Footnote(_) | Control::Endnote(_)) {
                return None;
            }
            let raw = *raw_positions.get(index)?;
            let style_id = para
                .char_shapes
                .iter()
                .rev()
                .find(|shape| shape.start_pos <= raw)
                .map_or(0, |shape| shape.char_shape_id);
            Some(reference(Some(control), number, styles, style_id, index))
        })
        .collect()
}

pub(super) fn before_table(
    para: &Paragraph,
    styles: &ResolvedStyleSet,
    table_index: usize,
) -> Vec<Reference> {
    let Some(owner) = control_line_seg_index(para, table_index) else {
        return Vec::new();
    };
    let previous_table =
        para.controls.iter().take(table_index).rposition(
            |control| matches!(control,Control::Table(table)if table.common.treat_as_char),
        );
    leading(para, styles, 0)
        .into_iter()
        .filter(|reference| {
            reference.control_index < table_index
                && previous_table.is_none_or(|index| reference.control_index > index)
                && control_line_seg_index(para, reference.control_index) == Some(owner)
        })
        .collect()
}

pub(super) fn append(
    tree: &mut PageLayoutContext,
    parent: &mut RenderNode,
    references: &[Reference],
    origin: (f64, f64),
    line: (f64, f64),
    owner: (usize, usize),
) {
    let mut x = origin.0;
    for reference in references {
        let baseline =
            FootnoteMarkerNode::reference_baseline(reference.base_style.font_size, line.1);
        let mut run = reference.run.clone();
        run.baseline = baseline;
        run.section_index = Some(owner.0);
        run.para_index = Some(owner.1);
        parent.children.push(RenderNode::new(
            tree.next_id(),
            RenderNodeType::FootnoteMarker(FootnoteMarkerNode {
                source_run: Some(Box::new(run)),
                number: reference.number,
                text: reference.text.clone(),
                base_font_size: reference.base_style.font_size,
                baseline,
                font_family: reference.base_style.font_family.clone(),
                color: reference.base_style.color,
                section_index: owner.0,
                para_index: owner.1,
                control_index: reference.control_index,
            }),
            BoundingBox::new(x, origin.1, reference.width, line.0),
        ));
        x += reference.width;
    }
}
