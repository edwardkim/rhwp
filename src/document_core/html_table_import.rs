//! HTML 표 파싱 + BorderFill 생성 + 이미지 파싱 관련 native 메서드

use super::helpers::*;
use crate::document_core::DocumentCore;
use crate::model::control::Control;
use crate::model::paragraph::Paragraph;
use crate::model::shape::common_obj_offsets;

/// 배경에 칠이나 무늬, 그림이 있는지. 단색의 상위 바이트가 0 이 아니면 투명이다.
fn border_fill_paints(border_fill: &crate::model::style::BorderFill) -> bool {
    use crate::model::style::FillType;
    match border_fill.fill.fill_type {
        FillType::None => false,
        FillType::Solid => border_fill
            .fill
            .solid
            .is_some_and(|solid| solid.hatch().is_some() || solid.background_color >> 24 == 0),
        FillType::Image | FillType::Gradient => true,
    }
}

impl DocumentCore {
    /// `container_width` 는 표가 놓일 폭(HWPUNIT)이다. 폭을 적지 않은 열은 이 폭을 나눠 갖는다.
    pub(crate) fn parse_table_html(
        &mut self,
        paragraphs: &mut Vec<Paragraph>,
        table_html: &str,
        container_width: u32,
        depth: u32,
    ) {
        use crate::model::control::Control;
        use crate::model::table::{Cell, Table, TablePageBreak};

        // --- 1. HTML 파싱: 행/셀 구조 추출 ---
        let table_lower = table_html.to_lowercase();

        struct ParsedCell {
            col_span: u16,
            row_span: u16,
            width_pt: f64,
            height_pt: f64,
            padding_pt: [f64; 4],          // left, right, top, bottom
            border_widths_pt: [f64; 4],    // left, right, top, bottom
            border_colors: [u32; 4],       // BGR
            border_styles: [u8; 4],        // 0=none, 1=solid, 2=dashed, 3=dotted, 4=double
            background_color: Option<u32>, // BGR
            content_html: String,
            is_header: bool,
            vertical_align: u8, // 0=top, 1=center, 2=bottom
        }

        let mut parsed_rows: Vec<Vec<ParsedCell>> = Vec::new();

        // `<table border="1">` 은 CSS 없이도 칸마다 1px 실선을 그린다 (HTML 표 속성).
        // 칸의 `border` CSS 가 있으면 그 값이 이긴다.
        let attr_border_pt = match parse_html_attr_f64(table_html, "border") {
            Some(width) if width > 0.0 => 0.75,
            _ => 0.0,
        };

        let mut pos = 0;
        while let Some(tr_start) = table_lower[pos..].find("<tr") {
            let tr_abs = pos + tr_start;
            let tr_end = find_closing_tag(table_html, tr_abs, "tr");
            let tr_inner = &table_html[tr_abs..tr_end.min(table_html.len())];
            let tr_inner_lower = tr_inner.to_lowercase();

            let mut row_cells: Vec<ParsedCell> = Vec::new();

            // <td>와 <th>를 출현 순서대로 처리
            let mut td_pos = 0;
            loop {
                let td_match = tr_inner_lower[td_pos..].find("<td");
                let th_match = tr_inner_lower[td_pos..].find("<th");

                let (tag_offset, is_th) = match (td_match, th_match) {
                    (Some(a), Some(b)) => {
                        if a <= b {
                            (a, false)
                        } else {
                            (b, true)
                        }
                    }
                    (Some(a), None) => (a, false),
                    (None, Some(b)) => (b, true),
                    (None, None) => break,
                };

                let cell_abs = td_pos + tag_offset;
                let tag_name = if is_th { "th" } else { "td" };

                // <td ...> 태그에서 속성 추출
                if let Some(gt) = tr_inner[cell_abs..].find('>') {
                    let tag_str = &tr_inner[cell_abs..cell_abs + gt + 1];

                    // colspan / rowspan 파싱
                    let col_span = parse_html_attr_u16(tag_str, "colspan").unwrap_or(1).max(1);
                    let row_span = parse_html_attr_u16(tag_str, "rowspan").unwrap_or(1).max(1);

                    // 인라인 style 파싱
                    let css = parse_inline_style(tag_str);
                    let css_lower = css.to_lowercase();

                    // 크기 파싱
                    let width_pt = parse_css_dimension_pt(&css_lower, "width");
                    let height_pt = parse_css_dimension_pt(&css_lower, "height");

                    // 패딩 파싱
                    let padding_pt = parse_css_padding_pt(&css_lower);

                    // 테두리 파싱 (left, right, top, bottom)
                    let mut border_widths_pt = [attr_border_pt; 4];
                    let mut border_colors = [0u32; 4]; // black
                    let mut border_styles = [1u8; 4]; // solid default

                    // 축약형 border 먼저
                    if let Some(bval) = parse_css_value(&css_lower, "border") {
                        let (w, c, s) = parse_css_border_shorthand(&bval);
                        for i in 0..4 {
                            border_widths_pt[i] = w;
                            border_colors[i] = c;
                            border_styles[i] = s;
                        }
                    }
                    // 개별 방향 오버라이드
                    let sides = ["border-left", "border-right", "border-top", "border-bottom"];
                    for (i, side) in sides.iter().enumerate() {
                        if let Some(bval) = parse_css_value(&css_lower, side) {
                            let (w, c, s) = parse_css_border_shorthand(&bval);
                            border_widths_pt[i] = w;
                            border_colors[i] = c;
                            border_styles[i] = s;
                        }
                    }

                    // 배경색
                    let background_color = parse_css_value(&css_lower, "background-color")
                        .or_else(|| parse_css_value(&css_lower, "background"))
                        .and_then(|v| css_color_to_hwp_bgr(&v));

                    // 수직 정렬 (0=미지정, 1=center, 2=bottom, 3=명시적 top)
                    let vertical_align =
                        match parse_css_value(&css_lower, "vertical-align").as_deref() {
                            Some("middle") | Some("center") => 1u8,
                            Some("bottom") => 2u8,
                            Some("top") => 3u8, // 명시적 top
                            _ => 0u8,           // 미지정 → Center (HWP 기본)
                        };

                    // 셀 내용 HTML 추출 — 셀 안에 같은 태그 이름의 중첩 표(예:
                    // 우리 clipboard export 가 내보내는 중첩 <table>도 셀에
                    // <td>를 쓴다)가 있으면 얕은 find 는 안쪽 셀의 닫는 태그에서
                    // 먼저 멈춰 바깥 셀 내용을 잘라먹는다(#4413 왕복 검증 중
                    // 발견). <tr> 경계 탐색에 이미 쓰는 깊이 추적 헬퍼를 그대로
                    // 재사용해 같은 태그 이름의 중첩을 건너뛴다.
                    let content_start = cell_abs + gt + 1;
                    let close_tag = format!("</{}>", tag_name);
                    let cell_close = find_closing_tag(tr_inner, cell_abs, tag_name);
                    let content_end = cell_close
                        .saturating_sub(close_tag.len())
                        .max(content_start)
                        .min(tr_inner.len());
                    let content_html = tr_inner[content_start..content_end].to_string();

                    row_cells.push(ParsedCell {
                        col_span,
                        row_span,
                        width_pt,
                        height_pt,
                        padding_pt,
                        border_widths_pt,
                        border_colors,
                        border_styles,
                        background_color,
                        content_html,
                        is_header: is_th,
                        vertical_align,
                    });

                    td_pos = content_end
                        .saturating_add(close_tag.len())
                        .min(tr_inner_lower.len());
                } else {
                    break;
                }
            }

            if !row_cells.is_empty() {
                parsed_rows.push(row_cells);
            }
            pos = tr_end;
        }

        if parsed_rows.is_empty() {
            return;
        }

        // --- 2. 그리드 정규화: 실제 col 인덱스 계산 ---
        let row_count = parsed_rows.len() as u16;
        // colspan 합산으로 최대 열 수 추정
        let mut max_cols: usize = 0;
        for row in &parsed_rows {
            let sum: usize = row.iter().map(|c| c.col_span as usize).sum();
            if sum > max_cols {
                max_cols = sum;
            }
        }
        max_cols = max_cols.max(1);
        // rowspan 처리를 위한 점유 그리드
        let grid_rows = row_count as usize + 16;
        let grid_cols = max_cols + 16;
        let mut occupied = vec![vec![false; grid_cols]; grid_rows];

        struct CellPos {
            row: u16,
            col: u16,
            col_span: u16,
            row_span: u16,
            parsed_row: usize,
            parsed_col: usize,
        }

        let mut cell_positions: Vec<CellPos> = Vec::new();
        let mut actual_col_count: u16 = 0;

        for (ri, row) in parsed_rows.iter().enumerate() {
            let mut col_cursor: usize = 0;
            for (ci, cell) in row.iter().enumerate() {
                // 이미 점유된 위치 건너뛰기
                while col_cursor < grid_cols && occupied[ri][col_cursor] {
                    col_cursor += 1;
                }
                let col = col_cursor as u16;

                // 점유 표시
                for dr in 0..cell.row_span as usize {
                    for dc in 0..cell.col_span as usize {
                        let r = ri + dr;
                        let c = col_cursor + dc;
                        if r < grid_rows && c < grid_cols {
                            occupied[r][c] = true;
                        }
                    }
                }

                cell_positions.push(CellPos {
                    row: ri as u16,
                    col,
                    col_span: cell.col_span,
                    row_span: cell.row_span,
                    parsed_row: ri,
                    parsed_col: ci,
                });

                let end_col = col + cell.col_span;
                if end_col > actual_col_count {
                    actual_col_count = end_col;
                }
                col_cursor += cell.col_span as usize;
            }
        }

        let col_count = actual_col_count.max(1);

        // --- 3. 셀 크기 계산 ---
        // 폭을 적지 않은 열은 놓일 폭에서 표 바깥 좌우 여백을 뺀 폭을 고루 나눈다.
        // 표 만들기(create_table)·쪽 폭에 맞추기(fit_table_to_page_native)와 같은 기준이다.
        let outer_margin: i16 = 283; // 바깥 여백 ~1mm
        let table_width = container_width
            .saturating_sub(2 * outer_margin as u32)
            .max(1);
        let default_col_width = table_width / col_count as u32;
        let default_row_height: u32 = 1000;

        // 열별 폭 (CSS 지정 우선, 없으면 균등 분할)
        let mut col_widths = vec![0u32; col_count as usize];
        for cp in &cell_positions {
            if cp.col_span == 1 {
                let pc = &parsed_rows[cp.parsed_row][cp.parsed_col];
                if pc.width_pt > 0.0 {
                    let w = (pc.width_pt * 100.0).round() as u32;
                    if w > col_widths[cp.col as usize] {
                        col_widths[cp.col as usize] = w;
                    }
                }
            }
        }
        for w in col_widths.iter_mut() {
            if *w == 0 {
                *w = default_col_width;
            }
        }

        // 행별 높이
        let mut row_heights = vec![0u32; row_count as usize];
        for cp in &cell_positions {
            if cp.row_span == 1 {
                let pc = &parsed_rows[cp.parsed_row][cp.parsed_col];
                if pc.height_pt > 0.0 {
                    let h = (pc.height_pt * 100.0).round() as u32;
                    if h > row_heights[cp.row as usize] {
                        row_heights[cp.row as usize] = h;
                    }
                }
            }
        }
        for h in row_heights.iter_mut() {
            if *h == 0 {
                *h = default_row_height;
            }
        }

        // HTML <table> CSS에서 표 패딩 파싱
        let table_style =
            parse_inline_style(&table_html[..table_html.find('>').unwrap_or(table_html.len()) + 1])
                .to_lowercase();
        let table_padding_pt = parse_css_padding_pt(&table_style);
        // 기본값: L:510 R:510 T:141 B:141 (정상 HWP 파일 패턴)
        let table_padding = crate::model::Padding {
            left: if table_padding_pt[0] > 0.01 {
                (table_padding_pt[0] * 100.0).round() as i16
            } else {
                510
            },
            right: if table_padding_pt[1] > 0.01 {
                (table_padding_pt[1] * 100.0).round() as i16
            } else {
                510
            },
            top: if table_padding_pt[2] > 0.01 {
                (table_padding_pt[2] * 100.0).round() as i16
            } else {
                141
            },
            bottom: if table_padding_pt[3] > 0.01 {
                (table_padding_pt[3] * 100.0).round() as i16
            } else {
                141
            },
        };

        // --- 4. BorderFill 생성 및 Cell 구조체 조립 ---
        let mut cells: Vec<Cell> = Vec::new();
        let mut has_header_row = false;

        for cp in &cell_positions {
            let pc = &parsed_rows[cp.parsed_row][cp.parsed_col];

            // 셀 폭/높이 (병합 고려)
            let cell_width: u32 = (cp.col..cp.col + cp.col_span)
                .map(|c| {
                    col_widths
                        .get(c as usize)
                        .copied()
                        .unwrap_or(default_col_width)
                })
                .sum();
            let cell_height: u32 = (cp.row..cp.row + cp.row_span)
                .map(|r| {
                    row_heights
                        .get(r as usize)
                        .copied()
                        .unwrap_or(default_row_height)
                })
                .sum();

            // BorderFill 생성/재사용
            let border_fill_id = self.create_border_fill_from_css(
                &pc.border_widths_pt,
                &pc.border_colors,
                &pc.border_styles,
                pc.background_color,
            );

            // 패딩 (pt → HWPUNIT16, CSS 미지정 시 기본 1.4mm ≈ 397 HWPUNIT)
            let default_pad: f64 = 141.0; // ~0.5mm HWPUNIT
            let padding = crate::model::Padding {
                left: if pc.padding_pt[0] > 0.01 {
                    (pc.padding_pt[0] * 100.0).round() as i16
                } else {
                    default_pad as i16
                },
                right: if pc.padding_pt[1] > 0.01 {
                    (pc.padding_pt[1] * 100.0).round() as i16
                } else {
                    default_pad as i16
                },
                top: if pc.padding_pt[2] > 0.01 {
                    (pc.padding_pt[2] * 100.0).round() as i16
                } else {
                    default_pad as i16
                },
                bottom: if pc.padding_pt[3] > 0.01 {
                    (pc.padding_pt[3] * 100.0).round() as i16
                } else {
                    default_pad as i16
                },
            };

            // 평문이 없어도 중첩 표·그림은 파싱 결과로 확인한다.
            let cell_paragraphs = if pc.content_html.trim().is_empty() {
                vec![Paragraph::new_empty()]
            } else {
                // 셀 안 표는 이 셀 안쪽 폭에 맞춘다.
                let inner_width = cell_width.saturating_sub(
                    table_padding.left.max(0) as u32 + table_padding.right.max(0) as u32,
                );
                let parsed = self.parse_html_to_paragraphs_at_depth(
                    &pc.content_html,
                    depth + 1,
                    inner_width,
                );
                if parsed.is_empty()
                    || parsed
                        .iter()
                        .all(|p| p.text.trim().is_empty() && p.controls.is_empty())
                {
                    vec![Paragraph::new_empty()]
                } else {
                    parsed
                }
            };

            // 셀 문단 보정: char_count_msb, char_count, raw_header_extra, line_segs
            let mut cell_paragraphs = cell_paragraphs;
            for cp_para in &mut cell_paragraphs {
                cp_para.char_count_msb = true; // 셀 문단은 항상 MSB 설정
                                               // char_count에 문단끝 마커(+1) 포함
                let text_chars = cp_para.text.chars().count() as u32;
                // 컨트롤(그림·중첩 표)은 확장 제어문자 8 코드유닛을 차지한다.
                // 그 자리를 빼먹으면 저장 때 컨트롤이 통째로 사라진다(셀 안 그림 실측).
                let control_units = cp_para.controls.len() as u32 * 8;
                cp_para.char_count = text_chars + control_units + 1;

                // [#4275] CSS 에서 만든 para_shape_id 를 보존한다. 종전에는 무조건 0 으로
                // 덮어 정렬·줄간격이 교차 문서 HTML 붙여넣기에서 사라졌다.

                // DIFF-2: char_shapes가 비어있으면 기본 CharShapeRef 추가
                // 모든 셀 문단은 최소 1개의 명시적 CharShapeRef를 가져야 함
                if cp_para.char_shapes.is_empty() {
                    let base_cs_id = if !self.document.doc_info.char_shapes.is_empty() {
                        0u32
                    } else {
                        0u32
                    };
                    cp_para
                        .char_shapes
                        .push(crate::model::paragraph::CharShapeRef {
                            start_pos: 0,
                            char_shape_id: base_cs_id,
                        });
                }

                // raw_header_extra에 instance_id = 0x80000000 설정
                if cp_para.raw_header_extra.len() >= 10 {
                    cp_para.raw_header_extra[6..10].copy_from_slice(&0x80000000u32.to_le_bytes());
                } else {
                    let mut rhe = vec![0u8; 10];
                    let n_cs = cp_para.char_shapes.len() as u16;
                    rhe[0..2].copy_from_slice(&n_cs.to_le_bytes());
                    // [2..4] n_range_tags = 0
                    let n_ls = cp_para.line_segs.len().max(1) as u16;
                    rhe[4..6].copy_from_slice(&n_ls.to_le_bytes());
                    rhe[6..10].copy_from_slice(&0x80000000u32.to_le_bytes());
                    cp_para.raw_header_extra = rhe;
                }

                // line_segs: 폰트 크기 기반 높이 계산
                let font_size = cp_para
                    .char_shapes
                    .first()
                    .and_then(|cs| {
                        self.document
                            .doc_info
                            .char_shapes
                            .get(cs.char_shape_id as usize)
                    })
                    .map(|cs| cs.base_size.max(400))
                    .unwrap_or(1000);
                let line_h = font_size;
                let text_h = font_size;
                let baseline = (font_size as f64 * 0.85) as i32;
                let spacing = (font_size as f64 * 0.6) as i32;
                // seg_width: 셀 폭에서 좌우 패딩을 뺀 텍스트 영역 폭
                let seg_w = (cell_width as i32)
                    - (table_padding.left as i32)
                    - (table_padding.right as i32);
                // tag(flags): bit 17(first segment) + bit 18(last segment).
                let line_tag: u32 = crate::model::paragraph::LineSeg::TAG_SINGLE_SEGMENT_LINE;

                if cp_para.line_segs.is_empty() {
                    cp_para.line_segs.push(crate::model::paragraph::LineSeg {
                        text_start: 0,
                        line_height: line_h,
                        text_height: text_h,
                        baseline_distance: baseline,
                        line_spacing: spacing,
                        segment_width: seg_w,
                        tag: line_tag,
                        ..Default::default()
                    });
                } else {
                    for ls in &mut cp_para.line_segs {
                        if ls.line_height < font_size {
                            ls.line_height = line_h;
                            ls.text_height = text_h;
                            ls.baseline_distance = baseline;
                            ls.line_spacing = spacing;
                        }
                        if ls.segment_width == 0 {
                            ls.segment_width = seg_w;
                        }
                        if ls.tag == 0 {
                            ls.tag = line_tag;
                        }
                    }
                }
            }

            if pc.is_header {
                has_header_row = true;
            }

            // list_header_width_ref: is_header면 bit 2 설정
            let lh_width_ref: u16 = if pc.is_header { 0x04 } else { 0 };

            // vertical_align → VerticalAlign enum
            // CSS에서 지정하지 않으면 기본값 Center (정상 HWP 파일 패턴)
            let v_align = match pc.vertical_align {
                0 => crate::model::table::VerticalAlign::Center, // CSS 미지정 → Center (HWP 기본)
                1 => crate::model::table::VerticalAlign::Center,
                2 => crate::model::table::VerticalAlign::Bottom,
                3 => crate::model::table::VerticalAlign::Top, // 명시적 top
                _ => crate::model::table::VerticalAlign::Center,
            };

            // raw_list_extra: 13바이트 (첫 4바이트 = 셀 폭 u32, 나머지 0)
            // 정상 파일에서 raw_list_extra[0..4] = cell_width (u32)
            let mut raw_list_extra = vec![0u8; 13];
            raw_list_extra[0..4].copy_from_slice(&cell_width.to_le_bytes());

            cells.push(Cell {
                col: cp.col,
                row: cp.row,
                col_span: cp.col_span,
                row_span: cp.row_span,
                width: cell_width,
                height: cell_height,
                padding,
                border_fill_id,
                paragraphs: cell_paragraphs,
                is_header: pc.is_header,
                list_header_width_ref: lh_width_ref,
                vertical_align: v_align,
                raw_list_extra,
                ..Default::default()
            });
        }

        // 한 셀의 선호 폭보다 자식 표/줄 나눔 토큰이 넓으면 부모 열이 그 점유를
        // 예약한다. 1인치 바닥값으로 자식을 부풀리거나 paint에서 잘라내지 않는다.
        super::html_table_width::reserve_content_widths(
            &mut cells,
            &mut col_widths,
            &table_padding,
            &self.resolve_render_styles(),
            self.dpi,
        );

        // 행 우선 순서로 정렬
        cells.sort_by(|a, b| a.row.cmp(&b.row).then(a.col.cmp(&b.col)));

        // --- 5. Table 구조체 조립 ---
        let total_width: u32 = col_widths.iter().sum();
        let total_height: u32 = row_heights.iter().sum();

        // table.attr: 기존 문서의 표와 동일한 패턴 사용
        // 0x082A2311 = treat_as_char | vert_rel_to=Para | horz_rel_to=Column |
        //              allow_overlap | width_criterion | various layout flags
        // 정상 HWP 파일의 모든 표에서 사용되는 표준값
        let table_attr: u32 = 0x082A2311;

        // raw_ctrl_data: CommonObjAttr 전체 (attr 포함, parse_common_obj_attr 정합)
        // [0..4] attr, [4..8] vertical_offset, [8..12] horizontal_offset,
        // [12..16] width, [16..20] height, [20..24] z_order,
        // [24..26] margin.left, [26..28] margin.right,
        // [28..30] margin.top, [30..32] margin.bottom,
        // [32..36] instance_id, [36..38] desc_len(=0)
        let mut raw_ctrl_data = vec![0u8; 38]; // 32(base) + 2(desc_len) + 4(extra)
        raw_ctrl_data[common_obj_offsets::FLAGS].copy_from_slice(&table_attr.to_le_bytes());
        raw_ctrl_data[common_obj_offsets::WIDTH].copy_from_slice(&total_width.to_le_bytes());
        raw_ctrl_data[common_obj_offsets::HEIGHT].copy_from_slice(&total_height.to_le_bytes());
        // 바깥 여백 (left, right, top, bottom)
        raw_ctrl_data[common_obj_offsets::MARGIN_LEFT].copy_from_slice(&outer_margin.to_le_bytes());
        raw_ctrl_data[common_obj_offsets::MARGIN_RIGHT]
            .copy_from_slice(&outer_margin.to_le_bytes());
        raw_ctrl_data[common_obj_offsets::MARGIN_TOP].copy_from_slice(&outer_margin.to_le_bytes());
        raw_ctrl_data[common_obj_offsets::MARGIN_BOTTOM]
            .copy_from_slice(&outer_margin.to_le_bytes());
        // [32..36] instance_id — 공용 할당기로 받은 고유 개체 id.
        //
        // [#7231] 종전에는 행·열 수와 셀 수·전체 폭·높이로 만든 해시를 썼다. 크기가 같은
        // 표끼리 같은 값이 나오고, `common.instance_id` 는 0 으로 남아 HWPX `<hp:tbl id>`
        // 가 `"0"` 이 됐다. `model/identity.rs` 의 주석이 그 함정을 적어 뒀다 —
        // *"dimensions, clock time and wrapping hashes cannot establish uniqueness"*.
        //
        // 이 함수는 HTML 하나에 표가 여러 개면 **반복 호출**되고, 만든 표는 아직
        // `self.document` 에 들어가지 않은 `paragraphs` 에 쌓인다. 그래서 문서의 사용
        // 집합에 이번 붙여넣기 분(`paragraph_ids`)까지 더해 예약한다.
        let instance_id: u32 = {
            let mut used = crate::model::identity::used_instance_ids(&self.document);
            used.extend(crate::model::identity::paragraph_ids(paragraphs));
            crate::model::identity::Allocator { used, next: 1 }
                .id()
                .unwrap_or(0)
        };
        raw_ctrl_data[common_obj_offsets::INSTANCE_ID].copy_from_slice(&instance_id.to_le_bytes());
        // [36..38] desc_len = 0

        // row_sizes: 각 행의 셀 수
        let row_sizes: Vec<i16> = (0..row_count)
            .map(|r| cells.iter().filter(|c| c.row == r).count() as i16)
            .collect();

        // 표 전체 기본 BorderFill: 정상 파일에서 모든 표가 border_fill_id=3 사용
        // border_fill_id는 1-based (DocInfo.border_fills 인덱스 + 1)
        let mut table_border_fill_id = if self.document.doc_info.border_fills.len() >= 3 {
            3u16
        } else if !self.document.doc_info.border_fills.is_empty() {
            1u16
        } else {
            0u16
        };
        // 새 문서에서는 방금 만든 첫 칸의 BorderFill 이 3번이 된다. 칠이 있는 것을 표에 쓰면
        // 그 색이 표 전체로 번지므로 테두리와 배경이 없는 BorderFill 을 대신 쓴다.
        let painted = usize::from(table_border_fill_id)
            .checked_sub(1)
            .and_then(|index| self.document.doc_info.border_fills.get(index))
            .is_some_and(border_fill_paints);
        if painted {
            table_border_fill_id =
                self.create_border_fill_from_css(&[0.0; 4], &[0; 4], &[0; 4], None);
        }

        // raw_table_record_attr: 정상 파일 패턴 기반 (DIFF-5 수정)
        // bit 1: 셀 분리 금지 (항상 설정), bit 2: repeat_header
        // bit 26: 추가 레이아웃 속성
        // 정상 HWP 파일에서 모든 표는 bit 1 (셀 분리 금지) 이 항상 설정됨
        let tbl_rec_attr: u32 = 0x04000006; // bit 1(셀분리금지) + bit 2 + bit 26

        let mut table = Table {
            attr: table_attr,
            row_count,
            col_count,
            cell_spacing: 0,
            padding: table_padding,
            row_sizes,
            border_fill_id: table_border_fill_id,
            zones: Vec::new(),
            cells,
            cell_grid: Vec::new(),
            page_break: TablePageBreak::None,
            repeat_header: has_header_row,
            caption: None,
            // 하나의 바이너리 속성을 같은 parser로 해소한다. HWP5 raw에는
            // flowWithText가 있는데 HWPX common에는 없는 상태를 만들지 않는다.
            common: crate::parser::control::parse_common_obj_attr(&raw_ctrl_data),
            outer_margin_left: outer_margin,
            outer_margin_right: outer_margin,
            outer_margin_top: outer_margin,
            outer_margin_bottom: outer_margin,
            raw_ctrl_data,
            raw_ctrl_seal: None,
            raw_table_record_attr: tbl_rec_attr,
            raw_table_record_extra: vec![0u8; 2], // 표준 추가 2바이트
            hwpx_label: None,
            layout_page_break_cache: Default::default(),
        };
        table.rebuild_grid();
        // 재조판의 공통 행 측정을 저장 크기로 확정한다. 중첩 표의 직접 paint와
        // 상위 표 측정이 같은 행 상자를 소비하도록 HWP/HWPX 크기도 함께 갱신한다.
        super::html_table_width::reserve_content_heights(
            &mut table,
            &self.resolve_render_styles(),
            self.dpi,
        );
        let total_height = table.common.height;

        // --- 6. Table Control을 포함하는 Paragraph 생성 ---
        // 제어문자는 text에 포함하지 않음 (serialize_para_text가 controls에서 생성)
        let default_char_shape_id = if !self.document.doc_info.char_shapes.is_empty() {
            0u32
        } else {
            self.document
                .doc_info
                .char_shapes
                .push(crate::model::style::CharShape::default());
            0
        };

        // raw_header_extra: [0..2] n_char_shapes, [2..4] n_range_tags, [4..6] n_line_segs, [6..10] instance_id
        // 정상 파일에서 표 문단의 instance_id = 0x80000000
        let mut table_raw_header_extra = vec![0u8; 10];
        table_raw_header_extra[0..2].copy_from_slice(&1u16.to_le_bytes()); // n_char_shapes=1
                                                                           // [2..4] n_range_tags=0, [4..6] n_line_segs=1
        table_raw_header_extra[4..6].copy_from_slice(&1u16.to_le_bytes());
        // [6..10] instance_id=0x80000000
        table_raw_header_extra[6..10].copy_from_slice(&0x80000000u32.to_le_bytes());

        let table_para = Paragraph {
            text: String::new(),
            char_count: 9, // 확장 제어문자(8 code units) + 문단끝(1 code unit)
            control_mask: 0x00000800, // DrawTableObject (bit 11)
            char_offsets: vec![],
            char_shapes: vec![crate::model::paragraph::CharShapeRef {
                start_pos: 0,
                char_shape_id: default_char_shape_id,
            }],
            line_segs: vec![crate::model::paragraph::LineSeg {
                text_start: 0,
                line_height: total_height.min(i32::MAX as u32) as i32,
                text_height: total_height.min(i32::MAX as u32) as i32,
                baseline_distance: (total_height as f64 * 0.85).min(i32::MAX as f64) as i32,
                line_spacing: 600,
                segment_width: total_width.min(i32::MAX as u32) as i32,
                tag: crate::model::paragraph::LineSeg::TAG_SINGLE_SEGMENT_LINE,
                ..Default::default()
            }],
            // 표 문단은 style 없는 붙인 문단처럼 기본 문단 모양(0)을 쓴다. 다른 문단의 모양을
            // 빌리면(빈 문서의 1번은 왼쪽 여백 15pt 인 "본문") HTML 에 없는 여백만큼 표가 밀려
            // 본문 오른쪽 끝을 넘는다.
            para_shape_id: 0,
            style_id: 0,
            controls: vec![Control::Table(Box::new(table))],
            ctrl_data_records: vec![None],
            has_para_text: true,
            raw_header_extra: table_raw_header_extra,
            // 표 문단 자체의 MSB는 false (기존 HWP 문서 패턴)
            // FIX-1은 빈 문서 케이스에만 해당, 내용이 있는 문서에서는 false
            // 셀 내부 문단의 MSB는 true (셀 보정 코드에서 설정)
            char_count_msb: false,
            ..Default::default()
        };

        paragraphs.push(table_para);
    }

