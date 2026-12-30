//! 관계형·고정형(전체 쪽수). 글상자·그림·OLE가 저장 줄에 놓이는 자리와 글줄·표의 쪽 소속(#11085~#11093).
//! 주석 갱신: 2026-12-30 16:36 KST (새 파일)
//! 측정: 2026-12-30, 한/글 2020 Print PDF와 96 DPI `silhouette_raw_match_percent`(색상 경계
//! 보정 전 2px 실루엣)로 비교했다. `Native / fresh WASM` 순서다.
//! - `scaled-box-and-unrotated-group.hwp`(#11085, 전체 4쪽) 전쪽 최저 99.75 / 99.60,
//!   대표 3쪽 99.79 / 99.60 (수정 전 Native 42.38)
//! - `picture-on-line-after-blank.hwp`(#11086, 전체 6쪽) 전쪽 최저 99.25 / 99.26,
//!   대표 4쪽 99.25 / 99.26 (수정 전 Native 13.63)
//! - `cell-picture-below-blank-line.hwp`(#11086, 전체 5쪽) 전쪽 최저 100.00 / 100.00,
//!   대표 3쪽 100.00 / 100.00 (수정 전 Native 94.71)
//! - `textbox-bullets-and-borders.hwp`(#11087, 전체 3쪽) 전쪽 최저 99.98 / 99.94,
//!   대표 3쪽 100.00 / 100.00 (수정 전 Native 59.69)
//! - `ole-in-group.hwp`(#11088, 전체 4쪽) 전쪽 최저 100.00 / 100.00,
//!   대표 3쪽 100.00 / 100.00 (수정 전 Native 61.55)
//! - `split-table-below-text-line.hwp`(#11089, 전체 5쪽) 전쪽 최저 99.99 / 99.98,
//!   대표 3쪽 99.99 / 99.98 (수정 전 Native 74.54)
//! - `host-lines-split-before-table.hwp`(#11090, 전체 5쪽) 전쪽 최저 99.84 / 99.79,
//!   대표 3쪽 99.98 / 99.95 (수정 전 Native 46.81)
//! - `host-line-on-page-after-table.hwp`(#11090, 전체 4쪽) 전쪽 최저 100.00 / 99.97,
//!   대표 4쪽 100.00 / 100.00 (수정 전 Native 74.69)
//! - `text-in-gap-above-table.hwp`(#11091, 전체 5쪽) 전쪽 최저 99.60 / 99.63,
//!   대표 3쪽 99.60 / 99.63 (수정 전 Native 54.38)
//! - `object-band-before-spacing.hwp`(#11092, 전체 2쪽) 전쪽 최저 100.00 / 99.67,
//!   대표 2쪽 100.00 / 99.67 (수정 전 Native 87.46)
//! - `float-on-rewound-line.hwpx`(#11093, 전체 4쪽) 전쪽 최저 99.95 / 99.79,
//!   대표 4쪽 99.95 / 99.79 (수정 전 Native 1.51)
//!
//! 증거: `mydocs/pr/assets/issue_11055/{native,wasm,base}/`.
//!
//! 견본은 공공 문서에서 문제가 난 문단만 남기고 글을 중립 문자로, 그림을 단색으로 바꾼 것이다.
//! 저장 줄과 개체 속성은 그대로다. 기준 PDF는 한/글 2020(11.0.0.9172)으로 Print했다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::model::paragraph::Paragraph;
use rhwp::model::shape::ShapeObject;
use rhwp::wasm_api::HwpDocument;
use serde_json::Value;

fn open(name: &str, pages: u32) -> HwpDocument {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue11085")
        .join(name);
    let doc = HwpDocument::from_bytes(&std::fs::read(path).expect("견본 읽기")).expect("견본 파싱");
    assert_eq!(
        doc.page_count(),
        pages,
        "{name}: 한/글 2020 Print 전체 쪽수"
    );
    doc
}

fn px(hwpunit: i32) -> f64 {
    f64::from(hwpunit) / 75.0
}

/// 본문 문단의 저장 줄 위치.
fn stored(doc: &HwpDocument, para: usize, line: usize) -> f64 {
    px(doc.document().sections[0].paragraphs[para].line_segs[line].vertical_pos)
}

fn children(node: &Value) -> impl Iterator<Item = &Value> {
    node["children"].as_array().into_iter().flatten()
}

fn top(node: &Value) -> f64 {
    node["bbox"]["y"].as_f64().expect("위끝")
}

fn bottom(node: &Value) -> f64 {
    top(node) + node["bbox"]["h"].as_f64().expect("높이")
}

fn page(doc: &HwpDocument, page: u32) -> Value {
    let tree = doc.get_page_render_tree(page - 1).expect("렌더 트리");
    serde_json::from_str(&tree).expect("JSON")
}

