#[path = "column_width_contract_tests.rs"]
mod column_width_contract_tests;

use super::super::page_layout::PageLayoutInfo;
use super::super::pagination::{ColumnContent, PageContent, PageItem};
use super::table_row_heights::TableRowHeightScopes;
use super::text_measurement::estimate_text_width;
use super::utils::expand_numbering_format;
use super::*;
use crate::model::image::Picture;
use crate::model::page::{ColumnDef, PageDef};
use crate::model::paragraph::{CharShapeRef, LineSeg, Paragraph};
use crate::model::shape::{
    Caption, CaptionDirection, CommonObjAttr, RectangleShape, TextWrap, VertRelTo,
};
use crate::model::style::{Numbering, NumberingHead};
use crate::model::table::{Cell, Table, TablePageBreak};
use crate::renderer::composer::compose_paragraph;
use crate::renderer::style_resolver::ResolvedStyleSet;
use crate::renderer::{TabStop, TextStyle};
use crate::DocumentCore;

fn a4_page_def() -> PageDef {
    PageDef {
        width: 59528,
        height: 84188,
        margin_left: 8504,
        margin_right: 8504,
        margin_top: 5669,
        margin_bottom: 4252,
        margin_header: 4252,
        margin_footer: 4252,
        margin_gutter: 0,
        ..Default::default()
    }
}

#[test]
fn test_build_empty_page() {
    let engine = LayoutEngine::with_default_dpi();
    let layout = PageLayoutInfo::from_page_def_default(&a4_page_def(), &ColumnDef::default());
    let page_content = PageContent {
        page_index: 0,
        page_number: 0,
        page_number_restarted: false,
        page_number_parity: None,
        section_index: 0,
        layout,
        column_contents: Vec::new(),
        active_header: None,
        active_footer: None,
        page_number_pos: None,
        page_hide: None,
        footnotes: Vec::new(),
        active_master_page: None,
        extra_master_pages: Vec::new(),
        ladder_band_tables: Vec::new(),
    };
    let styles = ResolvedStyleSet::default();
    let tree = engine.build_render_tree(
        &page_content,
        &[],
        &[],
        &[],
        &[],
        &styles,
        &FootnoteShape::default(),
        &[],
        None,
        &[],
        None,
        0,
        &[],
    );
    // 페이지 노드 + 배경 + 머리말 + 본문 + 각주 + 꼬리말
    assert!(tree.root.children.len() >= 4);
}

#[test]
fn physical_outer_box_paint_inset_layout_gate_requires_single_active_zone_column_and_height_match()
{
    use super::physical_outer_box_paint_inset_layout_gate;

    assert!(physical_outer_box_paint_inset_layout_gate(
        1,
        Some(317.2),
        317.2,
    ));
    assert!(physical_outer_box_paint_inset_layout_gate(
        1,
        Some(317.7),
        317.2,
    ));
    assert!(!physical_outer_box_paint_inset_layout_gate(
        2,
        Some(317.2),
        317.2,
    ));
    assert!(!physical_outer_box_paint_inset_layout_gate(1, None, 317.2,));
    assert!(!physical_outer_box_paint_inset_layout_gate(
        1,
        Some(317.71),
        317.2,
    ));
}

#[test]
fn note_separator_length_resolves_schema_sentinels_and_absolute_hwpunit() {
    use super::{footnote_separator_length_px, note_separator_length_px};

    let width = 600.0;
    let dpi = 96.0;
    assert!((note_separator_length_px(-1, width, dpi) - 188.976_377_95).abs() < 1e-6);
    assert!((note_separator_length_px(-2, width, dpi) - 75.590_551_18).abs() < 1e-6);
    assert!((note_separator_length_px(-3, width, dpi) - 200.0).abs() < 1e-9);
    assert!((note_separator_length_px(-4, width, dpi) - width).abs() < 1e-9);
    assert!((note_separator_length_px(7_200, width, dpi) - 96.0).abs() < 1e-9);
    assert!((note_separator_length_px(72_000, width, dpi) - width).abs() < 1e-9);
    assert_eq!(note_separator_length_px(0, width, dpi), 0.0);

    // 실제 각주 프레임이 넘긴 폭에서 1/3·전체 너비 sentinel을 해석한다.
    assert!((footnote_separator_length_px(-3, width, dpi) - 200.0).abs() < 1e-9);
    assert!((footnote_separator_length_px(-4, width, dpi) - width).abs() < 1e-9);
}

#[test]
fn endnote_separator_caller_uses_schema_sentinel_widths() {
    fn rendered_width(separator_length: i32) -> f64 {
        let engine = LayoutEngine::with_default_dpi();
        let mut tree = PageRenderTree::new(0, 800.0, 1_100.0);
        let area = LayoutRect {
            x: 100.0,
            y: 100.0,
            width: 600.0,
            height: 900.0,
        };
        let mut column = RenderNode::new(
            tree.next_id(),
            RenderNodeType::Column(0),
            BoundingBox::new(area.x, area.y, area.width, area.height),
        );
        engine.layout_endnote_separator_item(
            &mut tree,
            &mut column,
            &area,
            area.y,
            separator_length,
            0,
            0,
            1,
            1,
            0,
        );
        let line = column.children.first().expect("endnote separator line");
        match &line.node_type {
            RenderNodeType::Line(line) => (line.x2 - line.x1).abs(),
            other => panic!("expected separator Line, got {other:?}"),
        }
    }

    assert!((rendered_width(-2) - 96.0 * 2.0 / 2.54).abs() < 1e-6);
    assert!((rendered_width(-4) - 600.0).abs() < 1e-9);
}

#[test]
fn footnote_separator_caller_uses_absolute_hwpunit_width() {
    let engine = LayoutEngine::with_default_dpi();
    let mut tree = PageRenderTree::new(0, 800.0, 1_100.0);
    let area = LayoutRect {
        x: 100.0,
        y: 900.0,
        width: 600.0,
        height: 100.0,
    };
    let mut footnote_area = RenderNode::new(
        tree.next_id(),
        RenderNodeType::FootnoteArea,
        BoundingBox::new(area.x, area.y, area.width, area.height),
    );
    let paragraphs = vec![Paragraph {
        controls: vec![Control::Footnote(Box::new(
            crate::model::footnote::Footnote {
                number: 1,
                ..Default::default()
            },
        ))],
        ..Default::default()
    }];
    let footnotes = vec![FootnoteRef {
        column_index: 0,
        number: 1,
        source: FootnoteSource::Body {
            para_index: 0,
            control_index: 0,
        },
        fragment: None,
    }];
    let shape = FootnoteShape {
        separator_length: 7_200,
        separator_line_type: 1,
        separator_line_width: 1,
        ..Default::default()
    };

    engine.layout_footnote_area(
        &mut tree,
        &mut footnote_area,
        &footnotes,
        &paragraphs,
        &ResolvedStyleSet::default(),
        &area,
        &shape,
        &[0],
        &[],
    );

    let line = footnote_area
        .children
        .iter()
        .find(|child| matches!(child.node_type, RenderNodeType::Line(_)))
        .expect("footnote separator line");
    assert!((line.bbox.width - 96.0).abs() < 1e-9);
}

/// Task #3216: AutoNumber(Page)와 명시 쪽번호 필드가 같은 문단에 있어도 각각은
/// 모델 한 글자를 유지하고 표시값만 확장해야 한다.
#[test]
fn issue3216_page_auto_number_does_not_expand_manual_page_field_model_text() {
    use crate::model::control::{AutoNumber, AutoNumberType};

    let para = Paragraph {
        // 앞 U+0015는 Studio에서 삽입한 명시 쪽번호 필드, 뒤 U+0015는 HWPX
        // AutoNumber(Page) placeholder다. char_offsets의 8-unit gap이 컨트롤 위치를
        // 뒤 placeholder로 고정한다.
        text: "\u{0015}\u{0015}".to_string(),
        char_offsets: vec![0, 9],
        char_count: 10,
        controls: vec![Control::AutoNumber(AutoNumber {
            number_type: AutoNumberType::Page,
            ..Default::default()
        })],
        ..Default::default()
    };
    let engine = LayoutEngine::with_default_dpi();
    let mut composed = compose_paragraph(&para);

    engine.substitute_hf_field_markers(&mut composed, 12);
    engine.substitute_page_auto_numbers_in_composed(&para, &mut composed, 12);

    let runs: Vec<(String, Option<String>)> = composed
        .lines
        .iter()
        .flat_map(|line| line.runs.iter())
        .map(|run| (run.text.clone(), run.display_text.clone()))
        .collect();
    assert_eq!(
        runs,
        vec![
            ("\u{0015}".to_string(), Some("12".to_string())),
            ("\u{0015}".to_string(), Some("12".to_string())),
        ],
        "명시 필드와 AutoNumber 모두 raw text는 모델 marker 한 글자여야 한다"
    );
}

fn issue2817_textless_picture_host(vert_rel_to: VertRelTo, text_wrap: TextWrap) -> Paragraph {
    let mut picture = crate::model::image::Picture::default();
    picture.common.treat_as_char = false;
    picture.common.vert_rel_to = vert_rel_to;
    picture.common.text_wrap = text_wrap;
    Paragraph {
        controls: vec![Control::Picture(Box::new(picture))],
        ..Default::default()
    }
}

#[test]
fn issue2817_paper_anchor_infront_picture_host_reserves_line_advance() {
    let para = issue2817_textless_picture_host(VertRelTo::Paper, TextWrap::InFrontOfText);
    assert!(textless_infront_para_host_requires_line_advance(&para));
}

#[test]
fn issue2817_paper_anchor_behind_picture_host_keeps_no_line_advance() {
    let para = issue2817_textless_picture_host(VertRelTo::Paper, TextWrap::BehindText);
    assert!(!textless_infront_para_host_requires_line_advance(&para));
}

#[test]
fn issue2439_fragment_margin_evidence_is_narrow_and_structural() {
    let anchor = Paragraph {
        line_segs: vec![LineSeg {
            line_height: 1200,
            line_spacing: 240,
            ..Default::default()
        }],
        controls: vec![Control::Table(Box::new(Table {
            page_break: TablePageBreak::RowBreak,
            common: CommonObjAttr {
                treat_as_char: false,
                text_wrap: TextWrap::TopAndBottom,
                vert_rel_to: VertRelTo::Para,
                vertical_offset: 399,
                ..Default::default()
            },
            ..Default::default()
        }))],
        ..Default::default()
    };
    // [#2808] 접힌 ladder 증거(next.vpos = host.vpos + host 줄 advance)가 있어야
    // native 재현 형상으로 인정된다 — typeset::tests::issue2439_native_empty_host_
    // rowbreak_evidence_is_narrow 의 스탬프와 동일.
    let signature = Paragraph {
        text: "signature".to_string(),
        line_segs: vec![LineSeg {
            line_height: 1000,
            vertical_pos: 1440,
            ..Default::default()
        }],
        ..Default::default()
    };
    let paragraphs = vec![anchor.clone(), signature];

    assert!(repeats_native_empty_host_rowbreak_fragment_margin(
        true,
        &paragraphs,
        0,
        0,
    ));
    assert!(!repeats_native_empty_host_rowbreak_fragment_margin(
        false,
        &paragraphs,
        0,
        0,
    ));

    let no_plain_tail = vec![anchor, Paragraph::new_empty()];
    assert!(!repeats_native_empty_host_rowbreak_fragment_margin(
        true,
        &no_plain_tail,
        0,
        0,
    ));
}

#[test]
fn issue2439_full_table_top_matches_first_partial_fragment_top() {
    let para_y = 100.0;
    let vertical_offset = 5.32;
    let outer_top = 3.77;

    let full_table_top = empty_host_float_raw_top(para_y, vertical_offset, outer_top);
    let first_partial_fragment_top = para_y + outer_top + vertical_offset;
    assert!((full_table_top - first_partial_fragment_top).abs() < 1e-9);

    // The generic empty-host float contract remains unchanged when the strict structural
    // evidence is absent, and negative offsets remain clamped at the host paragraph top.
    assert_eq!(empty_host_float_raw_top(para_y, -8.0, 0.0), para_y);
}

#[test]
fn native_multiline_visible_float_uses_host_end_only_for_short_offset() {
    let mut table = Table {
        common: CommonObjAttr {
            treat_as_char: false,
            text_wrap: TextWrap::TopAndBottom,
            vert_rel_to: VertRelTo::Para,
            vertical_offset: 4_000,
            flow_with_text: true,
            ..Default::default()
        },
        ..Default::default()
    };
    let para = Paragraph {
        text: "표 앞 본문 첫째 줄\n둘째 줄\n셋째 줄".to_string(),
        line_segs: vec![
            LineSeg {
                vertical_pos: 0,
                line_height: 1_000,
                ..Default::default()
            },
            LineSeg {
                vertical_pos: 2_000,
                line_height: 1_000,
                ..Default::default()
            },
            LineSeg {
                vertical_pos: 4_000,
                line_height: 1_000,
                ..Default::default()
            },
        ],
        controls: vec![Control::Table(Box::new(table.clone()))],
        ..Default::default()
    };

    assert!(native_multiline_visible_float_table_top(true, &para, &table, 100.0, 96.0).is_some());

    // p9 같은 3줄 host에서 offset(5,317 HU)이 마지막 줄의 bottom(5,000 HU)
    // 이후를 이미 가리키면, host 높이를 다시 가산하지 않아야 한다.
    table.common.vertical_offset = 5_317;
    assert!(native_multiline_visible_float_table_top(true, &para, &table, 100.0, 96.0).is_none());
}

#[test]
fn stored_layout_relocated_picture_caption_uses_next_saved_flow_anchor() {
    let picture = Picture {
        common: CommonObjAttr {
            height: 24_791,
            treat_as_char: false,
            text_wrap: TextWrap::TopAndBottom,
            vert_rel_to: VertRelTo::Para,
            vertical_offset: (-52_790_i32) as u32,
            flow_with_text: true,
            ..Default::default()
        },
        caption: Some(Caption {
            direction: CaptionDirection::Bottom,
            paragraphs: vec![Paragraph::default()],
            ..Default::default()
        }),
        ..Default::default()
    };
    let table = Table {
        row_count: 1,
        col_count: 1,
        page_break: TablePageBreak::RowBreak,
        common: CommonObjAttr {
            height: 18_257,
            treat_as_char: false,
            text_wrap: TextWrap::TopAndBottom,
            vert_rel_to: VertRelTo::Para,
            vertical_offset: 560,
            ..Default::default()
        },
        cells: vec![Cell {
            row: 0,
            col: 0,
            row_span: 1,
            col_span: 1,
            height: 36_782,
            paragraphs: vec![Paragraph {
                line_segs: vec![LineSeg {
                    vertical_pos: 0,
                    ..Default::default()
                }],
                controls: vec![Control::Picture(Box::new(picture))],
                ..Default::default()
            }],
            ..Default::default()
        }],
        ..Default::default()
    };
    let host = Paragraph {
        line_segs: vec![LineSeg {
            vertical_pos: 52_230,
            ..Default::default()
        }],
        controls: vec![Control::Table(Box::new(table.clone()))],
        ..Default::default()
    };
    let next = Paragraph {
        line_segs: vec![LineSeg {
            vertical_pos: 30_689,
            ..Default::default()
        }],
        ..Default::default()
    };
    let col = LayoutRect {
        x: 0.0,
        y: 79.2,
        width: 600.0,
        height: 900.0,
    };

    let flow_top =
        stored_relocated_picture_successor_origin(true, &host, &table, Some(&next), 96.0)
            .filter(|origin| *origin <= col.height)
            .map(|origin| col.y + origin)
            .expect("이월 그림의 다음 저장 원점");
    assert!(
        (flow_top - 488.386_666_7).abs() < 0.001,
        "flow_top={flow_top}"
    );
    assert!(
        stored_relocated_picture_successor_origin(false, &host, &table, Some(&next), 96.0)
            .is_none()
    );
}

