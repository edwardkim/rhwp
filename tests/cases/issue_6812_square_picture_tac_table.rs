//! #6812: 어울림 그림의 물리 영역에서 TAC 표의 줄 위치를 계산해야 한다.
//! 파일의 저장 vpos를 답으로 쓰지 않고, 공개 API가 만든 두 사각형을 비교한다.

#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::image::Picture;
use rhwp::model::shape::{HorzAlign, HorzRelTo, TextWrap, VertAlign, VertRelTo};
use rhwp::renderer::page_layout::PageLayoutInfo;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

fn sample() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue6797/156160455-social-pig-farm-income.hwp");
    let bytes = std::fs::read(&path)
        .unwrap_or_else(|error| panic!("필수 원본 {}: {error}", path.display()));
    DocumentCore::from_bytes(&bytes).expect("원본 로드")
}

fn change_picture(core: &mut DocumentCore, change: impl FnOnce(&mut Picture)) {
    let mut doc = core.document().clone();
    let Control::Picture(picture) = &mut doc.sections[0].paragraphs[0].controls[3] else {
        panic!("원본 그림 컨트롤");
    };
    change(picture);
    core.set_document(doc);
}

fn collect(node: &RenderNode, pictures: &mut Vec<BoundingBox>, tables: &mut Vec<BoundingBox>) {
    match &node.node_type {
        RenderNodeType::Image(image)
            if image.para_index == Some(0) && image.control_index == Some(3) =>
        {
            pictures.push(node.bbox);
        }
        RenderNodeType::Table(table)
            if table.para_index == Some(0)
                && table.control_index == Some(4)
                && table.cell_context.is_none() =>
        {
            tables.push(node.bbox);
        }
        _ => {}
    }
    for child in &node.children {
        collect(child, pictures, tables);
    }
}

fn boxes(core: &DocumentCore) -> (BoundingBox, BoundingBox) {
    let tree = core.build_page_render_tree(0).expect("첫 쪽 렌더 트리");
    let (mut pictures, mut tables) = (Vec::new(), Vec::new());
    collect(&tree.root, &mut pictures, &mut tables);
    assert_eq!(pictures.len(), 1, "그림 누락/중복으로 통과하면 안 된다");
    assert_eq!(tables.len(), 1, "표 누락/중복으로 통과하면 안 된다");
    (pictures[0], tables[0])
}

fn assert_below_picture(core: &DocumentCore) {
    let (picture, table) = boxes(core);
    let horizontal_overlap =
        ((picture.x + picture.width).min(table.x + table.width) - picture.x.max(table.x)).max(0.0);
    let vertical_overlap = ((picture.y + picture.height).min(table.y + table.height)
        - picture.y.max(table.y))
    .max(0.0);
    assert!(
        horizontal_overlap > 0.5,
        "이 입력은 가로로 함께 놓을 수 없다"
    );
    assert!(
        vertical_overlap <= 0.5,
        "그림/표 교집합: 가로 {horizontal_overlap:.3}, 세로 {vertical_overlap:.3}; \
         그림 {picture:?}, 표 {table:?}"
    );
    // 교집합과 여백은 다른 축이다. 여백을 빼서 겹침 검사만 통과시키지 않는다.
    let Control::Table(source) = &core.document().sections[0].paragraphs[0].controls[4] else {
        panic!("원본 표 컨트롤");
    };
    let required_top = picture.y + picture.height + f64::from(source.outer_margin_top) / 75.0;
    assert!(
        table.y + 0.5 >= required_top,
        "바깥 위 여백: {table:?}, 필요 {required_top}"
    );
}

