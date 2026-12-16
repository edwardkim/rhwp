//! 검사 유형: 관계형. 각주·미주·머리말·꼬리말 찾기와 모두 바꾸기를 같은 문서의 한 자리씩
//! 고치는 편집 API와 견준다.
//! 주석 갱신 2026-12-17T00:20:00+09:00. 직전 커밋 7bd04dfaff7b68b070902f3b048262a6c5ae3139.
//! 입력은 테스트가 만드는 합성 문서다. 한컴 화면과의 좌표 비교는 하지 않는다.

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use serde_json::Value;

const OLD: &str = "옛말";
const NEW: &str = "새로운 긴 낱말";

fn parse(json: &str) -> Value {
    serde_json::from_str(json).expect("JSON")
}

fn index(value: &Value, key: &str) -> usize {
    value[key]
        .as_u64()
        .unwrap_or_else(|| panic!("{key}: {value}")) as usize
}

fn path(hit: &Value) -> Vec<(usize, usize, usize)> {
    hit["cellPath"]
        .as_array()
        .unwrap()
        .iter()
        .map(|step| {
            (
                index(step, "controlIndex"),
                index(step, "cellIndex"),
                index(step, "cellParaIndex"),
            )
        })
        .collect()
}

/// 본문·본문 표·각주·미주·머리말·꼬리말에 같은 낱말이 있는 문서.
fn document() -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, "본문 옛말").unwrap();
    let note = parse(&core.insert_footnote_native(0, 0, 1).unwrap());
    // 줄이 넘어가는 긴 각주라 바꾼 뒤 줄을 다시 나눠야 한다.
    let long = format!("각주 {OLD} {}{OLD}", "긴 설명 글 ".repeat(20));
    core.insert_text_in_footnote_native(
        0,
        index(&note, "paraIdx"),
        index(&note, "controlIdx"),
        0,
        1,
        &long,
    )
    .unwrap();
    let note = parse(&core.insert_endnote_native(0, 0, 2).unwrap());
    core.insert_text_in_footnote_native(
        0,
        index(&note, "paraIdx"),
        index(&note, "controlIdx"),
        0,
        1,
        "미주 옛말",
    )
    .unwrap();
    for (is_header, text) in [(true, "머리말 옛말"), (false, "꼬리말 옛말")] {
        core.create_header_footer_native(0, is_header, 0).unwrap();
        core.insert_text_in_header_footer_native(0, is_header, 0, 0, 0, text)
            .unwrap();
    }
    let end = core.document().sections[0].paragraphs[0]
        .text
        .chars()
        .count();
    let table = parse(&core.create_table_native(0, 0, end, 1, 1).unwrap());
    core.insert_text_in_cell_native(
        0,
        index(&table, "paraIdx"),
        index(&table, "controlIdx"),
        0,
        0,
        0,
        "표 옛말",
    )
    .unwrap();
    core
}

fn pages(core: &DocumentCore) -> Vec<String> {
    (0..core.page_count())
        .map(|page| core.render_page_svg_native(page).unwrap())
        .collect()
}

fn areas(core: &DocumentCore, query: &str) -> Vec<String> {
    let mut areas: Vec<String> = parse(&core.search_note_header_text_native(query, true))
        .as_array()
        .unwrap()
        .iter()
        .map(|hit| hit["area"].as_str().unwrap().to_string())
        .collect();
    areas.sort();
    areas
}

#[test]
fn every_area_is_found_and_body_is_left_to_the_body_search() {
    let core = document();
    assert_eq!(
        areas(&core, OLD),
        ["endnote", "footer", "footnote", "footnote", "header"]
    );
    let body = parse(&core.search_all_text_native(OLD, true, true).unwrap());
    assert_eq!(body.as_array().unwrap().len(), 2, "본문과 본문 표");
    assert_eq!(core.search_note_header_text_native("", true), "[]");
    assert_eq!(core.search_note_header_text_native("없는 말", true), "[]");
}

#[test]
fn hit_coordinates_point_at_the_text() {
    let core = document();
    for hit in parse(&core.search_note_header_text_native(OLD, true))
        .as_array()
        .unwrap()
    {
        let (control, cell, para) = path(hit)[0];
        let host = &core.document().sections[index(hit, "sec")].paragraphs[index(hit, "para")];
        let (area, text) = match &host.controls[control] {
            Control::Footnote(note) => ("footnote", &note.paragraphs[para].text),
            Control::Endnote(note) => ("endnote", &note.paragraphs[para].text),
            Control::Header(header) => ("header", &header.paragraphs[para].text),
            Control::Footer(footer) => ("footer", &footer.paragraphs[para].text),
            _ => panic!("영역 개체가 아니다: {hit}"),
        };
        assert_eq!((hit["area"].as_str().unwrap(), cell), (area, 0));
        let found: String = text
            .chars()
            .skip(index(hit, "charOffset"))
            .take(index(hit, "length"))
            .collect();
        assert_eq!(found, OLD, "{hit}");
        let heading = area == "header" || area == "footer";
        assert_eq!(hit.get("applyTo").is_some(), heading, "{hit}");
    }
}

