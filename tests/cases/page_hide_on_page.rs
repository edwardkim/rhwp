//! 관계형. 편집한 감추기 부호의 쪽 소속과 농식품부 원본의 쪽 번호를 확인한다.
//! 주석 갱신 2026-12-08T15:30:22+09:00. 합성 회귀의 기존 근거는 `mydocs/pr/pr_9215_review.md`에 있다.
//! 2026-12-08 한컴 2020, 96 DPI 보정 전 2px 실루엣 일치율(Native / fresh WASM).
//! 감추기 4쪽 발췌본 2쪽 100.00% / 100.00%, 3쪽 99.96% / 99.96%, 전쪽 최저 96.65% / 97.52%.
//! 반려동물사료 산업화센터 3쪽 98.88% / 98.51%, 36쪽 최저 96.56% / 93.60%.
//! 농식품부 산업화센터 원본의 쪽 번호는 한컴 2020 인쇄본 36쪽과 대조한다. 출처와 인쇄 기록은
//! `mydocs/pr/assets/pet-feed-center/README.md`에 있다.
//!
//! 쪽 감추기를 쪽 단위로 고치기: 앞 쪽에서 이어지는 문단 가운데와 표 셀 안의 감추기.
//!
//! 한/글 12.30 Mac(2026-11-17) 쪽 > 감추기는 앞 쪽에서 이어지는 문단만 있는 쪽에서도 캐럿 자리에
//! 감추기 조판 부호를 넣고, 그 부호가 놓인 줄의 쪽에만 적용한다. 같은 쪽에서 다시 설정하면 그 쪽의
//! 부호를 새 캐럿 자리로 옮겨 하나만 남기고, 모두 끄면 지운다. 나뉜 표의 둘째 쪽 셀에서 설정하면 부호는
//! 그 셀에 들지만 표가 처음 놓인 쪽을 감추고, 창은 그 셀이 놓인 쪽에서 그 값을 읽는다.
#![cfg(not(target_arch = "wasm32"))]
use rhwp::model::control::{Control, PageHide};
use rhwp::model::paragraph::Paragraph;
use rhwp::wasm_api::HwpDocument;

const HIDE: PageHide = PageHide {
    hide_header: true,
    hide_footer: false,
    hide_master_page: false,
    hide_border: false,
    hide_fill: false,
    hide_page_num: true,
};

fn blank_with_header() -> HwpDocument {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().unwrap();
    doc.create_header_footer_native(0, true, 0).unwrap();
    doc.insert_text_in_header_footer_native(0, true, 0, 0, 0, "HEADERMARK")
        .unwrap();
    doc
}

fn hides(doc: &HwpDocument, page: u32) -> serde_json::Value {
    serde_json::from_str(&doc.get_page_hides_on_page_native(page).unwrap()).unwrap()
}

fn header_drawn(doc: &HwpDocument, page: u32) -> bool {
    let svg = doc.render_page_svg_native(page).unwrap();
    let text: String = svg
        .split("<text")
        .skip(1)
        .filter_map(|t| t.split_once('>').and_then(|(_, r)| r.split_once("</text>")))
        .map(|(t, _)| t)
        .collect();
    text.contains("HEADERMARK")
}

fn page_hide_count(paragraphs: &[Paragraph]) -> usize {
    paragraphs
        .iter()
        .flat_map(|p| &p.controls)
        .map(|c| match c {
            Control::PageHide(_) => 1,
            Control::Table(t) => t.cells.iter().map(|c| page_hide_count(&c.paragraphs)).sum(),
            _ => 0,
        })
        .sum()
}

/// HWP·HWPX 각각 저장 → 다시 열기 → 다시 저장 → 다시 열기.
fn reopened(doc: &HwpDocument) -> Vec<HwpDocument> {
    let hwp = |d: &HwpDocument| HwpDocument::from_bytes(&d.export_hwp_native().unwrap()).unwrap();
    let hwpx = |d: &HwpDocument| HwpDocument::from_bytes(&d.export_hwpx_native().unwrap()).unwrap();
    vec![hwp(&hwp(doc)), hwpx(&hwpx(doc))]
}