#[test]
fn compact_endnote_tail_log_tolerance_allows_line_box_bleed_only() {
    let col_bottom = 1092.3;

    assert!(is_tolerated_endnote_column_bottom_bleed(
        true,
        col_bottom + 43.3,
        col_bottom
    ));
    assert!(!is_tolerated_endnote_column_bottom_bleed(
        true,
        col_bottom + 49.0,
        col_bottom
    ));
    assert!(is_tolerated_endnote_column_bottom_bleed_with_limit(
        true,
        col_bottom + 64.0,
        col_bottom,
        ENDNOTE_EQUATION_TAIL_LINE_BOX_OVERFLOW_LOG_TOLERANCE_PX,
    ));
    assert!(!is_tolerated_endnote_column_bottom_bleed_with_limit(
        true,
        col_bottom + 69.0,
        col_bottom,
        ENDNOTE_EQUATION_TAIL_LINE_BOX_OVERFLOW_LOG_TOLERANCE_PX,
    ));
    assert!(!is_tolerated_endnote_column_bottom_bleed(
        false,
        col_bottom + 1.0,
        col_bottom
    ));
}

#[test]
fn test_build_page_with_paragraph() {
    let engine = LayoutEngine::with_default_dpi();
    let layout = PageLayoutInfo::from_page_def_default(&a4_page_def(), &ColumnDef::default());

    let paragraphs = vec![Paragraph {
        text: "안녕하세요".to_string(),
        line_segs: vec![LineSeg {
            line_height: 400,
            baseline_distance: 320,
            ..Default::default()
        }],
        ..Default::default()
    }];

    let composed: Vec<_> = paragraphs.iter().map(|p| compose_paragraph(p)).collect();
    let styles = ResolvedStyleSet::default();

    let page_content = PageContent {
        page_index: 0,
        page_number: 0,
        page_number_restarted: false,
        page_number_parity: None,
        section_index: 0,
        layout,
        column_contents: vec![ColumnContent {
            paragraph_origins: Default::default(),
            computed_paragraphs: Default::default(),
            column_index: 0,
            start_height: 0.0,
            endnote_flow: false,
            items: vec![PageItem::FullParagraph { para_index: 0 }],
            zone_layout: None,
            zone_y_offset: 0.0,
            wrap_around_paras: Vec::new(),
            used_height: 0.0,
            wrap_anchors: std::collections::HashMap::new(),
            overlay_continuations: Vec::new(),
            overlay_cuts: Vec::new(),
            inline_placements: Default::default(),
            inline_flow_plans: Default::default(),
            stored_paragraph_flow_ends: Default::default(),
            host_compositions: Default::default(),
            stored_column_top_spacings: Default::default(),
            paragraph_float_placements: Default::default(),
            float_pushed_line_spacings: Default::default(),
            page_band_flow_starts: Default::default(),
        }],
        active_header: None,
        active_footer: None,
        page_number_pos: None,
        page_hide: None,
        footnotes: Vec::new(),
        active_master_page: None,
        extra_master_pages: Vec::new(),
        ladder_band_tables: Vec::new(),
    };

    let tree = engine.build_render_tree(
        &page_content,
        &paragraphs,
        &paragraphs,
        &paragraphs,
        &composed,
        &styles,
        &FootnoteShape::default(),
        &[],
        None,
        &[],
        None,
        0,
        &[],
    );

    // Body 노드 찾기
    let body = tree
        .root
        .children
        .iter()
        .find(|n| matches!(n.node_type, RenderNodeType::Body { .. }));
    assert!(body.is_some());
    let body = body.unwrap();
    // Column 노드가 있어야 함
    assert!(!body.children.is_empty());
}

/// [Issue #1945] PartialParagraph 의 start_line 이 조판 라인 수를 넘어도
/// 패닉하지 않아야 한다 (실문서 크래시 — paragraph_layout.rs 슬라이스 범위 밖).
/// 수정 전에는 `composed.lines[start_line..end]` 직접 인덱싱이
/// "range start index N out of range" 로 패닉했다.
#[test]
fn partial_paragraph_start_line_beyond_lines_does_not_panic() {
    let engine = LayoutEngine::with_default_dpi();
    let layout = PageLayoutInfo::from_page_def_default(&a4_page_def(), &ColumnDef::default());

    // 조판 라인 1개짜리 문단.
    let paragraphs = vec![Paragraph {
        text: "한 줄".to_string(),
        line_segs: vec![LineSeg {
            line_height: 400,
            baseline_distance: 320,
            ..Default::default()
        }],
        ..Default::default()
    }];
    let composed: Vec<_> = paragraphs.iter().map(|p| compose_paragraph(p)).collect();
    let styles = ResolvedStyleSet::default();

    let page_content = PageContent {
        page_index: 0,
        page_number: 0,
        page_number_restarted: false,
        page_number_parity: None,
        section_index: 0,
        layout,
        column_contents: vec![ColumnContent {
            paragraph_origins: Default::default(),
            computed_paragraphs: Default::default(),
            column_index: 0,
            start_height: 0.0,
            endnote_flow: false,
            // start_line(5) > 조판 라인 수(1) — 이월 오버슛 재현.
            items: vec![PageItem::PartialParagraph {
                para_index: 0,
                start_line: 5,
                end_line: 6,
            }],
            zone_layout: None,
            zone_y_offset: 0.0,
            wrap_around_paras: Vec::new(),
            used_height: 0.0,
            wrap_anchors: std::collections::HashMap::new(),
            overlay_continuations: Vec::new(),
            overlay_cuts: Vec::new(),
            inline_placements: Default::default(),
            inline_flow_plans: Default::default(),
            stored_paragraph_flow_ends: Default::default(),
            host_compositions: Default::default(),
            stored_column_top_spacings: Default::default(),
            paragraph_float_placements: Default::default(),
            float_pushed_line_spacings: Default::default(),
            page_band_flow_starts: Default::default(),
        }],
        active_header: None,
        active_footer: None,
        page_number_pos: None,
        page_hide: None,
        footnotes: Vec::new(),
        active_master_page: None,
        extra_master_pages: Vec::new(),
        ladder_band_tables: Vec::new(),
    };

    // 패닉 없이 반환하면 성공 (범위 밖 조각은 빈 렌더).
    let _tree = engine.build_render_tree(
        &page_content,
        &paragraphs,
        &paragraphs,
        &paragraphs,
        &composed,
        &styles,
        &FootnoteShape::default(),
        &[],
        None,
        &[],
        None,
        0,
        &[],
    );
}

#[test]
fn test_layout_with_composed_styles() {
    use crate::renderer::style_resolver::ResolvedCharStyle;

    let engine = LayoutEngine::with_default_dpi();
    let layout = PageLayoutInfo::from_page_def_default(&a4_page_def(), &ColumnDef::default());

    let paragraphs = vec![Paragraph {
        text: "AAABBB".to_string(),
        char_offsets: vec![0, 1, 2, 3, 4, 5],
        char_count: 7,
        char_shapes: vec![
            CharShapeRef {
                start_pos: 0,
                char_shape_id: 0,
            },
            CharShapeRef {
                start_pos: 3,
                char_shape_id: 1,
            },
        ],
        line_segs: vec![LineSeg {
            line_height: 800,
            baseline_distance: 640,
            ..Default::default()
        }],
        ..Default::default()
    }];

    let composed: Vec<_> = paragraphs.iter().map(|p| compose_paragraph(p)).collect();

    let styles = ResolvedStyleSet {
        section_tab_width_bits: Default::default(),
        source_hwp3_native: false,
        legacy_body_symbols: false,
        word_compat_target: false,
        word_cell_trailing_spacing: false,
        word_spacing: Default::default(),
        source_program_projection_slots: Default::default(),
        unsubstituted_font_slots: Default::default(),
        isolated_jamo_font: None,
        script_metrics: Default::default(),
        hangul2024_layout: false,
        modern_hft_triangle_advance: false,
        legacy_hft_symbol_point: false,
        preserve_hwp2007_hft_round_marker: false,
        stored_rows_before_hancom_2024: false,
        native_pua_fonts: Default::default(),
        display_only_otf_slots: Default::default(),
        inferred_ttf_requires_selection: false,
        char_overlap_size_bounds: None,
        source_char_shapes: Default::default(),
        resolved_dpi: None,
        page_number_char_style_id: None,
        style_char_shapes: Vec::new(),
        page_number_font_is_hft: false,
        hwp3_variant: false,
        hft_ascii_halfwidth: false,
        char_styles: vec![
            ResolvedCharStyle {
                font_family: "함초롬돋움".to_string(),
                font_size: 16.0,
                bold: true,
                ..Default::default()
            },
            ResolvedCharStyle {
                font_family: "함초롬바탕".to_string(),
                font_size: 12.0,
                italic: true,
                text_color: 0x00FF0000,
                ..Default::default()
            },
        ],
        para_styles: Vec::new(),
        border_styles: Vec::new(),
        numberings: Vec::new(),
        bullets: Vec::new(),
        kerning_measurement_context: None,
        horizontal_shaping_context: None,
        word_line_factors: None,
        supplemental_metrics: None,
    };

    let page_content = PageContent {
        page_index: 0,
        page_number: 0,
        page_number_restarted: false,
        page_number_parity: None,
        section_index: 0,
        layout,
        column_contents: vec![ColumnContent {
            paragraph_origins: Default::default(),
            computed_paragraphs: Default::default(),
            column_index: 0,
            start_height: 0.0,
            endnote_flow: false,
            items: vec![PageItem::FullParagraph { para_index: 0 }],
            zone_layout: None,
            zone_y_offset: 0.0,
            wrap_around_paras: Vec::new(),
            used_height: 0.0,
            wrap_anchors: std::collections::HashMap::new(),
            overlay_continuations: Vec::new(),
            overlay_cuts: Vec::new(),
            inline_placements: Default::default(),
            inline_flow_plans: Default::default(),
            stored_paragraph_flow_ends: Default::default(),
            host_compositions: Default::default(),
            stored_column_top_spacings: Default::default(),
            paragraph_float_placements: Default::default(),
            float_pushed_line_spacings: Default::default(),
            page_band_flow_starts: Default::default(),
        }],
        active_header: None,
        active_footer: None,
        page_number_pos: None,
        page_hide: None,
        footnotes: Vec::new(),
        active_master_page: None,
        extra_master_pages: Vec::new(),
        ladder_band_tables: Vec::new(),
    };

    let tree = engine.build_render_tree(
        &page_content,
        &paragraphs,
        &paragraphs,
        &paragraphs,
        &composed,
        &styles,
        &FootnoteShape::default(),
        &[],
        None,
        &[],
        None,
        0,
        &[],
    );

    // Body > Column > TextLine 찾기
    let body = tree
        .root
        .children
        .iter()
        .find(|n| matches!(n.node_type, RenderNodeType::Body { .. }))
        .unwrap();
    let col = &body.children[0];
    let line = &col.children[0];

    // TextLine 내에 2개의 TextRun이 있어야 함
    assert_eq!(line.children.len(), 2);

    // 첫 번째 TextRun: "AAA", bold, 함초롬돋움
    match &line.children[0].node_type {
        RenderNodeType::TextRun(run) => {
            assert_eq!(run.text, "AAA");
            assert_eq!(run.style.font_family, "함초롬돋움");
            assert!(run.style.bold);
            assert!(!run.style.italic);
            assert!((run.style.font_size - 16.0).abs() < 0.01);
        }
        _ => panic!("Expected TextRun"),
    }

    // 두 번째 TextRun: "BBB", italic, 함초롬바탕
    match &line.children[1].node_type {
        RenderNodeType::TextRun(run) => {
            assert_eq!(run.text, "BBB");
            assert_eq!(run.style.font_family, "함초롬바탕");
            assert!(!run.style.bold);
            assert!(run.style.italic);
            assert_eq!(run.style.color, 0x00FF0000);
        }
        _ => panic!("Expected TextRun"),
    }
}

#[test]
fn test_layout_multi_run_x_position() {
    use crate::renderer::style_resolver::ResolvedCharStyle;

    let engine = LayoutEngine::with_default_dpi();
    let layout = PageLayoutInfo::from_page_def_default(&a4_page_def(), &ColumnDef::default());

    let paragraphs = vec![Paragraph {
        text: "AB가나".to_string(),
        char_offsets: vec![0, 1, 2, 3],
        char_count: 5,
        char_shapes: vec![
            CharShapeRef {
                start_pos: 0,
                char_shape_id: 0,
            },
            CharShapeRef {
                start_pos: 2,
                char_shape_id: 1,
            },
        ],
        line_segs: vec![LineSeg {
            line_height: 400,
            baseline_distance: 320,
            ..Default::default()
        }],
        ..Default::default()
    }];

    let composed: Vec<_> = paragraphs.iter().map(|p| compose_paragraph(p)).collect();
    let styles = ResolvedStyleSet {
        section_tab_width_bits: Default::default(),
        source_hwp3_native: false,
        legacy_body_symbols: false,
        word_compat_target: false,
        word_cell_trailing_spacing: false,
        word_spacing: Default::default(),
        source_program_projection_slots: Default::default(),
        unsubstituted_font_slots: Default::default(),
        isolated_jamo_font: None,
        script_metrics: Default::default(),
        hangul2024_layout: false,
        modern_hft_triangle_advance: false,
        legacy_hft_symbol_point: false,
        preserve_hwp2007_hft_round_marker: false,
        stored_rows_before_hancom_2024: false,
        native_pua_fonts: Default::default(),
        display_only_otf_slots: Default::default(),
        inferred_ttf_requires_selection: false,
        char_overlap_size_bounds: None,
        source_char_shapes: Default::default(),
        resolved_dpi: None,
        page_number_char_style_id: None,
        style_char_shapes: Vec::new(),
        page_number_font_is_hft: false,
        hwp3_variant: false,
        hft_ascii_halfwidth: false,
        char_styles: vec![
            ResolvedCharStyle {
                font_size: 16.0,
                ..Default::default()
            },
            ResolvedCharStyle {
                font_size: 16.0,
                ..Default::default()
            },
        ],
        para_styles: Vec::new(),
        border_styles: Vec::new(),
        numberings: Vec::new(),
        bullets: Vec::new(),
        kerning_measurement_context: None,
        horizontal_shaping_context: None,
        word_line_factors: None,
        supplemental_metrics: None,
    };

    let page_content = PageContent {
        page_index: 0,
        page_number: 0,
        page_number_restarted: false,
        page_number_parity: None,
        section_index: 0,
        layout,
        column_contents: vec![ColumnContent {
            paragraph_origins: Default::default(),
            computed_paragraphs: Default::default(),
            column_index: 0,
            start_height: 0.0,
            endnote_flow: false,
            items: vec![PageItem::FullParagraph { para_index: 0 }],
            zone_layout: None,
            zone_y_offset: 0.0,
            wrap_around_paras: Vec::new(),
            used_height: 0.0,
            wrap_anchors: std::collections::HashMap::new(),
            overlay_continuations: Vec::new(),
            overlay_cuts: Vec::new(),
            inline_placements: Default::default(),
            inline_flow_plans: Default::default(),
            stored_paragraph_flow_ends: Default::default(),
            host_compositions: Default::default(),
            stored_column_top_spacings: Default::default(),
            paragraph_float_placements: Default::default(),
            float_pushed_line_spacings: Default::default(),
            page_band_flow_starts: Default::default(),
        }],
        active_header: None,
        active_footer: None,
        page_number_pos: None,
        page_hide: None,
        footnotes: Vec::new(),
        active_master_page: None,
        extra_master_pages: Vec::new(),
        ladder_band_tables: Vec::new(),
    };

    let tree = engine.build_render_tree(
        &page_content,
        &paragraphs,
        &paragraphs,
        &paragraphs,
        &composed,
        &styles,
        &FootnoteShape::default(),
        &[],
        None,
        &[],
        None,
        0,
        &[],
    );

    let body = tree
        .root
        .children
        .iter()
        .find(|n| matches!(n.node_type, RenderNodeType::Body { .. }))
        .unwrap();
    let col = &body.children[0];
    let line = &col.children[0];

    assert_eq!(line.children.len(), 2);

    // 두 번째 TextRun의 x 좌표가 첫 번째 TextRun 끝 이후여야 함
    let run1_x = line.children[0].bbox.x;
    let run1_w = line.children[0].bbox.width;
    let run2_x = line.children[1].bbox.x;
    assert!((run2_x - (run1_x + run1_w)).abs() < 0.01);
}