    /// CSS 테두리/배경 정보로 BorderFill을 생성하고 DocInfo에 등록한다.
    /// 동일한 BorderFill이 이미 있으면 기존 ID를 반환한다.
    pub(crate) fn create_border_fill_from_css(
        &mut self,
        border_widths_pt: &[f64; 4],
        border_colors: &[u32; 4],
        border_styles: &[u8; 4],
        background_color: Option<u32>,
    ) -> u16 {
        use crate::model::style::{
            BorderFill, BorderLine, BorderLineType, CenterLine, DiagonalLine, Fill, FillType,
            SolidFill,
        };

        let mut borders = [BorderLine::default(); 4];
        for i in 0..4 {
            if border_widths_pt[i] > 0.01 {
                borders[i] = BorderLine {
                    line_type: match border_styles[i] {
                        0 => BorderLineType::None,
                        1 => BorderLineType::Solid,
                        2 => BorderLineType::Dash,
                        3 => BorderLineType::Dot,
                        4 => BorderLineType::Double,
                        _ => BorderLineType::Solid,
                    },
                    width: css_border_width_to_hwp(border_widths_pt[i]),
                    color: border_colors[i],
                };
            } else {
                borders[i] = BorderLine {
                    line_type: BorderLineType::None,
                    width: 0,
                    color: 0,
                };
            }
        }

        let fill = if let Some(bg) = background_color {
            if bg != 0xFFFFFF {
                Fill {
                    fill_type: FillType::Solid,
                    solid: Some(SolidFill {
                        background_color: bg,
                        pattern_color: 0,
                        pattern_type: -1_i32, // 무늬 없음
                    }),
                    ..Default::default()
                }
            } else {
                Fill::default()
            }
        } else {
            Fill::default()
        };

        let bf = BorderFill {
            raw_data: None,
            attr: 0,
            borders,
            diagonal: DiagonalLine::default(),
            center_line: CenterLine::None,
            fill,
            three_d: false,
            break_cell_separate_line: false,
        };

        // 기존 BorderFill에서 동일한 항목 검색
        for (i, existing) in self.document.doc_info.border_fills.iter().enumerate() {
            if border_fills_equal(existing, &bf) {
                return (i + 1) as u16; // border_fill_id는 1-based
            }
        }

        // 새로 추가
        self.document.doc_info.border_fills.push(bf);
        self.document.doc_info.raw_stream_dirty = true;
        self.rebuild_resolved_styles();
        self.document.doc_info.border_fills.len() as u16
    }