#[test]
fn issue_6812_original_paper_picture_precedes_tac_table_without_intersection() {
    let core = sample();
    let Control::Picture(picture) = &core.document().sections[0].paragraphs[0].controls[3] else {
        panic!("원본 그림");
    };
    assert!(!picture.common.treat_as_char);
    assert_eq!(picture.common.text_wrap, TextWrap::Square);
    assert_eq!(picture.common.horz_rel_to, HorzRelTo::Paper);
    assert_eq!(picture.common.vert_rel_to, VertRelTo::Paper);
    assert!(
        picture.common.allow_overlap,
        "원본 bit 14를 꺼서 회피 조건을 맞추지 않는다"
    );
    eprintln!(
        "#6812 원본 overlap={}, attr={:#x}, flow={:?}",
        picture.common.allow_overlap, picture.common.attr, picture.common.text_flow
    );
    assert_below_picture(&core);
}

/// 실제 paint의 Paper/Page 기준·정렬·여백은 공통 좌표 계산 분리 후에도 유지한다.
/// 기대값은 공개 PageDef/ColumnDef의 물리 영역에서 직접 구하고 내부 helper는 호출하지 않는다.
#[test]
fn issue_6812_reference_frame_geometry_preserves_alignment_and_outer_margins() {
    let mut core = sample();
    let page = &core.document().sections[0].section_def.page_def;
    let layout = PageLayoutInfo::from_page_def(page, &Default::default(), 96.0);
    for paper in [true, false] {
        for horizontal in [HorzAlign::Left, HorzAlign::Center, HorzAlign::Right] {
            for vertical in [VertAlign::Top, VertAlign::Center, VertAlign::Bottom] {
                change_picture(&mut core, |picture| {
                    picture.common.horz_rel_to = if paper {
                        HorzRelTo::Paper
                    } else {
                        HorzRelTo::Page
                    };
                    picture.common.vert_rel_to = if paper {
                        VertRelTo::Paper
                    } else {
                        VertRelTo::Page
                    };
                    picture.common.horz_align = horizontal;
                    picture.common.vert_align = vertical;
                    picture.common.horizontal_offset = 750;
                    picture.common.vertical_offset = 1500;
                    picture.common.margin.left = 75;
                    picture.common.margin.right = 150;
                    picture.common.margin.top = 225;
                    picture.common.margin.bottom = 300;
                });
                let (image, _) = boxes(&core);
                let (x, y, w, h) = if paper {
                    (0.0, 0.0, layout.page_width, layout.page_height)
                } else {
                    let body = &layout.body_area;
                    (body.x, body.y, body.width, body.height)
                };
                let box_width = image.width + 3.0;
                let box_height = image.height + 7.0;
                let expected_x = match horizontal {
                    HorzAlign::Left => x + 10.0,
                    HorzAlign::Center => x + (w - box_width) / 2.0 + 10.0,
                    HorzAlign::Right => x + w - box_width - 10.0,
                    _ => unreachable!(),
                } + 1.0;
                let expected_y = match vertical {
                    VertAlign::Top => y + 20.0,
                    VertAlign::Center => y + (h - box_height) / 2.0 + 20.0,
                    VertAlign::Bottom => y + h - box_height - 20.0,
                    _ => unreachable!(),
                } + 3.0;
                assert!(
                    (image.x - expected_x).abs() < 0.01,
                    "paper={paper}, {horizontal:?}: {image:?}, expected_x={expected_x}"
                );
                assert!(
                    (image.y - expected_y).abs() < 0.01,
                    "paper={paper}, {vertical:?}: {image:?}, expected_y={expected_y}"
                );
            }
        }
    }
}

#[test]
fn issue_6812_picture_height_change_recomputes_clearance_without_saved_vpos() {
    let mut core = sample();
    change_picture(&mut core, |picture| {
        picture.common.height += 1500;
        picture.shape_attr.current_height += 1500;
    });
    assert_below_picture(&core);
}

#[test]
fn issue_6812_picture_offset_change_recomputes_clearance_without_saved_vpos() {
    let mut core = sample();
    change_picture(&mut core, |picture| picture.common.vertical_offset += 750);
    assert_below_picture(&core);
}