/// `kind` 자손. 표 안으로는 들어가지 않는다.
fn within<'a>(node: &'a Value, kind: &str) -> Vec<&'a Value> {
    children(node)
        .flat_map(|child| {
            if child["type"] == kind {
                vec![child]
            } else if child["type"] == "Table" {
                Vec::new()
            } else {
                within(child, kind)
            }
        })
        .collect()
}

/// 본문 문단 `para`의 첫 글줄.
fn line(tree: &Value, para: usize) -> &Value {
    within(tree, "TextLine")
        .into_iter()
        .find(|line| line["pi"] == para)
        .unwrap_or_else(|| panic!("문단 {para}의 글줄"))
}

/// 본문 문단 `para`의 `control`번 표.
fn table(tree: &Value, para: usize, control: usize) -> &Value {
    within(tree, "Table")
        .into_iter()
        .find(|table| table["pi"] == para && table["ci"] == control)
        .unwrap_or_else(|| panic!("문단 {para}의 표 {control}"))
}

/// 본문 문단 `para`의 모든 글줄 위끝.
fn line_tops(tree: &Value, para: usize) -> Vec<f64> {
    within(tree, "TextLine")
        .into_iter()
        .filter(|line| line["pi"] == para)
        .map(top)
        .collect()
}

/// 본문 위끝.
fn body_top(tree: &Value) -> f64 {
    top(within(tree, "Body")[0])
}

fn paragraph(doc: &HwpDocument, para: usize) -> &Paragraph {
    &doc.document().sections[0].paragraphs[para]
}

/// `parent` 바로 아래에 있는 `kind` 노드의 위끝.
fn child_tops(parent: &Value, kind: &str) -> Vec<f64> {
    children(parent)
        .filter(|node| node["type"] == kind)
        .map(top)
        .collect()
}

/// 표까지 들어가 `kind`를 바로 아래에 가진 노드.
fn parents<'a>(node: &'a Value, kind: &str, found: &mut Vec<&'a Value>) {
    if children(node).any(|child| child["type"] == kind) {
        found.push(node);
    }
    children(node).for_each(|child| parents(child, kind, found));
}

fn close(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= 1.0,
        "{what}: {actual:.1} != {expected:.1}"
    );
}

/// 묶음까지 들어가 모은 도형.
fn shapes(doc: &HwpDocument) -> Vec<&ShapeObject> {
    fn collect<'a>(shape: &'a ShapeObject, found: &mut Vec<&'a ShapeObject>) {
        found.push(shape);
        if let ShapeObject::Group(group) = shape {
            for child in &group.children {
                collect(child, found);
            }
        }
    }
    let mut found = Vec::new();
    for para in &doc.document().sections[0].paragraphs {
        for control in &para.controls {
            if let Control::Shape(shape) = control {
                collect(shape, &mut found);
            }
        }
    }
    found
}

fn saved_again(doc: &HwpDocument) -> HwpDocument {
    HwpDocument::from_bytes(&doc.export_hwp().expect("다시 저장")).expect("다시 열기")
}

/// #11085. 원본 크기에 배율을 곱한 높이가 프레임과 같은 글상자는 저장 줄 위끝에서 시작한다.
#[test]
fn scaled_box_starts_at_stored_line() {
    let doc = open("scaled-box-and-unrotated-group.hwp", 4);
    let tree = page(&doc, 3);
    let expected = body_top(&tree) + stored(&doc, 28, 0) - stored(&doc, 20, 0);
    assert!(
        within(&tree, "Rect")
            .into_iter()
            .any(|rect| (top(rect) - expected).abs() <= 1.0),
        "저장 줄 {expected:.1}에서 시작하는 글상자"
    );
}

/// #11085. 회전 행렬이 단위 행렬인 개체는 각도 필드가 남아 있어도 돌리지 않고, 값은 저장본에 남긴다.
#[test]
fn identity_rotation_matrix_ignores_leftover_angle() {
    let angles = |doc: &HwpDocument| {
        shapes(doc)
            .into_iter()
            .map(|shape| {
                let attr = shape.shape_attr();
                (attr.rotation_angle, attr.idle_rotation_angle)
            })
            .collect::<Vec<_>>()
    };
    let doc = open("scaled-box-and-unrotated-group.hwp", 4);
    let before = angles(&doc);
    assert!(
        before.iter().any(|(drawn, idle)| *drawn == 0 && *idle != 0),
        "돌리지 않는 각도 필드"
    );
    assert_eq!(angles(&saved_again(&doc)), before);
}

