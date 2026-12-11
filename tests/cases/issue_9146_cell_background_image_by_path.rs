//! 고정형·관계형: 칸 배경 그림 넣기·지우기(`setCellBackgroundImage[ByPath]`·
//! `clearCellBackgroundImage[ByPath]`)가 본문 표와 표 안의 표 칸에서 한/글 2022 와 같은
//! 칸 테두리·그림 채우기(크기에 맞추어, 밝기·대비 0, 원래 그림)·그림 바이트를 만들고, 다른 칸과
//! 본문, 되돌리기, 반복 저장(HWP·HWPX) 결과를 보존하는지 검사한다.
//! 주석 갱신: 2026-12-10 KST (+09:00). 새 파일.
//! 시각 측정: 비해당 — 조판·렌더러 코드를 바꾸지 않으며 칸이 가리키는 BorderFill 만 바꾼다.
//! 화면 좌표는 고정하지 않는다. 그림이 그려지는지는 SVG 에 그림 요소가 생기는지로만 본다.
//! 고정형 기대값은 아래 한/글 2022 저장본의 칸별 BorderFill(테두리·대각선·그림 채우기 속성)과
//! 그림 바이트, BinData 수다.
//! 입력: `tests/fixtures/issue_9146/cell_bg_base.hwpx` — 한/글 2022 를 pyhwpx 자동화로 조작해
//! 만든 합성 견본(본문 BODYA / 바깥 2×2 글자처럼 취급 표 CA·CB·CC·CD / BODYZ, 칸 CA 의 둘째
//! 문단에 안쪽 2×2 표 n0..n3). `cell_bg_hancom2022_*.hwpx` 는 같은 견본에서 칸을 블록으로 잡고
//! 한/글 자체 동작 `InsertBackgroundPicture("SelectedCell", 그림, 넣음, 크기에 맞추어)`·
//! `InsertBackgroundPicture("SelectedCellDelete")` 를 자동화로 실행해 저장한 독립 기대값이다.
//! 그림 `cell_bg_fill_a.png`·`cell_bg_fill_b.png` 는 같은 스크립트가 만든 가짜 그림(단색 바탕 +
//! 도형)이다. 작성자 정보(creator·lastsaveby)는 지웠다.
//!
//! 한/글과 다른 점: 한/글은 저장할 때 쓰지 않는 BorderFill 을 버린다. rhwp 는 BorderFill 을
//! 지우지 않는 기존 계약(`setCellProperties` 와 같음)을 따르므로, 그림을 지우거나 바꾼 뒤에도
//! 앞 그림 BorderFill 이 목록에 남고 그 그림이 저장본에 남는다. 이 검사는 칸이 가리키는 값만
//! 한/글과 대조하고, 그 차이는 고정하지 않는다.

use rhwp::document_core::DocumentCore;
use rhwp::model::border_paint::{CellBorderPaint, CellSide};
use rhwp::model::control::Control;
use rhwp::model::shape::{RectangleShape, ShapeObject};
use rhwp::model::style::{FillType, ImageFillMode};
use rhwp::model::table::Table;
use serde_json::Value;

type Path = Vec<(usize, usize, usize)>;

/// 견본 본문에서 바깥 표가 든 문단.
const OUTER_PARA: usize = 1;
/// 바깥 칸 CB — 본문 표(깊이 1) 대상.
const CB: usize = 1;
/// 안쪽 표 칸 n1 — 표 안의 표(깊이 2) 대상.
const N1: usize = 1;

