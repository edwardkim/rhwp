//! 검사 유형: 관계형·고정형. 글자처럼 취급한 표가 둘 이상인 문단의 글과 표 자리를 본다.
//! 주석 갱신 2026-12-28T04:20:26+09:00. 직전 파일 변경 2026-12-28T02:01:06+09:00 (cdc86f69ad6cfd6f5d5b27d7377f55751843be02).
//! 2026-12-28 독립 한컴 Print 대조. 96 DPI, 색상 경계 보정 전 2px 실루엣 일치율, Native / fresh WASM 순.
//! mixed-inline-tables 1쪽(전쪽 최저) 100.00/100.00%.
//! para-table 전 3쪽 최저 99.73/99.98%. 1쪽 99.73/99.98%, 2쪽 99.99/100.00%, 3쪽 100.00/99.98%.
//! tail-line 전 2쪽 최저 98.82/98.39%. 1쪽 98.82/98.39%, 2쪽 99.30/99.36%.
//! growth 전 2쪽 최저 99.79/99.78%. 1쪽 99.79/99.78%, 2쪽 99.90/99.93%.
//! nested-float 전 2쪽 최저 99.79/99.79%. 1쪽 99.79/99.79%, 2쪽 99.90/99.92%.
//! 원본별 수치와 인쇄본 경로는 mydocs/pr/assets/layout9-20261228/{source-pages,inputs}.tsv 참조.
//! 인쇄 대조는 저장된 실물로 수행했다. 편집 조합은 아래 동작 검사로 별도 확인한다.
//! 문단의 글은 모두 그려지고, 줄 폭을 거의 채우는 표는 자기 줄을 가지며, 표는 단 폭을 넘지 않고,
//! 뒤 문단은 마지막 줄 아래에서 시작한다. 편집 직후와 저장해 다시 연 문서에서 모두 확인한다.
//! 수정 전에는 넓은 표와 작은 표가 함께 있으면 문단의 글이 그려지지 않았다.

use rhwp::wasm_api::HwpDocument;

const TEXT: &str = "가나다라마바사아자차카타파하 거너더러머버서어저처커터퍼허";
const WIDE: (u32, u32) = (41000, 3000);
const SMALL: (u32, u32) = (3000, 1000);
const TALL: (u32, u32) = (41000, 32000);
/// 이름과, 문단 앞에서부터 넣는 표의 글자 위치·크기. 앞서 넣은 표도 한 글자로 센다.
type Case = (&'static str, &'static [(usize, (u32, u32))]);

const CASES: [Case; 6] = [
    ("작은 표, 글 끝의 넓은 표", &[(5, SMALL), (30, WIDE)]),
    ("글 앞의 넓은 표, 작은 표", &[(0, WIDE), (7, SMALL)]),
    ("작은 표, 글 가운데의 넓은 표", &[(5, SMALL), (16, WIDE)]),
    (
        "작은 표 둘, 글 끝의 넓은 표",
        &[(5, SMALL), (10, SMALL), (31, WIDE)],
    ),
    (
        "작은 표를 사이에 둔 넓은 표 둘",
        &[(0, WIDE), (7, SMALL), (31, WIDE)],
    ),
    ("작은 표, 글 끝의 높은 표", &[(5, SMALL), (30, TALL)]),
];

fn insert_tables(doc: &mut HwpDocument, para: usize, tables: &[(usize, (u32, u32))]) {
    for &(at, (width, height)) in tables {
        doc.create_table_ex_native(0, para, at, 1, 1, true, Some(&[width]), Some(&[height]))
            .unwrap();
    }
}

/// 표를 넣을 문단 앞뒤로 한 문단씩 둔 문서.
fn document(tables: &[(usize, (u32, u32))]) -> HwpDocument {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().unwrap();
    doc.insert_text_native(0, 0, 0, "앞").unwrap();
    doc.split_paragraph_native(0, 0, 1, None).unwrap();
    doc.insert_text_native(0, 1, 0, TEXT).unwrap();
    doc.split_paragraph_native(0, 1, TEXT.chars().count(), None)
        .unwrap();
    doc.insert_text_native(0, 2, 0, "뒤").unwrap();
    insert_tables(&mut doc, 1, tables);
    doc
}