    /// JSON에서 border/fill 속성을 파싱하여 BorderFill을 생성/재사용한다.
    /// 프론트엔드 글자 테두리/배경 대화상자에서 호출된다.
    pub(crate) fn create_border_fill_from_json(&mut self, json: &str) -> u16 {
        use crate::model::style::{
            BorderFill, BorderLine, CenterLine, DiagonalLine, Fill, FillType, SolidFill,
        };

        fn json_diag_bits(json: &str, key: &str) -> Option<u16> {
            json_i32(json, key)
                .map(|v| (v as u16) & 0x07)
                .or_else(|| json_bool(json, key).map(|v| if v { 0b010 } else { 0 }))
        }

        fn json_center_line(json: &str) -> Option<CenterLine> {
            json_str(json, "centerLine").map(|value| {
                let normalized = value.trim().to_ascii_uppercase();
                match normalized.as_str() {
                    "VERTICAL" | "HORIZONTAL_BAR" => CenterLine::Vertical,
                    "HORIZONTAL" | "VERTICAL_BAR" => CenterLine::Horizontal,
                    "CROSS" => CenterLine::Cross,
                    _ => CenterLine::None,
                }
            })
        }

        let mut bf = json_u32(json, "borderFillId")
            .and_then(|id| {
                if id == 0 {
                    None
                } else {
                    self.document
                        .doc_info
                        .border_fills
                        .get((id - 1) as usize)
                        .cloned()
                }
            })
            .unwrap_or(BorderFill {
                raw_data: None,
                attr: 0,
                borders: [BorderLine::default(); 4],
                diagonal: DiagonalLine::default(),
                center_line: CenterLine::None,
                fill: Fill::default(),
                three_d: false,
                break_cell_separate_line: false,
            });
        bf.raw_data = None;

        // 4방향 테두리 파싱
        let dir_keys = ["borderLeft", "borderRight", "borderTop", "borderBottom"];
        for (i, key) in dir_keys.iter().enumerate() {
            if let Some(obj_str) = json_object(json, key) {
                let type_val = json_u8(&obj_str, "type").unwrap_or(0);
                bf.borders[i].line_type = u8_to_border_line_type(type_val);
                bf.borders[i].width = json_u8(&obj_str, "width").unwrap_or(0);
                bf.borders[i].color = json_color(&obj_str, "color").unwrap_or(0);
            }
        }

        // 채우기 파싱 — 그러데이션·그림은 조회가 종류만 알려 주므로 기준 정의의 채우기를 둔다.
        if let Some(fill_type_str) = json_str(json, "fillType")
            .filter(|fill_type| !matches!(fill_type.as_str(), "gradient" | "image"))
        {
            bf.fill = if fill_type_str == "solid" {
                // 부분 편집은 기존 색상/무늬를 보존한다. 새 단색의 무늬 없음은 -1이며,
                // HWP에서 읽은 가로 무늬 0을 무늬 없음으로 바꾸면 안 된다 (#8733).
                let existing = bf.fill.solid;
                let bg = json_color(json, "fillColor")
                    .unwrap_or_else(|| existing.map_or(0xFFFFFF, |fill| fill.background_color));
                let pat_c = json_color(json, "patternColor")
                    .unwrap_or_else(|| existing.map_or(0, |fill| fill.pattern_color));
                let pat_t = json_i32(json, "patternType")
                    .unwrap_or_else(|| existing.map_or(-1, |fill| fill.pattern_type));
                Fill {
                    fill_type: FillType::Solid,
                    solid: Some(SolidFill {
                        background_color: bg,
                        pattern_color: pat_c,
                        pattern_type: pat_t,
                    }),
                    ..Default::default()
                }
            } else {
                Fill::default()
            };
        }

        let has_diagonal_json = json.contains("\"diagonalLine\"")
            || json.contains("\"diagonalSlash\"")
            || json.contains("\"diagonalBackSlash\"")
            || json.contains("\"diagonalWidth\"")
            || json.contains("\"diagonalColor\"")
            || json.contains("\"centerLine\"");
        if has_diagonal_json {
            let slash_bits_json = json_diag_bits(json, "diagonalSlash");
            let backslash_bits_json = json_diag_bits(json, "diagonalBackSlash");
            let center_line_json = json_center_line(json);
            let mut slash_bits = slash_bits_json.unwrap_or(((bf.attr >> 2) & 0x07) as u16);
            let mut backslash_bits = backslash_bits_json.unwrap_or(((bf.attr >> 5) & 0x07) as u16);
            let explicit_diagonal_bits = slash_bits_json.is_some() || backslash_bits_json.is_some();
            let previous_attr = bf.attr;
            let previous_center_line = bf.center_line;
            if let Some(center_line) = center_line_json {
                bf.center_line = center_line;
            }
            bf.diagonal.diagonal_type =
                json_u8(json, "diagonalLine").unwrap_or(bf.diagonal.diagonal_type);
            bf.diagonal.width = json_u8(json, "diagonalWidth").unwrap_or(bf.diagonal.width);
            bf.diagonal.color = json_color(json, "diagonalColor").unwrap_or(bf.diagonal.color);

            if bf.center_line != CenterLine::None
                && (center_line_json.is_some() || !explicit_diagonal_bits)
            {
                slash_bits = 0;
                backslash_bits = 0;
            } else if slash_bits != 0 || backslash_bits != 0 {
                bf.center_line = CenterLine::None;
            }

            // 모양이 그대로인 대각선은 꺾임(빗금 8~9, 반대 빗금 10)과 뒤집힘(11, 12) 비트를
            // 지킨다. 중심선도 같은 비트를 쓰므로 앞뒤 어느 쪽에 중심선이 있으면 다시 쓴다(#9955).
            let mut kept_shape_bits = 0;
            if previous_center_line == CenterLine::None && bf.center_line == CenterLine::None {
                if slash_bits != 0 && slash_bits == (previous_attr >> 2) & 0x07 {
                    kept_shape_bits |= previous_attr & ((0x03 << 8) | (1 << 11));
                }
                if backslash_bits != 0 && backslash_bits == (previous_attr >> 5) & 0x07 {
                    kept_shape_bits |= previous_attr & ((1 << 10) | (1 << 12));
                }
            }
            bf.attr &= !((0x07 << 2)
                | (0x07 << 5)
                | (0x03 << 8)
                | (1 << 10)
                | (1 << 11)
                | (1 << 12)
                | (1 << 13));
            bf.attr |= (slash_bits & 0x07) << 2;
            bf.attr |= (backslash_bits & 0x07) << 5;
            bf.attr |= kept_shape_bits;
            bf.attr |= bf.center_line.hwp_attr_bits();
        }

        // 기존 BorderFill에서 동일한 항목 검색
        for (i, existing) in self.document.doc_info.border_fills.iter().enumerate() {
            if border_fills_equal(existing, &bf) {
                return (i + 1) as u16;
            }
        }

        // 새로 추가
        self.document.doc_info.border_fills.push(bf);
        self.document.doc_info.raw_stream_dirty = true;
        self.rebuild_resolved_styles();
        self.document.doc_info.border_fills.len() as u16
    }

