//! 검사 유형: 관계형·고정형. 문단 앞쪽에 그림이나 책갈피를 넣거나 지운 직후의 화면을 본다.
//! 주석 갱신 2026-12-28T12:29:51+09:00. 직전 파일 변경 2026-12-28T10:56:35+09:00 (2b2476f1c51f035914b27d7c6f0d7a6aa0e9844b).
//! 2026-12-28 독립 한컴 Print 대조. 96 DPI, 색상 경계 보정 전 2px 실루엣 일치율, Native / fresh WASM 순.
//! control-insert-refresh 전 1쪽 최저 99.99/100.00%.
//! footer-logos 전 9쪽 최저 96.70/96.69%.
//!   1쪽 99.38/99.45%, 2쪽 98.52/99.69%, 3쪽 98.98/99.41%, 4쪽 99.88/99.94%.
//!   5쪽 99.57/99.61%, 6쪽 98.03/98.05%, 7쪽 98.73/98.78%, 8쪽 99.97/99.98%.
//!   9쪽 96.70/96.69%.
//! startup 전 10쪽 최저 93.67/94.24%.
//!   1쪽 94.34/94.58%, 2쪽 93.67/94.24%, 3쪽 95.16/95.54%, 4쪽 97.19/97.32%.
//!   5쪽 99.88/99.96%, 6쪽 99.85/100.00%, 7쪽 99.81/99.98%, 8쪽 99.84/99.82%.
//!   9쪽 100.00/99.99%, 10쪽 99.73/99.73%.
//! line-reset 전 2쪽 최저 100.00/100.00%.
//!   1쪽 100.00/100.00%, 2쪽 100.00/100.00%.
//! sangju 전 8쪽 최저 99.89/99.91%.
//!   1쪽 99.93/99.96%, 2쪽 99.89/99.91%, 3쪽 99.92/99.96%, 4쪽 99.98/100.00%.
//!   5쪽 99.98/100.00%, 6쪽 99.95/99.98%, 7쪽 99.96/99.98%, 8쪽 99.97/100.00%.
//! float1510 전 1쪽 최저 100.00/100.00%.
//! nested-float 전 2쪽 최저 99.79/99.79%.
//!   1쪽 99.79/99.79%, 2쪽 99.90/99.92%.
//! growth 전 2쪽 최저 99.79/99.78%.
//!   1쪽 99.79/99.78%, 2쪽 99.90/99.93%.
//! square 전 1쪽 최저 100.00/100.00%.
//! exambank 전 1쪽 최저 100.00/100.00%.
//! 원본별 수치와 인쇄본 경로는 mydocs/pr/assets/layout9-20261228/{source-pages,inputs}.tsv 참조.
//! 인쇄 대조는 저장된 실물로 수행했다. 편집 조합은 아래 동작 검사로 별도 확인한다.
//! 글과 떨어진 자리의 그림과, 보이지 않는 책갈피·색인 표시는 다른 개체를 움직이지 않는다.
//! 그래서 기대값은 넣기 전 화면이다. 수정 전에는 그림이 두 번 그려지고 뒤 개체가 줄 앞으로
//! 가거나, 뒤 개체가 화면에서 사라졌다.

use rhwp::document_core::queries::{parse_bookmark_place, BookmarkPlace};
use rhwp::wasm_api::HwpDocument;

const PNG: &[u8] = include_bytes!("../../assets/logo/logo-16.png");
/// 앞쪽 개체와 뒤쪽 개체의 글자 위치.
const FRONT: usize = 6;
const BACK: usize = 20;
const BACKS: [&str; 4] = ["수식", "도형", "그림", "표"];

fn insert_picture(doc: &mut HwpDocument, at: usize) -> usize {
    let result = doc
        .insert_picture_native(
            0,
            0,
            at,
            &[],
            PNG,
            5000,
            1500,
            16,
            16,
            "png",
            "",
            Some(9000),
            Some(30000),
        )
        .unwrap();
    let result: serde_json::Value = serde_json::from_str(&result).unwrap();
    result["controlIdx"].as_u64().unwrap() as usize
}