#[test]
fn continuation_page_hide_goes_at_caret_and_hides_only_that_page() {
    let mut doc = blank_with_header();
    let words: Vec<String> = (0..400)
        .map(|i| format!("word{i} continues here."))
        .collect();
    let text = words.join(" ");
    doc.insert_text_native(0, 0, 0, &text).unwrap();
    let pages = doc.page_count();
    assert!(pages >= 3, "문단이 셋째 쪽까지 이어진다: {pages}");
    // 둘째 쪽 가운데 줄의 글자 자리: 문단 시작 쪽(0)이 아닌 쪽에 캐럿을 둔다.
    let offset = text.find("word250").unwrap();
    let rect: serde_json::Value =
        serde_json::from_str(&doc.get_cursor_rect_native(0, 0, offset).unwrap()).unwrap();
    let page = rect["pageIndex"].as_u64().unwrap() as u32;
    assert!(page > 0);
    assert_eq!(hides(&doc, page)["hides"].as_array().unwrap().len(), 0);

    doc.set_page_hide_on_page_native(page, 0, &[], offset, HIDE)
        .unwrap();
    let found = hides(&doc, page);
    assert_eq!(found["hides"].as_array().unwrap().len(), 1, "{found}");
    assert_eq!(found["hides"][0]["hidePageNum"], true);
    assert_eq!(
        doc.document().sections[0].paragraphs[0].text,
        text,
        "글은 그대로다"
    );
    for p in 0..pages {
        assert_eq!(header_drawn(&doc, p), p != page, "쪽 {p}");
    }

    // 같은 쪽의 다른 자리에서 다시 고치면 부호를 그 자리로 옮겨 하나만 남긴다.
    let only_header = PageHide {
        hide_page_num: false,
        ..HIDE
    };
    let later = offset + 30;
    doc.set_page_hide_on_page_native(page, 0, &[], later, only_header)
        .unwrap();
    assert_eq!(page_hide_count(&doc.document().sections[0].paragraphs), 1);
    let para = &doc.document().sections[0].paragraphs[0];
    // 8유닛 조판 부호 자리가 새 캐럿 글자 바로 앞에 있다.
    assert_eq!(
        para.char_offsets[later],
        para.char_offsets[later - 1] + 1 + 8,
        "부호가 캐럿 자리로 옮겨졌다"
    );
    assert_eq!(hides(&doc, page)["hides"][0]["hidePageNum"], false);

    for again in reopened(&doc) {
        assert_eq!(again.document().sections[0].paragraphs[0].text, text);
        let found = hides(&again, page);
        assert_eq!(found["hides"].as_array().unwrap().len(), 1, "{found}");
        assert!(!header_drawn(&again, page));
        assert!(header_drawn(&again, 0));
    }

    // 모두 끄면 그 부호를 지우고 글자 자리를 되돌린다.
    doc.set_page_hide_on_page_native(page, 0, &[], 0, PageHide::default())
        .unwrap();
    assert_eq!(page_hide_count(&doc.document().sections[0].paragraphs), 0);
    assert_eq!(doc.document().sections[0].paragraphs[0].text, text);
    assert!(header_drawn(&doc, page));
}