fn fixture(name: &str) -> Vec<u8> {
    let path = format!(
        "{}/tests/fixtures/issue_9146/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn open(name: &str) -> DocumentCore {
    DocumentCore::from_bytes(&fixture(name)).expect("open fixture")
}

fn base() -> DocumentCore {
    open("cell_bg_base.hwpx")
}

fn hancom(case: &str) -> DocumentCore {
    open(&format!("cell_bg_hancom2022_{case}.hwpx"))
}

fn image_a() -> Vec<u8> {
    fixture("cell_bg_fill_a.png")
}

fn image_b() -> Vec<u8> {
    fixture("cell_bg_fill_b.png")
}

fn json(s: &str) -> Value {
    serde_json::from_str(s).expect("json answer")
}

/// 칸 CA 둘째 문단의 안쪽 표.
fn inner() -> Path {
    vec![(0, 0, 1), (0, 0, 0)]
}

/// 본문 바깥 표(깊이 1 경로).
fn outer() -> Path {
    vec![(0, 0, 0)]
}

fn outer_table(doc: &DocumentCore) -> &Table {
    match &doc.document().sections[0].paragraphs[OUTER_PARA].controls[0] {
        Control::Table(t) => t,
        _ => panic!("outer table"),
    }
}

fn inner_table(doc: &DocumentCore) -> &Table {
    match &outer_table(doc).cells[0].paragraphs[1].controls[0] {
        Control::Table(t) => t,
        _ => panic!("inner table"),
    }
}

/// BorderFill 의 뜻: 테두리·대각선·중심선과 채우기. 그림은 BinData 번호 대신 바이트로 적는다.
/// HWPX `TOTAL` 과 HWP 5 는 모두 「크기에 맞추어」라 같은 값으로 적는다.
fn border_fill_meaning(doc: &DocumentCore, id: u16) -> String {
    let d = doc.document();
    let bf = &d.doc_info.border_fills[usize::from(id) - 1];
    let fill = match (&bf.fill.fill_type, &bf.fill.image) {
        (FillType::Image, Some(image)) => {
            let mode = match image.fill_mode {
                ImageFillMode::Total => ImageFillMode::FitToSize,
                mode => mode,
            };
            let bytes = d.bin_data_content[usize::from(image.bin_data_id) - 1]
                .data
                .load();
            format!(
                "image {mode:?} b{} c{} e{} alpha{} bytes{bytes:?}",
                image.brightness, image.contrast, image.effect, bf.fill.alpha
            )
        }
        (kind, _) => format!("{kind:?} {:?}", bf.fill.solid),
    };
    format!(
        "{:?} {:?} {:?} | {fill}",
        bf.borders, bf.diagonal, bf.center_line
    )
}

/// 바깥 표·안쪽 표 모든 칸의 (이름, BorderFill 뜻).
fn cells_view(doc: &DocumentCore) -> Vec<(String, String)> {
    let mut view = Vec::new();
    for (name, table) in [("outer", outer_table(doc)), ("inner", inner_table(doc))] {
        for (i, cell) in table.cells.iter().enumerate() {
            view.push((
                format!("{name}[{i}]"),
                border_fill_meaning(doc, cell.border_fill_id),
            ));
        }
    }
    view
}

/// 문서가 가진 그림 바이트(순서대로).
fn bin_data(doc: &DocumentCore) -> Vec<Vec<u8>> {
    doc.document()
        .bin_data_content
        .iter()
        .map(|c| c.data.load())
        .collect()
}

fn body_text(doc: &DocumentCore) -> Vec<String> {
    doc.document().sections[0]
        .paragraphs
        .iter()
        .map(|p| p.text.clone())
        .collect()
}

fn sections_and_border_fills(doc: &DocumentCore) -> String {
    let d = doc.document();
    format!("{:?}\n{:?}", d.sections, d.doc_info.border_fills)
}

/// 구역과 DocInfo 의 BorderFill·BinData 목록 — 거절이 아무것도 바꾸지 않았는지 볼 때 쓴다.
fn snapshot(doc: &DocumentCore) -> String {
    let d = doc.document();
    format!(
        "{:?}\n{:?}\n{}",
        d.sections,
        d.doc_info.border_fills,
        d.bin_data_content.len()
    )
}

fn reopened(bytes: &[u8]) -> DocumentCore {
    DocumentCore::from_bytes(bytes).expect("reopen")
}

fn hwpx_saved(doc: &DocumentCore) -> DocumentCore {
    reopened(&doc.export_hwpx_native().expect("export hwpx"))
}

fn set(doc: &mut DocumentCore, path: &Path, cell: usize, image: &[u8]) -> Value {
    json(
        &doc.set_cell_background_image_by_path_native(0, OUTER_PARA, path, cell, image, "png")
            .expect("set background image"),
    )
}

fn clear(doc: &mut DocumentCore, path: &Path, cell: usize) -> Value {
    json(
        &doc.clear_cell_background_image_by_path_native(0, OUTER_PARA, path, cell)
            .expect("clear background image"),
    )
}

/// 저장본을 한/글 저장본과 대조한다: 칸별 BorderFill 뜻, 본문 글.
fn assert_cells_match(doc: &DocumentCore, expected: &DocumentCore, why: &str) {
    let saved = hwpx_saved(doc);
    assert_eq!(cells_view(&saved), cells_view(expected), "{why}: cells");
    assert_eq!(body_text(&saved), body_text(expected), "{why}: body");
}

/// 칸 값에 더해 저장본의 그림 바이트 목록과 BorderFill 수까지 한/글과 같은지.
fn assert_file_matches(doc: &DocumentCore, expected: &DocumentCore, why: &str) {
    assert_cells_match(doc, expected, why);
    let saved = hwpx_saved(doc);
    assert_eq!(bin_data(&saved), bin_data(expected), "{why}: BinData");
    assert_eq!(
        saved.document().doc_info.border_fills.len(),
        expected.document().doc_info.border_fills.len(),
        "{why}: BorderFill count"
    );
}

#[test]
fn set_matches_hancom_2022() {
    // 본문 표 칸 CB.
    let mut doc = base();
    let r = set(&mut doc, &outer(), CB, &image_a());
    assert_eq!(r["changes"].as_array().map(Vec::len), Some(1), "{r}");
    assert_eq!(r["binDataId"], 1, "{r}");
    assert_file_matches(&doc, &hancom("set_flat"), "flat cell");

    // 표 안의 표 칸 n1.
    let mut doc = base();
    set(&mut doc, &inner(), N1, &image_a());
    assert_file_matches(&doc, &hancom("set_nested"), "nested cell");
    assert_eq!(
        inner_table(&doc).cells[0].border_fill_id,
        inner_table(&base()).cells[0].border_fill_id,
        "the neighbour cell keeps its border fill"
    );
}

#[test]
fn the_same_image_in_two_cells_shares_one_bin_data() {
    // 한/글: 같은 그림을 두 칸에 넣으면 그림 하나·BorderFill 하나를 함께 쓴다.
    let mut doc = base();
    let first = set(&mut doc, &outer(), CB, &image_a());
    let second = set(&mut doc, &inner(), N1, &image_a());
    assert_eq!(first["binDataId"], second["binDataId"]);
    assert_eq!(
        second["borderFillLenBefore"],
        doc.document().doc_info.border_fills.len(),
        "the second cell reuses the first image border fill: {second}"
    );
    assert_eq!(doc.document().bin_data_content.len(), 1);
    assert_file_matches(&doc, &hancom("set_two_same"), "two cells");
}

#[test]
fn replacing_an_image_matches_hancom_cells() {
    let mut doc = base();
    set(&mut doc, &inner(), N1, &image_a());
    set(&mut doc, &inner(), N1, &image_b());
    // 칸은 한/글처럼 새 그림을 가리킨다. 앞 그림 BorderFill 은 목록에 남는다(머리 주석).
    assert_cells_match(&doc, &hancom("set_replace"), "replace");
}

#[test]
fn clear_matches_hancom_2022() {
    // 한/글이 그림을 넣어 저장한 문서를 열어 지운다.
    let mut doc = hancom("set_nested");
    let r = clear(&mut doc, &inner(), N1);
    assert_eq!(r["changes"].as_array().map(Vec::len), Some(1), "{r}");
    assert!(r.get("binDataId").is_none(), "{r}");
    assert_cells_match(&doc, &hancom("clear_nested"), "clear nested");

    // 같은 그림을 쓰는 두 칸 중 하나만 지우면 그림은 남는다 — 저장본 전체가 한/글과 같다.
    let mut doc = hancom("set_two_same");
    clear(&mut doc, &outer(), CB);
    assert_file_matches(&doc, &hancom("clear_one_of_two"), "clear one of two");

    // rhwp 에서 넣은 그림을 지우면 칸은 넣기 전 BorderFill 로 돌아간다.
    let mut doc = base();
    let before = outer_table(&doc).cells[CB].border_fill_id;
    set(&mut doc, &outer(), CB, &image_a());
    let r = clear(&mut doc, &outer(), CB);
    assert_eq!(outer_table(&doc).cells[CB].border_fill_id, before, "{r}");
    assert_eq!(cells_view(&doc), cells_view(&base()));
}

#[test]
fn clearing_a_cell_without_an_image_changes_nothing() {
    let mut doc = base();
    let before = snapshot(&doc);
    let r = clear(&mut doc, &inner(), 2);
    assert_eq!(r["changes"], serde_json::json!([]), "{r}");
    let r = clear(&mut doc, &outer(), CB);
    assert_eq!(r["changes"], serde_json::json!([]), "{r}");
    assert_eq!(snapshot(&doc), before);
}

#[test]
fn a_one_step_path_is_the_flat_call() {
    let mut by_path = base();
    let mut flat = base();
    let a = by_path
        .set_cell_background_image_by_path_native(
            0,
            OUTER_PARA,
            &[(0, 0, 0)],
            CB,
            &image_a(),
            "png",
        )
        .expect("set by path");
    let b = flat
        .set_cell_background_image_native(0, OUTER_PARA, 0, CB, &image_a(), "png")
        .expect("flat set");
    assert_eq!(a, b, "set answer");
    assert_eq!(snapshot(&by_path), snapshot(&flat), "set document");

    let a = by_path
        .clear_cell_background_image_by_path_native(0, OUTER_PARA, &[(0, 0, 0)], CB)
        .expect("clear by path");
    let b = flat
        .clear_cell_background_image_native(0, OUTER_PARA, 0, CB)
        .expect("flat clear");
    assert_eq!(a, b, "clear answer");
    assert_eq!(snapshot(&by_path), snapshot(&flat), "clear document");
}

/// 되돌리기: `setCellProperties` 와 같이 전 id 대입 + 덧붙인 BorderFill 꼬리 자르기.
fn undo(doc: &mut DocumentCore, path: &Path, answer: &Value) {
    let cells: Vec<Value> = answer["changes"]
        .as_array()
        .expect("changes")
        .iter()
        .map(|c| serde_json::json!({"cellIdx": c["cellIdx"], "id": c["beforeId"]}))
        .collect();
    let payload = serde_json::json!({"cells": cells}).to_string();
    doc.apply_cell_border_fill_ids_by_path_native(0, OUTER_PARA, path, &payload)
        .expect("restore ids");
    let tails = serde_json::json!({
        "fromLen": answer["borderFillLenBefore"],
        "dirtyWas": answer["docInfoDirtyBefore"],
    })
    .to_string();
    doc.remove_border_fill_tails_native(&tails)
        .expect("remove tails");
}

#[test]
fn set_and_clear_undo_and_redo() {
    for (path, cell, why) in [(outer(), CB, "flat"), (inner(), N1, "nested")] {
        let mut doc = base();
        let original = sections_and_border_fills(&doc);
        let r = set(&mut doc, &path, cell, &image_a());
        let set_view = cells_view(&doc);
        undo(&mut doc, &path, &r);
        assert_eq!(
            sections_and_border_fills(&doc),
            original,
            "{why}: undo restores cells and border fills"
        );
        // 되돌린 뒤 저장하면 참조가 끊긴 그림은 빠진다.
        let saved = hwpx_saved(&doc);
        assert!(bin_data(&saved).is_empty(), "{why}: no image after undo");
        assert_eq!(cells_view(&saved), cells_view(&base()), "{why}: saved undo");

        // 다시 실행 = 같은 호출.
        set(&mut doc, &path, cell, &image_a());
        assert_eq!(cells_view(&doc), set_view, "{why}: redo");
        assert_file_matches(
            &doc,
            &hancom(if why == "flat" {
                "set_flat"
            } else {
                "set_nested"
            }),
            &format!("{why}: redo"),
        );

        // 지우기 되돌리기.
        let r = clear(&mut doc, &path, cell);
        undo(&mut doc, &path, &r);
        assert_eq!(cells_view(&doc), set_view, "{why}: undo clear");
    }
}

fn put_drawn_border(doc: &mut DocumentCore) {
    let mut piece = RectangleShape::default();
    piece.common.cell_border_paint = Some(CellBorderPaint {
        side: CellSide::Left,
        source_id: 1,
        sides: 0,
        cell_pen: None,
    });
    let Control::Table(outer) =
        &mut doc.document_mut().sections[0].paragraphs[OUTER_PARA].controls[0]
    else {
        panic!("outer table");
    };
    let Control::Table(t) = &mut outer.cells[0].paragraphs[1].controls[0] else {
        panic!("inner table");
    };
    t.cells[0].paragraphs[0]
        .controls
        .push(Control::Shape(Box::new(ShapeObject::Rectangle(piece))));
}

fn refused(doc: &mut DocumentCore, path: &Path, cell: usize, image: &[u8], why: &str) {
    let before = snapshot(doc);
    assert!(
        doc.set_cell_background_image_by_path_native(0, OUTER_PARA, path, cell, image, "png")
            .is_err(),
        "{why}: set is refused"
    );
    assert_eq!(snapshot(doc), before, "{why}: set changes nothing");
    if !image.is_empty() {
        assert!(
            doc.clear_cell_background_image_by_path_native(0, OUTER_PARA, path, cell)
                .is_err(),
            "{why}: clear is refused"
        );
        assert_eq!(snapshot(doc), before, "{why}: clear changes nothing");
    }
}

#[test]
fn refused_edits_change_nothing() {
    let mut doc = base();
    refused(&mut doc, &outer(), CB, &[], "empty image (flat)");
    refused(&mut doc, &inner(), N1, &[], "empty image (nested)");
    refused(&mut doc, &outer(), 9, &image_a(), "no such cell (flat)");
    refused(&mut doc, &inner(), 9, &image_a(), "no such cell (nested)");
    let wrong: [(&str, Path); 6] = [
        ("empty path", vec![]),
        ("no such control", vec![(0, 0, 1), (3, 0, 0)]),
        ("no such outer cell", vec![(0, 9, 1), (0, 0, 0)]),
        ("no such cell paragraph", vec![(0, 0, 9), (0, 0, 0)]),
        ("a paragraph without a table", vec![(0, 0, 0), (0, 0, 0)]),
        ("no such outer control", vec![(5, 0, 1), (0, 0, 0)]),
    ];
    for (why, path) in &wrong {
        refused(&mut doc, path, 0, &image_a(), why);
    }

    let mut doc = base();
    put_drawn_border(&mut doc);
    refused(&mut doc, &inner(), N1, &image_a(), "drawn borders");
}

/// 편집 → 저장 → 다시 열기 → 재저장 → 다시 열기 (HWP·HWPX 각각).
fn survives_double_roundtrip(doc: &DocumentCore, why: &str) {
    let edited = cells_view(doc);
    let pictures = bin_data(&hwpx_saved(doc));
    for (format, once) in [
        ("hwp", reopened(&doc.export_hwp_native().expect("hwp1"))),
        ("hwpx", reopened(&doc.export_hwpx_native().expect("hwpx1"))),
    ] {
        let twice = if format == "hwp" {
            reopened(&once.export_hwp_native().expect("hwp2"))
        } else {
            reopened(&once.export_hwpx_native().expect("hwpx2"))
        };
        for (round, saved) in [("1", &once), ("2", &twice)] {
            assert_eq!(cells_view(saved), edited, "{why}: {format} save {round}");
            assert_eq!(
                bin_data(saved),
                pictures,
                "{why}: {format} save {round} BinData"
            );
            assert_eq!(body_text(saved), body_text(doc), "{why}: {format} body");
        }
    }
}

#[test]
fn background_images_survive_repeated_saves() {
    let mut doc = base();
    set(&mut doc, &outer(), CB, &image_a());
    survives_double_roundtrip(&doc, "flat");

    let mut doc = base();
    set(&mut doc, &inner(), N1, &image_a());
    survives_double_roundtrip(&doc, "nested");

    let mut doc = base();
    set(&mut doc, &outer(), CB, &image_a());
    set(&mut doc, &inner(), N1, &image_b());
    survives_double_roundtrip(&doc, "two images");

    // 한/글 HWPX 저장본에서 읽은 그림은 편집하지 않아도 HWP 로 저장하면 바이트가 비는
    // 기존 동작이 있어(이 PR 밖), 지우기 왕복은 rhwp 에서 넣은 그림으로 본다.
    let mut doc = base();
    set(&mut doc, &outer(), CB, &image_a());
    set(&mut doc, &inner(), N1, &image_a());
    clear(&mut doc, &outer(), CB);
    survives_double_roundtrip(&doc, "clear one of two");
}

fn svg_images(doc: &DocumentCore) -> usize {
    doc.render_page_svg_native(0)
        .expect("render page")
        .matches("<image")
        .count()
}

#[test]
fn the_background_image_is_painted() {
    let base_images = svg_images(&base());
    for (path, cell, why) in [(outer(), CB, "flat"), (inner(), N1, "nested")] {
        let mut doc = base();
        set(&mut doc, &path, cell, &image_a());
        assert_eq!(svg_images(&doc), base_images + 1, "{why}: painted");
        clear(&mut doc, &path, cell);
        assert_eq!(svg_images(&doc), base_images, "{why}: cleared");
    }
}