    /// <img> 태그를 파싱하여 이미지 데이터를 문서에 추가한다.
    /// (base64 data URI만 지원)
    pub(crate) fn parse_img_html(&mut self, paragraphs: &mut Vec<Paragraph>, img_tag: &str) {
        let Some(src) = html_img_src(img_tag) else {
            return;
        };

        if !src.starts_with("data:") {
            // 외부 URL 이미지는 처리하지 않음 — 텍스트로 대체
            let mut para = Paragraph::default();
            para.text = "[이미지]".to_string();
            // [#3494] char_count 는 문단 종결자를 포함한다 (model/paragraph.rs:1042).
            para.char_count = para.text.encode_utf16().count() as u32 + 1;
            para.char_offsets = para
                .text
                .chars()
                .scan(0u32, |acc, c| {
                    let off = *acc;
                    *acc += c.len_utf16() as u32;
                    Some(off)
                })
                .collect();
            paragraphs.push(para);
            return;
        }

        let Some(pic) = self.html_data_img_picture(img_tag, src) else {
            return;
        };
        let (w_hu, h_hu) = (pic.common.width, pic.common.height);

        // 종전에는 본문 텍스트를 "[이미지]" 로 두고 Picture 컨트롤만 붙여
        // 저장·렌더 어느 쪽도 그림을 보지 못했다(HWPX 에 <hp:pic> 없음, 화면엔 글자 "[이미지]").
        // 표 문단(parse_table_html)과 같은 규약으로 만든다 —
        // 본문 없음 + 확장 제어문자 자리(char_count 9) + control_mask bit11 + 글자처럼 취급(인라인).
        let mut para = Paragraph::default();
        // 그림이 든 문단의 정렬(가운데 등)은 <img> 로 옮겨 실어 온다 —
        // 스튜디오가 문단 밖으로 올리면서 style 을 복사한다. 없으면 기본 문단서식.
        let img_style = extract_html_attr(img_tag, "style").unwrap_or_default();
        para.para_shape_id = if img_style.is_empty() {
            0
        } else {
            self.css_to_para_shape_id(&img_style)
        };
        para.text = String::new();
        para.char_count = 9; // 확장 제어문자(8 code units) + 문단끝(1)
        para.control_mask = 0x00000800;
        para.char_offsets = vec![];
        para.has_para_text = true;
        if self.document.doc_info.char_shapes.is_empty() {
            self.document
                .doc_info
                .char_shapes
                .push(crate::model::style::CharShape::default());
        }
        para.char_shapes = vec![crate::model::paragraph::CharShapeRef {
            start_pos: 0,
            char_shape_id: 0,
        }];
        para.line_segs = vec![crate::model::paragraph::LineSeg {
            text_start: 0,
            line_height: h_hu.min(i32::MAX as u32) as i32,
            text_height: h_hu.min(i32::MAX as u32) as i32,
            baseline_distance: (h_hu as f64 * 0.85).min(i32::MAX as f64) as i32,
            line_spacing: 600,
            segment_width: w_hu.min(i32::MAX as u32) as i32,
            tag: crate::model::paragraph::LineSeg::TAG_SINGLE_SEGMENT_LINE,
            ..Default::default()
        }];
        para.controls.push(Control::Picture(Box::new(pic)));
        para.ctrl_data_records = vec![None];

        paragraphs.push(para);
    }

