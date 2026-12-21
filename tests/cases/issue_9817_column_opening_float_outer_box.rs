//! #9817 단 첫 빈 호스트 표의 바깥 상자. 한컴 2020 Print의 괘선 원점을 검증한다.
use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::RenderNodeType;
use std::path::Path;

#[test]
fn opening_float_owns_offset_and_top_outer_margin() {
    // 각 원본의 저장 LINE_SEG는 앞 간격 뒤의 글줄을 가리키며 다음 저장 줄은
    // 단 위끝 + 세로 오프셋 + 두 바깥 여백 + 표 높이와 정확하게 일치한다.
    let cases = [
        ("06675_worker_welfare_indicators.hwp", 75, 2, 336, 300.31),
        ("06675_worker_welfare_indicators.hwp", 76, 2, 343, 350.50),
        ("06675_worker_welfare_indicators.hwp", 77, 2, 343, 151.2),
        (
            "06542_seongnam_management_evaluation.hwp",
            356,
            0,
            3878,
            434.25,
        ),
        (
            "06542_seongnam_management_evaluation.hwp",
            404,
            0,
            4254,
            115.9,
        ),
        ("06713_wage_arrears_relief.hwp", 163, 1, 1412, 146.6),
    ];
    for (file, page, section, paragraph, expected_top) in cases {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("samples/issue9817")
            .join(file);
        let document = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
        let tree = document.build_page_render_tree(page).unwrap();
        let mut pending = vec![&tree.root];
        let mut top = None;
        while let Some(node) = pending.pop() {
            if let RenderNodeType::Table(table) = &node.node_type {
                if table.section_index == Some(section)
                    && table.para_index == Some(paragraph)
                    && table.control_index == Some(0)
                {
                    top = Some(node.bbox.y);
                }
            }
            pending.extend(node.children.iter());
        }
        let actual_top = top.expect("원본 표가 지정 페이지에 있어야 한다");
        assert!(
            (actual_top - expected_top).abs() <= 1.0,
            "{file} p{}: {actual_top} vs {expected_top}",
            page + 1
        );
    }
}

#[test]
fn stored_serial_tables_and_later_float_keep_their_outer_origins() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue9817/06675_worker_welfare_indicators.hwp");
    let document = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    for (page, section, paragraph, control, expected) in [
        (0, 0, 0, 4, 154.96),
        (0, 0, 0, 5, 214.47),
        (236, 2, 1630, 0, 578.5),
        (324, 3, 12, 0, 240.5),
        (324, 3, 13, 0, 515.0),
        (326, 3, 25, 0, 215.1),
        (326, 3, 26, 0, 287.4),
        (326, 3, 27, 0, 546.5),
    ] {
        let tree = document.build_page_render_tree(page).unwrap();
        let mut pending = vec![&tree.root];
        let mut actual = None;
        while let Some(node) = pending.pop() {
            if let RenderNodeType::Table(table) = &node.node_type {
                if table.section_index == Some(section)
                    && table.para_index == Some(paragraph)
                    && table.control_index == Some(control)
                {
                    actual = Some(node.bbox.y);
                }
            }
            pending.extend(node.children.iter());
        }
        assert!((actual.expect("원본 표의 쪽 소속") - expected).abs() <= 1.0);
    }
}

#[test]
fn unstored_picture_consumes_its_own_before_spacing() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue9817/06713_wage_arrears_relief.hwp");
    let document = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    for (page, paragraph, expected_y) in [(25, 338, 331.48), (40, 447, 602.38), (47, 508, 652.73)] {
        let tree = document.build_page_render_tree(page).unwrap();
        let mut pending = vec![&tree.root];
        let mut actual = None;
        while let Some(node) = pending.pop() {
            if let RenderNodeType::Image(image) = &node.node_type {
                if image.section_index == Some(1)
                    && image.para_index == Some(paragraph)
                    && image.control_index == Some(0)
                {
                    actual = Some(node.bbox.y);
                }
            }
            pending.extend(node.children.iter());
        }
        let y = actual.expect("원본 글자취급 그림의 쪽 소속");
        assert!(
            (y - expected_y).abs() <= 1.0,
            "p{}: {y} vs {expected_y}",
            page + 1
        );
    }
}

#[test]
fn final_centered_cell_fragment_closes_at_the_source_outer_frame() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue9817/06713_wage_arrears_relief.hwp");
    let document = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    let tree = document.build_page_render_tree(124).unwrap();
    let mut pending = vec![&tree.root];
    let mut actual = None;
    while let Some(node) = pending.pop() {
        if let RenderNodeType::Table(table) = &node.node_type {
            if table.section_index == Some(1) && table.para_index == Some(1118) {
                actual = Some(node.bbox);
            }
        }
        pending.extend(node.children.iter());
    }
    let frame = actual.expect("원본 마지막 표 조각의 쪽 소속");
    assert!((frame.y - 134.09).abs() <= 1.0);
    assert!((frame.y + frame.height - 716.82).abs() <= 1.0, "{frame:?}");
}