#[test]
fn issue_6812_nonwrapping_picture_does_not_reserve_a_tac_line() {
    let mut core = sample();
    change_picture(&mut core, |picture| {
        picture.common.text_wrap = TextWrap::BehindText
    });
    let (_, before) = boxes(&core);
    change_picture(&mut core, |picture| picture.common.vertical_offset += 750);
    let (_, after) = boxes(&core);
    assert!(
        (before.y - after.y).abs() < 0.01,
        "배경 그림의 위치는 표 흐름을 바꾸지 않는다"
    );
}

#[test]
fn issue_6812_picture_outside_the_horizontal_frame_does_not_push_table_down() {
    let mut core = sample();
    change_picture(&mut core, |picture| {
        picture.common.horizontal_offset = 70000
    });
    let (_, before) = boxes(&core);
    change_picture(&mut core, |picture| picture.common.vertical_offset += 750);
    let (_, after) = boxes(&core);
    assert!(
        (before.y - after.y).abs() < 0.01,
        "가로로 만나지 않는 영역은 줄을 차지하지 않는다"
    );
}

#[test]
fn issue_6812_small_table_uses_the_available_side_lane() {
    let mut core = sample();
    let mut doc = core.document().clone();
    let para = &mut doc.sections[0].paragraphs[0];
    let Control::Picture(picture) = &mut para.controls[3] else {
        panic!("그림");
    };
    picture.common.width = 12000;
    picture.shape_attr.current_width = 12000;
    let Control::Table(table) = &mut para.controls[4] else {
        panic!("표");
    };
    let mut cell = table.cells[9].clone();
    cell.row = 0;
    cell.col = 0;
    cell.row_span = 1;
    cell.col_span = 1;
    cell.width = 10000;
    cell.height = 2500;
    table.row_count = 1;
    table.col_count = 1;
    table.cells = vec![cell];
    table.cell_grid = vec![Some(0)];
    table.common.width = 10000;
    table.common.height = 2500;
    table.row_sizes = vec![1];
    core.set_document(doc);
    let (picture, table) = boxes(&core);
    assert!(
        table.x >= picture.x + picture.width - 0.5,
        "옆 구간: {picture:?}, {table:?}"
    );
    assert!(
        table.y < picture.y + picture.height - 1.0,
        "옆에 공간이 있으면 내려가지 않는다"
    );
}

#[test]
fn issue_6812_already_below_picture_does_not_add_another_clearance() {
    let mut core = sample();
    change_picture(&mut core, |picture| picture.common.vertical_offset = 0);
    let (_, before) = boxes(&core);
    change_picture(&mut core, |picture| picture.common.height += 750);
    let (picture, after) = boxes(&core);
    assert!(picture.y + picture.height < after.y);
    assert!((before.y - after.y).abs() < 0.01);
}

#[test]
fn issue_6812_missing_lineseg_does_not_disable_physical_clearance() {
    let mut core = sample();
    let mut doc = core.document().clone();
    doc.sections[0].paragraphs[0].line_segs.clear();
    core.set_document(doc);
    assert_below_picture(&core);
}

#[test]
fn issue_6812_equivalent_paper_page_and_paragraph_anchors_share_clearance() {
    let mut core = sample();
    let (original_picture, original_table) = boxes(&core);
    let page = &core.document().sections[0].section_def.page_def;
    let layout = PageLayoutInfo::from_page_def(page, &Default::default(), 96.0);
    for paragraph in [false, true] {
        change_picture(&mut core, |picture| {
            picture.common.horz_rel_to = HorzRelTo::Column;
            picture.common.vert_rel_to = if paragraph {
                VertRelTo::Para
            } else {
                VertRelTo::Page
            };
            picture.common.horizontal_offset =
                ((original_picture.x - layout.body_area.x) * 75.0).round() as u32;
            picture.common.vertical_offset =
                ((original_picture.y - layout.body_area.y) * 75.0).round() as u32;
        });
        let (picture, table) = boxes(&core);
        assert!((picture.x - original_picture.x).abs() < 0.02);
        assert!((picture.y - original_picture.y).abs() < 0.02);
        assert!(
            (table.y - original_table.y).abs() < 0.02,
            "동일 물리 배치의 줄 위치"
        );
        assert_below_picture(&core);
    }
}