    /// `data:` URI `<img>` 를 글자처럼 취급하는 그림 컨트롤로 만든다.
    /// 그림 데이터는 문서에 등록한다. 디코드할 수 없으면 None.
    pub(crate) fn html_data_img_picture(
        &mut self,
        img_tag: &str,
        src: &str,
    ) -> Option<crate::model::image::Picture> {
        // data:image/png;base64,XXXXX 파싱
        let after_data = src.strip_prefix("data:")?; // "image/png;base64,XXXXX"
        let base64_str = &after_data[after_data.find(',')? + 1..];

        use base64::Engine;
        let decoded = base64::engine::general_purpose::STANDARD
            .decode(base64_str)
            .ok()?;

        if decoded.is_empty() {
            return None;
        }

        // 종전에는 bin_data_content 에만 넣어 DocInfo BinData 레코드가 없었다 —
        // HWPX 로는 나가지만 HWP(5.0) 저장에서 그림이 통째로 사라졌다(클라우드 '웹 저장' 실측).
        // 그림 삽입 경로와 같은 register_embedded_bin_data 로 등록해 두 형식 모두에서 살아남게 한다.
        let extension = detect_clipboard_image_mime(&decoded)
            .split('/')
            .nth(1)
            .unwrap_or("png")
            .to_string();
        let new_bin_id = self.register_embedded_bin_data(&decoded, &extension);

        // width/height 추출
        let width = parse_html_attr_f64(img_tag, "width").unwrap_or(200.0);
        let height = parse_html_attr_f64(img_tag, "height").unwrap_or(150.0);

        // px → HWPUNIT
        let w_hu = crate::renderer::px_to_hwpunit(width, self.dpi) as u32;
        let h_hu = crate::renderer::px_to_hwpunit(height, self.dpi) as u32;

        // Picture 컨트롤 — insert_picture_native 와 같은 절대 크기 기준, 인라인(글자처럼 취급).
        let mut pic = crate::model::image::Picture::default();
        pic.image_attr.bin_data_id = new_bin_id;
        pic.common.ctrl_id = 0x67736F20; // 'gso '
        pic.common.attr = 0x01 | (4 << 15) | (2 << 18); // treat_as_char + 폭·높이 절대값
        pic.common.treat_as_char = true;
        pic.common.text_wrap = crate::model::shape::TextWrap::TopAndBottom;
        pic.common.width = w_hu;
        pic.common.height = h_hu;
        pic.common.vertical_offset = 0;
        pic.common.horizontal_offset = 0;
        pic.common.z_order = 1;
        // 한글이 내보낸 문서와 같은 배치 기준(문단 기준·글자처럼 취급·본문 흐름 따라감).
        pic.common.vert_rel_to = crate::model::shape::VertRelTo::Para;
        pic.common.horz_rel_to = crate::model::shape::HorzRelTo::Para;
        pic.common.flow_with_text = true;
        let (nat_w, nat_h) =
            image_pixel_size(&decoded).unwrap_or((width.max(1.0) as u32, height.max(1.0) as u32));
        let pic =
            crate::model::image::Picture::from_embedded_image(pic.common, new_bin_id, nat_w, nat_h);
        Some(pic)
    }
}