#[test]
fn replace_all_matches_one_by_one_edits_and_keeps_the_body() {
    let mut replaced = document();
    let result = parse(
        &replaced
            .replace_all_in_notes_headers_native(OLD, NEW, true)
            .unwrap(),
    );
    assert_eq!(result["ok"], true);
    assert_eq!(result["count"], 5);

    let mut edited = document();
    let hits = parse(&edited.search_note_header_text_native(OLD, true));
    for hit in hits.as_array().unwrap().iter().rev() {
        let (host, offset, length) = (
            index(hit, "para"),
            index(hit, "charOffset"),
            index(hit, "length"),
        );
        let (control, _, para) = path(hit)[0];
        if let Some(apply_to) = hit["applyTo"].as_u64() {
            let is_header = hit["area"] == "header";
            let apply_to = apply_to as u8;
            edited
                .insert_text_in_header_footer_native(
                    0,
                    is_header,
                    apply_to,
                    para,
                    offset + length,
                    NEW,
                )
                .unwrap();
            edited
                .delete_text_in_header_footer_native(0, is_header, apply_to, para, offset, length)
                .unwrap();
        } else {
            edited
                .insert_text_in_footnote_native(0, host, control, para, offset + length, NEW)
                .unwrap();
            edited
                .delete_text_in_footnote_native(0, host, control, para, offset, length)
                .unwrap();
        }
    }
    assert_eq!(pages(&replaced), pages(&edited));

    assert!(areas(&replaced, OLD).is_empty());
    let body = parse(&replaced.search_all_text_native(OLD, true, true).unwrap());
    assert_eq!(body.as_array().unwrap().len(), 2, "본문은 그대로다");
}

#[test]
fn replaced_text_survives_both_formats() {
    let mut core = document();
    core.replace_all_in_notes_headers_native(OLD, NEW, true)
        .unwrap();
    let body = |core: &DocumentCore| {
        let found = parse(&core.search_all_text_native(OLD, true, true).unwrap());
        found.as_array().unwrap().len()
    };
    // 저장 → 다시 열기 → 재저장 → 다시 열기. 바꾼 글과 바꾸지 않은 본문·표를 함께 본다.
    for save in [
        DocumentCore::export_hwp_with_adapter_snapshot,
        DocumentCore::export_hwpx_native,
    ] {
        let first = DocumentCore::from_bytes(&save(&core).unwrap()).unwrap();
        let second = DocumentCore::from_bytes(&save(&first).unwrap()).unwrap();
        for reopened in [&first, &second] {
            assert!(areas(reopened, OLD).is_empty());
            assert_eq!(areas(reopened, NEW), areas(&core, NEW));
            assert_eq!(body(reopened), body(&core));
            assert_eq!(reopened.page_count(), core.page_count());
        }
    }
}

#[test]
fn table_inside_a_note_is_searched_and_rewrapped() {
    let source = document();
    let mut document = source.document().clone();
    let paragraphs = &mut document.sections[0].paragraphs;
    let is_table = |control: &Control| matches!(control, Control::Table(_));
    let table_host = paragraphs
        .iter()
        .find(|para| para.controls.iter().any(is_table))
        .unwrap()
        .clone();
    // 각주가 든 첫 문단에 표가 함께 있어도 되도록 표만 남긴 문단을 각주 끝에 붙인다.
    let mut inner = table_host;
    inner.controls.retain(is_table);
    let (host, control) = paragraphs
        .iter()
        .enumerate()
        .find_map(|(host, para)| {
            let control = para
                .controls
                .iter()
                .position(|control| matches!(control, Control::Footnote(_)))?;
            Some((host, control))
        })
        .unwrap();
    let Control::Footnote(note) = &mut paragraphs[host].controls[control] else {
        unreachable!()
    };
    note.paragraphs.push(inner);
    let mut core = DocumentCore::new_empty();
    core.set_document(document);

    let found = parse(&core.search_note_header_text_native("표 옛말", true));
    assert_eq!(found.as_array().unwrap().len(), 1, "{found}");
    assert_eq!(found[0]["area"], "footnote");
    assert_eq!(path(&found[0]), [(control, 0, 1), (0, 0, 0)]);

    let lines = |core: &DocumentCore| {
        let Control::Footnote(note) =
            &core.document().sections[0].paragraphs[host].controls[control]
        else {
            unreachable!()
        };
        let Control::Table(table) = &note.paragraphs[1].controls[0] else {
            unreachable!()
        };
        table.cells[0].paragraphs[0].line_segs.len()
    };
    assert_eq!(lines(&core), 1);
    let long = "칸을 넘는 긴 글 ".repeat(30);
    core.replace_all_in_notes_headers_native("표 옛말", &long, true)
        .unwrap();
    assert!(lines(&core) > 1, "칸 폭으로 줄을 다시 나눈다");
}