fn table_box_for_control(node: &RenderNode, control_index: usize, out: &mut Vec<BoundingBox>) {
    if let RenderNodeType::Table(table) = &node.node_type {
        if table.para_index == Some(0)
            && table.control_index == Some(control_index)
            && table.cell_context.is_none()
        {
            out.push(node.bbox);
        }
    }
    for child in &node.children {
        table_box_for_control(child, control_index, out);
    }
}

#[test]
fn issue_6812_multiple_picture_boundaries_are_consumed_before_placing_table() {
    let core = multiple_pictures();
    let Control::Picture(second) = &core.document().sections[0].paragraphs[0].controls[4] else {
        panic!("두 번째 그림");
    };
    let Control::Table(source) = &core.document().sections[0].paragraphs[0].controls[5] else {
        panic!("두 그림 뒤 원본 표");
    };
    let required_top = (f64::from(second.common.vertical_offset + second.common.height)
        + f64::from(source.outer_margin_top))
        / 75.0;
    let tree = core.build_page_render_tree(0).unwrap();
    let mut tables = Vec::new();
    table_box_for_control(&tree.root, 5, &mut tables);
    assert_eq!(tables.len(), 1);
    assert!(
        tables[0].y + 0.5 >= required_top,
        "두 경계를 모두 지나야 한다: {:?}, {required_top}",
        tables[0]
    );
}

fn multiple_pictures() -> DocumentCore {
    let mut core = sample();
    let mut doc = core.document().clone();
    let para = &mut doc.sections[0].paragraphs[0];
    let Control::Picture(mut second) = para.controls[3].clone() else {
        panic!("그림");
    };
    second.common.vertical_offset += 4500;
    para.controls.insert(4, Control::Picture(second));
    core.set_document(doc);
    core
}

#[test]
fn issue_6812_following_table_preserves_the_preceding_table_flow_bottom() {
    let mut core = sample();
    let mut doc = core.document().clone();
    doc.sections[0].paragraphs[0].controls.swap(3, 4);
    core.set_document(doc);
    let tree = core.build_page_render_tree(0).unwrap();
    let mut tables = Vec::new();
    collect_top_level_tables(&tree.root, &mut tables);
    let preceding: Vec<_> = tables
        .iter()
        .filter(|(pi, ci, _)| (*pi, *ci) == (0, 3))
        .collect();
    let following: Vec<_> = tables
        .iter()
        .filter(|(pi, ci, _)| (*pi, *ci) == (1, 0))
        .collect();
    assert_eq!(preceding.len(), 1);
    assert_eq!(following.len(), 1);
    assert!(
        following[0].2.y + 0.5 >= preceding[0].2.y + preceding[0].2.height,
        "후속 표가 선행 표의 실제 하단을 되돌아가지 않는다: before={:?}, after={:?}",
        preceding[0],
        following[0]
    );
}