/// `<img>` 태그의 src 값(따옴표 양쪽 지원).
pub(crate) fn html_img_src(img_tag: &str) -> Option<&str> {
    ['"', '\''].into_iter().find_map(|quote| {
        let after = &img_tag[img_tag.find(&format!("src={quote}"))? + 5..];
        Some(&after[..after.find(quote)?])
    })
}

/// 태그에서 속성 문자열을 그대로 뽑는다(따옴표 양쪽 지원).
pub(crate) fn extract_html_attr(tag: &str, attr: &str) -> Option<String> {
    html_quoted_attribute(tag, attr).map(str::to_owned)
}

/// PNG·JPEG·BMP·GIF 헤더에서 원본 픽셀 크기를 읽는다.
/// 그림 `crop`·`img_dim` 은 **원본 픽셀 좌표계**라서 표시 크기로 채우면 그림이 잘린다.
pub(crate) fn image_pixel_size(data: &[u8]) -> Option<(u32, u32)> {
    if data.len() > 24 && data[..8] == [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a] {
        let w = u32::from_be_bytes([data[16], data[17], data[18], data[19]]);
        let h = u32::from_be_bytes([data[20], data[21], data[22], data[23]]);
        return Some((w, h));
    }
    if data.len() > 26 && data[0] == b'B' && data[1] == b'M' {
        let w = i32::from_le_bytes([data[18], data[19], data[20], data[21]]).unsigned_abs();
        let h = i32::from_le_bytes([data[22], data[23], data[24], data[25]]).unsigned_abs();
        return Some((w, h));
    }
    if data.len() > 10 && &data[..3] == b"GIF" {
        let w = u16::from_le_bytes([data[6], data[7]]) as u32;
        let h = u16::from_le_bytes([data[8], data[9]]) as u32;
        return Some((w, h));
    }
    if data.len() > 4 && data[0] == 0xFF && data[1] == 0xD8 {
        let mut i = 2usize;
        while i + 9 < data.len() {
            if data[i] != 0xFF {
                i += 1;
                continue;
            }
            let marker = data[i + 1];
            let len = u16::from_be_bytes([data[i + 2], data[i + 3]]) as usize;
            if (0xC0..=0xCF).contains(&marker) && marker != 0xC4 && marker != 0xC8 && marker != 0xCC
            {
                let h = u16::from_be_bytes([data[i + 5], data[i + 6]]) as u32;
                let w = u16::from_be_bytes([data[i + 7], data[i + 8]]) as u32;
                return Some((w, h));
            }
            i += 2 + len;
        }
    }
    None
}

