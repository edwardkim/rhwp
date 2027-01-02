//! 검사 유형: 관계형·고정형.
//! 주석 갱신 2027-01-02T15:23:15+09:00. 새 파일.
//! 2027-01-02 한글 독립 Print(주 문서 2024), 96 DPI, 2px 보정 전 실루엣 일치율(Native / fresh WASM).
//! side-wrap-following-table 18쪽 전쪽 최저 100.00/100.00%. 모든 쪽이 100%다.
//! 36376848_gyeoljae.hwpx 1쪽(한글 2024) 전쪽 최저 96.39/96.32%.
//! 1쪽 96.39/96.32%
//! 인쇄본은 pdf/, 쪽별 원값은 mydocs/pr/assets/side-wrap-following-table/ 참조.
//!
//! 어울림 표가 있는 문단에 글자처럼 취급한 수식·그림·도형을 넣었을 때, 그 개체와 캡션, 뒤 글이
//! 표와 겹치지 않고 편집 화면과 저장한 뒤 다시 연 HWP·HWPX에서 한글과 같은 자리에 놓이는지 본다. 기대값은 같은 문서를
//! 한글 2024로 인쇄해 잰 글줄 가운데(px, 96dpi)다.

use rhwp::wasm_api::HwpDocument;

const PNG: &[u8] = &[
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0,
    0, 0, 31, 21, 196, 137, 0, 0, 0, 13, 73, 68, 65, 84, 120, 218, 99, 100, 248, 207, 80, 15, 0, 3,
    134, 1, 128, 90, 52, 125, 107, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
];

/// 「앞 글」, 두 행짜리 어울림 표가 든 문단(`host` 가 비면 빈 문단), 「뒤 글」, 「끝 글」.
fn document(width: u32, host: &str) -> HwpDocument {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().unwrap();
    doc.insert_text_native(0, 0, 0, "앞 글").unwrap();
    for para in 0..3 {
        let at = if para == 0 { 3 } else { 0 };
        doc.split_paragraph_native(0, para, at, None).unwrap();
    }
    let result = doc
        .create_table_ex_native(0, 1, 0, 2, 1, false, Some(&[width]), Some(&[1000, 1000]))
        .unwrap();
    let table = serde_json::from_str::<serde_json::Value>(&result).unwrap()["controlIdx"]
        .as_u64()
        .unwrap() as usize;
    let props = serde_json::json!({
        "textWrap": "Square", "vertRelTo": "Para", "horzRelTo": "Column", "treatAsChar": false,
    });
    doc.set_table_properties_native(0, 1, table, &props.to_string())
        .unwrap();
    if !host.is_empty() {
        doc.insert_text_native(0, 1, 1, host).unwrap();
    }
    doc.insert_text_native(0, 2, 0, "뒤 글").unwrap();
    doc.insert_text_native(0, 3, 0, "끝 글").unwrap();
    doc
}

fn line_center(doc: &HwpDocument, text: &str) -> f64 {
    let layout: serde_json::Value =
        serde_json::from_str(&doc.get_page_text_layout_native(0).unwrap()).unwrap();
    let runs = layout["runs"].as_array().unwrap();
    let first = text.chars().next().unwrap();
    let run = runs
        .iter()
        .find(|run| run["text"].as_str().unwrap().starts_with(first))
        .unwrap();
    run["y"].as_f64().unwrap() + run["h"].as_f64().unwrap() / 2.0
}

/// 1쪽의 표와 넣은 개체의 상자(왼쪽, 위, 오른쪽, 아래). 도형은 컨트롤 목록에 없어 그려진 네모를 본다.
fn boxes(doc: &HwpDocument, kind: &str) -> ([f64; 4], [f64; 4]) {
    let layout: serde_json::Value =
        serde_json::from_str(&doc.get_page_control_layout_native(0).unwrap()).unwrap();
    let find = |kind: &str| {
        let control = layout["controls"]
            .as_array()
            .unwrap()
            .iter()
            .find(|control| control["type"] == kind)
            .unwrap_or_else(|| panic!("{kind} 없음"));
        let [x, y, w, h] = ["x", "y", "w", "h"].map(|key| control[key].as_f64().unwrap());
        [x, y, x + w, y + h]
    };
    let object = if kind == "shape" {
        drawn_square(doc)
    } else {
        find(kind)
    };
    (find("table"), object)
}