#[test]
fn issue_6812_following_text_respects_column_bottom_after_multiple_pictures() {
    let core = multiple_pictures();
    let mut lines = Vec::new();
    fn collect_owned_content(node: &RenderNode, owners: &mut Vec<u32>, text: &mut String) {
        if matches!(node.node_type, RenderNodeType::TableCell(_)) {
            return;
        }
        match &node.node_type {
            RenderNodeType::TextLine(line) if line.para_index == Some(8) => {
                owners.push(line.line_index.expect("원본 문단 줄 소유"));
            }
            RenderNodeType::TextRun(run) if run.para_index == Some(8) => {
                text.push_str(&run.text);
            }
            _ => {}
        }
        for child in &node.children {
            collect_owned_content(child, owners, text);
        }
    }
    let (mut owners, mut content) = (Vec::new(), String::new());
    for page in 0..core.page_count() {
        let tree = core.build_page_render_tree(page).unwrap();
        collect_body_lines(&tree.root, None, &mut lines);
        collect_owned_content(&tree.root, &mut owners, &mut content);
    }
    let source = &core.document().sections[0].paragraphs[8];
    let target: Vec<_> = lines.iter().filter(|(pi, _, _)| *pi == 8).collect();
    assert_eq!(
        target.len(),
        source.line_segs.len(),
        "문단의 세 줄을 쪽을 넘어도 누락/중복하지 않는다"
    );
    assert_eq!(
        owners,
        (0..source.line_segs.len() as u32).collect::<Vec<_>>(),
        "원본 줄의 순서와 단일 소유를 보존한다"
    );
    let compact = |value: &str| {
        value
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect::<String>()
    };
    assert_eq!(
        compact(&content),
        compact(&source.text),
        "뒤 본문 내용 보존"
    );
    for (_, line, bottom) in target {
        assert!(
            line.y + line.height <= bottom + 0.5,
            "그림 뒤 문단 줄의 실제 하단은 단 안에 있어야 한다: {line:?}, column_bottom={bottom}"
        );
    }
}

fn collect_body_lines(
    node: &RenderNode,
    column_bottom: Option<f64>,
    out: &mut Vec<(usize, BoundingBox, f64)>,
) {
    if matches!(node.node_type, RenderNodeType::TableCell(_)) {
        return;
    }
    let column_bottom = if matches!(node.node_type, RenderNodeType::Column(_)) {
        Some(node.bbox.y + node.bbox.height)
    } else {
        column_bottom
    };
    if let (RenderNodeType::TextLine(line), Some(bottom)) = (&node.node_type, column_bottom) {
        if let Some(pi) = line.para_index {
            out.push((pi, node.bbox, bottom));
        }
    }
    for child in &node.children {
        collect_body_lines(child, column_bottom, out);
    }
}

#[test]
fn issue_6812_future_picture_does_not_reposition_an_already_placed_table() {
    let mut core = sample();
    let mut doc = core.document().clone();
    doc.sections[0].paragraphs[0].controls.swap(3, 4);
    core.set_document(doc);
    let with_future_picture = core.build_page_render_tree(0).unwrap();
    let mut tables = Vec::new();
    table_box_for_control(&with_future_picture.root, 3, &mut tables);
    assert_eq!(tables.len(), 1);

    // 동일한 표 앞 입력을 유지한 채 뒤 그림만 제거한 대조군과 비교한다.
    // 과거 81.24px 원점은 문서/여백이 바뀌어도 지켜야 할 계약이 아니다.
    let mut without_future = core.document().clone();
    assert!(matches!(
        without_future.sections[0].paragraphs[0].controls.remove(4),
        Control::Picture(_)
    ));
    core.set_document(without_future);
    let baseline = core.build_page_render_tree(0).unwrap();
    let mut baseline_tables = Vec::new();
    table_box_for_control(&baseline.root, 3, &mut baseline_tables);
    assert_eq!(baseline_tables.len(), 1, "대조군에서도 앞 표를 보존한다");
    assert!(
        (tables[0].y - baseline_tables[0].y).abs() < 0.5,
        "뒤 그림의 존재가 앞 표의 배치를 바꾸면 안 된다: with={:?}, without={:?}",
        tables[0],
        baseline_tables[0]
    );
}