#[test]
fn test_resolved_to_text_style() {
    use crate::model::style::UnderlineType;
    use crate::renderer::style_resolver::ResolvedCharStyle;

    let styles = ResolvedStyleSet {
        section_tab_width_bits: Default::default(),
        source_hwp3_native: false,
        legacy_body_symbols: false,
        word_compat_target: false,
        word_cell_trailing_spacing: false,
        word_spacing: Default::default(),
        source_program_projection_slots: Default::default(),
        unsubstituted_font_slots: Default::default(),
        isolated_jamo_font: None,
        script_metrics: Default::default(),
        hangul2024_layout: false,
        modern_hft_triangle_advance: false,
        legacy_hft_symbol_point: false,
        preserve_hwp2007_hft_round_marker: false,
        stored_rows_before_hancom_2024: false,
        native_pua_fonts: Default::default(),
        display_only_otf_slots: Default::default(),
        inferred_ttf_requires_selection: false,
        char_overlap_size_bounds: None,
        source_char_shapes: Default::default(),
        resolved_dpi: None,
        page_number_char_style_id: None,
        style_char_shapes: Vec::new(),
        page_number_font_is_hft: false,
        hwp3_variant: false,
        hft_ascii_halfwidth: false,
        char_styles: vec![ResolvedCharStyle {
            font_family: "나눔고딕".to_string(),
            font_size: 14.0,
            bold: true,
            italic: false,
            text_color: 0x000000FF,
            underline: UnderlineType::Bottom,
            letter_spacing: 1.5,
            ..Default::default()
        }],
        para_styles: Vec::new(),
        border_styles: Vec::new(),
        numberings: Vec::new(),
        bullets: Vec::new(),
        kerning_measurement_context: None,
        horizontal_shaping_context: None,
        word_line_factors: None,
        supplemental_metrics: None,
    };

    let ts = resolved_to_text_style(&styles, 0, 0);
    assert_eq!(ts.font_family, "나눔고딕");
    assert!((ts.font_size - 14.0).abs() < 0.01);
    assert!(ts.bold);
    assert!(!ts.italic);
    assert!(matches!(ts.underline, UnderlineType::Bottom));
    assert_eq!(ts.color, 0x000000FF);
    assert!((ts.letter_spacing - 1.5).abs() < 0.01);
    assert!((ts.ratio - 1.0).abs() < 0.01); // 기본 장평 100%
}

#[test]
fn test_resolved_to_text_style_with_ratio() {
    use crate::renderer::style_resolver::ResolvedCharStyle;

    let styles = ResolvedStyleSet {
        section_tab_width_bits: Default::default(),
        source_hwp3_native: false,
        legacy_body_symbols: false,
        word_compat_target: false,
        word_cell_trailing_spacing: false,
        word_spacing: Default::default(),
        source_program_projection_slots: Default::default(),
        unsubstituted_font_slots: Default::default(),
        isolated_jamo_font: None,
        script_metrics: Default::default(),
        hangul2024_layout: false,
        modern_hft_triangle_advance: false,
        legacy_hft_symbol_point: false,
        preserve_hwp2007_hft_round_marker: false,
        stored_rows_before_hancom_2024: false,
        native_pua_fonts: Default::default(),
        display_only_otf_slots: Default::default(),
        inferred_ttf_requires_selection: false,
        char_overlap_size_bounds: None,
        source_char_shapes: Default::default(),
        resolved_dpi: None,
        page_number_char_style_id: None,
        style_char_shapes: Vec::new(),
        page_number_font_is_hft: false,
        hwp3_variant: false,
        hft_ascii_halfwidth: false,
        char_styles: vec![ResolvedCharStyle {
            font_family: "함초롬돋움".to_string(),
            font_size: 16.0,
            ratio: 0.8,
            ..Default::default()
        }],
        para_styles: Vec::new(),
        border_styles: Vec::new(),
        numberings: Vec::new(),
        bullets: Vec::new(),
        kerning_measurement_context: None,
        horizontal_shaping_context: None,
        word_line_factors: None,
        supplemental_metrics: None,
    };

    let ts = resolved_to_text_style(&styles, 0, 0);
    assert!((ts.ratio - 0.8).abs() < 0.01);
}

#[test]
fn test_resolved_to_text_style_missing_id() {
    let styles = ResolvedStyleSet::default();
    let ts = resolved_to_text_style(&styles, 999, 0);
    assert!(ts.font_family.is_empty());
    assert!((ts.font_size - 0.0).abs() < 0.01);
    assert!((ts.ratio - 1.0).abs() < 0.01); // 기본값 1.0
}

#[test]
fn test_estimate_text_width() {
    let style = TextStyle {
        font_size: 16.0,
        ..Default::default()
    };

    // Latin characters: 0.5 * font_size each
    let w = estimate_text_width("AB", &style);
    assert!((w - 16.0).abs() < 0.01); // 2 * 8.0

    // CJK characters: 1.0 * font_size each
    let w = estimate_text_width("가나", &style);
    assert!((w - 32.0).abs() < 0.01); // 2 * 16.0

    // Mixed
    let w = estimate_text_width("A가", &style);
    assert!((w - 24.0).abs() < 0.01); // 8.0 + 16.0
}

#[test]
fn test_estimate_text_width_with_ratio() {
    // 장평 80%: 기본 폭의 80%
    let style = TextStyle {
        font_size: 16.0,
        ratio: 0.8,
        ..Default::default()
    };
    let w = estimate_text_width("가나", &style);
    // base: 2 * 16.0 = 32.0, * 0.8 = 25.6 → round = 26.0
    assert!((w - 26.0).abs() < 0.01);

    // 장평 150%
    let style = TextStyle {
        font_size: 16.0,
        ratio: 1.5,
        ..Default::default()
    };
    let w = estimate_text_width("AB", &style);
    // base: 2 * 8.0 = 16.0, * 1.5 = 24.0
    assert!((w - 24.0).abs() < 0.01);

    // 장평 100%: 기존과 동일
    let style = TextStyle {
        font_size: 16.0,
        ratio: 1.0,
        ..Default::default()
    };
    let w = estimate_text_width("가나", &style);
    assert!((w - 32.0).abs() < 0.01);
}

#[test]
fn test_compute_char_positions_extra_word_spacing() {
    // extra_word_spacing은 공백 문자에만 추가 간격 적용
    let style = TextStyle {
        font_size: 16.0,
        extra_word_spacing: 10.0,
        ..Default::default()
    };
    let positions = compute_char_positions("A B", &style);
    // A: 8.0, ' ': 8.0 + 10.0 = 18.0, B: 8.0
    assert_eq!(positions.len(), 4); // 3문자 + 1
    assert!((positions[0] - 0.0).abs() < 0.01);
    assert!((positions[1] - 8.0).abs() < 0.01); // A
    assert!((positions[2] - 26.0).abs() < 0.01); // A + space(8+10)
    assert!((positions[3] - 34.0).abs() < 0.01); // A + space + B
}

#[test]
fn test_compute_char_positions_extra_char_spacing() {
    // extra_char_spacing은 모든 문자에 추가 간격 적용
    let style = TextStyle {
        font_size: 16.0,
        extra_char_spacing: 5.0,
        ..Default::default()
    };
    let positions = compute_char_positions("AB", &style);
    // A: 8.0 + 5.0 = 13.0, B: 8.0 + 5.0 = 13.0
    assert_eq!(positions.len(), 3);
    assert!((positions[0] - 0.0).abs() < 0.01);
    assert!((positions[1] - 13.0).abs() < 0.01);
    assert!((positions[2] - 26.0).abs() < 0.01);
}

#[test]
fn test_estimate_text_width_with_extra_spacing() {
    // extra_word_spacing + extra_char_spacing 동시 적용
    let style = TextStyle {
        font_size: 16.0,
        extra_word_spacing: 10.0,
        extra_char_spacing: 2.0,
        ..Default::default()
    };
    // "A B": A(8+2) + space(8+2+10) + B(8+2) = 10 + 20 + 10 = 40
    let w = estimate_text_width("A B", &style);
    assert!((w - 40.0).abs() < 0.01);
}

#[test]
fn test_extra_spacing_zero_default() {
    // 기본값(0.0)에서는 기존 동작과 동일
    let style = TextStyle {
        font_size: 16.0,
        ..Default::default()
    };
    let w_no_extra = estimate_text_width("가나다", &style);
    let positions_no_extra = compute_char_positions("가나다", &style);

    let style_explicit = TextStyle {
        font_size: 16.0,
        extra_word_spacing: 0.0,
        extra_char_spacing: 0.0,
        ..Default::default()
    };
    let w_explicit = estimate_text_width("가나다", &style_explicit);
    let positions_explicit = compute_char_positions("가나다", &style_explicit);

    assert!((w_no_extra - w_explicit).abs() < 0.01);
    for (a, b) in positions_no_extra.iter().zip(positions_explicit.iter()) {
        assert!((a - b).abs() < 0.01);
    }
}

#[test]
fn test_extra_word_spacing_no_effect_on_non_space() {
    // 공백 없는 텍스트에서 extra_word_spacing은 영향 없음
    let style_base = TextStyle {
        font_size: 16.0,
        ..Default::default()
    };
    let style_extra = TextStyle {
        font_size: 16.0,
        extra_word_spacing: 100.0,
        ..Default::default()
    };
    let w_base = estimate_text_width("가나다", &style_base);
    let w_extra = estimate_text_width("가나다", &style_extra);
    assert!((w_base - w_extra).abs() < 0.01);
}

#[test]
fn test_tab_not_affected_by_extra_spacing() {
    // 탭 문자는 extra_char_spacing/extra_word_spacing에 영향받지 않음
    let style = TextStyle {
        font_size: 16.0,
        extra_char_spacing: 100.0,
        extra_word_spacing: 100.0,
        ..Default::default()
    };
    let positions = compute_char_positions("\t", &style);
    assert_eq!(positions.len(), 2);
    // 탭은 tab_w로 스냅 (font_size * 4 = 64)
    assert!((positions[1] - 64.0).abs() < 0.01);
}

#[test]
fn nested_cell_edits_invalidate_original_lines_after_scope_exit() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue10555/artist_rights_act_comparison.hwp");
    let mut core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    let styles = ResolvedStyleSet::default();
    let scopes = TableRowHeightScopes::default();
    let check = |core: &DocumentCore, original: bool| {
        let Control::Table(parent) = &core.document().sections[0].paragraphs[7].controls[0] else {
            panic!("바깥 표");
        };
        let Control::Table(child) = &parent.cells[0].paragraphs[8].controls[0] else {
            panic!("중첩 표");
        };
        let scope = scopes.scope(parent, &styles);
        assert_eq!(scopes.source_is_current(child), original);
        assert_eq!(scopes.source_is_current(parent), original);
        drop(scope);
        assert_eq!(scopes.source_is_current(parent), original);
        assert_eq!(scopes.source_is_current(child), original);
        child
            .cells
            .iter()
            .position(|c| c.row == 6 && c.col == 1)
            .unwrap()
    };
    let cell = check(&core, true);
    let text = "추가 문장을 넣어 줄을 늘리는 시험입니다. ".repeat(4);
    core.insert_text_in_cell_by_path(0, 7, &[(0, 0, 8), (0, cell, 0)], 0, &text)
        .unwrap();
    check(&core, false);
}