/// 1쪽 SVG에서 한 변이 40px인 네모의 상자.
fn drawn_square(doc: &HwpDocument) -> [f64; 4] {
    let svg = doc.render_page_svg_native(0).unwrap();
    let number = |tag: &str, name: &str| -> f64 {
        let from = tag.find(&format!(" {name}=\"")).unwrap() + name.len() + 3;
        tag[from..].split('"').next().unwrap().parse().unwrap()
    };
    svg.split("<rect")
        .skip(1)
        .map(|rest| {
            let tag = rest.split('>').next().unwrap();
            ["x", "y", "width", "height"].map(|name| number(tag, name))
        })
        .find(|[_, _, width, height]| (width - 40.0).abs() < 0.1 && (height - 40.0).abs() < 0.1)
        .map(|[x, y, width, height]| [x, y, x + width, y + height])
        .expect("도형이 그려지지 않음")
}

/// `lines` 는 글줄의 첫 글자와 한글의 글줄 가운데.
fn check(doc: &HwpDocument, width: u32, kind: &str, lines: &[(&str, f64)]) {
    let hwp = HwpDocument::from_bytes(&doc.export_hwp_with_adapter_snapshot().unwrap()).unwrap();
    let hwpx = HwpDocument::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
    for (screen, doc) in [
        ("편집 화면", doc),
        ("HWP로 다시 열기", &hwp),
        ("HWPX로 다시 열기", &hwpx),
    ] {
        let (table, object) = boxes(doc, kind);
        assert!(
            object[1] >= table[3] || object[0] >= table[2],
            "{screen} {width} {kind}: 표 {table:?}와 개체 {object:?}가 겹친다"
        );
        for &(text, hancom) in lines {
            let drawn = line_center(doc, text);
            assert!(
                (drawn - hancom).abs() < 1.0,
                "{screen} {width} {kind} {text}: 화면 {drawn}, 한글 {hancom}"
            );
        }
    }
}

/// 표 문단의 `at` 자리에 3000HWPUNIT 정사각형 그림을 넣는다.
fn insert_picture(doc: &mut HwpDocument, at: usize, props: &str) {
    let result = doc
        .insert_picture_native(
            0,
            1,
            at,
            &[],
            PNG,
            3000,
            3000,
            1,
            1,
            "png",
            "그림",
            None,
            None,
        )
        .unwrap();
    let picture = serde_json::from_str::<serde_json::Value>(&result).unwrap()["controlIdx"]
        .as_u64()
        .unwrap() as usize;
    doc.set_picture_properties_native(0, 1, picture, props)
        .unwrap();
}

/// 표가 단을 꽉 채우면 수식은 표 아래 줄에, 좁으면 표 오른쪽에 놓인다.
#[test]
fn an_inline_equation_keeps_clear_of_the_side_wrapped_table() {
    for (width, following, last) in [(42520, 225.6, 246.9), (20000, 183.9, 205.2)] {
        let mut doc = document(width, "");
        doc.insert_equation_native(0, 1, 1, "x^2 + y^2 = z^2", 1000, 0)
            .unwrap();
        check(
            &doc,
            width,
            "equation",
            &[("뒤 글", following), ("끝 글", last)],
        );
    }
}