#[test]
fn issue_6812_clearance_participates_in_page_fit_and_expires_at_page_boundary() {
    let mut core = sample();
    let mut doc = core.document().clone();
    doc.sections.truncate(1);
    doc.sections[0].paragraphs.truncate(1);
    let page = &mut doc.sections[0].section_def.page_def;
    let layout = PageLayoutInfo::from_page_def(page, &Default::default(), 96.0);
    // 표 단독은 들어가지만 그림을 피한 표는 들어가지 않는 200px 본문이다.
    page.height = page.height - (layout.body_area.height * 75.0).round() as u32 + 15000;
    core.set_document(doc);
    assert_eq!(core.page_count(), 2, "추가 줄 이동량도 쪽 예산을 소비한다");
    let first = core.build_page_render_tree(0).unwrap();
    let second = core.build_page_render_tree(1).unwrap();
    let (mut old, mut moved) = (Vec::new(), Vec::new());
    table_box_for_control(&first.root, 4, &mut old);
    table_box_for_control(&second.root, 4, &mut moved);
    assert!(old.is_empty(), "표가 첫 쪽에 중복/넘침 배치되면 안 된다");
    assert_eq!(moved.len(), 1);
    // 한글 2024는 새 쪽 맨 위에서도 문단의 위 간격을 남긴다. 이 문단의 간격을 0, 4px, 26.7px로
    // 바꿔 인쇄하면 새 쪽의 표도 그만큼 내려간다. 원본 값은 600(HWP5 단위로 4px)이다.
    let spacing_before = 600.0 / 2.0 / 75.0;
    assert!(
        (moved[0].y
            - layout.body_area.y
            - spacing_before
            - match &core.document().sections[0].paragraphs[0].controls[4] {
                Control::Table(table) => f64::from(table.outer_margin_top) / 75.0,
                _ => panic!("새 쪽을 소유한 원본 표"),
            })
        .abs()
            < 0.5,
        "앞 쪽의 그림 회피를 새 쪽에 중복 가산하면 안 된다: {:?}",
        moved[0]
    );
}

#[test]
fn issue_6812_previous_paragraph_picture_reserves_space_until_its_bottom() {
    let mut core = sample();
    let mut doc = core.document().clone();
    doc.sections.truncate(1);
    doc.sections[0].paragraphs.truncate(1);
    let picture_host = &mut doc.sections[0].paragraphs[0];
    let table = picture_host.controls.remove(4);
    let mut table_host = picture_host.clone();
    table_host.controls = vec![table];
    // 구역 첫 문단을 복제한 것이므로 새 문단에 명시적 구역/쪽 나눔을 복제하지 않는다.
    table_host.column_type = Default::default();
    table_host.raw_break_type = 0;
    // 앞 문단은 그림의 앵커이며 짧은 실제 줄이다. 표를 포함했던 저장 줄높이를
    // 남겨서 우연히 이미 그림 아래에 놓이는 가짜 대조를 만들지 않는다.
    picture_host.line_segs.clear();
    table_host.line_segs.clear();
    doc.sections[0].paragraphs.push(table_host);
    core.set_document(doc);
    let tree = core.build_page_render_tree(0).unwrap();
    let mut tables = Vec::new();
    collect_top_level_tables(&tree.root, &mut tables);
    let matching: Vec<_> = tables
        .iter()
        .filter(|(pi, ci, _)| (*pi, *ci) == (1, 0))
        .collect();
    assert_eq!(
        matching.len(),
        1,
        "본문 표 목록: {tables:?}, 쪽 수: {}",
        core.page_count()
    );
    let (mut pictures, mut unused) = (Vec::new(), Vec::new());
    collect(&tree.root, &mut pictures, &mut unused);
    assert_eq!(pictures.len(), 1);
    let required_y = pictures[0].y + pictures[0].height + 141.0 / 75.0;
    assert!(
        (matching[0].2.y - required_y).abs() < 0.5,
        "다른 문단의 유효한 선행 점유 영역도 소비한다: {:?}, {required_y}",
        matching[0]
    );
}

fn collect_top_level_tables(node: &RenderNode, out: &mut Vec<(usize, usize, BoundingBox)>) {
    if let RenderNodeType::Table(table) = &node.node_type {
        if table.cell_context.is_none() {
            if let (Some(pi), Some(ci)) = (table.para_index, table.control_index) {
                out.push((pi, ci, node.bbox));
            }
        }
    }
    for child in &node.children {
        collect_top_level_tables(child, out);
    }
}