/// #4413: clipboard export가 셀 안 중첩 표를 `<table>`로 내보내도, import 쪽이 셀
/// 내용(`<td>...</td>`) 경계를 얕은(비-깊이추적) `find`로 잘라내면 안쪽 표에서
/// 잘못 멈춰 왕복이 깨진다. `<tr>` 경계 탐색에 이미 쓰는 `find_closing_tag` 깊이
/// 추적을 셀 경계에도 재사용해 중첩 `<td>`를 올바르게 건너뛰는지 검증한다.
#[cfg(test)]
mod nested_table_cell_boundary_tests {
    use crate::document_core::DocumentCore;
    use crate::model::control::Control;
    use crate::model::paragraph::Paragraph;

    /// red→green: 바깥 셀 안에 중첩 `<table>`이 있는 HTML을 파싱하면, 바깥 셀은
    /// "OUTER" 텍스트 문단과 중첩 `Control::Table`(안쪽 셀 텍스트 "INNER") 문단을
    /// 모두 포함해야 한다. 수정 전에는 셀 내용 추출이 안쪽 `</td>`에서 먼저 멈춰
    /// 바깥 셀 내용이 잘리고(중첩 표가 통째로 사라지거나 파싱이 깨졌다).
    #[test]
    fn nested_table_in_cell_round_trips_through_import() {
        let mut core = DocumentCore::new_empty();
        core.document
            .doc_info
            .char_shapes
            .push(crate::model::style::CharShape::default());
        core.document
            .doc_info
            .para_shapes
            .push(crate::model::style::ParaShape::default());
        core.document
            .doc_info
            .border_fills
            .push(crate::model::style::BorderFill::default());

        let html =
            r#"<table><tr><td>OUTER<table><tr><td>INNER</td></tr></table></td></tr></table>"#;
        let mut paragraphs: Vec<Paragraph> = Vec::new();
        core.parse_table_html(&mut paragraphs, html, 42520, 0);

        assert_eq!(paragraphs.len(), 1, "표 문단 1개가 나와야 함");
        let outer_table = match &paragraphs[0].controls.first() {
            Some(Control::Table(t)) => t.as_ref(),
            other => panic!("Table 컨트롤이어야 함, 실제: {other:?}"),
        };
        assert_eq!(outer_table.cells.len(), 1, "바깥 표는 셀 1개");

        let outer_cell_paragraphs = &outer_table.cells[0].paragraphs;
        let has_outer_text = outer_cell_paragraphs
            .iter()
            .any(|p| p.text.contains("OUTER"));
        assert!(
            has_outer_text,
            "바깥 셀 텍스트 'OUTER'가 살아있어야 함. 실제 문단들: {outer_cell_paragraphs:?}"
        );

        let inner_table = outer_cell_paragraphs.iter().find_map(|p| {
            p.controls.iter().find_map(|c| match c {
                Control::Table(t) => Some(t.as_ref()),
                _ => None,
            })
        });
        let inner_table = inner_table.unwrap_or_else(|| {
            panic!(
                "바깥 셀 문단 중 하나에 중첩 Control::Table이 있어야 함. 실제 문단들: {outer_cell_paragraphs:?}"
            )
        });
        assert_eq!(inner_table.cells.len(), 1, "안쪽 표는 셀 1개");
        assert!(
            inner_table.cells[0]
                .paragraphs
                .iter()
                .any(|p| p.text.contains("INNER")),
            "안쪽 셀 텍스트 'INNER'가 살아있어야 함. 실제: {:?}",
            inner_table.cells[0].paragraphs
        );
    }
}
