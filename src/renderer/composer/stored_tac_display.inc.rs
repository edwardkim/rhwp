/// 저장 물리 줄을 소유한 빈/공백 캐리어 TAC 표의 흐름.
/// top/end는 첫 저장 줄 원점 기준 HU이며, 테두리가 아닌 바깥여백 포함 pen이다.
#[derive(Debug, Clone, Copy)]
pub(crate) struct StoredTacLine {
    pub control: usize,
    pub top: i32,
    pub end: i32,
    pub occupied_end: i32,
}

/// 가시 텍스트 없이 첫 저장 줄 전체를 소유한 TAC 표의 줄 상자다.
/// 다중 줄의 페인트 단축과 달리 단일 표도 수용하며, 합성/편집 줄은 원본 근거가 아니다.
pub(crate) fn stored_first_tac_line(para: &Paragraph) -> Option<&LineSeg> {
    let first = para.line_segs.first()?;
    if para.stored_text_partition_dirty
        || para
            .line_segs
            .iter()
            .any(|line| line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
        || para
            .text
            .chars()
            .any(|c| !c.is_whitespace() && c > '\u{001f}' && c != '\u{fffc}')
    {
        return None;
    }
    para.controls
        .iter()
        .enumerate()
        .any(|(ci, control)| {
            let Control::Table(table) = control else {
                return false;
            };
            table.common.treat_as_char
                && table.caption.is_none()
                && control_line_seg_index(para, ci) == Some(0)
                && i64::from(first.line_height)
                    == i64::from(table.common.height)
                        + i64::from(table.outer_margin_top)
                        + i64::from(table.outer_margin_bottom)
        })
        .then_some(first)
}

/// 가시 텍스트 없는 문단에서 TAC 표 하나가 혼자 차지한 저장 줄과 그 번호다.
/// [`stored_first_tac_line`]과 같은 원본 조건을 쓰되, 여러 표가 각자의 저장 줄을
/// 소유한 문단의 둘째 이후 줄(쪽을 넘겨 vpos 를 되감은 줄 포함)도 수용한다.
/// 같은 줄의 다른 글자 취급 개체가 있으면 그 줄은 이 표 혼자의 상자가 아니다.
pub(crate) fn stored_owned_tac_line(
    para: &Paragraph,
    control_index: usize,
) -> Option<(usize, &LineSeg)> {
    if para.stored_text_partition_dirty
        || para
            .line_segs
            .iter()
            .any(|line| line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
        || para
            .text
            .chars()
            .any(|c| !c.is_whitespace() && c > '\u{001f}' && c != '\u{fffc}')
    {
        return None;
    }
    let Control::Table(table) = para.controls.get(control_index)? else {
        return None;
    };
    if !table.common.treat_as_char {
        return None;
    }
    // 위·아래 캡션도 저장 줄이 캡션까지 포함한 개체 상자를 소유하면 같은 줄 계약이다
    // (07362 193쪽: 위 캡션 표 줄 lh 54260 = 표 50878 + 캡션 3100 + 바깥 여백 282).
    let caption_extent = match &table.caption {
        None => 0,
        Some(caption) => {
            if !matches!(
                caption.direction,
                crate::model::shape::CaptionDirection::Top
                    | crate::model::shape::CaptionDirection::Bottom
            ) || caption.paragraphs.is_empty()
                || caption.paragraphs.iter().any(|paragraph| {
                    paragraph.stored_text_partition_is_dirty()
                        || paragraph.cell_format_vpos_dirty
                        || paragraph.line_segs.is_empty()
                        || paragraph.line_segs.iter().any(|line| {
                            line.line_height <= 0
                                || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                        })
                })
            {
                return None;
            }
            i64::from(crate::renderer::px_to_hwpunit(
                caption_height_px(&table.caption, crate::renderer::DEFAULT_DPI),
                crate::renderer::DEFAULT_DPI,
            )) + i64::from(caption.spacing)
        }
    };
    let owner = control_line_seg_index(para, control_index)?;
    let line = para.line_segs.get(owner)?;
    let shares_line = para.controls.iter().enumerate().any(|(index, control)| {
        index != control_index
            && match control {
                Control::Table(other) => other.common.treat_as_char,
                Control::Picture(picture) => picture.common.treat_as_char,
                Control::Shape(shape) => shape.common().treat_as_char,
                _ => false,
            }
            && control_line_seg_index(para, index) == Some(owner)
    });
    (!shares_line
        && i64::from(line.line_height)
            == i64::from(table.common.height)
                + i64::from(table.outer_margin_top)
                + i64::from(table.outer_margin_bottom)
                + caption_extent)
    .then_some((owner, line))
}

/// Ordinary whitespace rows before an object in the same stored fragment.
/// A vpos reset has a different continuation owner; its prefix cannot be
/// emitted again beside the object after that owner advances the page.
pub(crate) fn ordinary_tac_prefix_rows(para: &Paragraph, owner: usize) -> bool {
    !para.text.is_empty()
        && para.text.chars().all(char::is_whitespace)
        && stored_prefix_rows_are_text_rows(para, owner)
}

/// 개체 줄 앞의 저장 줄이 이 문단이 실제로 쌓는 줄인가 — 공백 줄
/// ([`ordinary_tac_prefix_rows`]) 또는 글자 없는 host 의 필드 시작 줄(책갈피 등 다른 줄 내용
/// 제어 문자 포함, [`control_is_line_content_marker`], #8684).
///
/// [#8782] 필드 시작(누름틀 등)은 폭이 없어도 줄의 내용이라, 그 뒤 남은 폭에 들지 않는
/// 개체는 다음 줄에서 시작하고 필드 시작은 글자 높이의 빈 줄로 남는다(#8507, #8684).
/// 글자가 없어도 그 줄은 이 문단이 쌓는 줄이다(36368775 2쪽: ts 0 vpos 1652 필드 줄,
/// ts 8 vpos 3304 표 줄). 쪽을 넘길 때도 그 줄은 이 쪽에 남고 개체 줄만 넘어간다
/// (36454509 1→2쪽). 저장 줄 없는 재조판 줄은
/// [`crate::renderer::para_has_composed_object_rows`] 계약이 맡으므로 한/글 저장 줄만 받는다.
pub(crate) fn owned_tac_prefix_rows(para: &Paragraph, owner: usize) -> bool {
    ordinary_tac_prefix_rows(para, owner)
        || (para.text.is_empty()
            && !crate::renderer::para_has_no_stored_line_segs(para)
            && marker_led_prefix_rows(para, owner)
            && stored_prefix_rows_are_text_rows(para, owner))
}

/// 첫 글자처럼 취급 개체 앞에 줄 내용 제어 문자가 있어 앞 저장 줄이 그 제어 문자 줄인지.
/// 필드 시작은 #8782 계약 그대로 받는다. [#8684] 다른 표식은 첫 개체가 이 개체 줄에 있을
/// 때만 받는다 — 앞 줄에 묶음 개체 등이 함께 있으면(156739836 3쪽: 쪽 번호·새 번호와 묶음이
/// 첫 줄, 표가 둘째 줄) 그 줄은 개체 줄이라 기존 경로가 그린다.
fn marker_led_prefix_rows(para: &Paragraph, owner: usize) -> bool {
    let first_object = para
        .controls
        .iter()
        .position(|control| control.is_treat_as_char_object());
    let leading = &para.controls[..first_object.unwrap_or(para.controls.len())];
    leading
        .iter()
        .any(|control| matches!(control, Control::Field(_)))
        || (leading.iter().any(control_is_line_content_marker)
            && first_object.and_then(|ci| control_line_seg_index(para, ci)) == Some(owner))
}

/// 개체 줄 앞 저장 줄들이 같은 조각 안에서 앞으로만 진행하는 글자 높이 줄인지.
fn stored_prefix_rows_are_text_rows(para: &Paragraph, owner: usize) -> bool {
    owner > 0
        && para.line_segs.get(owner).is_some_and(|row| {
            row.vertical_pos >= para.line_segs[0].vertical_pos
                && para.line_segs[..=owner]
                    .windows(2)
                    .all(|pair| pair[1].vertical_pos >= pair[0].vertical_pos)
                && para.line_segs[..owner]
                    .iter()
                    .all(|prefix| prefix.line_height == prefix.text_height)
        })
}

pub(crate) fn stored_tac_lines(para: &Paragraph) -> Option<Vec<StoredTacLine>> {
    // 공백도 자기 저장 줄을 가질 수 있다. 표 앞 공백 줄의 line_height에는
    // 문단의 최대 개체 높이가 반복 저장되므로 text_height와 다음 원점을 확인한다.
    let whitespace_carrier = !para.text.is_empty() && para.text.chars().all(char::is_whitespace);
    if !whitespace_carrier {
        para.empty_control_stream_position(0)?;
    }
    if para.stored_text_partition_dirty
        || para
            .line_segs
            .iter()
            .any(|s| s.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0)
    {
        return None;
    }
    let origin = para.line_segs.first()?.vertical_pos;
    let mut lines = Vec::new();
    let mut previous_owner = None;
    let first_tac_table = para
        .controls
        .iter()
        .position(|control| matches!(control, Control::Table(table) if table.common.treat_as_char));
    for (ci, control) in para.controls.iter().enumerate() {
        let table = match control {
            Control::Table(table) if table.common.treat_as_char => table,
            // [#7344] 누름틀 시작 마커는 원시 스트림의 8유닛 칸만 차지하고 줄 상자를
            // 만들지 않는다(결재문서 `본문` 누름틀이 표 문단 첫머리에 놓인다). 같은 문단에서
            // 닫히는 필드는 위 `empty_control_stream_position`이 이미 거른다.
            Control::SectionDef(_)
            | Control::ColumnDef(_)
            | Control::Header(_)
            | Control::Footer(_)
            | Control::PageNumberPos(_)
            // 감추기는 쪽 표시 설정이며 본문 글줄을 점유하지 않는다.
            | Control::PageHide(_)
            | Control::Field(_) => continue,
            // [#8684] 표 앞의 책갈피·새 번호·쪽 번호 제어·찾아보기 표식도 누름틀 시작처럼
            // 8유닛 칸만 차지하고 개체 상자를 만들지 않는다. 그 뒤 넘친 표는 저장 줄이 다음
            // 줄로 적는다. 표 뒤 표식 줄은 이 경로가 소유하지 않으므로 기존 경로에 둔다.
            marker
                if first_tac_table.is_some_and(|first| ci < first)
                    && control_is_line_content_marker(marker) =>
            {
                continue
            }
            _ => return None,
        };
        let owner = control_line_seg_index(para, ci)?;
        let seg = para.line_segs.get(owner)?;
        // 저장 줄은 아래 캡션까지 포함한 온전한 객체 상자를 소유한다.
        // 실제 원본 줄이 있는 캡션만 인증하며 위·옆 캡션은 별도 경로에 둔다.
        let caption_extent = match &table.caption {
            None => 0,
            Some(caption) => {
                if caption.direction != crate::model::shape::CaptionDirection::Bottom
                    || caption.paragraphs.is_empty()
                    || caption.paragraphs.iter().any(|paragraph| {
                        paragraph.stored_text_partition_is_dirty()
                            || paragraph.cell_format_vpos_dirty
                            || paragraph.line_segs.is_empty()
                            || paragraph.line_segs.iter().any(|line| {
                                line.line_height <= 0
                                    || line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                            })
                    })
                {
                    return None;
                }
                i64::from(crate::renderer::px_to_hwpunit(
                    caption_height_px(&table.caption, crate::renderer::DEFAULT_DPI),
                    crate::renderer::DEFAULT_DPI,
                )) + i64::from(caption.spacing)
            }
        };
        let outer_height = i64::from(table.common.height)
            + i64::from(table.outer_margin_top)
            + i64::from(table.outer_margin_bottom)
            + caption_extent;
        // 여기서 높이가 같다는 것은 baseline 정렬된 객체의 전체 점유 줄을 뜻한다.
        // 텍스트와 같은 줄, 더 큰 이웃 객체, 쪽 리셋은 기존 분할/재조판이 처리한다.
        if previous_owner.is_some_and(|previous| previous > owner)
            || i64::from(seg.line_height) != outer_height
            || seg.vertical_pos < origin
        {
            return None;
        }
        // Ordinary prefix rows own their text/empty-line boxes and indentation.
        // A table-only placement cannot replace those rows with an anonymous
        // offset. Let the common composed paragraph route emit and measure them.
        // Carriers whose lh repeats the object maximum still need this band's
        // th-based physical-space contract.
        if ordinary_tac_prefix_rows(para, owner) {
            return None;
        }
        // 빈 컨트롤 캐리어도 표 앞에 짧은 저장 줄을 가질 수 있다.
        // 표 높이가 반복된 line_height 대신 실제 text_height와 다음 원점을
        // 대조하여 빈 줄의 물리 점유를 보존한다.
        if (whitespace_carrier || (lines.is_empty() && owner > 0))
            && (table.caption.is_some()
                || owner == 0
                || para.line_segs[..owner].iter().any(|blank| {
                    // 음수 줄간격도 실제 줄 전진량이 유효하면 저장 줄의 일부다.
                    blank.text_height <= 0
                        || i64::from(blank.text_height) + i64::from(blank.line_spacing) < 0
                })
                || i64::from(seg.text_height) != outer_height
                || para.line_segs[..owner].windows(2).any(|pair| {
                    i64::from(pair[0].vertical_pos)
                        + i64::from(pair[0].text_height)
                        + i64::from(pair[0].line_spacing)
                        != i64::from(pair[1].vertical_pos)
                })
                || i64::from(para.line_segs[owner - 1].vertical_pos)
                    + i64::from(para.line_segs[owner - 1].text_height)
                    + i64::from(para.line_segs[owner - 1].line_spacing)
                    != i64::from(seg.vertical_pos))
        {
            return None;
        }
        let top = seg.vertical_pos.checked_sub(origin)?;
        if lines
            .last()
            .is_some_and(|line: &StoredTacLine| {
                line.top > top || (line.top == top && previous_owner != Some(owner))
            })
        {
            return None;
        }
        let occupied_end = top.checked_add(seg.line_height)?;
        let end = occupied_end.checked_add(seg.line_spacing)?;
        if end < top {
            return None;
        }
        lines.push(StoredTacLine {
            control: ci,
            top,
            occupied_end,
            end,
        });
        previous_owner = Some(owner);
    }
    let single_prefix_carrier = lines.len() == 1
        && previous_owner.is_some_and(|owner| owner > 0 && owner == para.line_segs.len() - 1);
    if lines.len() < 2 && !whitespace_carrier && !single_prefix_carrier {
        return None;
    }
    // 글자가 있는 일반 문단은 재조판 경로가 처리한다.
    // 공백 캐리어의 단축은 앞 공백 줄과 마지막 표 줄이 분리된 단일 표만 수용한다.
    if whitespace_carrier && (lines.len() != 1 || previous_owner != Some(para.line_segs.len() - 1))
    {
        return None;
    }
    // 같은 저장 줄의 여러 TAC 표는 한 줄의 점유를 함께 소유한다. 각 표의
    // 외곽 높이가 저장 줄과 같은 것만 위에서 수용했으며, 그 줄의 물리 폭도 확인한다.
    for group in lines.chunk_by(|left, right| left.top == right.top) {
        if group.len() == 1 {
            continue;
        }
        if whitespace_carrier || !para.text.is_empty() {
            return None;
        }
        let owner = control_line_seg_index(para, group[0].control)?;
        let seg = para.line_segs.get(owner)?;
        let mut row_width = 0i64;
        for line in group {
            let Control::Table(table) = para.controls.get(line.control)? else {
                return None;
            };
            if table.caption.is_some() || control_line_seg_index(para, line.control) != Some(owner) {
                return None;
            }
            let outer_width = i64::from(table.common.width)
                + i64::from(table.outer_margin_left)
                + i64::from(table.outer_margin_right);
            if outer_width <= 0 || table.common.width > i32::MAX as u32 {
                return None;
            }
            row_width += outer_width;
        }
        if row_width <= 0 || row_width > i64::from(seg.segment_width) {
            return None;
        }
    }
    // 다음 소유 줄로 이동한다. 같은 줄의 앞 개체도 그 줄의 전진 끝을 공유한다.
    for i in (0..lines.len() - 1).rev() {
        lines[i].end = if lines[i].top == lines[i + 1].top {
            lines[i + 1].end
        } else {
            lines[i + 1].top
        };
    }
    Some(lines)
}

/// 캡션(문단 목록)의 총 높이를 px 로 계산한다.
///
/// 렌더(`calculate_caption_height`)와 측정(`measure_caption`)이 각자 재구현하며 갈라졌던
/// 산식을 통일한 것이다(#4320). 저장된 `line_segs` 는 한컴이 실제로 배치한 레이아웃 값이므로
/// `compose_paragraph` 재계산 높이의 하한으로 쓴다 — `line_segs`가 있어도 폰트 대체 등으로
/// 재계산 높이가 더 작게 나오면 실제보다 낮게 예약되어 다음 요소가 겹친다
/// (`2d973021c`가 `samples/rowbreak-problem-pages.hwpx`에서 고친 오버랩이 이 경우다).
/// `line_segs`가 비어 있으면(레이아웃 전/미저장 캡션) `compose_paragraph`로만 계산한다.
pub fn caption_height_px(caption: &Option<Caption>, dpi: f64) -> f64 {
    caption_height_px_in_context(caption, None, dpi)
}

/// [`caption_height_px`] 에 글자 모양을 더한 판. 저장 줄이 없는 **빈** 캡션 문단의 줄 높이를
/// 그 문단 글자 크기로 잡는다 — 캡션을 실제로 그리는 `layout_caption` 이 그 크기의 줄 하나를
/// 그리므로 측정과 배치가 같은 높이를 쓴다. 글자 모양이 없으면 종전 기본값(400 HU)이다.
///
/// 78494 10쪽: 표 위 캡션은 빈 문단 하나(글자 2pt = 200 HU, 저장 줄 없음)다. 기본값 400 HU 로
/// 재면 표가 2.67px 아래로 밀린다(rhwp 245.93, 한/글 2020 243.09; 200 HU 면 243.27).
pub(crate) fn caption_height_px_in_context(
    caption: &Option<Caption>,
    styles: Option<&ResolvedStyleSet>,
    dpi: f64,
) -> f64 {
    match caption_height_px_in_context_with_storage(
        caption,
        styles,
        dpi,
        &crate::storage::Unbounded,
    ) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

pub(crate) fn caption_height_px_in_context_with_storage<S: crate::storage::Storage>(
    caption: &Option<Caption>,
    styles: Option<&ResolvedStyleSet>,
    dpi: f64,
    storage: &S,
) -> Result<f64, S::Error> {
    let caption = match caption {
        Some(c) => c,
        None => return Ok(0.0),
    };

    if caption.paragraphs.is_empty() {
        return Ok(0.0);
    }

    // 여러 문단의 저장 줄이 한 사다리로 닫히면 그 끝이 캡션 높이다. 문단 사이 전진은 앞 문단
    // 마지막 줄의 줄 간격(음수 포함)이고, 줄 높이만 더하면 그 간격을 잃는다.
    if let Some(extent) = stored_closed_caption_extent_hu(caption, styles, dpi) {
        return Ok(hwpunit_to_px(extent, dpi));
    }

    // line_segs가 비어 컴포즈로 대체할 때 쓰는 기본 줄 높이(HWPUNIT).
    const DEFAULT_LINE_HEIGHT_HWPUNIT: i32 = 400;

    let mut line_seg_height = 0.0f64;
    let mut composed_height = 0.0f64;
    for (para_index, para) in caption.paragraphs.iter().enumerate() {
        if let (Some(first), Some(last)) = (para.line_segs.first(), para.line_segs.last()) {
            let para_top = first.vertical_pos.min(0);
            let para_bottom = last.vertical_pos.saturating_add(last.line_height);
            line_seg_height = line_seg_height.max(hwpunit_to_px(para_bottom - para_top, dpi));
        }

        let composed = compose_caption_paragraph_with_storage(para, styles, storage)?;
        if composed.lines.is_empty() {
            let own_font_size = styles
                .filter(|_| para.line_segs.is_empty())
                .and_then(|styles| {
                    let id = para
                        .char_shape_id_at(0)
                        .or_else(|| para.char_shapes.first().map(|shape| shape.char_shape_id))?;
                    styles.char_styles.get(id as usize)
                })
                .map(|style| style.font_size)
                .filter(|size| *size > 0.0);
            composed_height +=
                own_font_size.unwrap_or_else(|| hwpunit_to_px(DEFAULT_LINE_HEIGHT_HWPUNIT, dpi));
        // 기본 줄 높이
        } else {
            for (i, line) in composed.lines.iter().enumerate() {
                let line_h = hwpunit_to_px(line.line_height, dpi);
                // 저장 사다리가 없는 캡션은 다음 문단이 앞 문단의 줄 간격을 소비한다.
                // 캡션 전체의 마지막 줄에서만 후행 간격을 제외한다 (#9356).
                let next_caption_paragraph = para_index + 1 < caption.paragraphs.len()
                    && crate::renderer::para_has_no_stored_line_segs(para);
                let spacing = if i < composed.lines.len() - 1 || next_caption_paragraph {
                    hwpunit_to_px(line.line_spacing, dpi)
                } else {
                    0.0 // 마지막 줄은 line_spacing 제외
                };
                composed_height += line_h + spacing;
            }
        }
    }
    Ok(line_seg_height.max(composed_height))
}

/// 원본 저장 줄의 전진과 확인된 문단 앞 간격이 다음 줄 원점에 정확히 이어져야 한다.
fn stored_closed_caption_extent_hu(
    caption: &Caption,
    styles: Option<&ResolvedStyleSet>,
    dpi: f64,
) -> Option<i32> {
    use crate::model::paragraph::LineSeg;
    if caption.paragraphs.len() < 2 {
        return None;
    }
    let mut expected: Option<i32> = None;
    let mut end = 0;
    for para in &caption.paragraphs {
        if para.line_segs.is_empty()
            || para.stored_text_partition_is_dirty()
            || para.cell_format_vpos_dirty
        {
            return None;
        }
        if expected.is_some_and(|top| top != para.line_segs[0].vertical_pos) {
            // [#8480, #10298] 저장 vpos는 문단 앞 간격을 포함한 줄 원점이다.
            // 배치와 같은 문단 모양의 앞 간격으로만 줄 사이의 차이를 설명한다.
            let before = styles?.para_styles.get(para.para_shape_id as usize)?.spacing_before;
            expected = Some(expected?.checked_add(crate::renderer::px_to_hwpunit(before.max(0.0), dpi))?);
        }
        for line in &para.line_segs {
            if line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0
                || line.line_height <= 0
                || line.vertical_pos < 0
                || expected.is_some_and(|top| top != line.vertical_pos)
            {
                return None;
            }
            end = line.vertical_pos.checked_add(line.line_height)?;
            expected = Some(end.checked_add(line.line_spacing)?);
        }
    }
    // 첫 문단의 앞 간격도 저장 원점에 든다. 0이 아니면 그 문단 모양의 앞 간격과 같아야 한다
    // (문서 #285 29쪽: 앞 간격 1000HU, 줄 간격 -1300HU인 첫 줄과 둘째 줄이 같은 자리에 겹친다).
    let opening = caption.paragraphs[0].line_segs[0].vertical_pos;
    let opens_at_caption_top = opening == 0
        || styles
            .and_then(|styles| {
                styles
                    .para_styles
                    .get(caption.paragraphs[0].para_shape_id as usize)
            })
            .is_some_and(|style| {
                crate::renderer::px_to_hwpunit(style.spacing_before.max(0.0), dpi) == opening
            });
    (opens_at_caption_top && end > 0).then_some(end)
}

/// 도형 캡션 선택은 실제 배치와 흐름 측정이 같은 속성을 소비한다.
/// 글줄이 예약하는 글자처럼 취급 도형의 가로 폭.
///
/// 왼쪽·오른쪽 캡션은 개체 옆에 자기 상자(폭 + 개체와의 간격)를 갖고, 한/글은 개체와 캡션을
/// 합친 폭을 한 글자처럼 줄에 놓는다. 위·아래 캡션은 가로 폭을 늘리지 않는다.
pub(crate) fn inline_shape_width_hu(shape: &ShapeObject) -> i32 {
    let width = crate::renderer::stored_picture_metrics::stored_shape_size_hu(shape).0;
    match shape_caption_for_layout(shape) {
        Some(caption)
            if matches!(
                caption.direction,
                CaptionDirection::Left | CaptionDirection::Right
            ) =>
        {
            width
                .saturating_add(caption.width as i32)
                .saturating_add(i32::from(caption.spacing))
        }
        _ => width,
    }
}

/// 글줄이 예약할 일반 여백과 틀 밖 그림자의 합(좌·우·상·하).
/// 도형의 실제 위치는 일반 여백 안에서 paint가 그림자의 방향을 반영한다.
pub(crate) fn inline_shape_outsets_hu(shape: &ShapeObject) -> [i32; 4] {
    let margin = shape.common().margin;
    let [left, right, top, bottom] =
        crate::model::shape::shadow::hwp_margin_extents(shape).unwrap_or_default();
    [
        i32::from(margin.left) + i32::from(left),
        i32::from(margin.right) + i32::from(right),
        i32::from(margin.top) + i32::from(top),
        i32::from(margin.bottom) + i32::from(bottom),
    ]
}

pub(crate) fn inline_shape_occupied_size_hu(shape: &ShapeObject) -> (i32, i32) {
    let [left, right, top, bottom] = inline_shape_outsets_hu(shape);
    let height = crate::renderer::stored_picture_metrics::stored_shape_size_hu(shape).1;
    (
        inline_shape_width_hu(shape).saturating_add(left + right),
        height.saturating_add(top + bottom),
    )
}

pub(crate) fn shape_caption_for_layout(shape: &ShapeObject) -> Option<Caption> {
    match shape {
        ShapeObject::Line(s) => s.drawing.caption.clone(),
        ShapeObject::Rectangle(s) => s.drawing.caption.clone(),
        ShapeObject::Ellipse(s) => s.drawing.caption.clone(),
        ShapeObject::Arc(s) => s.drawing.caption.clone(),
        ShapeObject::Polygon(s) => s.drawing.caption.clone(),
        ShapeObject::Curve(s) => s.drawing.caption.clone(),
        ShapeObject::Group(s) => s.caption.clone(),
        ShapeObject::Picture(s) => s.caption.clone(),
        ShapeObject::Chart(s) => s.caption.clone().or_else(|| s.drawing.caption.clone()),
        ShapeObject::Ole(s) => s.caption.clone().or_else(|| s.drawing.caption.clone()),
    }
}

/// 캡션 마지막 줄의 후행 간격을 제외한 도형·캡션의 세로 점유 상자.
/// 위·아래 캡션은 틀과의 간격을 포함하고 옆 캡션은 같은 세로 띠를 공유한다.
pub(crate) fn captioned_shape_height_px(
    shape_height: f64,
    caption: &Option<Caption>,
    dpi: f64,
) -> f64 {
    let Some(cap) = caption.as_ref().filter(|cap| !cap.paragraphs.is_empty()) else {
        return shape_height;
    };
    let caption_height = caption_height_px(caption, dpi);
    match cap.direction {
        CaptionDirection::Top | CaptionDirection::Bottom => {
            shape_height + hwpunit_to_px(cap.spacing as i32, dpi) + caption_height
        }
        CaptionDirection::Left | CaptionDirection::Right => shape_height.max(caption_height),
    }
}

/// Hanyang-PUA 옛한글 코드포인트와 한컴 PUA를 렌더링용 텍스트로 변환한다.
///
/// 한컴 자체 폰트 (함초롬바탕 LVT 등) 는 PUA 영역에 옛한글 글리프를 직접
/// 보유하나, OFL 폰트 (Noto Serif KR / Source Han Serif K 등) 는 KS X 1026-1
/// 자모 영역만 지원하므로 PUA → 자모 변환 후 합자 렌더링이 필요.
///
/// 표준 Unicode 단일 문자 대응이 없는 한컴 전용 PUA 기호는 검증된 표시 문자열로
/// 확장한다. 본 함수는 `run.text` 를 변경하지 않고 `run.display_text` 에만 변환
/// 결과를 저장한다. 이는 `char_offsets`, `line.char_start`, `line_chars` 등 인덱싱
/// 불변성을 유지하기 위함이다(PUA 1 char = display N chars). `U+F012B` 서명·날인
/// 기호처럼 렌더러가 합성하는 기호(`EnclosedPua`)는 원 키를 유지한다(#8201).
///
/// 매핑 표: KTUG HanyangPuaTableProject (Public Domain).
fn try_convert_pua_display_text<S: crate::storage::Storage>(
    composed: &mut ComposedParagraph,
    para: &Paragraph,
    soft_hyphen_control: bool,
    styles: Option<&ResolvedStyleSet>,
    storage: &S,
) -> Result<(), S::Error> {
    use super::pua_oldhangul::map_pua_old_hangul;

    let total_chars = para.char_offsets.len();
    let line_starts: Vec<usize> = composed.lines.iter().map(|line| line.char_start).collect();
    for (line_index, line) in composed.lines.iter_mut().enumerate() {
        // [#7993] 제어 표기 소프트 하이픈은 줄 끝에서만 `-` 로 보이고, 줄 중간에서는
        // 보이지도 폭을 갖지도 않는다(한/글 2020 Print: task1725 162쪽 `<hp:hypen/>` 16개가
        // 줄 첫머리에 아무 자국도 남기지 않는다). 모델 글자는 offset 공간에 남기고
        // 표시 문자열만 바꾼다 — 줄 끝 판정은 이 줄의 마지막 모델 글자다.
        let line_last_run = line.runs.iter().rposition(|run| !run.text.is_empty());
        // [#9426] 저장 줄 경계의 줄 끝 하이픈은 그 세그먼트의 auto-hyphenation 비트가
        // 정한다. 한/글 2020·2024 Print 는 비트 없는 줄 끝 코드 24 를 그리지 않는다
        // (rhwp 가 HWP3 에서 변환한 HWP5, 독일의 법령체계 260쪽). 현재 조판이 새로 나눈
        // 줄은 세그먼트 발행 때 비트를 맞추며, 저장 경계가 아니면 종전처럼 그린다.
        let line_end_model_char = line_starts[line_index + 1..]
            .iter()
            .copied()
            .find(|&start| start > line.char_start)
            .unwrap_or(total_chars)
            .checked_sub(1);
        let line_end_hyphen_visible = line_end_model_char
            .and_then(|index| para.stored_line_end_hyphenation(index))
            .unwrap_or(true);
        // 영어 낱말을 하이픈으로 나눈 저장 줄은 본문에 하이픈 글자를 남기지 않고 같은
        // 비트만 세운다. 한/글은 그 줄 끝에 `-` 를 그리고 줄 나눔 폭에도 넣는다(docs#816
        // 14쪽 한/글 2020 Print `cul-`·`avail-`). 코드 24 가 없는 라틴 글자 끝에만 적용한다.
        let hyphenated_word_end = line_index + 1 < line_starts.len()
            && line_end_model_char.is_some_and(|index| {
                para.stored_line_end_hyphenation(index) == Some(true)
                    && para
                        .text
                        .chars()
                        .nth(index)
                        .is_some_and(|ch| ch.is_alphabetic() && (ch as u32) < 0x0250)
            });
        for (run_index, run) in line.runs.iter_mut().enumerate() {
            let program = match styles {
                Some(styles) => run.try_text_style(styles, storage)?.native_pua_metrics,
                None => None,
            };
            let chars: Vec<char> = storage.collect(run.text.chars())?;
            run.literal_soft_hyphen = !soft_hyphen_control && chars.contains(&'\u{00AD}');
            let has_pua_display = chars.iter().any(|ch| {
                pua_plain_text_display(*ch).is_some()
                    || map_pua_old_hangul(*ch).is_some()
                    || map_pua_bullet_char(*ch) != *ch
                    || *ch == '\u{00AD}'
            });
            let line_end_char = if Some(run_index) == line_last_run {
                chars.len().checked_sub(1)
            } else {
                None
            };
            let word_hyphen = hyphenated_word_end && line_end_char.is_some();
            if !has_pua_display && !word_hyphen {
                continue;
            }
            // 옛한글 한 글자가 여러 자모가 되거나 제어 문자가 사라지면 원문과
            // 표시 위치를 1:1로 묶을 수 없다. 이때는 확장된 위치에 기호 원 키를
            // 남겨 두고 최종 그리기에서만 표시 문자로 투영한다 (#7153).
            let mixed_symbols = chars.iter().any(|&ch| super::implicit_symbol::advance_em(ch).is_some())
                && chars.iter().any(|&ch| {
                    ch == '\u{00AD}'
                        || map_pua_old_hangul(ch).is_some_and(|jamos| jamos.len() != 1)
                        || pua_plain_text_display(ch).is_some_and(|text| text.chars().count() != 1)
                });
            let mut display = storage.string("")?;
            let mut changed = false;
            for (index, ch) in chars.iter().copied().enumerate() {
                if ch == '\u{00AD}' {
                    // 제어 표기는 줄 끝에서만, 리터럴은 본문에서도 하이픈으로 보인다.
                    // 모델 문자와 offset은 그대로 유지한다.
                    if !soft_hyphen_control
                        || (line_end_char == Some(index) && line_end_hyphen_visible)
                    {
                        storage.push_char(&mut display, '-')?;
                    }
                    changed = true;
                } else if program
                    .as_ref()
                    .is_some_and(|program| program.advance_em(ch).is_some())
                    || super::enclosed_pua(ch).is_some()
                    || (mixed_symbols && super::implicit_symbol::advance_em(ch).is_some())
                {
                    // 실제 공급한 원 glyph와 렌더러 합성 기호(#8201)는 Unicode 표시 대체보다
                    // 우선한다. 측정과 paint가 같은 원 키의 전진·표시를 소비한다.
                    storage.push_char(&mut display, ch)?;
                } else if let Some(replacement) = pua_plain_text_display(ch) {
                    storage.push_str(&mut display, replacement)?;
                    changed = true;
                } else if let Some(jamos) = map_pua_old_hangul(ch) {
                    for &jamo in jamos {
                        storage.push_char(&mut display, jamo)?;
                    }
                    changed = true;
                } else {
                    // paint와 같은 표시 투영을 사용하되 원본 프로그램의
                    // 확인된 전진폭은 char_width_decision이 소유한다.
                    // 표시용 전각 글리프로 원본 PUA의 반각 폭을 바꾸지 않는다.
                    let mapped = map_pua_bullet_char(ch);
                    storage.push_char(&mut display, mapped)?;
                    if mapped != ch {
                        changed = true;
                    }
                }
            }
            if word_hyphen {
                storage.push_char(&mut display, '-')?;
                changed = true;
            }
            // 글꼴 공급 뒤 재구성할 때 앞선 일반 compose의 대체 문자열도 폐기한다.
            // 원 PUA를 그대로 쓰는 결과는 changed=false여도 이전 display와 다르다.
            run.display_text = changed.then_some(display);
        }
    }
    Ok(())
}

/// 각주 마커를 해당 텍스트 위치의 런에 인라인 삽입
/// 각주 위치에서 기존 런을 분할하고 마커 런("1)" 등)을 사이에 삽입
fn inject_footnote_markers(lines: &mut [ComposedLine], positions: &[(usize, u16)]) {
    for &(char_pos, number) in positions {
        let marker_text = format!("{})", number);
        // char_pos에 해당하는 줄과 런 찾기
        for line in lines.iter_mut() {
            let line_start = line.char_start;
            let line_end = line_start
                + line
                    .runs
                    .iter()
                    .map(|r| r.text.chars().count())
                    .sum::<usize>();
            if char_pos < line_start || char_pos > line_end {
                continue;
            }

            // 이 줄 내에서 char_pos에 해당하는 런 찾기
            let mut run_char = line_start;
            let mut target_run_idx = None;
            let mut offset_in_run = 0;
            for (ri, run) in line.runs.iter().enumerate() {
                let run_len = run.text.chars().count();
                if char_pos >= run_char && char_pos <= run_char + run_len {
                    target_run_idx = Some(ri);
                    offset_in_run = char_pos - run_char;
                    break;
                }
                run_char += run_len;
            }

            if let Some(ri) = target_run_idx {
                let orig_run = &line.runs[ri];
                let cs_id = orig_run.char_style_id;
                let lang = orig_run.lang_index;

                // 런을 분할: [앞부분] [마커] [뒷부분]
                let orig_text: Vec<char> = orig_run.text.chars().collect();
                let before: String = orig_text[..offset_in_run].iter().collect();
                let after: String = orig_text[offset_in_run..].iter().collect();

                let marker_run = ComposedTextRun {
                    text: marker_text.clone(),
                    char_style_id: cs_id,
                    lang_index: lang,
                    neutral_space_origin: None,
                    char_overlap: None,
                    footnote_marker: Some(number),
                    display_text: None,
                    supplemental_metrics_blocked: false,
                    inserted_control_text: false,
                    space_metric: crate::renderer::composer::SpaceMetric::Stored,
                    regenerated_font_metrics: line.runs[ri].regenerated_font_metrics,
                    literal_figure_space: line.runs[ri].literal_figure_space,
                    literal_nb_space: line.runs[ri].literal_nb_space,
                    unpaired_low_surrogate: line.runs[ri].unpaired_low_surrogate,
                    literal_soft_hyphen: line.runs[ri].literal_soft_hyphen,
                };

                let mut new_runs = Vec::new();
                // 앞부분에서 기존 런 교체
                for (i, run) in line.runs.iter().enumerate() {
                    if i == ri {
                        if !before.is_empty() {
                            new_runs.push(ComposedTextRun {
                                text: before.clone(),
                                char_style_id: cs_id,
                                lang_index: lang,
                                neutral_space_origin: None,
                                char_overlap: run.char_overlap.clone(),
                                footnote_marker: None,
                                display_text: None,
                                supplemental_metrics_blocked: run.supplemental_metrics_blocked,
                                inserted_control_text: run.inserted_control_text,
                                space_metric: run.space_metric,
                                regenerated_font_metrics: run.regenerated_font_metrics,
                                literal_figure_space: run.literal_figure_space,
                                literal_nb_space: run.literal_nb_space,
                                unpaired_low_surrogate: run.unpaired_low_surrogate,
                                literal_soft_hyphen: run.literal_soft_hyphen,
                            });
                        }
                        new_runs.push(marker_run.clone());
                        if !after.is_empty() {
                            new_runs.push(ComposedTextRun {
                                text: after.clone(),
                                char_style_id: cs_id,
                                lang_index: lang,
                                neutral_space_origin: None,
                                char_overlap: run.char_overlap.clone(),
                                footnote_marker: None,
                                display_text: None,
                                supplemental_metrics_blocked: run.supplemental_metrics_blocked,
                                inserted_control_text: run.inserted_control_text,
                                space_metric: run.space_metric,
                                regenerated_font_metrics: run.regenerated_font_metrics,
                                literal_figure_space: run.literal_figure_space,
                                literal_nb_space: run.literal_nb_space,
                                unpaired_low_surrogate: run.unpaired_low_surrogate,
                                literal_soft_hyphen: run.literal_soft_hyphen,
                            });
                        }
                    } else {
                        new_runs.push(run.clone());
                    }
                }
                line.runs = new_runs;
                break; // 이 각주 처리 완료
            }
        }
    }
}

/// 글자처럼 취급한 개체의 높이가 앞 안내 줄에도 남은 저장 줄에서 그 줄 자신의 글자 높이.
fn tac_guide_line_height(seg: &LineSeg) -> Option<i32> {
    (seg.text_height > 0 && seg.text_height < seg.line_height / 3).then_some(seg.text_height)
}

// 저장 줄의 실제 점유 높이. 줄 구성과 저장 줄 소속 재사용 판정이 같은
// 메트릭을 비교해야 글자 테두리로 높아진 정상 줄을 재조판 줄로 오인하지 않는다.
fn stored_line_box_height(seg: &LineSeg) -> i32 {
    seg.line_height.max(seg.text_height)
}

/// 표시 프레임과 캡션의 점유는 측정·paint가 같은 결과를 쓴다.
pub(crate) fn captioned_picture_height_px(picture: &crate::model::image::Picture, dpi: f64) -> f64 {
    let (_, height) = super::layout::picture_flow_frame_size_hu(picture);
    captioned_shape_height_px(hwpunit_to_px(height, dpi), &picture.caption, dpi)
}