#[test]
fn test_layout_table_basic() {
    use crate::model::control::Control;
    use crate::model::table::{Cell, Table};
    use crate::renderer::style_resolver::ResolvedBorderStyle;

    let engine = LayoutEngine::with_default_dpi();
    let layout = PageLayoutInfo::from_page_def_default(&a4_page_def(), &ColumnDef::default());

    // 2x2 표가 있는 문단 (각 셀에 border_fill_id=1 설정)
    let table = Table {
        row_count: 2,
        col_count: 2,
        row_sizes: vec![2, 2], // 행별 셀 수
        cells: vec![
            Cell {
                col: 0,
                row: 0,
                col_span: 1,
                row_span: 1,
                width: 3000,
                height: 1200,
                border_fill_id: 1,
                paragraphs: vec![Paragraph {
                    text: "A".to_string(),
                    ..Default::default()
                }],
                ..Default::default()
            },
            Cell {
                col: 1,
                row: 0,
                col_span: 1,
                row_span: 1,
                width: 3000,
                height: 1200,
                border_fill_id: 1,
                paragraphs: vec![Paragraph {
                    text: "B".to_string(),
                    ..Default::default()
                }],
                ..Default::default()
            },
            Cell {
                col: 0,
                row: 1,
                col_span: 1,
                row_span: 1,
                width: 3000,
                height: 1200,
                border_fill_id: 1,
                paragraphs: vec![Paragraph {
                    text: "C".to_string(),
                    ..Default::default()
                }],
                ..Default::default()
            },
            Cell {
                col: 1,
                row: 1,
                col_span: 1,
                row_span: 1,
                width: 3000,
                height: 1200,
                border_fill_id: 1,
                paragraphs: vec![Paragraph {
                    text: "D".to_string(),
                    ..Default::default()
                }],
                ..Default::default()
            },
        ],
        ..Default::default()
    };

    let paragraphs = vec![Paragraph {
        text: String::new(),
        controls: vec![Control::Table(Box::new(table))],
        line_segs: vec![LineSeg {
            line_height: 400,
            ..Default::default()
        }],
        ..Default::default()
    }];

    let composed: Vec<_> = paragraphs.iter().map(|p| compose_paragraph(p)).collect();
    // border_fill_id=1은 styles.border_styles[0]을 참조 (1-indexed)
    let styles = ResolvedStyleSet {
        section_tab_width_bits: Default::default(),
        page_number_char_style_id: None,
        style_char_shapes: Vec::new(),
        hwp3_variant: false,
        hft_ascii_halfwidth: false,
        border_styles: vec![ResolvedBorderStyle::default()],
        ..Default::default()
    };

    let page_content = PageContent {
        page_index: 0,
        page_number: 0,
        page_number_restarted: false,
        page_number_parity: None,
        section_index: 0,
        layout,
        column_contents: vec![ColumnContent {
            paragraph_origins: Default::default(),
            computed_paragraphs: Default::default(),
            column_index: 0,
            start_height: 0.0,
            endnote_flow: false,
            items: vec![
                PageItem::FullParagraph { para_index: 0 },
                PageItem::Table {
                    para_index: 0,
                    control_index: 0,
                },
            ],
            zone_layout: None,
            zone_y_offset: 0.0,
            wrap_around_paras: Vec::new(),
            used_height: 0.0,
            wrap_anchors: std::collections::HashMap::new(),
            overlay_continuations: Vec::new(),
            overlay_cuts: Vec::new(),
            inline_placements: Default::default(),
            inline_flow_plans: Default::default(),
            stored_paragraph_flow_ends: Default::default(),
            host_compositions: Default::default(),
            stored_column_top_spacings: Default::default(),
            paragraph_float_placements: Default::default(),
            float_pushed_line_spacings: Default::default(),
            page_band_flow_starts: Default::default(),
        }],
        active_header: None,
        active_footer: None,
        page_number_pos: None,
        page_hide: None,
        footnotes: Vec::new(),
        active_master_page: None,
        extra_master_pages: Vec::new(),
        ladder_band_tables: Vec::new(),
    };

    let tree = engine.build_render_tree(
        &page_content,
        &paragraphs,
        &paragraphs,
        &paragraphs,
        &composed,
        &styles,
        &FootnoteShape::default(),
        &[],
        None,
        &[],
        None,
        0,
        &[],
    );

    // Body > Column 내에 Table 노드가 있어야 함
    let body = tree
        .root
        .children
        .iter()
        .find(|n| matches!(n.node_type, RenderNodeType::Body { .. }))
        .unwrap();
    let col = &body.children[0];

    let table_node = col
        .children
        .iter()
        .find(|n| matches!(n.node_type, RenderNodeType::Table(_)))
        .expect("Table node should exist");

    // 4개 셀 + 엣지 기반 테두리 Line 노드들
    let cell_count = table_node
        .children
        .iter()
        .filter(|c| matches!(c.node_type, RenderNodeType::TableCell(_)))
        .count();
    assert_eq!(cell_count, 4);

    // 엣지 기반 테두리: 표 노드의 직접 자식으로 Line 노드가 있어야 함
    // 2x2 표: 수평 3줄 + 수직 3줄 = 6개 이상의 Line 노드
    // (기본 Solid 테두리이므로 이중선/삼중선이 아니면 각 엣지당 1개)
    let table_line_count = table_node
        .children
        .iter()
        .filter(|c| matches!(c.node_type, RenderNodeType::Line(_)))
        .count();
    assert!(
        table_line_count >= 6,
        "표에 6개 이상의 엣지 테두리가 있어야 함 (실제: {})",
        table_line_count
    );
}

#[test]
fn test_layout_table_cell_positions() {
    use crate::model::control::Control;
    use crate::model::table::{Cell, Table};

    let engine = LayoutEngine::with_default_dpi();
    let layout = PageLayoutInfo::from_page_def_default(&a4_page_def(), &ColumnDef::default());

    let table = Table {
        row_count: 2,
        col_count: 2,
        row_sizes: vec![2, 2], // 행별 셀 수
        cells: vec![
            Cell {
                col: 0,
                row: 0,
                col_span: 1,
                row_span: 1,
                width: 3600,
                height: 720,
                ..Default::default()
            },
            Cell {
                col: 1,
                row: 0,
                col_span: 1,
                row_span: 1,
                width: 3600,
                height: 720,
                ..Default::default()
            },
            Cell {
                col: 0,
                row: 1,
                col_span: 1,
                row_span: 1,
                width: 3600,
                height: 720,
                ..Default::default()
            },
            Cell {
                col: 1,
                row: 1,
                col_span: 1,
                row_span: 1,
                width: 3600,
                height: 720,
                ..Default::default()
            },
        ],
        ..Default::default()
    };

    let paragraphs = vec![Paragraph {
        text: String::new(),
        controls: vec![Control::Table(Box::new(table))],
        line_segs: vec![LineSeg {
            line_height: 400,
            ..Default::default()
        }],
        ..Default::default()
    }];

    let composed: Vec<_> = paragraphs.iter().map(|p| compose_paragraph(p)).collect();
    let styles = ResolvedStyleSet::default();

    let page_content = PageContent {
        page_index: 0,
        page_number: 0,
        page_number_restarted: false,
        page_number_parity: None,
        section_index: 0,
        layout,
        column_contents: vec![ColumnContent {
            paragraph_origins: Default::default(),
            computed_paragraphs: Default::default(),
            column_index: 0,
            start_height: 0.0,
            endnote_flow: false,
            items: vec![
                PageItem::FullParagraph { para_index: 0 },
                PageItem::Table {
                    para_index: 0,
                    control_index: 0,
                },
            ],
            zone_layout: None,
            zone_y_offset: 0.0,
            wrap_around_paras: Vec::new(),
            used_height: 0.0,
            wrap_anchors: std::collections::HashMap::new(),
            overlay_continuations: Vec::new(),
            overlay_cuts: Vec::new(),
            inline_placements: Default::default(),
            inline_flow_plans: Default::default(),
            stored_paragraph_flow_ends: Default::default(),
            host_compositions: Default::default(),
            stored_column_top_spacings: Default::default(),
            paragraph_float_placements: Default::default(),
            float_pushed_line_spacings: Default::default(),
            page_band_flow_starts: Default::default(),
        }],
        active_header: None,
        active_footer: None,
        page_number_pos: None,
        page_hide: None,
        footnotes: Vec::new(),
        active_master_page: None,
        extra_master_pages: Vec::new(),
        ladder_band_tables: Vec::new(),
    };

    let tree = engine.build_render_tree(
        &page_content,
        &paragraphs,
        &paragraphs,
        &paragraphs,
        &composed,
        &styles,
        &FootnoteShape::default(),
        &[],
        None,
        &[],
        None,
        0,
        &[],
    );

    let body = tree
        .root
        .children
        .iter()
        .find(|n| matches!(n.node_type, RenderNodeType::Body { .. }))
        .unwrap();
    let col = &body.children[0];
    let table_node = col
        .children
        .iter()
        .find(|n| matches!(n.node_type, RenderNodeType::Table(_)))
        .unwrap();

    // 셀 (1,0)의 x좌표는 셀 (0,0)의 x + width 이후
    let cell_00 = &table_node.children[0];
    let cell_10 = &table_node.children[1];
    let cell_01 = &table_node.children[2];

    // 3600 HWPUNIT @ 96dpi = 48.0 px
    let cell_width = 3600.0 * 96.0 / 7200.0;
    assert!((cell_10.bbox.x - cell_00.bbox.x - cell_width).abs() < 0.1);

    // 셀 (0,1)의 y좌표는 셀 (0,0)의 y + row_height 이후
    let row_height = 720.0 * 96.0 / 7200.0;
    assert!((cell_01.bbox.y - cell_00.bbox.y - row_height).abs() < 0.1);
}

#[test]
fn test_layout_rect_to_bbox() {
    let rect = LayoutRect {
        x: 10.0,
        y: 20.0,
        width: 100.0,
        height: 200.0,
    };
    let bbox = layout_rect_to_bbox(&rect);
    assert!((bbox.x - 10.0).abs() < 0.01);
    assert!((bbox.width - 100.0).abs() < 0.01);
}

#[test]
fn test_numbering_state_advance() {
    let mut state = NumberingState::default();

    // 첫 번째 수준 0 → counter[0] = 1
    let c = state.advance(0, 0, None, NumberingChain::SameList);
    assert_eq!(c[0], 1);

    // 수준 1 → counter[1] = 1
    let c = state.advance(0, 1, None, NumberingChain::SameList);
    assert_eq!(c[0], 1);
    assert_eq!(c[1], 1);

    // 수준 1 반복 → counter[1] = 2
    let c = state.advance(0, 1, None, NumberingChain::SameList);
    assert_eq!(c[1], 2);

    // 수준 0으로 복귀 → counter[0] = 2, counter[1] 리셋
    let c = state.advance(0, 0, None, NumberingChain::SameList);
    assert_eq!(c[0], 2);
    assert_eq!(c[1], 0);

    // 다른 numbering_id → 히스토리 없으면 리셋
    let c = state.advance(1, 0, None, NumberingChain::SameList);
    assert_eq!(c[0], 1);
}