/// 그림도 같다. 뒤 글은 그림이 놓인 줄 아래에서 시작한다.
#[test]
fn an_inline_picture_keeps_clear_of_the_side_wrapped_table() {
    for (width, following, last) in [(42520, 250.1, 271.3), (20000, 208.3, 229.8)] {
        let mut doc = document(width, "");
        insert_picture(&mut doc, 1, r#"{"treatAsChar":true}"#);
        check(
            &doc,
            width,
            "image",
            &[("뒤 글", following), ("끝 글", last)],
        );
    }
}

/// 캡션도 그림과 함께 움직이고, 뒤 글은 캡션까지 비켜 놓인다.
#[test]
fn a_picture_caption_moves_with_its_picture() {
    for (width, direction, caption, following, last) in [
        (42520, "Bottom", 245.9, 267.2, 288.4),
        (42520, "Top", 202.1, 267.2, 288.4),
        (20000, "Top", 160.4, 225.5, 246.7),
        (20000, "Bottom", 204.4, 225.7, 247.0),
        (42520, "Right", 202.1, 250.1, 271.3),
        (20000, "Left", 160.4, 208.3, 229.8),
    ] {
        let mut doc = document(width, "");
        let props = serde_json::json!({
            "treatAsChar": true, "hasCaption": true, "captionDirection": direction,
            "captionWidth": 3000, "captionSpacing": 283,
        });
        insert_picture(&mut doc, 1, &props.to_string());
        check(
            &doc,
            width,
            "image",
            &[("그림", caption), ("뒤 글", following), ("끝 글", last)],
        );
    }
}

/// 도형도 그림과 같은 자리에 놓인다.
#[test]
fn an_inline_shape_keeps_clear_of_the_side_wrapped_table() {
    for (width, following, last) in [(42520, 250.3, 271.6), (20000, 208.6, 230.0)] {
        let mut doc = document(width, "");
        doc.create_shape_control_native(
            0,
            1,
            1,
            3000,
            3000,
            0,
            0,
            true,
            "TopAndBottom",
            "rectangle",
            false,
            false,
            &[],
        )
        .unwrap();
        check(
            &doc,
            width,
            "shape",
            &[("뒤 글", following), ("끝 글", last)],
        );
    }
}

/// 표 문단에 글이 있어도 같다. 글줄 기록이 없는 HWPX로 다시 연 화면도 편집 화면과 같다.
#[test]
fn objects_after_text_keep_clear_of_the_side_wrapped_table() {
    let mut doc = document(42520, "본문 글");
    doc.insert_equation_native(0, 1, 5, "x^2 + y^2 = z^2", 1000, 0)
        .unwrap();
    check(
        &doc,
        42520,
        "equation",
        &[("뒤 글", 225.9), ("끝 글", 247.1)],
    );
    let mut doc = document(20000, "본문 글");
    insert_picture(&mut doc, 5, r#"{"treatAsChar":true}"#);
    check(&doc, 20000, "image", &[("뒤 글", 208.6), ("끝 글", 230.0)]);
}

/// 자리차지 표는 글줄을 비키게 하지 않는다. 그 표가 달린 글 문단에 수식을 넣어도 글 조각은 저장 전후에 같다.
#[test]
fn text_beside_an_equation_under_a_top_and_bottom_table_reopens_unchanged() {
    let bytes = std::fs::read("samples/task2279/36376848_gyeoljae.hwpx").unwrap();
    let mut doc = HwpDocument::from_bytes(&bytes).unwrap();
    doc.insert_equation_native(0, 0, 0, "a+b", 1000, 0).unwrap();
    let runs = |doc: &HwpDocument| {
        let layout: serde_json::Value =
            serde_json::from_str(&doc.get_page_text_layout_native(0).unwrap()).unwrap();
        let of = |run: &serde_json::Value| {
            let px = |key: &str| run[key].as_f64().unwrap();
            (run["text"].to_string(), px("x"), px("y"))
        };
        layout["runs"]
            .as_array()
            .unwrap()
            .iter()
            .map(of)
            .collect::<Vec<_>>()
    };
    let edited = runs(&doc);
    for (format, saved) in [
        ("HWP", doc.export_hwp_native().unwrap()),
        ("HWPX", doc.export_hwpx_native().unwrap()),
    ] {
        let reopened = runs(&HwpDocument::from_bytes(&saved).unwrap());
        assert_eq!(edited, reopened, "{format}");
    }
}