fn inline_host_document() -> rhwp::model::document::Document {
    let core = sample();
    let mut doc = core.document().clone();
    let para = &mut doc.sections[0].paragraphs[0];
    para.text = "앞뒤".into();
    // 네 선행 extended control(32 units), 앞, 표(8 units), 뒤.
    para.char_offsets = vec![32, 41];
    para.char_count = 43;
    para.line_segs.clear();
    assert_eq!(
        para.control_text_positions()[4],
        1,
        "표 앵커는 두 글자 사이"
    );
    let Control::Table(table) = &mut para.controls[4] else {
        panic!("표")
    };
    let mut cell = table.cells[9].clone();
    cell.row = 0;
    cell.col = 0;
    cell.row_span = 1;
    cell.col_span = 1;
    cell.width = 10000;
    cell.height = 2500;
    table.row_count = 1;
    table.col_count = 1;
    table.cells = vec![cell];
    table.cell_grid = vec![Some(0)];
    table.common.width = 10000;
    table.common.height = 2500;
    table.row_sizes = vec![1];
    let Control::Table(table) = &para.controls[4] else {
        panic!("표")
    };
    assert!(rhwp::renderer::height_measurer::is_tac_table_inline_in_para(table, 48000, para));
    doc
}

#[test]
fn issue_6812_inline_table_between_text_respects_picture_exclusion() {
    let mut core = sample();
    core.set_document(inline_host_document());
    assert_below_picture(&core);
    assert_inline_text_order(&core);
    let mut lines = Vec::new();
    for page in 0..core.page_count() {
        collect_body_lines(
            &core.build_page_render_tree(page).unwrap().root,
            None,
            &mut lines,
        );
    }
    let following: Vec<_> = lines.iter().filter(|(pi, _, _)| *pi == 8).collect();
    assert_eq!(following.len(), 3, "후속 문단 세 줄 보존");
    for (_, bbox, bottom) in following {
        assert!(
            bbox.y + bbox.height <= bottom + 0.5,
            "후속 본문이 단 하단 안에 있어야 한다: {bbox:?}, {bottom}"
        );
    }
}

#[test]
fn issue_6812_inline_text_and_table_use_available_side_lane() {
    let mut core = sample();
    let mut doc = inline_host_document();
    let Control::Picture(picture) = &mut doc.sections[0].paragraphs[0].controls[3] else {
        panic!("그림")
    };
    picture.common.width = 9000;
    picture.shape_attr.current_width = 9000;
    core.set_document(doc);
    let (picture, table) = boxes(&core);
    assert!(
        table.y < picture.y + picture.height,
        "충분한 옆 공간을 사용해야 한다"
    );
    assert!(
        table.x >= picture.x + picture.width,
        "그림 오른쪽 가용 구간"
    );
    assert_inline_text_order(&core);
}

#[test]
fn issue_6812_inline_table_wrap_does_not_pull_preceding_text_below_picture() {
    let mut core = sample();
    let mut doc = inline_host_document();
    let Control::Picture(picture) = &mut doc.sections[0].paragraphs[0].controls[3] else {
        panic!("그림")
    };
    // 오른쪽에 글자는 들어가지만 표의 바깥 폭은 들어가지 않는다.
    picture.common.width = 39000;
    picture.shape_attr.current_width = 39000;
    core.set_document(doc);
    let (picture, table) = boxes(&core);
    assert!(table.y >= picture.y + picture.height);
    fn preceding_y(node: &RenderNode) -> Option<f64> {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            if run.para_index == Some(0) && run.cell_context.is_none() && run.char_start == Some(0)
            {
                return Some(node.bbox.y);
            }
        }
        node.children.iter().find_map(preceding_y)
    }
    let tree = core.build_page_render_tree(0).unwrap();
    assert!(
        preceding_y(&tree.root).unwrap() < picture.y + picture.height,
        "선행 텍스트는 그림 옆 기존 줄에 남는다"
    );
    assert_inline_text_order(&core);
}