#[test]
fn cell_page_hide_on_a_split_table_hides_the_table_start_page() {
    let mut doc = blank_with_header();
    doc.insert_text_native(0, 0, 0, "before").unwrap();
    let table: serde_json::Value =
        serde_json::from_str(&doc.create_table_native(0, 0, 6, 80, 2).unwrap()).unwrap();
    let para = table["paraIdx"].as_u64().unwrap() as usize;
    let ctrl = table["controlIdx"].as_u64().unwrap() as usize;
    // 한컴 새 표처럼 쪽 경계에서 셀 단위로 나눈다(HWPX CELL = RowBreak).
    doc.set_table_properties_native(0, para, ctrl, r#"{"pageBreak":2}"#)
        .unwrap();
    assert!(doc.page_count() >= 2, "표가 둘째 쪽으로 이어진다");
    let last = 159;
    doc.insert_text_in_cell_native(0, para, ctrl, last, 0, 0, "cell")
        .unwrap();
    let rect: serde_json::Value = serde_json::from_str(
        &doc.get_cursor_rect_in_cell_native(0, para, ctrl, last, 0, 2)
            .unwrap(),
    )
    .unwrap();
    let page = rect["pageIndex"].as_u64().unwrap() as u32;
    assert!(page > 0, "{rect}");
    doc.set_page_hide_on_page_native(page, para, &[(ctrl, last, 0)], 2, HIDE)
        .unwrap();
    // 둘째 쪽 칸 안의 중첩 표 칸에서 고친 감추기도 그 쪽에서 찾는다.
    let nested: serde_json::Value = serde_json::from_str(
        &doc.create_table_in_cell_by_path_native(
            0,
            para,
            &[(ctrl, last - 1, 0)],
            0,
            1,
            1,
            None,
            None,
            false,
        )
        .unwrap(),
    )
    .unwrap();
    let path: Vec<(usize, usize, usize)> = nested["cellPath"]
        .as_array()
        .unwrap()
        .iter()
        .map(|step| {
            let n = |k: &str| step[k].as_u64().unwrap() as usize;
            (n("controlIndex"), n("cellIndex"), n("cellParaIndex"))
        })
        .collect();
    assert_eq!(path.len(), 2, "{nested}");
    doc.set_page_hide_on_page_native(page, para, &path, 0, HIDE)
        .unwrap();
    let found = hides(&doc, page);
    assert_eq!(found["hides"].as_array().unwrap().len(), 1, "{found}");
    assert_eq!(found["hides"][0]["cellPath"].as_array().unwrap().len(), 2);
    let mut docs = reopened(&doc);
    docs.push(doc);
    for again in &docs {
        let found = hides(again, page);
        assert_eq!(
            found["hides"][0]["cellPath"][0]["cellIndex"],
            last - 1,
            "{found}"
        );
        assert_eq!(hides(again, 0)["hides"].as_array().unwrap().len(), 0);
        assert!(!header_drawn(again, 0), "표 첫 쪽을 감춘다");
        assert!(header_drawn(again, page));
    }
}

#[test]
fn page_hide_at_the_first_character_of_a_page_stays_on_that_page() {
    let mut doc = blank_with_header();
    let text = "long body text. ".repeat(600);
    doc.insert_text_native(0, 0, 0, &text).unwrap();
    let page_of = |doc: &HwpDocument, offset: usize| {
        let rect: serde_json::Value =
            serde_json::from_str(&doc.get_cursor_rect_native(0, 0, offset).unwrap()).unwrap();
        rect["pageIndex"].as_u64().unwrap() as u32
    };
    // 둘째 쪽 첫 글자 자리: 캐럿이 둘째 쪽 첫 줄 첫머리에 있다.
    let first = (0..text.len()).find(|&o| page_of(&doc, o) == 1).unwrap();
    doc.set_page_hide_on_page_native(1, 0, &[], first, HIDE)
        .unwrap();
    assert_eq!(hides(&doc, 1)["hides"].as_array().unwrap().len(), 1);
    assert_eq!(hides(&doc, 0)["hides"].as_array().unwrap().len(), 0);
    assert!(header_drawn(&doc, 0));
    assert!(!header_drawn(&doc, 1));
    for again in reopened(&doc) {
        assert_eq!(hides(&again, 1)["hides"].as_array().unwrap().len(), 1);
        assert!(header_drawn(&again, 0));
    }
}

/// 같은 문단의 감추기 조판 부호를 넣거나 빼거나 옮겨도 활성 누름틀 끝 입력은 그 누름틀에 든다.
#[test]
fn page_hide_on_page_keeps_typing_in_the_active_field() {
    for (before, hide) in [(false, true), (true, false), (true, true)] {
        let mut doc = HwpDocument::create_empty();
        doc.create_blank_document_native().unwrap();
        doc.insert_text_native(0, 0, 0, "앞  뒤").unwrap();
        doc.insert_click_here_field_at(0, 0, 2, "안내문", "메모", "남을 필드", true)
            .unwrap();
        doc.set_field_value_by_name("남을 필드", "AB").unwrap();
        if before {
            doc.set_page_hide_on_page_native(0, 0, &[], 0, HIDE)
                .unwrap();
        }
        let fields: Vec<serde_json::Value> =
            serde_json::from_str(&doc.get_field_list_json()).unwrap();
        let end = fields[0]["endCharIdx"].as_u64().unwrap() as usize;
        assert!(doc.set_active_field(0, 0, end));
        let ph = PageHide {
            hide_header: hide,
            ..Default::default()
        };
        doc.set_page_hide_on_page_native(0, 0, &[], 0, ph).unwrap();
        doc.insert_text_native(0, 0, end, "C").unwrap();
        let field: serde_json::Value =
            serde_json::from_str(&doc.get_field_value_by_name("남을 필드").unwrap()).unwrap();
        assert_eq!(field["value"], "ABC", "앞 감추기 {before}, 감추기 {hide}");
    }
}

fn printed_number(doc: &HwpDocument, page: u32, number: u32) -> bool {
    use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
    fn has_number(node: &RenderNode, mark: &str) -> bool {
        matches!(&node.node_type, RenderNodeType::TextRun(run)
            if run.display_or_text().split_whitespace().collect::<String>() == mark)
            || node.children.iter().any(|child| has_number(child, mark))
    }
    let tree = doc.build_page_render_tree(page).unwrap();
    has_number(&tree.root, &format!("-{number}-"))
}

#[test]
fn page_number_hide_in_a_grouped_text_box_belongs_to_the_shape_page() {
    let input = include_bytes!("../fixtures/group-text-page-hide/group-text-page-hide.hwpx");
    let mut doc = HwpDocument::from_bytes(input).unwrap();
    assert_eq!(doc.page_count(), 4);

    for page in 0..4 {
        assert_eq!(
            printed_number(&doc, page, page + 1),
            page != 1,
            "쪽 {}",
            page + 1
        );
    }

    let on_shape = hides(&doc, 1);
    let marks = on_shape["hides"].as_array().unwrap();
    assert_eq!(marks.len(), 1);
    assert_eq!(marks[0]["hidePageNum"], true);
    assert_eq!(marks[0]["cellPath"].as_array().unwrap().len(), 1);
    assert!(hides(&doc, 2)["hides"].as_array().unwrap().is_empty());

    let owner = marks[0]["para"].as_u64().unwrap() as usize;
    doc.set_page_hide_on_page_native(1, owner, &[], 0, PageHide::default())
        .unwrap();
    assert!(hides(&doc, 1)["hides"].as_array().unwrap().is_empty());
    assert!(printed_number(&doc, 1, 2));
    let saved = HwpDocument::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
    assert!(hides(&saved, 1)["hides"].as_array().unwrap().is_empty());
    assert!(printed_number(&saved, 2, 3));
}

#[test]
fn pet_feed_center_contents_hides_its_number_before_the_numbered_body() {
    let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/hwpx/pet-industry/mafra-pet-feed-center-2026.hwpx");
    let doc = HwpDocument::from_bytes(&std::fs::read(source).unwrap()).unwrap();
    assert_eq!(doc.page_count(), 36);
    // 한컴 2020 인쇄본은 3쪽 목차까지 번호가 없고 4쪽부터 1~33을 인쇄한다.
    for page in 0..3 {
        assert!(!printed_number(&doc, page, 1), "쪽 {}", page + 1);
    }
    for page in 3..36 {
        assert!(printed_number(&doc, page, page - 2), "쪽 {}", page + 1);
    }
}

#[test]
fn pet_feed_center_box_encloses_the_last_stored_line() {
    use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

    fn find_table(node: &RenderNode) -> Option<&RenderNode> {
        if matches!(&node.node_type, RenderNodeType::Table(table)
            if table.section_index == Some(1) && table.para_index == Some(424))
        {
            return Some(node);
        }
        node.children.iter().find_map(find_table)
    }

    let source = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/hwpx/pet-industry/mafra-pet-feed-center-2026.hwpx");
    let doc = HwpDocument::from_bytes(&std::fs::read(source).unwrap()).unwrap();
    let Control::Table(table) = &doc.document().sections[1].paragraphs[424].controls[0] else {
        panic!("23쪽 시설 안내 표");
    };
    let cell = &table.cells[0];
    let line = cell.paragraphs.last().unwrap().line_segs.last().unwrap();
    let ink_end = line.vertical_pos + line.line_height;
    let padded = ink_end + cell.effective_vertical_padding_hu(&table.padding);
    assert_eq!(i64::from(padded), i64::from(table.common.height));
    assert!(cell.height < table.common.height);

    // 한컴 인쇄본의 하단 괘선은 마지막 저장 줄과 안쪽 아래 여백을 모두 감싼다.
    let page = doc.build_page_render_tree(22).unwrap();
    let painted = find_table(&page.root).unwrap();
    let expected = f64::from(padded) * 96.0 / 7200.0;
    assert!((painted.bbox.height - expected).abs() < 0.1);
}
