//! 검사 유형: 고정형.
//! 주석 갱신 2027-01-02T15:23:15+09:00. 새 파일.
//! 2027-01-02 한글 독립 Print(주 문서 2024), 96 DPI, 2px 보정 전 실루엣 일치율(Native / fresh WASM).
//! text-beside-side-wrap 7쪽 전쪽 최저 100.00/100.00%. 모든 쪽이 100%다.
//! 인쇄본은 pdf/, 쪽별 원값은 mydocs/pr/assets/text-beside-side-wrap/ 참조.
//!
//! 편집한 문서에서 단보다 좁은 어울림 표 뒤의 문단이 표 옆에 놓이는지 본다. 편집 화면과 저장한 뒤
//! 다시 연 HWP·HWPX에서 글줄마다 왼쪽 끝과 가운데를 한글과 비교한다. 기대값은 같은 문서를 한글 2024로 인쇄해 잰
//! 글줄의 왼쪽 끝과 가운데(px, 96dpi)다.

use rhwp::wasm_api::HwpDocument;

const LONG: &str =
    " 가나다라마바사아자차카타파하 거너더러머버서어저처커터퍼허 고노도로모보소오조초코토포호";

/// 표를 넣을 빈 문단과 `texts` 문단들. `text_first` 면 글을 쓴 뒤에 표를 넣는다.
fn document(texts: &[String], align: &str, text_first: bool) -> HwpDocument {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().unwrap();
    doc.insert_text_native(0, 0, 0, "앞 글").unwrap();
    for para in 0..=texts.len() {
        let at = if para == 0 { 3 } else { 0 };
        doc.split_paragraph_native(0, para, at, None).unwrap();
    }
    let write = |doc: &mut HwpDocument| {
        for (index, text) in texts.iter().enumerate() {
            if !text.is_empty() {
                doc.insert_text_native(0, index + 2, 0, text).unwrap();
            }
        }
    };
    if text_first {
        write(&mut doc);
    }
    let result = doc
        .create_table_ex_native(0, 1, 0, 4, 1, false, Some(&[20000]), Some(&[1000; 4]))
        .unwrap();
    let table = serde_json::from_str::<serde_json::Value>(&result).unwrap()["controlIdx"]
        .as_u64()
        .unwrap() as usize;
    let props = serde_json::json!({
        "textWrap": "Square", "vertRelTo": "Para", "horzRelTo": "Column", "horzAlign": align,
        "treatAsChar": false,
    });
    doc.set_table_properties_native(0, 1, table, &props.to_string())
        .unwrap();
    if !text_first {
        write(&mut doc);
    }
    doc
}

/// 1쪽에서 `start`로 시작하는 글줄의 왼쪽 끝과 가운데.
fn line(doc: &HwpDocument, start: &str) -> (f64, f64) {
    let layout: serde_json::Value =
        serde_json::from_str(&doc.get_page_text_layout_native(0).unwrap()).unwrap();
    let mut rows: Vec<(f64, f64, String)> = Vec::new();
    for run in layout["runs"].as_array().unwrap() {
        let [x, y, h] = ["x", "y", "h"].map(|key| run[key].as_f64().unwrap());
        let text = run["text"].as_str().unwrap();
        match rows
            .iter_mut()
            .find(|row| (row.1 - (y + h / 2.0)).abs() < 0.5)
        {
            Some(row) => row.2.push_str(text),
            None => rows.push((x, y + h / 2.0, text.to_string())),
        }
    }
    let row = rows
        .iter()
        .find(|row| row.2.starts_with(start))
        .unwrap_or_else(|| panic!("{start} 없음: {rows:?}"));
    (row.0, row.1)
}

fn check(doc: &HwpDocument, expected: &[(&str, f64, f64)]) {
    let hwp = HwpDocument::from_bytes(&doc.export_hwp_with_adapter_snapshot().unwrap()).unwrap();
    let hwpx = HwpDocument::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
    for (screen, doc) in [
        ("편집 화면", doc),
        ("HWP로 다시 열기", &hwp),
        ("HWPX로 다시 열기", &hwpx),
    ] {
        for &(start, x, y) in expected {
            let drawn = line(doc, start);
            assert!(
                (drawn.0 - x).abs() < 1.5 && (drawn.1 - y).abs() < 1.0,
                "{screen} {start}: 화면 {drawn:?}, 한글 ({x}, {y})"
            );
        }
    }
}

fn texts(items: &[&str]) -> Vec<String> {
    items.iter().map(|text| text.to_string()).collect()
}

/// 표 높이 안에 드는 문단은 모두 표 오른쪽에, 그 아래 문단은 단의 왼쪽 끝에 놓인다.
#[test]
fn every_paragraph_within_the_table_height_stays_beside_it() {
    let items = texts(&["첫째", "둘째", "셋째", "넷째"]);
    check(
        &document(&items, "Left", false),
        &[
            ("첫째", 387.5, 181.8),
            ("둘째", 387.5, 203.1),
            ("셋째", 387.5, 224.3),
            ("넷째", 113.4, 245.7),
        ],
    );
}

/// 글을 먼저 쓰고 표를 나중에 넣어도 같다. 이때는 표 문단 뒤에 빈 문단이 하나 더 생겨 글이 한 줄씩 아래에 있다.
#[test]
fn paragraphs_written_before_the_table_also_move_beside_it() {
    let items = texts(&["첫째", "둘째", "셋째", "넷째"]);
    check(
        &document(&items, "Left", true),
        &[
            ("첫째", 387.5, 203.1),
            ("둘째", 387.5, 224.3),
            ("셋째", 113.4, 245.7),
            ("넷째", 113.4, 267.0),
        ],
    );
}

/// 사이에 빈 문단이 있어도 표 옆에 남는다.
#[test]
fn blank_paragraphs_do_not_end_the_space_beside_the_table() {
    let items = texts(&["첫째", "", "둘째", "", "셋째"]);
    check(
        &document(&items, "Left", false),
        &[
            ("첫째", 387.5, 181.8),
            ("둘째", 387.5, 224.3),
            ("셋째", 113.4, 267.0),
        ],
    );
}

/// 표가 오른쪽에 있으면 둘째 문단의 긴 글도 표 왼쪽의 좁은 폭에서 줄을 나눈다.
#[test]
fn a_long_paragraph_wraps_within_the_space_beside_the_table() {
    let items = texts(&["5번 첫째 글", &format!("5번 둘째 글{LONG}"), "5번 셋째 글"]);
    check(
        &document(&items, "Right", false),
        &[
            ("5번 첫째", 113.4, 181.8),
            ("5번 둘째", 113.4, 203.1),
            ("너더러", 113.4, 224.3),
            ("초코토", 113.4, 245.7),
            ("5번 셋째", 113.4, 267.0),
        ],
    );
}

/// 표 옆에서 시작한 긴 문단은 표 아래로 내려온 줄부터 단 전체 폭을 쓴다.
#[test]
fn a_long_paragraph_returns_to_the_full_width_below_the_table() {
    let long = format!("7번 둘째 글{}", LONG.repeat(3));
    let items = texts(&["7번 첫째 글", &long, "7번 셋째 글"]);
    check(
        &document(&items, "Left", false),
        &[
            ("7번 첫째", 387.5, 181.8),
            ("7번 둘째", 387.5, 203.1),
            ("너더러", 387.5, 224.3),
            ("초코토", 113.4, 245.7),
            ("7번 셋째", 113.4, 309.7),
        ],
    );
}