/// #11086. 둘째 줄이 소유한 그림은 앞의 공백 줄을 그림 높이만큼 늘리지 않는다.
#[test]
fn picture_on_second_line_keeps_blank_line_step() {
    let doc = open("picture-on-line-after-blank.hwp", 6);
    let tree = page(&doc, 4);
    let lines = line_tops(&tree, 39);
    assert_eq!(lines.len(), 2, "공백 줄과 그림 줄");
    close(
        lines[1] - lines[0],
        stored(&doc, 39, 1) - stored(&doc, 39, 0),
        "공백 줄의 걸음",
    );
    let picture = within(&tree, "Image")
        .into_iter()
        .find(|image| image["pi"] == 39)
        .expect("그림");
    close(top(picture), lines[1], "그림 위끝");
    assert!(
        top(line(&tree, 40)) >= bottom(picture),
        "뒤 문단은 그림 아래"
    );
}

/// #11086. 나뉜 표의 칸에서도 그림은 자기 저장 줄에 그린다.
#[test]
fn split_cell_picture_sits_on_its_stored_line() {
    let doc = open("cell-picture-below-blank-line.hwp", 5);
    let tree = page(&doc, 3);
    let mut cells = Vec::new();
    parents(&tree, "Image", &mut cells);
    let cell = cells
        .into_iter()
        .filter(|node| node["type"] == "Cell")
        .find(|cell| child_tops(cell, "TextLine").len() > 1)
        .expect("글과 그림이 함께 있는 칸");
    let lines = child_tops(cell, "TextLine");
    let picture = child_tops(cell, "Image")[0];
    close(picture, lines[lines.len() - 1], "그림과 마지막 줄");
    assert!(picture > lines[lines.len() - 2], "공백 줄 아래의 그림");
}

/// #11087. 글상자 안 문단도 배경, 아래 테두리, 글머리표를 자기 줄에 그린다.
#[test]
fn textbox_paragraphs_draw_bullets_and_borders() {
    let doc = open("textbox-bullets-and-borders.hwp", 3);
    let tree = page(&doc, 3);
    let mut boxes = Vec::new();
    parents(&tree, "TextLine", &mut boxes);
    let bulleted = boxes
        .into_iter()
        .filter(|node| node["type"] == "TextBox")
        .filter(|node| child_tops(node, "Line").len() == 3)
        .collect::<Vec<_>>();
    assert!(!bulleted.is_empty(), "아래 테두리가 셋인 글상자");
    assert!(
        bulleted
            .iter()
            .any(|node| child_tops(node, "Rect") == child_tops(node, "TextLine")),
        "줄마다 배경이 있는 글상자"
    );
    for text_box in bulleted {
        let lines = child_tops(text_box, "TextLine");
        assert_eq!(lines.len(), 3, "테두리마다 글줄 하나");
        for line in children(text_box).filter(|node| node["type"] == "TextLine") {
            let runs = within(line, "TextRun");
            let left = |run: &Value| run["bbox"]["x"].as_f64().expect("왼끝");
            assert!(left(runs[1]) > left(runs[0]) + 20.0, "글머리표 뒤의 글");
        }
    }
}