#[test]
fn issue_6812_inline_flow_page_fit_drops_previous_page_exclusion() {
    let mut core = sample();
    let mut doc = inline_host_document();
    doc.sections.truncate(1);
    doc.sections[0].paragraphs.truncate(1);
    let mut text_host = doc.sections[0].paragraphs[0].clone();
    let table = text_host.controls.remove(4);
    text_host.controls = vec![table];
    text_host.char_offsets = vec![0, 9];
    text_host.char_count = 11;
    text_host.column_type = Default::default();
    text_host.raw_break_type = 0;
    let picture_host = &mut doc.sections[0].paragraphs[0];
    picture_host.controls.truncate(4);
    picture_host.text.clear();
    picture_host.char_offsets.clear();
    picture_host.char_count = 33;
    doc.sections[0].paragraphs.push(text_host);
    let page = &mut doc.sections[0].section_def.page_def;
    let layout = PageLayoutInfo::from_page_def(page, &Default::default(), 96.0);
    page.height = page.height - (layout.body_area.height * 75.0).round() as u32 + 7500;
    core.set_document(doc);
    assert_eq!(
        core.page_count(),
        2,
        "회피 후 물리 높이를 쪽 예산에 포함한다"
    );
    let mut first = Vec::new();
    let mut second = Vec::new();
    collect_top_level_tables(&core.build_page_render_tree(0).unwrap().root, &mut first);
    collect_top_level_tables(&core.build_page_render_tree(1).unwrap().root, &mut second);
    assert!(first.is_empty());
    assert_eq!(second.len(), 1);
    let (_, _, table) = second[0];
    let new_layout = PageLayoutInfo::from_page_def(
        &core.document().sections[0].section_def.page_def,
        &Default::default(),
        96.0,
    );
    assert!(
        table.y + table.height <= new_layout.body_area.y + new_layout.body_area.height + 0.5,
        "새 쪽의 실제 본문 하단 안에 배치"
    );
    let Control::Picture(picture) = &core.document().sections[0].paragraphs[0].controls[3] else {
        panic!("그림")
    };
    let previous_bottom = f64::from(picture.common.vertical_offset + picture.common.height) / 75.0;
    assert!(
        table.y < previous_bottom,
        "앞 쪽 그림의 하단을 새 쪽에 재사용하지 않는다"
    );
}

fn assert_inline_text_order(core: &DocumentCore) {
    fn collect_text(node: &RenderNode, result: &mut Vec<(usize, String, BoundingBox)>) {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            if run.para_index == Some(0) && run.cell_context.is_none() {
                result.push((run.char_start.unwrap(), run.text.clone(), node.bbox));
            }
        }
        for child in &node.children {
            collect_text(child, result);
        }
    }
    let tree = core.build_page_render_tree(0).unwrap();
    let mut runs = Vec::new();
    collect_text(&tree.root, &mut runs);
    runs.sort_by_key(|r| r.0);
    assert_eq!(
        runs.iter().map(|r| r.1.as_str()).collect::<String>(),
        "앞뒤",
        "텍스트 누락/중복 금지"
    );
    assert_eq!(runs.len(), 2, "표 anchor에서 텍스트 경계 보존");
    // char_start는 인라인 개체 슬롯을 포함한 논리 주소이므로 원문 글자 인덱스
    // (0, 1)을 고정하지 않는다. 본문 보존·표 앞뒤 관계 검사는 유지한다.
    let (_, table) = boxes(core);
    let before = runs[0].2;
    let after = runs[1].2;
    assert!(
        before.y + before.height <= table.y + 0.5 || before.x + before.width <= table.x + 0.5,
        "앞 텍스트는 표 앞: {before:?}, {table:?}"
    );
    assert!(
        after.y >= table.y + table.height - 0.5 || after.x >= table.x + table.width - 0.5,
        "뒤 텍스트는 표 뒤: {after:?}, {table:?}"
    );
}