/// 편집한 문서와, 두 형식으로 저장해 다시 연 문서.
fn states(doc: HwpDocument) -> [(&'static str, HwpDocument); 3] {
    let hwp = HwpDocument::from_bytes(&doc.export_hwp_native().unwrap()).unwrap();
    let hwpx = HwpDocument::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
    [("편집", doc), ("HWP", hwp), ("HWPX", hwpx)]
}

fn json(text: String) -> serde_json::Value {
    serde_json::from_str(&text).unwrap()
}

/// 보이는 글과 그 세로 자리(px).
fn runs(doc: &HwpDocument) -> Vec<(String, f64)> {
    json(doc.get_page_text_layout_native(0).unwrap())["runs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|run| {
            (
                run["text"].as_str().unwrap().trim().to_string(),
                run["y"].as_f64().unwrap(),
            )
        })
        .filter(|(text, _)| !text.is_empty())
        .collect()
}

/// 표의 왼쪽·위·폭·높이(px). 문서 순서다.
fn tables(doc: &HwpDocument) -> Vec<[f64; 4]> {
    json(doc.get_page_control_layout_native(0).unwrap())["controls"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|control| control["type"] == "table")
        .map(|control| ["x", "y", "w", "h"].map(|key| control[key].as_f64().unwrap()))
        .collect()
}

/// 본문의 왼쪽과 오른쪽(px).
fn body(doc: &HwpDocument) -> (f64, f64) {
    let page = json(doc.get_page_info_native(0).unwrap());
    let side = |key: &str| page[key].as_f64().unwrap();
    (side("marginLeft"), side("width") - side("marginRight"))
}

#[test]
fn text_beside_a_wide_and_a_small_table_is_drawn() {
    for (name, inserted) in CASES {
        for (state, doc) in states(document(inserted)) {
            let drawn: String = runs(&doc).into_iter().map(|(text, _)| text).collect();
            let expected = format!("앞{TEXT}뒤");
            assert_eq!(
                drawn.replace(' ', ""),
                expected.replace(' ', ""),
                "{name}, {state}"
            );
        }
    }
}

#[test]
fn a_wide_table_takes_its_own_row_inside_the_column() {
    for (name, inserted) in CASES {
        for (state, doc) in states(document(inserted)) {
            let (left, right) = body(&doc);
            let tables = tables(&doc);
            assert_eq!(tables.len(), inserted.len(), "{name}, {state}");
            let mut bottom = 0.0;
            let mut previous_is_wide = false;
            for (table, (_, size)) in tables.iter().zip(inserted) {
                let [x, y, width, height] = *table;
                assert!(
                    x >= left && x + width <= right + 1.0,
                    "{name}, {state}: 표가 단 폭을 넘음 {table:?}"
                );
                let wide = *size != SMALL;
                if wide {
                    assert!(x < left + 10.0, "{name}, {state}: 줄 머리가 아님 {table:?}");
                }
                if wide || previous_is_wide {
                    assert!(y >= bottom, "{name}, {state}: 앞 표와 겹침 {table:?}");
                }
                bottom = f64::max(bottom, y + height);
                previous_is_wide = wide;
            }
            let runs = runs(&doc);
            let next = runs.last().unwrap();
            assert_eq!(next.0, "뒤", "{name}, {state}");
            assert!(next.1 >= bottom, "{name}, {state}: 뒤 문단이 표와 겹침");
        }
    }
}

#[test]
fn saving_keeps_the_rows() {
    for (name, inserted) in CASES {
        let [(_, edited), reopened @ ..] = states(document(inserted));
        for (state, doc) in reopened {
            assert_eq!(runs(&doc), runs(&edited), "{name}, {state}");
            assert_eq!(tables(&doc), tables(&edited), "{name}, {state}");
        }
    }
}

/// 줄 기록이 없는 문단에서 표 앞에 글자가 아닌 기호만 있어도 표 줄의 글을 그린다.
#[test]
fn a_paragraph_without_line_records_keeps_the_text_of_the_table_row() {
    let sample = include_bytes!("../../samples/issue10145/repro_a_nols.hwp");
    let mut doc = HwpDocument::from_bytes(sample).unwrap();
    let end = "[COL1_TOP] Left column".chars().count();
    doc.insert_text_native(0, 0, end, &format!(" {TEXT}"))
        .unwrap();
    insert_tables(&mut doc, 0, &[(1, SMALL)]);
    // 수식이 있으면 편집한 뒤에도 줄 기록 없이 저장된다.
    doc.insert_equation_native(0, 0, 12, "x", 1100, 0).unwrap();
    for (state, doc) in states(doc) {
        let drawn: String = runs(&doc).into_iter().map(|(text, _)| text).collect();
        let drawn = drawn.replace(' ', "");
        assert!(
            drawn.starts_with("[COL1_TOP]Leftcolumn"),
            "{state}: {drawn}"
        );
    }
}