/// #11088. 묶음 안의 OLE는 미리보기를 그리고, 편집해 다시 저장해도 저마다의 원본을 가리킨다.
#[test]
fn grouped_ole_is_drawn_and_saved() {
    let records = |doc: &HwpDocument| {
        shapes(doc)
            .into_iter()
            .filter_map(|shape| match shape {
                ShapeObject::Ole(ole) => Some((ole.bin_data_id, ole.raw_tag_data.clone())),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let assert_drawn = |doc: &HwpDocument| {
        let tree = page(doc, 3);
        let mut hosts = Vec::new();
        parents(&tree, "RawSvg", &mut hosts);
        let drawn: usize = hosts
            .iter()
            .map(|host| child_tops(host, "RawSvg").len())
            .sum();
        assert_eq!(drawn, 2, "나란히 놓인 OLE 두 개");
    };
    let mut doc = open("ole-in-group.hwp", 4);
    let original = records(&doc);
    assert_eq!(
        original
            .iter()
            .map(|(id, bytes)| (*id, bytes.len()))
            .collect::<Vec<_>>(),
        [(2, 26), (3, 26)],
        "서로 다른 원본을 가리키는 OLE 두 개"
    );
    assert_drawn(&doc);
    for _ in 0..2 {
        doc.insert_text(0, 0, 0, "가").expect("본문 편집");
        doc = saved_again(&doc);
        assert_eq!(doc.page_count(), 4);
        assert_eq!(records(&doc), original, "다시 저장한 OLE");
        assert_drawn(&doc);
    }
}

/// #11089. 앞 글 문단 뒤에서 나뉘는 표는 그 글줄 아래에서 시작한다.
#[test]
fn split_table_stays_below_text_line() {
    let doc = open("split-table-below-text-line.hwp", 5);
    let tree = page(&doc, 3);
    let above = line(&tree, 20);
    let next = top(table(&tree, 21, 0));
    assert!(
        next >= bottom(above),
        "표 {next:.1}가 글줄 끝 {:.1}을 덮음",
        bottom(above)
    );
}

/// #11090. 저장 줄이 되감긴 호스트는 앞 줄을 앞 쪽에 남기고, 표를 되감긴 마지막 줄 아래에 둔다.
#[test]
fn rewound_host_lines_split_before_table() {
    let doc = open("host-lines-split-before-table.hwp", 5);
    let (before, after) = (page(&doc, 2), page(&doc, 3));
    assert_eq!(line_tops(&before, 7).len(), 2, "앞 쪽에 남은 줄");
    let lines = line_tops(&after, 7);
    assert_eq!(lines.len(), 2, "다음 쪽 줄");
    close(lines[0], body_top(&after), "되감긴 줄");
    let Control::Table(host) = &paragraph(&doc, 7).controls[0] else {
        panic!("자리차지 표");
    };
    let offset = host.common.vertical_offset as i32 + i32::from(host.outer_margin_top);
    // 표의 위 캡션이 세로 오프셋 자리에서 시작하고 표는 그 아래에 놓인다.
    let float = table(&after, 7, 0);
    assert!(top(float) >= lines[1] + px(offset), "마지막 줄 아래의 표");
    assert!(line_tops(&after, 8)[0] >= bottom(float), "표 뒤 문단");
}

/// #11090. 새 쪽 원점에 저장된 호스트 줄은 표를 앞 쪽에 두고 다음 쪽 첫 줄이 된다.
#[test]
fn host_line_opens_page_after_its_table() {
    let doc = open("host-line-on-page-after-table.hwp", 4);
    let (before, after) = (page(&doc, 3), page(&doc, 4));
    table(&before, 15, 0);
    assert!(line_tops(&before, 15).is_empty(), "앞 쪽에는 표만");
    close(top(line(&after, 15)), body_top(&after), "호스트 줄");
    close(
        top(line(&after, 16)) - top(line(&after, 15)),
        stored(&doc, 16, 0) - stored(&doc, 15, 0),
        "다음 문단",
    );
}

/// #11091. 표 위 틈에 든 문단은 표 아래 흐름을 더 밀지 않는다.
#[test]
fn text_in_gap_does_not_push_flow_below_table() {
    let doc = open("text-in-gap-above-table.hwp", 5);
    let tree = page(&doc, 2);
    let first = top(line(&tree, 5));
    for para in [6, 16, 18] {
        close(
            top(line(&tree, para)) - first,
            stored(&doc, para, 0) - stored(&doc, 5, 0),
            &format!("문단 {para}"),
        );
    }
    let next = page(&doc, 3);
    close(
        top(line(&next, 19)),
        body_top(&next) + stored(&doc, 19, 0),
        "다음 쪽 첫 문단",
    );
}

/// #11092. 앞 간격이 있는 다음 문단은 간격을 뺀 원점에서 시작하고, 개체는 그 원점에 매달린다.
#[test]
fn object_band_ends_at_next_paragraph_origin() {
    let doc = open("object-band-before-spacing.hwp", 2);
    let tree = page(&doc, 2);
    let above = &paragraph(&doc, 1).line_segs[0];
    let origin = body_top(&tree) + px(above.line_height + above.line_spacing);
    let Control::Shape(band) = &paragraph(&doc, 2).controls[0] else {
        panic!("장식 띠");
    };
    let expected = origin + px(band.common().vertical_offset as i32);
    let mut hosts = Vec::new();
    parents(&tree, "Rect", &mut hosts);
    let tops: Vec<f64> = hosts
        .iter()
        .flat_map(|host| child_tops(host, "Rect"))
        .collect();
    assert!(
        tops.iter().any(|y| (y - expected).abs() <= 1.0),
        "장식 띠 {expected:.1}: {tops:.1?}"
    );
}

/// #11093. 되감긴 둘째 줄의 자리차지 표는 첫 줄의 표 다음 쪽 위에서 세로 오프셋만큼 내려 시작한다.
#[test]
fn float_on_rewound_line_opens_next_page() {
    let doc = open("float-on-rewound-line.hwpx", 4);
    table(&page(&doc, 2), 3, 0);
    let tree = page(&doc, 3);
    let Control::Table(host) = &paragraph(&doc, 3).controls[1] else {
        panic!("자리차지 표");
    };
    let offset = host.common.vertical_offset as i32 + i32::from(host.outer_margin_top);
    let float = table(&tree, 3, 1);
    close(top(float), body_top(&tree) + px(offset), "표 위끝");
    assert!(
        children(float).any(|cell| cell["row"] == 0),
        "첫 행부터 놓인 표"
    );
}