/// 글 뒤쪽에 글자처럼 취급한 개체 하나를 둔 문서.
fn document(back: &str) -> HwpDocument {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().unwrap();
    doc.insert_text_native(0, 0, 0, "가나다라 마바사아 자차카타 파하가나 다라마바 사아")
        .unwrap();
    match back {
        "수식" => {
            doc.insert_equation_native(0, 0, BACK, "a over b", 1000, 0)
                .unwrap();
        }
        "도형" => {
            doc.create_shape_control_native(
                0,
                0,
                BACK,
                5000,
                1500,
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
        }
        "그림" => {
            let index = insert_picture(&mut doc, BACK);
            doc.set_picture_properties_native(0, 0, index, r#"{"treatAsChar":true}"#)
                .unwrap();
        }
        _ => {
            doc.create_table_ex_native(0, 0, BACK, 1, 1, true, Some(&[5000]), Some(&[1500]))
                .unwrap();
        }
    }
    doc
}

/// 화면에 놓인 개체의 종류와 자리(px).
fn boxes(doc: &HwpDocument) -> Vec<String> {
    let layout = doc.get_page_control_layout_native(0).unwrap();
    let layout: serde_json::Value = serde_json::from_str(&layout).unwrap();
    let mut boxes: Vec<String> = layout["controls"]
        .as_array()
        .unwrap()
        .iter()
        .map(|control| {
            let px = |key: &str| control[key].as_f64().unwrap();
            format!(
                "{} {:.1},{:.1} {:.1}x{:.1}",
                control["type"].as_str().unwrap(),
                px("x"),
                px("y"),
                px("w"),
                px("h")
            )
        })
        .collect();
    boxes.sort();
    boxes
}

/// 쪽 SVG. 글을 나눠 더하는 차례에 따라 좌표의 소수 끝자리가 달라져 셋째 자리까지만 견준다.
fn svg(doc: &HwpDocument) -> String {
    page_svg(doc, 0)
}

fn page_svg(doc: &HwpDocument, page: u32) -> String {
    let svg = doc.render_page_svg_native(page).unwrap();
    let mut rounded = String::with_capacity(svg.len());
    let mut rest = svg.as_str();
    while let Some(start) = rest.find(|c: char| c.is_ascii_digit()) {
        rounded.push_str(&rest[..start]);
        rest = &rest[start..];
        let end = rest
            .find(|c: char| !c.is_ascii_digit() && c != '.')
            .unwrap_or(rest.len());
        match rest[..end].parse::<f64>() {
            Ok(number) if rest[..end].contains('.') => {
                // `440`과 `440.0000000000001`을 같게 본다.
                let number = format!("{number:.3}");
                rounded.push_str(number.trim_end_matches('0').trim_end_matches('.'));
            }
            _ => rounded.push_str(&rest[..end]),
        }
        rest = &rest[end..];
    }
    rounded + rest
}

fn body() -> BookmarkPlace {
    parse_bookmark_place(r#"{"section":0,"para":0}"#).unwrap()
}

#[test]
fn a_picture_placed_away_from_the_text_leaves_later_objects_alone() {
    for back in BACKS {
        let mut doc = document(back);
        let (before, images) = (boxes(&doc), svg(&doc).matches("<image").count());
        assert_eq!(before.len(), 1, "{back}");
        insert_picture(&mut doc, FRONT);
        let mut after = boxes(&doc);
        assert_eq!(after.len(), 2, "{back}: {after:?}");
        after.retain(|item| *item != before[0]);
        assert_eq!(
            after.len(),
            1,
            "뒤 {back}의 자리: {before:?} → {:?}",
            boxes(&doc)
        );
        assert_eq!(svg(&doc).matches("<image").count(), images + 1, "{back}");
    }
}

/// 묶음 편집에서는 쪽 나눔을 묶음 끝으로 미룬다. 끝난 뒤의 화면은 하나씩 넣은 것과 같다.
#[test]
fn pictures_inserted_in_a_batch_draw_the_same() {
    for back in BACKS {
        let mut single = document(back);
        insert_picture(&mut single, FRONT);
        let mut batch = document(back);
        batch.begin_batch_native().unwrap();
        insert_picture(&mut batch, FRONT);
        batch.end_batch_native().unwrap();
        assert_eq!(boxes(&batch), boxes(&single), "{back}");
        assert_eq!(svg(&batch), svg(&single), "{back}");
    }
}

#[test]
fn invisible_marks_do_not_change_the_page() {
    type Edit = (&'static str, fn(&mut HwpDocument));
    let edits: [Edit; 4] = [
        ("책갈피", |doc| {
            doc.add_bookmark_native(0, 0, FRONT, "표지").unwrap();
        }),
        ("책갈피, 주소로", |doc| {
            doc.add_bookmark_at_native(&body(), FRONT, "표지").unwrap();
        }),
        ("블록 책갈피", |doc| {
            doc.add_block_bookmark_native(&body(), FRONT, 0, FRONT + 3, "표지")
                .unwrap();
        }),
        ("색인 표시", |doc| {
            doc.insert_index_mark_native(0, 0, FRONT, "낱말", "")
                .unwrap();
        }),
    ];
    for back in BACKS {
        for (name, edit) in edits {
            let mut doc = document(back);
            let before = svg(&doc);
            edit(&mut doc);
            assert!(svg(&doc) == before, "{name} 뒤 {back}: {:?}", boxes(&doc));
        }
    }
}

#[test]
fn removing_a_mark_does_not_change_the_page() {
    type Edit = (&'static str, fn(&mut HwpDocument), fn(&mut HwpDocument));
    fn mark_index(doc: &HwpDocument) -> usize {
        use rhwp::model::control::Control;
        doc.document().sections[0].paragraphs[0]
            .controls
            .iter()
            .position(|control| matches!(control, Control::Bookmark(_)))
            .unwrap()
    }
    fn add(doc: &mut HwpDocument) {
        doc.add_bookmark_native(0, 0, FRONT, "표지").unwrap();
    }
    let edits: [Edit; 3] = [
        ("책갈피", add, |doc| {
            let index = mark_index(doc);
            doc.delete_bookmark_native(0, 0, index).unwrap();
        }),
        ("책갈피, 주소로", add, |doc| {
            let index = mark_index(doc);
            doc.delete_bookmark_at_native(&body(), index).unwrap();
        }),
        (
            "색인 표시",
            |doc| {
                doc.insert_index_mark_native(0, 0, FRONT, "낱말", "")
                    .unwrap();
            },
            |doc| {
                doc.remove_index_mark_native(0, 0, FRONT).unwrap();
            },
        ),
    ];
    // 표는 뺀다. 표시와 표가 함께 든 문단은 저장 줄 없이 열리는데, 그때 줄이 표 높이를 담지
    // 않아 지우기 전 화면이 기대값이 되지 못한다. 이 검사가 보는 갱신과는 다른 원인이다.
    for back in BACKS.into_iter().filter(|back| *back != "표") {
        for (name, add, remove) in edits {
            // 저장본을 열어 표시가 이미 배치된 상태에서 지운다.
            let mut marked = document(back);
            add(&mut marked);
            let mut doc = HwpDocument::from_bytes(&marked.export_hwp_native().unwrap()).unwrap();
            let before = svg(&doc);
            remove(&mut doc);
            assert!(svg(&doc) == before, "{name} 뒤 {back}: {:?}", boxes(&doc));
        }
    }
}

/// 머리말과 각주 내용도 쪽 배치가 컨트롤 번호로 찾는다.
#[test]
fn a_mark_keeps_the_header_and_note_after_it() {
    type Edit = (&'static str, fn(&mut HwpDocument));
    let cases: [Edit; 3] = [
        ("머리말", |doc| {
            doc.create_header_footer_native(0, true, 0).unwrap();
            doc.insert_text_in_header_footer_native(0, true, 0, 0, 0, "머리글")
                .unwrap();
        }),
        ("각주", |doc| {
            doc.insert_footnote_native(0, 0, BACK).unwrap();
        }),
        ("미주", |doc| {
            doc.insert_endnote_native(0, 0, BACK).unwrap();
        }),
    ];
    for (name, insert) in cases {
        let mut doc = HwpDocument::create_empty();
        doc.create_blank_document_native().unwrap();
        doc.insert_text_native(0, 0, 0, "가나다라 마바사아 자차카타 파하가나 다라마바 사아")
            .unwrap();
        insert(&mut doc);
        let before = svg(&doc);
        doc.add_bookmark_native(0, 0, 0, "표지").unwrap();
        assert!(svg(&doc) == before, "{name}");
    }
}

/// 표 칸 안 문단의 각주도 같다. 각주는 그 표가 든 본문 문단과 칸 자리, 컨트롤 번호로 찾는다.
#[test]
fn a_mark_in_a_cell_keeps_the_note_after_it() {
    let mut doc = document("표");
    let table = doc.document().sections[0].paragraphs[0]
        .controls
        .iter()
        .position(|control| matches!(control, rhwp::model::control::Control::Table(_)))
        .unwrap();
    doc.insert_text_in_cell_native(0, 0, table, 0, 0, 0, "가나")
        .unwrap();
    doc.insert_footnote_by_path_native(0, 0, &[(table, 0, 0)], 1)
        .unwrap();
    let before = svg(&doc);
    let place: BookmarkPlace = parse_bookmark_place(&format!(
        r#"{{"section":0,"para":0,"cellPath":[[{table},0,0]]}}"#
    ))
    .unwrap();
    doc.add_bookmark_at_native(&place, 0, "표지").unwrap();
    assert!(svg(&doc) == before, "책갈피 추가");
    let cell_controls = match &doc.document().sections[0].paragraphs[0].controls[table] {
        rhwp::model::control::Control::Table(table) => &table.cells[0].paragraphs[0].controls,
        _ => unreachable!(),
    };
    let mark = cell_controls
        .iter()
        .position(|control| matches!(control, rhwp::model::control::Control::Bookmark(_)))
        .unwrap();
    doc.delete_bookmark_at_native(&place, mark).unwrap();
    assert!(svg(&doc) == before, "책갈피 삭제");
}

/// 뒤에 쪽 배치가 번호로 찾는 것이 없으면 표지는 아무것도 옮기지 않는다. 저장된 쪽 나눔이 다시
/// 나눈 결과와 다른 문서에서도 책갈피나 색인을 넣고 지우는 동안 모든 쪽이 그대로다. 둘째
/// 문서의 문단에는 감추기가 있다.
#[test]
fn a_mark_without_later_objects_keeps_every_page() {
    for (path, section, para) in [
        ("samples/issue9396/fire_inspection_manual_p71-75.hwp", 1, 0),
        ("samples/table-vpos-01.hwp", 0, 8),
    ] {
        let bytes = std::fs::read(path).unwrap();
        let pages = |doc: &HwpDocument| -> Vec<String> {
            (0..doc.page_count())
                .map(|page| page_svg(doc, page))
                .collect()
        };
        let mut doc = HwpDocument::from_bytes(&bytes).unwrap();
        let before = pages(&doc);
        doc.add_bookmark_native(section, para, 1, "표지").unwrap();
        assert!(pages(&doc) == before, "{path} 책갈피 추가");
        let index = doc.document().sections[section].paragraphs[para]
            .controls
            .iter()
            .position(|control| matches!(control, rhwp::model::control::Control::Bookmark(_)))
            .unwrap();
        doc.delete_bookmark_native(section, para, index).unwrap();
        assert!(pages(&doc) == before, "{path} 책갈피 삭제");
        doc.insert_index_mark_native(section, para, 1, "낱말", "")
            .unwrap();
        assert!(pages(&doc) == before, "{path} 색인 추가");
        doc.remove_index_mark_native(section, para, 1).unwrap();
        assert!(pages(&doc) == before, "{path} 색인 삭제");
    }
}

/// 문서 모델에 직접 더한 문단은 아직 줄 구성이 없다. 거기에 넣어도 그림을 모두 한 번씩 그린다.
#[test]
fn a_paragraph_added_to_the_model_takes_pictures_and_marks() {
    use rhwp::model::paragraph::Paragraph;
    for mark in [false, true] {
        let mut doc = HwpDocument::create_empty();
        doc.document_mut().sections[0]
            .paragraphs
            .push(Paragraph::new_empty());
        for _ in 0..2 {
            doc.insert_picture_native(0, 1, 0, &[], PNG, 1200, 1200, 16, 16, "png", "", None, None)
                .unwrap();
        }
        if mark {
            doc.add_bookmark_native(0, 1, 0, "표지").unwrap();
        }
        let saved = HwpDocument::from_bytes(&doc.export_hwp().unwrap()).unwrap();
        let live = doc.render_page_svg_native(0).unwrap();
        assert_eq!(live.matches("<image").count(), 2, "책갈피 {mark}");
        assert_eq!(
            saved
                .render_page_svg_native(0)
                .unwrap()
                .matches("<image")
                .count(),
            2,
            "책갈피 {mark}"
        );
    }
}

/// 책갈피는 자리를 차지하지 않으므로 뒤에 개체가 있어 쪽을 다시 나눠도, 저장해 다시 열어도 쪽 수가
/// 그대로여야 한다. 책갈피를 넣어 저장한 파일을 한글 2024로 인쇄해도 이 쪽 수다.
#[test]
fn a_mark_before_an_object_keeps_the_page_count() {
    for (name, para, pages) in [
        ("issue7840/156465345_footer_tac_logos.hwp", 8, 9),
        ("issue6132/156482639_startup_ir_contest.hwp", 119, 10),
        (
            "issue8926/6540000-202500049-post-table-line-stored-page-reset.hwp",
            0,
            2,
        ),
        (
            "issue8715/20579561_sangju_ltc_designation_criteria.hwp",
            1,
            8,
        ),
        ("issue1510_coanchored_float_tables.hwp", 0, 1),
        ("issue7012/synth_cell_nested_float_lead_center.hwp", 1, 2),
        ("issue6882/synth_cell_enter_table_growth.hwp", 1, 2),
    ] {
        let path = format!("{}/samples/{name}", env!("CARGO_MANIFEST_DIR"));
        let mut doc = HwpDocument::from_bytes(&std::fs::read(path).unwrap()).unwrap();
        let check = |doc: &HwpDocument, step: &str| {
            let hwp = HwpDocument::from_bytes(&doc.export_hwp_native().unwrap()).unwrap();
            assert_eq!(doc.page_count(), pages, "{name}: {step} 편집 화면");
            assert_eq!(hwp.page_count(), pages, "{name}: {step} 다시 열기");
        };
        check(&doc, "연 직후");
        doc.add_bookmark_native(0, para, 1, "첫째").unwrap();
        check(&doc, "하나 넣음");
        doc.add_bookmark_native(0, para, 1, "둘째").unwrap();
        check(&doc, "둘 넣음");
        let marks: serde_json::Value =
            serde_json::from_str(&doc.get_bookmarks_native().unwrap()).unwrap();
        let index = marks
            .as_array()
            .unwrap()
            .iter()
            .find(|mark| mark["name"] == "첫째")
            .unwrap()["ctrlIdx"]
            .as_u64()
            .unwrap() as usize;
        doc.delete_bookmark_native(0, para, index).unwrap();
        check(&doc, "하나 지움");
    }
}

/// 어울림 수식을 비켜 놓인 글과, 다음 줄로 내려가지 않는 줄 기록을 가진 문서도 책갈피를 넣은 직후의
/// 화면과 저장해 다시 연 화면이 같아야 한다.
#[test]
fn rows_that_cannot_be_kept_are_broken_again() {
    for name in [
        "issue9670/equation-square.hwp",
        "hml/exambank_math_equations_min.hwp",
    ] {
        let path = format!("{}/samples/{name}", env!("CARGO_MANIFEST_DIR"));
        let mut doc = HwpDocument::from_bytes(&std::fs::read(path).unwrap()).unwrap();
        doc.add_bookmark_native(0, 0, 1, "표지").unwrap();
        let expected = doc.render_page_svg_native(0).unwrap();
        for bytes in [
            doc.export_hwp_native().unwrap(),
            doc.export_hwpx_native().unwrap(),
        ] {
            let reopened = HwpDocument::from_bytes(&bytes).unwrap();
            assert_eq!(
                reopened.render_page_svg_native(0).unwrap(),
                expected,
                "{name}"
            );
        }
    }
}