/// 높은 표 여럿이 한 줄에 나란히 들어가면 줄이 넘쳐도 표마다 쪽을 넘기지 않는다.
#[test]
fn tall_tables_in_one_row_stay_side_by_side() {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().unwrap();
    doc.insert_text_native(0, 0, 0, "     ").unwrap();
    let row: Vec<_> = (0..5).map(|index| (index * 2, (9000, 40000))).collect();
    insert_tables(&mut doc, 0, &row);
    for (state, doc) in states(doc) {
        assert_eq!(doc.page_count(), 2, "{state}");
        let tables = tables(&doc);
        assert_eq!(tables.len(), 4, "{state}: {tables:?}");
        for pair in tables.windows(2) {
            assert_eq!(pair[0][1], pair[1][1], "{state}: 같은 줄이 아님");
            assert!(pair[1][0] >= pair[0][0] + pair[0][2], "{state}: 겹침");
        }
    }
}

/// 본문과 같은 줄의 표를 개별 표로도 조판하면, 글줄 일부가 사라지거나 표가 중복된다.
#[test]
fn inserted_inline_table_and_floating_sibling_keep_the_outer_text_once() {
    for (bytes, para) in [
        (
            include_bytes!("../../samples/hwpx/20260909-para-table.hwpx").as_slice(),
            1,
        ),
        (
            include_bytes!("../../samples/issue6184/156489124_tail_line_before_deferred_table.hwp")
                .as_slice(),
            38,
        ),
    ] {
        let mut doc = HwpDocument::from_bytes(bytes).unwrap();
        let compact = |text: &str| text.split_whitespace().collect::<String>();
        let expected = compact(&doc.document().sections[0].paragraphs[para].text);
        assert!(!expected.is_empty());
        insert_tables(&mut doc, para, &[(0, SMALL)]);
        for (state, doc) in states(doc) {
            let mut drawn = String::new();
            let mut indices = Vec::new();
            for page in 0..doc.page_count() {
                let layout = json(doc.get_page_text_layout_native(page).unwrap());
                for run in layout["runs"].as_array().unwrap() {
                    if run["secIdx"] == 0
                        && run["paraIdx"] == para
                        && run["cellPath"].as_array().is_none_or(Vec::is_empty)
                    {
                        drawn.push_str(run["text"].as_str().unwrap());
                    }
                }
                let layout = json(doc.get_page_control_layout_native(page).unwrap());
                for item in layout["controls"].as_array().unwrap() {
                    if item["secIdx"] == 0 && item["paraIdx"] == para && item["type"] == "table" {
                        indices.push(item["controlIdx"].as_u64().unwrap());
                    }
                }
            }
            indices.sort_unstable();
            assert_eq!(indices, [0, 1], "{state}, 문단 {para}");
            assert_eq!(compact(&drawn), expected, "{state}, 문단 {para}");
        }
    }
}

/// 마지막 두 빈 문단은 같은 저장 줄을 공유한다. 한 번 이월된 뒤 그 줄이나
/// 원래 표 앞 쪽 경계를 중복으로 예약하면 마지막 표의 한 행이 뒤로 밀린다.
#[test]
fn shifted_paragraph_and_unsplit_following_table_share_the_next_page() {
    for bytes in [
        include_bytes!("../../samples/issue6882/synth_cell_enter_table_growth.hwp").as_slice(),
        include_bytes!("../../samples/issue7012/synth_cell_nested_float_lead_center.hwp")
            .as_slice(),
    ] {
        let mut doc = HwpDocument::from_bytes(bytes).unwrap();
        insert_tables(&mut doc, 1, &[(0, SMALL)]);
        for (state, doc) in states(doc) {
            assert_eq!(doc.page_count(), 2, "{state}");
            let layout = json(doc.get_page_control_layout_native(0).unwrap());
            let host: Vec<_> = layout["controls"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|c| c["secIdx"] == 0 && c["paraIdx"] == 1 && c["type"] == "table")
                .collect();
            assert_eq!(host.len(), 2, "{state}");
            assert_eq!(host[0]["controlIdx"], 0);
            assert_eq!(host[1]["controlIdx"], 1);
            assert!(
                host[0]["y"].as_f64().unwrap() + host[0]["h"].as_f64().unwrap()
                    <= host[1]["y"].as_f64().unwrap(),
                "{state}"
            );
            let pages = doc.dump_page_items_json(None);
            let items = pages[1]["columns"][0]["items"].as_array().unwrap();
            let order: Vec<_> = items
                .iter()
                .map(|item| item["paraIndex"].as_u64().unwrap())
                .collect();
            assert_eq!(order, [4, 5, 6, 7], "{state}");
            let table = items.last().unwrap();
            assert_eq!(table["kind"], "table");
            assert_eq!(table["table"]["rowCount"], 4);
            assert_eq!(table["table"]["colCount"], 2);
        }
    }
}