#[test]
fn test_expand_numbering_format_digit() {
    let numbering = Numbering {
        raw_data: None,
        heads: [NumberingHead {
            number_format: 0,
            ..Default::default()
        }; 10],
        level_formats: [
            "^1.".to_string(),
            "^2.".to_string(),
            "^3)".to_string(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
        ],
        start_number: 0,
        level_start_numbers: [1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
        raw_para_heads: None,
    };
    let counters = [3, 2, 1, 0, 0, 0, 0, 0, 0, 0];
    let result = expand_numbering_format(
        "^1.",
        &counters,
        &numbering,
        &numbering.level_start_numbers,
        0,
    );
    assert_eq!(result, "3.");

    let result = expand_numbering_format(
        "^2.",
        &counters,
        &numbering,
        &numbering.level_start_numbers,
        1,
    );
    assert_eq!(result, "2.");

    let result = expand_numbering_format(
        "(^3)",
        &counters,
        &numbering,
        &numbering.level_start_numbers,
        2,
    );
    assert_eq!(result, "(1)");
}

#[test]
fn test_expand_numbering_format_hangul() {
    let mut heads = [NumberingHead::default(); 10];
    heads[1].number_format = 8; // HangulGaNaDa
    let numbering = Numbering {
        raw_data: None,
        heads,
        level_formats: [
            String::new(),
            "^2.".to_string(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
        ],
        start_number: 0,
        level_start_numbers: [1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
        raw_para_heads: None,
    };
    let counters = [1, 3, 0, 0, 0, 0, 0, 0, 0, 0];
    let result = expand_numbering_format(
        "^2.",
        &counters,
        &numbering,
        &numbering.level_start_numbers,
        1,
    );
    assert_eq!(result, "다.");
}

#[test]
fn test_expand_numbering_format_zero_start_number_does_not_underflow() {
    let numbering = Numbering {
        raw_data: None,
        heads: [NumberingHead {
            number_format: 0,
            ..Default::default()
        }; 10],
        level_formats: [
            "^1.".to_string(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
        ],
        start_number: 0,
        level_start_numbers: [0, 1, 1, 1, 1, 1, 1, 1, 1, 1],
        raw_para_heads: None,
    };
    let counters = [1, 0, 0, 0, 0, 0, 0, 0, 0, 0];

    let result = expand_numbering_format(
        "^1.",
        &counters,
        &numbering,
        &numbering.level_start_numbers,
        0,
    );

    assert_eq!(result, "1.");
}

#[test]
fn test_expand_numbering_format_level_path() {
    // ^n/^N: 레벨 경로 자동코드 (#2145). 재현 문서는 전 수준 "^N".
    let numbering = Numbering {
        raw_data: None,
        heads: [NumberingHead {
            number_format: 0,
            ..Default::default()
        }; 10],
        level_formats: [
            "^N".to_string(),
            "^N".to_string(),
            "^N".to_string(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
        ],
        start_number: 0,
        level_start_numbers: [1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
        raw_para_heads: None,
    };

    // level 0: "1.", 카운터 전진 후 "2."
    let counters = [1, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let result = expand_numbering_format(
        "^N",
        &counters,
        &numbering,
        &numbering.level_start_numbers,
        0,
    );
    assert_eq!(result, "1.");
    let counters = [2, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    let result = expand_numbering_format(
        "^N",
        &counters,
        &numbering,
        &numbering.level_start_numbers,
        0,
    );
    assert_eq!(result, "2.");

    // level 1: "1.1." → "1.4."
    let counters = [1, 1, 0, 0, 0, 0, 0, 0, 0, 0];
    let result = expand_numbering_format(
        "^N",
        &counters,
        &numbering,
        &numbering.level_start_numbers,
        1,
    );
    assert_eq!(result, "1.1.");
    let counters = [1, 4, 0, 0, 0, 0, 0, 0, 0, 0];
    let result = expand_numbering_format(
        "^N",
        &counters,
        &numbering,
        &numbering.level_start_numbers,
        1,
    );
    assert_eq!(result, "1.4.");

    // ^n: 후행 마침표 없음
    let counters = [2, 3, 0, 0, 0, 0, 0, 0, 0, 0];
    let result = expand_numbering_format(
        "^n",
        &counters,
        &numbering,
        &numbering.level_start_numbers,
        1,
    );
    assert_eq!(result, "2.3");

    // 접두·접미 문자 보존
    let result = expand_numbering_format(
        "[^n]",
        &counters,
        &numbering,
        &numbering.level_start_numbers,
        1,
    );
    assert_eq!(result, "[2.3]");

    // 상위 수준 카운터 0이면 시작번호로 폴백
    let counters = [0, 2, 0, 0, 0, 0, 0, 0, 0, 0];
    let result = expand_numbering_format(
        "^N",
        &counters,
        &numbering,
        &numbering.level_start_numbers,
        1,
    );
    assert_eq!(result, "1.2.");
}

#[test]
fn test_expand_numbering_format_level_path_mixed_format() {
    // 수준별 number_format 혼합: L1=Digit, L2=HangulGaNaDa → "1.가."
    let mut heads = [NumberingHead::default(); 10];
    heads[1].number_format = 8; // HangulGaNaDa
    let numbering = Numbering {
        raw_data: None,
        heads,
        level_formats: [
            "^N".to_string(),
            "^N".to_string(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
            String::new(),
        ],
        start_number: 0,
        level_start_numbers: [1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
        raw_para_heads: None,
    };
    let counters = [1, 1, 0, 0, 0, 0, 0, 0, 0, 0];
    let result = expand_numbering_format(
        "^N",
        &counters,
        &numbering,
        &numbering.level_start_numbers,
        1,
    );
    assert_eq!(result, "1.가.");
}

// =====================================================================
// NumberingState 카운터 재계산 테스트
// =====================================================================

#[test]
fn test_numbering_state_level_change_recalculation() {
    // 시나리오: 가, 나, 다 → 나를 한 단계 내리면 → 가, 1), 나
    let mut state = NumberingState::default();

    // 같은 numbering_id=1로 3개 문단 모두 level 0
    let c1 = state.advance(1, 0, None, NumberingChain::SameList); // "가"
    assert_eq!(c1[0], 1);

    let c2 = state.advance(1, 0, None, NumberingChain::SameList); // "나"
    assert_eq!(c2[0], 2);

    let c3 = state.advance(1, 0, None, NumberingChain::SameList); // "다"
    assert_eq!(c3[0], 3);

    // 이제 나를 level 1로 변경 후 처음부터 재계산
    state.reset();

    let c1 = state.advance(1, 0, None, NumberingChain::SameList); // "가" (level 0, counter[0]=1)
    assert_eq!(c1[0], 1);

    let c2 = state.advance(1, 1, None, NumberingChain::SameList); // level 1, counter[1]=1 → "1)"
    assert_eq!(c2[0], 1); // level 0 카운터 유지
    assert_eq!(c2[1], 1); // level 1 카운터 = 1

    let c3 = state.advance(1, 0, None, NumberingChain::SameList); // 다 → "나" (level 0, counter[0]=2)
    assert_eq!(c3[0], 2); // level 0 = 2, 즉 "나"
    assert_eq!(c3[1], 0); // 하위 수준 리셋
}

#[test]
fn test_numbering_state_promote_recalculation() {
    // 시나리오: 한 단계 올리기
    // 1), 2), 3) → 2)를 한 단계 올리면 → 1), 가, 1)
    let mut state = NumberingState::default();

    // 모두 level 1
    let c1 = state.advance(1, 1, None, NumberingChain::SameList);
    assert_eq!(c1[1], 1); // 1)

    let c2 = state.advance(1, 1, None, NumberingChain::SameList);
    assert_eq!(c2[1], 2); // 2)

    let c3 = state.advance(1, 1, None, NumberingChain::SameList);
    assert_eq!(c3[1], 3); // 3)

    // 2)를 level 0으로 올린 후 재계산
    state.reset();

    let c1 = state.advance(1, 1, None, NumberingChain::SameList);
    assert_eq!(c1[1], 1); // 1)

    let c2 = state.advance(1, 0, None, NumberingChain::SameList); // 한 단계 올림 → level 0
    assert_eq!(c2[0], 1); // "가"
    assert_eq!(c2[1], 0); // 하위 수준 리셋

    let c3 = state.advance(1, 1, None, NumberingChain::SameList);
    assert_eq!(c3[0], 1); // level 0 유지
    assert_eq!(c3[1], 1); // level 1 = 1 → "1)" (리셋되었으므로)
}

#[test]
fn test_numbering_state_different_numbering_id_resets() {
    use crate::model::paragraph::NumberingRestart;
    // para-head-num-2.hwp 패턴 재현:
    // id=3: 가(1), 나(2) → id=2: 가(1, 리셋) → id=3: 다(3, 복원) → id=4: 1(1) → id=4: 2(2)
    let mut state = NumberingState::default();

    // id=3: 가, 나
    let c1 = state.advance(3, 1, None, NumberingChain::SameList);
    assert_eq!(c1[1], 1); // "가"
    let c2 = state.advance(3, 1, None, NumberingChain::SameList);
    assert_eq!(c2[1], 2); // "나"

    // id=2: 새 번호 시작 (히스토리 없음 → 리셋)
    let c3 = state.advance(2, 1, None, NumberingChain::SameList);
    assert_eq!(c3[1], 1); // "가" (리셋)

    // id=3: 이전 번호 이어 (히스토리 복원 → 2에서 이어서 3)
    let c4 = state.advance(3, 1, None, NumberingChain::SameList);
    assert_eq!(c4[1], 3); // "다"

    // id=4: 새 번호 시작 (히스토리 없음 → 리셋)
    let c5 = state.advance(4, 1, None, NumberingChain::SameList);
    assert_eq!(c5[1], 1); // "1" (format이 다르지만 counter=1)

    // id=4: 앞 번호 이어
    let c6 = state.advance(4, 1, None, NumberingChain::SameList);
    assert_eq!(c6[1], 2); // "2"
}

#[test]
fn test_geometric_shapes_treated_as_fullwidth() {
    // Task #146: Geometric Shapes (U+25A0-U+25FF) 는 HWP 문서의 섹션 머리
    // 기호 (□ 1. / ■ 가. / ○ ㅇ 등) 로 널리 쓰이므로 전각(font_size) 폭
    // 으로 측정되어야 한다.
    let style = TextStyle {
        font_size: 20.0,
        ..Default::default()
    };
    for c in ['□', '■', '▲', '▼', '◆', '○', '●', '◇'] {
        let text = c.to_string();
        let positions = compute_char_positions(&text, &style);
        assert!(
            (positions[1] - 20.0).abs() < 0.01,
            "'{}' (U+{:04X}) expected full-width advance 20.0, got {}",
            c,
            c as u32,
            positions[1]
        );
    }
}

#[test]
fn test_square_bullet_with_space_preserves_layout() {
    // Task #146 회귀 방지: "□ 가" 제목 패턴에서 □ 가 반각으로 측정되면
    // 후속 글자 x 좌표가 em 단위만큼 좌측으로 붕괴한다.
    // 자간 -8% 는 text-align.hwp 제목 CharShape 와 동일.
    let style = TextStyle {
        font_size: 20.0,
        letter_spacing: -1.6, // -8% of 20
        ..Default::default()
    };
    let positions = compute_char_positions("□ 가", &style);
    assert_eq!(positions.len(), 4);
    // [#2279] 자간은 글자폭 비례 (통제 사다리 실측): 전각은 fs-비례와 동일,
    // 반각(공백)은 절반만 압축된다.
    // □: 전각(20) + 자간(20×-8%) = advance 18.4
    assert!(
        (positions[1] - 18.4).abs() < 0.01,
        "positions[1] expected 18.4, got {}",
        positions[1]
    );
    // 공백: [#7702] 한/글 장치 격자(ppem 375) — 반각 187.5 를 공백은 내려 187 단위,
    // 자간 187×-8% = -14.96 → -15 단위, 172 단위 × 4/75 = 9.1733 (min_clamp 5.0 미작동)
    assert!(
        (positions[2] - (18.4 + 172.0 * 4.0 / 75.0)).abs() < 0.01,
        "positions[2] expected 27.573, got {}",
        positions[2]
    );
    // 가: 전각(20) + 자간(-1.6) = advance 18.4
    assert!(
        (positions[3] - (18.4 + 172.0 * 4.0 / 75.0 + 18.4)).abs() < 0.01,
        "positions[3] expected 45.973, got {}",
        positions[3]
    );
}

#[test]
fn test_tac_leading_width_block_table_full_line() {
    // Task #146 v3: block 취급 TAC 표(너비 ≥ 90% seg_width)에서
    // composed.tac_controls 가 비어있을 때, 선행 텍스트는 line 0 전체로
    // 간주해 모든 run 폭을 합산해야 한다. text-align.hwp 문단 0.2 시나리오.
    use super::super::composer::{ComposedLine, ComposedParagraph, ComposedTextRun};
    use crate::renderer::style_resolver::{ResolvedCharStyle, ResolvedStyleSet};

    let line = ComposedLine {
        runs: vec![ComposedTextRun {
            text: "    ".to_string(),
            char_style_id: 0,
            lang_index: 0,
            ..Default::default()
        }],
        line_height: 400,
        baseline_distance: 320,
        segment_width: 48188,
        column_start: 0,
        line_spacing: 0,
        has_line_break: false,
        char_start: 0,
    };
    let composed = ComposedParagraph {
        lines: vec![line],
        para_style_id: 0,
        inline_controls: Vec::new(),
        numbering_text: None,
        tac_controls: Vec::new(), // block 취급이라 비어있음
        footnote_positions: Vec::new(),
        tab_extended: Vec::new(),
        is_caption: false,
        horizontal_shaping: None,
        frame_geometry: None,
    };
    let styles = ResolvedStyleSet {
        section_tab_width_bits: Default::default(),
        page_number_char_style_id: None,
        style_char_shapes: Vec::new(),
        hwp3_variant: false,
        hft_ascii_halfwidth: false,
        char_styles: vec![ResolvedCharStyle {
            font_size: 20.0,
            letter_spacing: -1.6,
            ..Default::default()
        }],
        ..Default::default()
    };
    let width = super::compute_tac_leading_width(&composed, 0, &styles, None, None);
    // [#2279] 자간 글자폭 비례: 4 spaces × (10 base + 10×-8% = 9.2) = 36.8
    // (min_clamp 5.0 미작동)
    assert!((width - 36.8).abs() < 0.5, "expected ~36.8, got {}", width);
}

#[test]
fn test_is_heavy_display_face_matches_known_heavy_faces() {
    // Task #146 v4: HY헤드라인M 등 heavy display face 는 CharShape.bold=false
    // 여도 본래 heavy 이므로 SVG 에서 font-weight="bold" 강제 대상이어야 한다.
    //
    // Task #574: HY견명조 는 한컴 일반 두께 명조 — heavy 가 아님. 제거.
    // HY견명조B 는 명시 Bold variant — 보존.
    use crate::renderer::style_resolver::is_heavy_display_face;
    for face in [
        "HY헤드라인M",
        "HYHeadLine M",
        "HYHeadLine Medium",
        "HY견고딕",
        "HY견명조B",
        "HY그래픽",
        "HY그래픽M",
    ] {
        assert!(is_heavy_display_face(face), "{} should be heavy", face);
    }
    // 일반 face 는 false (HY견명조 는 Task #574 에서 heavy 제거)
    for face in [
        "Malgun Gothic",
        "맑은 고딕",
        "함초롬바탕",
        "함초롬돋움",
        "바탕",
        "돋움",
        "HY신명조",
        "HY중고딕",
        "HY견명조",
    ] {
        assert!(!is_heavy_display_face(face), "{} should NOT be heavy", face);
    }
}

#[test]
fn test_is_heavy_display_face_with_family_chain() {
    // font-family 체인에서 primary face(첫 항목) 기준 판정.
    use crate::renderer::style_resolver::is_heavy_display_face;
    assert!(is_heavy_display_face(
        "HY헤드라인M,'Malgun Gothic',sans-serif"
    ));
    assert!(is_heavy_display_face("HY견고딕, 돋움"));
    // 따옴표 포함
    assert!(is_heavy_display_face("'HY헤드라인M',Malgun Gothic"));
    assert!(is_heavy_display_face("\"HY그래픽\",바탕"));
    // primary 가 heavy 가 아니면 false (HY헤드라인M 이 두번째여도 false)
    assert!(!is_heavy_display_face("Malgun Gothic,HY헤드라인M"));
}

#[test]
fn test_tac_leading_width_inline_table_partial() {
    // inline 취급 TAC 표: tac_controls 에 위치 기록. 해당 위치까지만 합산.
    use super::super::composer::{ComposedLine, ComposedParagraph, ComposedTextRun};
    use crate::renderer::style_resolver::{ResolvedCharStyle, ResolvedStyleSet};

    let line = ComposedLine {
        runs: vec![ComposedTextRun {
            text: "ab가나".to_string(),
            char_style_id: 0,
            lang_index: 0,
            ..Default::default()
        }],
        line_height: 400,
        baseline_distance: 320,
        segment_width: 48188,
        column_start: 0,
        line_spacing: 0,
        has_line_break: false,
        char_start: 0,
    };
    let composed = ComposedParagraph {
        lines: vec![line],
        para_style_id: 0,
        inline_controls: Vec::new(),
        numbering_text: None,
        tac_controls: vec![(2, 1000, 0)], // pos=2 (ab 뒤), control_index=0
        footnote_positions: Vec::new(),
        tab_extended: Vec::new(),
        is_caption: false,
        horizontal_shaping: None,
        frame_geometry: None,
    };
    let styles = ResolvedStyleSet {
        section_tab_width_bits: Default::default(),
        page_number_char_style_id: None,
        style_char_shapes: Vec::new(),
        hwp3_variant: false,
        hft_ascii_halfwidth: false,
        char_styles: vec![ResolvedCharStyle {
            font_size: 20.0,
            ..Default::default()
        }],
        ..Default::default()
    };
    let width = super::compute_tac_leading_width(&composed, 0, &styles, None, None);
    // "ab" 2 chars, 반각 × font_size/2 = 20*0.5*2 = 20
    assert!((width - 20.0).abs() < 0.5, "expected ~20.0, got {}", width);
}

// ────────────────────────────────────────────────────────────
// Task #290: resolve_last_tab_pending — cross-run 탭 감지 헬퍼
// ────────────────────────────────────────────────────────────

/// ext[2] 생성 편의: high=tab_type_enum+1, low=fill_type
fn mk_ext(width_hu: u16, tab_kind_hi: u8, fill_lo: u8) -> [u16; 7] {
    let tab_type = ((tab_kind_hi as u16) << 8) | (fill_lo as u16);
    [width_hu, 0, tab_type, 0, 0, 0, 9]
}

fn mk_text_style() -> TextStyle {
    TextStyle {
        font_size: 12.0,
        font_family: String::new(),
        line_x_offset: 0.0,
        ..Default::default()
    }
}

#[test]
fn task290_inline_left_returns_none() {
    // inline 이 LEFT (ext[2] high=1) 이면 pending 없음 — 본 수정의 핵심
    let ext = vec![mk_ext(100, 1, 0)]; // LEFT, fill=none
    let ts = mk_text_style();
    let tab_stops = vec![TabStop {
        position: 22.0,
        tab_type: 0,
        fill_type: 0,
    }];
    let result = super::paragraph_layout::resolve_last_tab_pending(
        "abc\t", 0, &ext, &ts, &tab_stops, 48.0, true, 420.0,
    );
    assert_eq!(result, None, "LEFT inline 은 pending 없음");
    {
        use super::paragraph_layout::{resolve_last_tab_pending, PendingTab};
        let style = TextStyle {
            font_size: 16.0,
            line_x_offset: 20.0,
            ..Default::default()
        };
        let stops = [TabStop {
            position: 300.0,
            tab_type: 1,
            fill_type: 3,
        }];
        for fill in [0, 3] {
            let extensions = [mk_ext(7500, 2, fill)];
            let pending =
                resolve_last_tab_pending("\t", 0, &extensions, &style, &stops, 48.0, false, 420.0)
                    .unwrap();
            assert_eq!(
                pending,
                PendingTab::StoredStart {
                    position: 120.0,
                    fill_type: fill
                }
            );
            // 독립 한컴 저장/Print 대조: fwSpace는 저장 탭 뒤에서 1/4em을 전진한다.
            let carried = pending.carry_over_blank("\u{2007}", &style);
            assert_eq!(
                carried,
                PendingTab::StoredStart {
                    position: 124.0,
                    fill_type: fill
                }
            );
            let same_run = resolve_last_tab_pending(
                "\t\u{2007}",
                0,
                &extensions,
                &style,
                &stops,
                48.0,
                false,
                420.0,
            );
            assert_eq!(
                same_run,
                Some(carried),
                "공백의 런 분리와 무관하게 전진 유지"
            );
            for aligned in [
                PendingTab::Right {
                    position: 300.0,
                    tab_start: 0.0,
                    fill_type: fill,
                },
                PendingTab::Center {
                    position: 300.0,
                    tab_start: 0.0,
                    fill_type: fill,
                },
            ] {
                assert_eq!(aligned.carry_over_blank("\u{2007}", &style), aligned);
            }
        }
    }
}

#[test]
fn task290_inline_right_preserves_stored_advance_with_auto_tab() {
    // 같은 저장 탭 계약의 조각별 순서와 동적 정지도 함께 확인한다.
    source_fragment_tab_record_order_preserves_stored_advance();
    source_fragment_tab_record_boundaries_preserve_dynamic_stop();
    // 유효한 저장 줄의 전진은 자동 우측 속성과 별개다. 재조판은 생산자가 제거한다.
    let ext = vec![mk_ext(200, 2, 3)]; // RIGHT, fill=dot
    let ts = mk_text_style();
    let tab_stops = vec![TabStop {
        position: 300.0,
        tab_type: 1,
        fill_type: 3,
    }];
    let result = super::paragraph_layout::resolve_last_tab_pending(
        "\t", 0, &ext, &ts, &tab_stops, 48.0, true, 420.0,
    );
    assert_eq!(
        result,
        Some(super::paragraph_layout::PendingTab::StoredStart {
            position: 200.0 * 96.0 / 7200.0,
            fill_type: 3
        }),
        "RIGHT inline → 원본 전진 유지, 자동 속성으로 TabDef 정지를 재적용하지 않음"
    );
    {
        use super::paragraph_layout::{resolve_last_tab_pending, PendingTab};
        let style = TextStyle {
            line_x_offset: 20.0,
            ..Default::default()
        };
        let extensions = [[0, 1, 0x0203, 0, 0, 0, 9]];
        let stops = [TabStop {
            position: 300.0,
            tab_type: 1,
            fill_type: 3,
        }];
        let pending =
            resolve_last_tab_pending("\t", 0, &extensions, &style, &stops, 48.0, false, 420.0)
                .unwrap();
        assert_eq!(
            pending,
            PendingTab::StoredStart {
                position: 20.0 + 65536.0 * 96.0 / 7200.0,
                fill_type: 3
            }
        );
    }
}

#[test]
fn task290_inline_center_uses_tabdef() {
    // inline 이 CENTER (ext[2] high=3) 면 TabDef 기반 위치
    let ext = vec![mk_ext(150, 3, 0)]; // CENTER
    let ts = mk_text_style();
    let tab_stops = vec![TabStop {
        position: 200.0,
        tab_type: 2,
        fill_type: 0,
    }];
    let result = super::paragraph_layout::resolve_last_tab_pending(
        "abc\t", 0, &ext, &ts, &tab_stops, 48.0, false, 420.0,
    );
    assert_eq!(
        result,
        Some(super::paragraph_layout::PendingTab::Center {
            position: 200.0,
            tab_start: estimate_text_width("abc", &ts),
            fill_type: 0
        }),
        "CENTER inline → TabDef 기반 위치, fill 없음"
    );
}

#[test]
fn task290_no_inline_fallback_to_tabdef() {
    // inline_tabs 가 비었으면 TabDef 폴백 — 기존 동작 유지
    let ext: Vec<[u16; 7]> = vec![];
    let ts = mk_text_style();
    let tab_stops = vec![TabStop {
        position: 250.0,
        tab_type: 1,
        fill_type: 0,
    }];
    let result = super::paragraph_layout::resolve_last_tab_pending(
        "abc\t", 0, &ext, &ts, &tab_stops, 48.0, false, 420.0,
    );
    assert_eq!(
        result,
        Some(super::paragraph_layout::PendingTab::Right {
            position: 250.0,
            tab_start: estimate_text_width("abc", &ts),
            fill_type: 0
        }),
        "inline 없음 → TabDef RIGHT stop 사용, fill 없음"
    );
    {
        use super::paragraph_layout::{resolve_last_tab_pending, PendingTab};
        let style = TextStyle::default();
        let stops = [TabStop {
            position: 300.0,
            tab_type: 1,
            fill_type: 3,
        }];
        let zero_advance = [mk_ext(0, 2, 3)];
        let placeholder = [[0, 0, 0, 0, 0, 0, 9]];
        for (extensions, auto_right) in [
            (&zero_advance[..], true),
            (&placeholder[..], false),
            (&[][..], false),
        ] {
            let pending = resolve_last_tab_pending(
                "\t", 0, extensions, &style, &stops, 48.0, auto_right, 420.0,
            )
            .unwrap();
            assert_eq!(
                pending,
                PendingTab::Right {
                    position: 300.0,
                    tab_start: 0.0,
                    fill_type: 3
                }
            );
        }
    }
}

#[test]
fn task290_no_inline_auto_tab_right_fallthrough() {
    // inline 없음 + TabDef stop 소진 + auto_tab_right=true → 우측 끝 RIGHT (기존 동작 유지)
    let ext: Vec<[u16; 7]> = vec![];
    let ts = mk_text_style();
    let tab_stops = vec![TabStop {
        position: 10.0,
        tab_type: 0,
        fill_type: 0,
    }]; // 이미 지나친 stop
    let result = super::paragraph_layout::resolve_last_tab_pending(
        "abcdef\t", 0, &ext, &ts, &tab_stops, 48.0, true, 420.0,
    );
    assert!(result.is_some(), "auto_tab_right 폴스루 → Some");
    assert_eq!(
        result.unwrap(),
        super::paragraph_layout::PendingTab::Right {
            position: 420.0,
            tab_start: estimate_text_width("abcdef", &ts),
            fill_type: 0
        }
    );
}

// [Task #296] inline_tab_type 헬퍼 단위 테스트
// HWP tab_extended 의 ext[2] 포맷: high byte = 탭 종류 enum+1, low byte = fill_type

#[test]
fn task296_inline_tab_type_left() {
    // ext[2] = 0x0100 (256) → high=1 = LEFT (exam_math #18 실측 케이스)
    let ext = [132u16, 0, 0x0100, 0, 0, 0, 9];
    assert_eq!(super::text_measurement::inline_tab_type(&ext), 1);
}

#[test]
fn task296_inline_tab_type_right() {
    // ext[2] = 0x0203 (515) → high=2 = RIGHT, low=3 = fill=dot
    //         (hwp-3.0-HWPML 저작권\t1 실측 케이스, PR #292 트러블슈팅 기록)
    let ext = [200u16, 0, 0x0203, 0, 0, 0, 9];
    assert_eq!(super::text_measurement::inline_tab_type(&ext), 2);
}

#[test]
fn task296_inline_tab_type_center() {
    // ext[2] = 0x0300 → high=3 = CENTER
    let ext = [150u16, 0, 0x0300, 0, 0, 0, 9];
    assert_eq!(super::text_measurement::inline_tab_type(&ext), 3);
}

#[test]
fn task296_inline_tab_type_decimal() {
    // ext[2] = 0x0400 → high=4 = DECIMAL
    let ext = [100u16, 0, 0x0400, 0, 0, 0, 9];
    assert_eq!(super::text_measurement::inline_tab_type(&ext), 4);
}

/// [#4334 stableIndex 서수화] `paper_node_sort_key`가 더 이상 `node.id`(next_id 카운터)
/// 를 참조하지 않음을 고정한다. **폐기된 이전 pin**(2026-08-09 이전 커밋)은 정확히
/// 반대를 검증했다 — layer 없는(inline) 노드는 `(plane=2, z=0, stable=node.id)` 폴백,
/// layer 있는(task1197) 노드는 `object_stable_index(para,ctrl)` 패킹 — 두 갈래가
/// 서로 다른 수 공간(para_index=1 layered 노드가 벌써 65536, 카운터인 inline 은
/// 보통 수십~수백)이라 하나의 수로 비교할 수 없었다. 이제 둘 다
/// `doc_path_for_node`(render_tree.rs, #4334)가 유도하는 같은 `DocPath` 좌표계를
/// 쓴다 — `RenderLayerInfo.stable_index` 는 더 이상 세 번째 정렬키가 아니다.
#[test]
fn issue_4334_paper_node_sort_key_no_longer_depends_on_node_id() {
    use crate::renderer::render_tree::ImageNode;

    fn image_at(id: u32, para: usize, control: usize) -> RenderNode {
        let mut image = ImageNode::new(0, None);
        image.section_index = Some(0);
        image.para_index = Some(para);
        image.control_index = Some(control);
        RenderNode::new(
            id,
            RenderNodeType::Image(image),
            BoundingBox::new(0.0, 0.0, 1.0, 1.0),
        )
    }

    // 같은 문서 위치(para=3, control=1), 다른 node.id(5 vs 999) → 같은 정렬키.
    // 카운터 기반이었다면 달랐을 것 — #4334 목표(node.id 로부터 독립)의 직접 증거.
    assert_eq!(
        LayoutEngine::paper_node_sort_key(&image_at(5, 3, 1)),
        LayoutEngine::paper_node_sort_key(&image_at(999, 3, 1)),
        "node.id 가 달라도 문서 위치(para,control)가 같으면 정렬키가 같아야 한다"
    );

    // node.id 는 "이르지만"(1) 문서 위치는 더 늦은(para=5) 노드가, node.id 는
    // "늦지만"(9000) 문서 위치는 더 이른(para=1) 노드보다 위(뒤)여야 한다 — 카운터
    // 순서였다면 반대로 나왔을 상황.
    let later_para_low_id = image_at(1, 5, 0);
    let earlier_para_high_id = image_at(9000, 1, 0);
    assert!(
        LayoutEngine::paper_node_sort_key(&later_para_low_id)
            > LayoutEngine::paper_node_sort_key(&earlier_para_high_id),
        "정렬은 node.id 가 아니라 문서 위치(para)를 따라야 한다"
    );

    // layer=Some(레이어 있음, task1197 케이스)과 layer=None(인라인)이 이제 같은
    // 좌표계를 공유한다 — `RenderLayerInfo.stable_index`(예전엔 65536 같은 패킹값)를
    // 더 이상 세 번째 원소로 읽지 않으므로, 그 값을 아무리 크게 채워도 무시된다.
    let mut layered_para1 = image_at(50, 1, 0);
    layered_para1.set_layer(RenderLayerInfo::new(None, 0, 999_999));
    let inline_para300 = image_at(1, 300, 0);
    assert!(
        LayoutEngine::paper_node_sort_key(&inline_para300)
            > LayoutEngine::paper_node_sort_key(&layered_para1),
        "para_index=300 인라인이 para_index=1 layered 보다 위여야 한다 — 예전엔 \
         layered 의 패킹된 stable_index 가 자릿수만으로 항상 이겼다(#4334 결함)"
    );

    // 문서 위치를 유도할 수 없는 노드(#4334 stage3 실측 잔여 — 대부분 구조 노드나
    // 아직 doc_path_for_node 가 다루지 않는 타입) → 빈 경로로 결정적으로 폴백한다.
    // node.id 를 전혀 참조하지 않으므로 서로 다른 id 라도 완전히 동일한 정렬키다.
    fn positionless(id: u32) -> RenderNode {
        RenderNode::new(
            id,
            RenderNodeType::Column(0),
            BoundingBox::new(0.0, 0.0, 1.0, 1.0),
        )
    }
    assert_eq!(
        LayoutEngine::paper_node_sort_key(&positionless(5)).2,
        Vec::<u32>::new(),
        "문서 위치를 못 만드는 노드는 빈 DocPath 로 폴백한다(node.id 아님)"
    );
    assert_eq!(
        LayoutEngine::paper_node_sort_key(&positionless(5)),
        LayoutEngine::paper_node_sort_key(&positionless(999)),
        "빈 경로 폴백은 node.id 값과 무관하게 항상 동일해야 한다"
    );
}

/// [#4334 갱신] 세 번째 정렬키가 `RenderLayerInfo.stable_index`(패킹된 u32) 에서
/// `doc_path_for_node`(문서 위치 — 이 테스트에서는 `GroupNode` 의 section/para/control)
/// 로 바뀌었다. 원래 이 테스트는 `RenderNodeType::Column` 을 자리표시자로 썼는데,
/// Column 은 out-of-flow 개체로 실제 존재하지 않고(`paper_images` 에 절대 들어가지
/// 않는 순수 레이아웃 구조 노드) `doc_path_for_node` 도 다루지 않으므로 이제 항상
/// 빈 경로를 반환해 정렬이 깨진다 — 실제로 `paper_images` 에 들어가는 타입(Group)
/// 으로 바꾸고, 원래 stable_index 값(0,2,3,0,1)과 같은 상대 순서가 나오도록
/// control_index 를 그대로 재사용한다. 정렬 결과(BehindText → flow → InFrontOfText,
/// 각 안에서 z_order/문서위치 오름차순)는 바뀌지 않는다 — 정렬 알고리즘이 아니라
/// 세 번째 키의 유도 방식만 바뀌었다는 근거.
#[test]
fn task1197_paper_nodes_sort_by_plane_z_order_and_stable_index() {
    use crate::renderer::render_tree::GroupNode;

    fn node(id: u32, text_wrap: TextWrap, z_order: i32, control_index: usize) -> RenderNode {
        RenderNode::new(
            id,
            RenderNodeType::Group(GroupNode {
                paint_transform: None,
                section_index: Some(0),
                para_index: Some(0),
                control_index: Some(control_index),
                cell_context: None,
            }),
            BoundingBox::new(0.0, 0.0, 1.0, 1.0),
        )
        .with_layer(RenderLayerInfo::new(
            Some(text_wrap),
            z_order,
            control_index as u32,
        ))
    }

    let mut nodes = vec![
        node(1, TextWrap::InFrontOfText, 0, 0),
        node(2, TextWrap::BehindText, 11, 2),
        node(3, TextWrap::BehindText, 1, 3),
        node(4, TextWrap::TopAndBottom, 0, 0),
        node(5, TextWrap::BehindText, 11, 1),
    ];

    LayoutEngine::sort_paper_render_nodes(&mut nodes);

    let order: Vec<u32> = nodes.iter().map(|node| node.id).collect();
    assert_eq!(
        order,
        vec![3, 5, 2, 4, 1],
        "BehindText는 z-order/stable 순서로 먼저, flow, InFrontOfText 순으로 정렬"
    );
}

#[test]
fn master_page_controls_sort_by_render_layer_z_order() {
    fn rect_control(z_order: i32, horizontal_offset: u32) -> Control {
        Control::Shape(Box::new(ShapeObject::Rectangle(RectangleShape {
            common: CommonObjAttr {
                width: 10_000,
                height: 10_000,
                horizontal_offset,
                z_order,
                text_wrap: TextWrap::InFrontOfText,
                horz_rel_to: HorzRelTo::Paper,
                vert_rel_to: VertRelTo::Paper,
                ..Default::default()
            },
            ..Default::default()
        })))
    }

    let engine = LayoutEngine::with_default_dpi();
    let layout = PageLayoutInfo::from_page_def_default(&a4_page_def(), &ColumnDef::default());
    let mut tree = PageRenderTree::new(0, layout.page_width, layout.page_height);
    let master_page = MasterPage {
        paragraphs: vec![Paragraph {
            controls: vec![
                rect_control(20, 0),
                rect_control(10, 20_000),
                rect_control(20, 40_000),
            ],
            ..Default::default()
        }],
        text_width: 10_000,
        text_height: 10_000,
        ..Default::default()
    };

    engine.build_master_page_into(
        &mut tree,
        Some(&master_page),
        &layout,
        &[],
        &ResolvedStyleSet::default(),
        &[],
        0,
        1,
    );

    let master_node = tree
        .root
        .children
        .iter()
        .find(|node| matches!(node.node_type, RenderNodeType::MasterPage))
        .expect("master page node should be rendered");
    let z_order: Vec<i32> = master_node
        .children
        .iter()
        .filter_map(|node| match node.node_type {
            RenderNodeType::Rectangle(_) => node.layer.map(|layer| layer.z_order),
            _ => None,
        })
        .collect();

    assert_eq!(
        z_order,
        vec![10, 20, 20],
        "master-page children should replay Hancom object order, not raw control order"
    );
}

fn first_master_child_layer<F>(tree: &PageRenderTree, predicate: F) -> RenderLayerInfo
where
    F: Fn(&RenderNodeType) -> bool + Copy,
{
    fn find<F>(node: &RenderNode, predicate: F) -> Option<RenderLayerInfo>
    where
        F: Fn(&RenderNodeType) -> bool + Copy,
    {
        if predicate(&node.node_type) {
            return node.layer;
        }
        node.children
            .iter()
            .find_map(|child| find(child, predicate))
    }

    let master = tree
        .root
        .children
        .iter()
        .find(|node| matches!(node.node_type, RenderNodeType::MasterPage))
        .expect("master page node should be rendered");
    find(master, predicate).expect("matching master-page child should carry a layer")
}

fn master_rect_control(width: u32, height: u32) -> Control {
    Control::Shape(Box::new(ShapeObject::Rectangle(RectangleShape {
        common: CommonObjAttr {
            width,
            height,
            text_wrap: TextWrap::InFrontOfText,
            horz_rel_to: HorzRelTo::Paper,
            vert_rel_to: VertRelTo::Paper,
            horz_align: HorzAlign::Left,
            vert_align: VertAlign::Top,
            ..Default::default()
        },
        ..Default::default()
    })))
}

#[test]
fn master_page_paper_sized_background_replays_behind_body_text() {
    let page = a4_page_def();
    let tree = render_tree_with_master_page_control(master_rect_control(page.width, page.height));
    let layer = first_master_child_layer(&tree, |node_type| {
        matches!(node_type, RenderNodeType::Rectangle(_))
    });

    assert_eq!(layer.text_wrap, Some(TextWrap::BehindText));
}

#[test]
fn master_page_smaller_front_control_stays_in_front_of_body_text() {
    let page = a4_page_def();
    let tree =
        render_tree_with_master_page_control(master_rect_control(page.width / 2, page.height / 2));
    let layer = first_master_child_layer(&tree, |node_type| {
        matches!(node_type, RenderNodeType::Rectangle(_))
    });

    assert_eq!(layer.text_wrap, Some(TextWrap::InFrontOfText));
}

fn first_master_child_bbox<F>(tree: &PageRenderTree, predicate: F) -> BoundingBox
where
    F: Fn(&RenderNodeType) -> bool + Copy,
{
    fn find<F>(node: &RenderNode, predicate: F) -> Option<BoundingBox>
    where
        F: Fn(&RenderNodeType) -> bool + Copy,
    {
        if predicate(&node.node_type) {
            return Some(node.bbox);
        }
        node.children
            .iter()
            .find_map(|child| find(child, predicate))
    }

    let master = tree
        .root
        .children
        .iter()
        .find(|node| matches!(node.node_type, RenderNodeType::MasterPage))
        .expect("master page node should be rendered");
    find(master, predicate).expect("matching master-page child should be rendered")
}

fn render_tree_with_master_page_control(control: Control) -> PageRenderTree {
    let engine = LayoutEngine::with_default_dpi();
    let layout = PageLayoutInfo::from_page_def_default(&a4_page_def(), &ColumnDef::default());
    let mut tree = PageRenderTree::new(0, layout.page_width, layout.page_height);
    let master_page = MasterPage {
        paragraphs: vec![Paragraph {
            controls: vec![control],
            ..Default::default()
        }],
        text_width: 10_000,
        text_height: 10_000,
        ..Default::default()
    };

    engine.build_master_page_into(
        &mut tree,
        Some(&master_page),
        &layout,
        &[],
        &ResolvedStyleSet::default(),
        &[],
        0,
        1,
    );
    tree
}

#[test]
fn master_page_paper_relative_shape_uses_page_origin() {
    let tree = render_tree_with_master_page_control(Control::Shape(Box::new(
        ShapeObject::Rectangle(RectangleShape {
            common: CommonObjAttr {
                width: 7_500,
                height: 3_000,
                horizontal_offset: 1_500,
                vertical_offset: 2_250,
                horz_rel_to: HorzRelTo::Paper,
                vert_rel_to: VertRelTo::Paper,
                text_wrap: TextWrap::InFrontOfText,
                ..Default::default()
            },
            ..Default::default()
        }),
    )));

    let bbox = first_master_child_bbox(&tree, |node_type| {
        matches!(node_type, RenderNodeType::Rectangle(_))
    });
    assert!((bbox.x - hwpunit_to_px(1_500, DEFAULT_DPI)).abs() < 0.01);
    assert!((bbox.y - hwpunit_to_px(2_250, DEFAULT_DPI)).abs() < 0.01);
}

#[test]
fn master_page_paper_relative_picture_uses_page_origin() {
    let tree = render_tree_with_master_page_control(Control::Picture(Box::new(
        crate::model::image::Picture {
            common: CommonObjAttr {
                width: 7_500,
                height: 3_000,
                horizontal_offset: 1_500,
                vertical_offset: 2_250,
                horz_rel_to: HorzRelTo::Paper,
                vert_rel_to: VertRelTo::Paper,
                text_wrap: TextWrap::InFrontOfText,
                ..Default::default()
            },
            ..Default::default()
        },
    )));

    let bbox = first_master_child_bbox(&tree, |node_type| {
        // [Task #2225] 데이터 없는 픽스처 그림은 MissingPicture placeholder 로
        // 방출된다 — 위치 검증 프로브이므로 두 형태 모두 수용 (bbox 동일).
        matches!(
            node_type,
            RenderNodeType::Image(_) | RenderNodeType::Placeholder(_)
        )
    });
    assert!((bbox.x - hwpunit_to_px(1_500, DEFAULT_DPI)).abs() < 0.01);
    assert!((bbox.y - hwpunit_to_px(2_250, DEFAULT_DPI)).abs() < 0.01);
}

fn first_header_child_bbox<F>(tree: &PageRenderTree, predicate: F) -> BoundingBox
where
    F: Fn(&RenderNodeType) -> bool + Copy,
{
    fn find<F>(node: &RenderNode, predicate: F) -> Option<BoundingBox>
    where
        F: Fn(&RenderNodeType) -> bool + Copy,
    {
        if predicate(&node.node_type) {
            return Some(node.bbox);
        }
        node.children
            .iter()
            .find_map(|child| find(child, predicate))
    }

    let header = tree
        .root
        .children
        .iter()
        .find(|node| matches!(node.node_type, RenderNodeType::Header))
        .expect("header node should be rendered");
    find(header, predicate).expect("matching header child should be rendered")
}

fn render_tree_with_header_control(control: Control) -> PageRenderTree {
    use crate::model::header_footer::Header;
    use crate::renderer::pagination::HeaderFooterRef;

    let engine = LayoutEngine::with_default_dpi();
    let layout = PageLayoutInfo::from_page_def_default(&a4_page_def(), &ColumnDef::default());
    let paragraphs = vec![Paragraph {
        controls: vec![Control::Header(Box::new(Header {
            paragraphs: vec![Paragraph {
                controls: vec![control],
                ..Default::default()
            }],
            ..Default::default()
        }))],
        ..Default::default()
    }];
    let page_content = PageContent {
        page_index: 0,
        page_number: 1,
        page_number_restarted: false,
        page_number_parity: None,
        section_index: 0,
        layout,
        column_contents: Vec::new(),
        active_header: Some(HeaderFooterRef {
            para_index: 0,
            control_index: 0,
            source_section_index: 0,
            table_path: Vec::new(),
        }),
        active_footer: None,
        page_number_pos: None,
        page_hide: None,
        footnotes: Vec::new(),
        active_master_page: None,
        extra_master_pages: Vec::new(),
        ladder_band_tables: Vec::new(),
    };
    engine.build_render_tree(
        &page_content,
        &paragraphs,
        &paragraphs,
        &paragraphs,
        &[],
        &ResolvedStyleSet::default(),
        &FootnoteShape::default(),
        &[],
        None,
        &[],
        None,
        0,
        &[],
    )
}

/// [#6608] 머리말 안 용지 기준 그림은 물리 용지가 아니라 **머리말 틀 원점**에서
/// 오프셋을 잰다. PR #1682 는 바탕쪽의 용지 원점 규칙을 머리말에도 유추해
/// 이 테스트를 용지 원점으로 적었지만, 실문서 `pic-in-head-02.hwp` 를 한/글 2020·2022
/// PDF 와 대조하면 머리말 그림(`PAPER`, 오프셋 (245, 1066)HU)이 틀 원점
/// (왼쪽 여백, 위 여백) + 오프셋 = (78.68, 51.94)px 에 있다 — 6쪽 전부.
#[test]
fn header_paper_relative_picture_uses_header_frame_origin() {
    let tree =
        render_tree_with_header_control(Control::Picture(Box::new(crate::model::image::Picture {
            common: CommonObjAttr {
                width: 7_500,
                height: 3_000,
                horizontal_offset: 1_500,
                vertical_offset: 2_250,
                horz_rel_to: HorzRelTo::Paper,
                vert_rel_to: VertRelTo::Paper,
                text_wrap: TextWrap::InFrontOfText,
                ..Default::default()
            },
            ..Default::default()
        })));

    let bbox = first_header_child_bbox(&tree, |node_type| {
        // [Task #2225] 데이터 없는 픽스처 그림은 MissingPicture placeholder 로
        // 방출된다 — 위치 검증 프로브이므로 두 형태 모두 수용 (bbox 동일).
        matches!(
            node_type,
            RenderNodeType::Image(_) | RenderNodeType::Placeholder(_)
        )
    });
    let header_area =
        PageLayoutInfo::from_page_def_default(&a4_page_def(), &ColumnDef::default()).header_area;
    assert!(
        header_area.x > 0.0 && header_area.y > 0.0,
        "픽스처 머리말 틀은 용지 원점과 달라야 한다"
    );
    assert!((bbox.x - (header_area.x + hwpunit_to_px(1_500, DEFAULT_DPI))).abs() < 0.01);
    assert!((bbox.y - (header_area.y + hwpunit_to_px(2_250, DEFAULT_DPI))).abs() < 0.01);
}

// 쪽 배경의 첫 쪽 제한은 PageDef의 채우기 플래그에 따라
// 이미지와 색 채우기에 함께 적용된다.

/// 이미지 채우기 + 색 채우기를 가진 쪽 테두리/배경으로 렌더 트리를 만든 뒤
/// 루트 자식에서 PageBackground 노드를 찾아 (background_color, image 유무) 를 반환.
fn page_bg_color_and_image_present(
    is_section_first: bool,
    fill_first_only: bool,
) -> (Option<u32>, bool) {
    use crate::model::bin_data::BinDataContent;
    use crate::model::image::ImageEffect;
    use crate::model::page::PageBorderFill;
    use crate::model::style::ImageFillMode;
    use crate::renderer::style_resolver::{ResolvedBorderStyle, ResolvedImageFill};

    let engine = LayoutEngine::with_default_dpi();
    let layout = PageLayoutInfo::from_page_def_default(&a4_page_def(), &ColumnDef::default());
    let page_content = PageContent {
        page_index: 0,
        page_number: 0,
        page_number_restarted: false,
        page_number_parity: None,
        section_index: 0,
        layout,
        column_contents: Vec::new(),
        active_header: None,
        active_footer: None,
        page_number_pos: None,
        page_hide: None,
        footnotes: Vec::new(),
        active_master_page: None,
        extra_master_pages: Vec::new(),
        ladder_band_tables: Vec::new(),
    };

    let styles = ResolvedStyleSet {
        section_tab_width_bits: Default::default(),
        page_number_char_style_id: None,
        style_char_shapes: Vec::new(),
        hwp3_variant: false,
        hft_ascii_halfwidth: false,
        border_styles: vec![ResolvedBorderStyle {
            fill_color: Some(0x00F0F0F0),
            image_fill: Some(ResolvedImageFill {
                bin_data_id: 1,
                fill_mode: ImageFillMode::FitToSize,
                brightness: 0,
                contrast: 0,
                effect: ImageEffect::RealPic,
            }),
            ..Default::default()
        }],
        ..Default::default()
    };
    let bin_data = vec![BinDataContent {
        id: 1,
        data: vec![0xFF, 0xD8, 0xFF, 0xE0].into(), // JPEG magic (내용 무관, 존재만 확인)
        extension: "jpg".to_string(),
    }];
    let page_border_fill = PageBorderFill {
        border_fill_id: 1,
        ..Default::default()
    };

    engine.set_current_page_is_section_first(is_section_first);
    engine.set_page_border_fill_first_page_only(false, fill_first_only);
    let tree = engine.build_render_tree(
        &page_content,
        &[],
        &[],
        &[],
        &[],
        &styles,
        &FootnoteShape::default(),
        &bin_data,
        None,
        &[],
        Some(&page_border_fill),
        0,
        &[],
    );

    let bg = tree.root.children.iter().find_map(|c| match &c.node_type {
        RenderNodeType::PageBackground(bg) => Some(bg),
        _ => None,
    });
    let bg = bg.expect("PageBackground 노드가 있어야 함");
    (bg.background_color, bg.image.is_some())
}

#[test]
fn page_bg_image_only_on_section_first_page() {
    // 첫 쪽 제한을 명시한 구역의 첫 쪽: 이미지와 색 채우기 적용.
    let (color_first, image_first) = page_bg_color_and_image_present(true, true);
    assert!(image_first, "구역 첫 쪽에는 배경 이미지가 있어야 한다");
    assert_eq!(color_first, Some(0x00F0F0F0), "문서의 색 채우기를 적용한다");

    // 같은 구역의 다음 쪽: 채우기를 숨기고 기본 흰 종이만 유지한다.
    let (color_rest, image_rest) = page_bg_color_and_image_present(false, true);
    assert!(!image_rest, "구역 첫 쪽이 아니면 배경 이미지가 없어야 한다");
    assert_eq!(color_rest, Some(0x00FFFFFF), "뒤쪽은 기본 흰 종이 배경이다");
    // 제한 플래그가 없으면 뒤쪽에서도 같은 이미지 채우기가 남는다.
    let (color_unrestricted, image_unrestricted) = page_bg_color_and_image_present(false, false);
    assert!(
        image_unrestricted,
        "첫 쪽 제한이 없으면 이미지 채우기를 유지한다"
    );
    assert_eq!(color_unrestricted, Some(0x00F0F0F0));
}

/// [Task #2835] TAC picture/shape 배치 경로의 좌측 margin 이 paragraph_layout.rs
/// (Task #544 v2, 커밋 a30dca73) 의 "margin_left 단일 가산" 규칙과 일치해야 한다.
///
/// 버그(수정 전): `has_visible_stroke && border_spacing[0]==[1]==0` 인 문단에서
/// `inner_pad_left = para_margin_left` 를 추가로 더해 TAC 그림이 같은 문단의 본문
/// 텍스트보다 `para_margin_left` 만큼 더 오른쪽으로 밀렸다 (exam_kor.hwp pi=46 등
/// 실측 inner_pad_left=11.33px). 본 테스트는 `border_fill_id`/`border_spacing` 유무와
/// 무관하게 `tac_picture_effective_margin_left` 가 `para_margin_left`(+indent) 만
/// 반환해야 함을 검증한다.
#[test]
fn tac_picture_effective_margin_left_matches_paragraph_layout_single_margin_rule() {
    use super::tac_picture_effective_margin_left;

    // 테두리(has_visible_stroke) + border_spacing=0 케이스 (버그 트리거 조건)여도
    // margin_left 를 한 번만 반영해야 한다. 버그 있던 구현이라면 11.33 + 11.33 = 22.66.
    let para_margin_left = 11.33;
    assert!(
        (tac_picture_effective_margin_left(para_margin_left, 0.0) - para_margin_left).abs() < 1e-9,
        "border_spacing=0/유테두리 문단에서도 margin_left 를 한 번만 더해야 함 \
         (이중 가산 버그: 22.66 이 아니라 11.33 이어야 함)"
    );

    // indent>0 (첫 줄 hanging indent) 이면 margin_left + indent 만 더해야 한다.
    let para_indent = 13.23;
    assert!(
        (tac_picture_effective_margin_left(para_margin_left, para_indent)
            - (para_margin_left + para_indent))
            .abs()
            < 1e-9,
        "indent>0 이면 margin_left + indent 만 반영해야 함 (inner_pad 이중 가산 없이)"
    );
}

/// [#4515] 최상위 표 y 겹침 검출 — 검출기 단위 동작.
///
/// `LAYOUT_OVERFLOW` 는 본문 하단 초과만 잡아 하단 clamp 겹침(#4514)에 침묵했다.
/// 검출기는 y 시작 정렬 후 인접 쌍의 `위 표 하단 - 아래 표 상단 > 임계` 를 겹침으로
/// 판정한다. 임계 2px 이하는 테두리 접합 오차다 (sample1 20쪽 1.7px 실측).
#[test]
fn detect_table_overlaps_flags_only_above_threshold() {
    // 겹침 없음 (접합 오차 1.7px 포함) → 0건
    let spans = vec![(10, 75.6, 312.7), (20, 311.0, 577.1)];
    assert!(detect_table_overlaps(spans, TABLE_OVERLAP_THRESHOLD_PX).is_empty());

    // #4514 8쪽 실측 좌표: 102(182.3~676.3) / 118(202.5~710.8) / 119(430.1~1046.9)
    // / 139(491.4~1046.9) → 인접 3쌍 전부 겹침. 입력 순서는 뒤섞여도 정렬로 복원된다.
    let spans = vec![
        (139, 491.4, 555.5 + 491.4),
        (119, 430.1, 616.8 + 430.1),
        (102, 182.3, 494.0 + 182.3),
        (118, 202.5, 508.3 + 202.5),
    ];
    let found = detect_table_overlaps(spans, TABLE_OVERLAP_THRESHOLD_PX);
    assert_eq!(found.len(), 3, "인접 3쌍 모두 겹침으로 검출돼야 한다");
    let pairs: Vec<(usize, usize)> = found.iter().map(|f| (f.0, f.1)).collect();
    assert_eq!(pairs, vec![(102, 118), (118, 119), (119, 139)]);
    let max_overlap = found.iter().map(|f| f.6).fold(0.0f64, f64::max);
    assert!(
        (max_overlap - 555.5).abs() < 0.1,
        "최대 겹침은 119~139 쌍의 555.5px 이어야 한다 (실측: {max_overlap})"
    );

    // 정확히 임계값(2.0px)은 접합 오차로 보고 무시한다
    let spans = vec![(1, 0.0, 100.0), (2, 98.0, 200.0)];
    assert!(detect_table_overlaps(spans, TABLE_OVERLAP_THRESHOLD_PX).is_empty());
}

/// [#4515] 최상위 표 수집 도메인 — Page 직계(overlay z-layer)와 Body→Column 직계
/// (흐름 표)는 포함하고, 셀 안 중첩 표와 비가시 노드는 제외한다.
#[test]
fn collect_top_level_table_spans_domain() {
    fn table_node(id: u32, pi: usize, y: f64, h: f64) -> RenderNode {
        RenderNode::new(
            id,
            RenderNodeType::Table(crate::renderer::render_tree::TableNode {
                row_count: 4,
                col_count: 5,
                border_fill_id: 0,
                section_index: Some(0),
                para_index: Some(pi),
                control_index: Some(0),
                cell_context: None,
            }),
            BoundingBox::new(75.6, y, 642.5, h),
        )
    }

    let mut root = RenderNode::new(
        0,
        RenderNodeType::Page(crate::renderer::render_tree::PageNode {
            page_index: 7,
            width: 793.7,
            height: 1122.5,
            section_index: 0,
        }),
        BoundingBox::new(0.0, 0.0, 793.7, 1122.5),
    );

    // Body → Column → 흐름 표 (+ 그 셀 안의 중첩 표는 제외 대상)
    let mut flow_table = table_node(4, 118, 202.5, 508.3);
    let mut cell = RenderNode::new(
        5,
        RenderNodeType::TableCell(crate::renderer::render_tree::TableCellNode {
            col: 0,
            row: 0,
            col_span: 1,
            row_span: 1,
            border_fill_id: 0,
            text_direction: 0,
            clip: false,
            closed_reflow_frame: false,
            page_fragment: false,
            model_cell_index: None,
            model_para_range: None,
        }),
        BoundingBox::new(75.6, 202.5, 100.0, 100.0),
    );
    cell.children.push(table_node(6, 999, 210.0, 50.0)); // 중첩 표 — 수집 금지
    flow_table.children.push(cell);
    let mut column = RenderNode::new(
        3,
        RenderNodeType::Column(0),
        BoundingBox::new(75.6, 75.6, 642.5, 971.3),
    );
    column.children.push(flow_table);
    let mut body = RenderNode::new(
        2,
        RenderNodeType::Body { clip_rect: None },
        BoundingBox::new(75.6, 75.6, 642.5, 971.3),
    );
    body.children.push(column);
    root.children.push(body);

    // Page 직계 overlay 표 2개 (하나는 비가시 — 제외)
    root.children.push(table_node(7, 102, 182.3, 494.0));
    let mut hidden = table_node(8, 555, 300.0, 100.0);
    hidden.visible = false;
    root.children.push(hidden);

    let mut spans = collect_top_level_table_spans(&root);
    spans.sort_by_key(|s| s.0);
    assert_eq!(
        spans.iter().map(|s| s.0).collect::<Vec<_>>(),
        vec![102, 118],
        "Page 직계 overlay 표와 Column 직계 흐름 표만 수집한다 \
         (중첩 표 999·비가시 표 555 는 제외)"
    );
}

// ── [#4610 · #4599 ④] 공백-전용 TAC 캐리어 문단 페인트 변위 게이트 ──

/// 야간방호일지 36374873 p1 pi4 형상: 공백 텍스트 + TAC 표 1개 + 저장 세그 2개가
/// 문단 안에서 개체 밴드만큼(>100px) 벌어진 캐리어.
fn whitespace_tac_carrier_para() -> Paragraph {
    Paragraph {
        text: " \u{FFFC} ".repeat(4),
        controls: vec![Control::Table(Box::new(Table {
            common: CommonObjAttr {
                treat_as_char: true,
                width: 19_000,
                height: 1_800,
                ..Default::default()
            },
            ..Default::default()
        }))],
        line_segs: vec![
            LineSeg {
                vertical_pos: 13_575,
                line_height: 2_414,
                text_start: 0,
                ..Default::default()
            },
            LineSeg {
                vertical_pos: 67_877,
                line_height: 1_000,
                text_start: 6,
                ..Default::default()
            },
        ],
        ..Default::default()
    }
}

/// 실제 배치 경로에서는 compose 결과가 존재하고, 대상 표가 inline TAC 로 등록돼야 한다.
fn whitespace_tac_carrier_composed(para: &Paragraph) -> ComposedParagraph {
    let mut composed = compose_paragraph(para);
    composed.tac_controls = vec![(0, 19_000, 0)];
    composed
}

#[test]
fn whitespace_tac_carrier_paint_y_rewinds_to_stored_vpos() {
    let para = whitespace_tac_carrier_para();
    let composed = whitespace_tac_carrier_composed(&para);
    // 흐름 커서가 선행 자리차지 표 하단(1064px)까지 밀린 상태 — 저장 위치로 되돌린다.
    let got =
        whitespace_tac_carrier_stored_paint_y(true, &para, Some(&composed), 75.6, 1064.0, 96.0);
    let expected = 75.6 + 13_575.0 / 75.0;
    assert!((got.unwrap() - expected).abs() < 0.1, "got {got:?}");
}

#[test]
fn whitespace_tac_carrier_paint_y_requires_hwpx_stored_profile() {
    let para = whitespace_tac_carrier_para();
    let composed = whitespace_tac_carrier_composed(&para);
    assert_eq!(
        whitespace_tac_carrier_stored_paint_y(false, &para, Some(&composed), 75.6, 1064.0, 96.0),
        None
    );
}

#[test]
fn whitespace_tac_carrier_paint_y_rejects_substantive_text_host() {
    let mut para = whitespace_tac_carrier_para();
    para.text = "본문 텍스트".into();
    let composed = whitespace_tac_carrier_composed(&para);
    assert_eq!(
        whitespace_tac_carrier_stored_paint_y(true, &para, Some(&composed), 75.6, 1064.0, 96.0),
        None
    );
}

#[test]
fn whitespace_tac_carrier_paint_y_rejects_float_host_para() {
    // 자리차지(비-TAC) 표를 함께 앵커한 host 문단은 기존 float 계약 소관 — 제외.
    let mut para = whitespace_tac_carrier_para();
    para.controls.push(Control::Table(Box::new(Table {
        common: CommonObjAttr {
            treat_as_char: false,
            text_wrap: TextWrap::TopAndBottom,
            ..Default::default()
        },
        ..Default::default()
    })));
    let composed = whitespace_tac_carrier_composed(&para);
    assert_eq!(
        whitespace_tac_carrier_stored_paint_y(true, &para, Some(&composed), 75.6, 1064.0, 96.0),
        None
    );
}

#[test]
fn whitespace_tac_carrier_paint_y_rejects_small_intra_gap() {
    // 낡은 세대 사다리(문단 간격 누락류)는 문단-내 거대 간격을 만들지 않는다 —
    // 세그 간 간격이 100px(7500HU) 미만이면 무동작.
    let mut para = whitespace_tac_carrier_para();
    para.line_segs[1].vertical_pos = 13_575 + 2_414 + 7_000;
    let composed = whitespace_tac_carrier_composed(&para);
    assert_eq!(
        whitespace_tac_carrier_stored_paint_y(true, &para, Some(&composed), 75.6, 1064.0, 96.0),
        None
    );
}

#[test]
fn whitespace_tac_carrier_paint_y_rejects_forward_displacement() {
    // 방향-한정: 흐름이 저장 위치보다 아래로 충분히 밀렸을 때만 되돌린다.
    let para = whitespace_tac_carrier_para();
    let composed = whitespace_tac_carrier_composed(&para);
    assert_eq!(
        whitespace_tac_carrier_stored_paint_y(true, &para, Some(&composed), 75.6, 200.0, 96.0),
        None
    );
}

#[test]
fn whitespace_tac_carrier_paint_y_rejects_synthetic_segs() {
    let mut para = whitespace_tac_carrier_para();
    para.line_segs[0].tag |= crate::model::paragraph::LineSeg::TAG_IMPLEMENTATION_PROPERTY;
    let composed = whitespace_tac_carrier_composed(&para);
    assert_eq!(
        whitespace_tac_carrier_stored_paint_y(true, &para, Some(&composed), 75.6, 1064.0, 96.0),
        None
    );
}

#[test]
fn whitespace_tac_carrier_paint_y_rejects_missing_or_block_tac() {
    let para = whitespace_tac_carrier_para();
    let block_composed = compose_paragraph(&para);
    assert!(
        block_composed.tac_controls.is_empty(),
        "이 fixture의 표는 강제 inline 등록 없이 block 후보여야 한다"
    );
    assert_eq!(
        whitespace_tac_carrier_stored_paint_y(true, &para, None, 75.6, 1064.0, 96.0),
        None
    );
    assert_eq!(
        whitespace_tac_carrier_stored_paint_y(
            true,
            &para,
            Some(&block_composed),
            75.6,
            1064.0,
            96.0,
        ),
        None
    );
}

// 저장 탭 세 개 중 첫 탭은 선행 인라인 개체 이전에 있고, 나머지 둘은 뒤 조각에 있다.
// 각 저장 전진은 차례로 7200·14400·21600 HU이고 마지막 탭은 오른쪽 정렬이다.
fn source_fragment_tab_record_order_preserves_stored_advance() {
    use super::paragraph_layout::{resolve_last_tab_pending, PendingTab};
    let extensions = [mk_ext(7200, 1, 0), mk_ext(14400, 1, 0), mk_ext(21600, 2, 0)];
    let mut style = TextStyle {
        line_x_offset: 20.0,
        ..mk_text_style()
    };
    style.inline_tabs = extensions.to_vec();
    let unsliced =
        resolve_last_tab_pending("\t\t", 2, &extensions, &style, &[], 48.0, false, 1000.0);
    let source = ['\t', 'X', '\t', '\t'];
    style = style.for_source_text_fragment(2, &source);
    let aligned = resolve_last_tab_pending(
        "\t\t",
        1,
        &style.inline_tabs,
        &style,
        &[],
        48.0,
        false,
        1000.0,
    );
    assert_eq!(
        aligned,
        Some(PendingTab::StoredStart {
            position: 500.0,
            fill_type: 0
        })
    );
    assert_ne!(
        unsliced, aligned,
        "조각 앞에서 소비한 탭의 레코드를 다시 사용하면 안 된다"
    );
}

fn source_fragment_tab_record_boundaries_preserve_dynamic_stop() {
    use super::paragraph_layout::{resolve_last_tab_pending, PendingTab};
    let extensions = [mk_ext(7200, 1, 0), mk_ext(14400, 2, 3)];
    let style = TextStyle {
        inline_tabs: extensions.to_vec(),
        line_x_offset: 20.0,
        ..mk_text_style()
    };
    let source = ['가', '\t', '나', '\t'];
    assert_eq!(
        style.for_source_text_fragment(1, &source).inline_tabs,
        extensions
    );
    let suffix = style.for_source_text_fragment(3, &source);
    assert_eq!(suffix.inline_tabs, extensions[1..]);
    assert_eq!(
        resolve_last_tab_pending(
            "\t",
            0,
            &suffix.inline_tabs,
            &suffix,
            &[],
            48.0,
            false,
            1000.0
        ),
        Some(PendingTab::StoredStart {
            position: 212.0,
            fill_type: 3
        }),
    );
    let stops = [TabStop {
        position: 300.0,
        tab_type: 1,
        fill_type: 0,
    }];
    let dynamic = TextStyle {
        inline_tabs: Vec::new(),
        ..style
    }
    .for_source_text_fragment(3, &source);
    assert!(dynamic.inline_tabs.is_empty());
    assert_eq!(
        resolve_last_tab_pending(
            "\t",
            0,
            &dynamic.inline_tabs,
            &dynamic,
            &stops,
            48.0,
            false,
            1000.0
        ),
        Some(PendingTab::Right {
            position: 300.0,
            tab_start: dynamic.line_x_offset,
            fill_type: 0
        }),
    );
}
