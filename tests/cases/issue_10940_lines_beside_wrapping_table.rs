//! 검사 유형: 고정형과 관계형. 글자처럼 취급한 표가 든 문단의 글줄이 같은 문단의 떠 있는 표를 비켜 가는지 본다.
//! 주석 갱신 2026-12-28T00:00:00+09:00. 새 파일.
//! 기대값은 같은 편집을 저장한 HWP를 한글 2024로 인쇄한 PDF에서 잰 글줄의 위끝과 글의 왼쪽 끝(96dpi px)이다.
//! 저장하고 다시 연 문서는 편집 화면과 같아야 한다.

use rhwp::wasm_api::HwpDocument;

const TEXT: &str = "아자차카 타파하 거너더러 머버서 어저처커 터퍼허 고노도로 모보소 오조초코 토포호 구누두루 무부수 우주추쿠";
const SHORT: &str = "가나다라 마바사 고노도로";

fn document(paragraphs: &[&str]) -> HwpDocument {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document_native().unwrap();
    for (index, text) in paragraphs.iter().enumerate() {
        if index > 0 {
            let end = paragraphs[index - 1].chars().count();
            doc.split_paragraph_native(0, index - 1, end, None).unwrap();
        }
        doc.insert_text_native(0, index, 0, text).unwrap();
    }
    doc
}

fn inline_table(doc: &mut HwpDocument, para: usize, offset: usize, width: u32, height: u32) -> u32 {
    let options = serde_json::json!({
        "sectionIdx": 0, "paraIdx": para, "charOffset": offset, "rowCount": 1, "colCount": 1,
        "treatAsChar": true, "colWidths": [width], "rowHeights": [height],
    });
    let result = doc.create_table_ex(&options.to_string()).unwrap();
    let result: serde_json::Value = serde_json::from_str(&result).unwrap();
    result["controlIdx"].as_u64().unwrap() as u32
}

struct Float {
    offset: usize,
    wrap: &'static str,
    left: u32,
    top: u32,
    height: u32,
}

fn floating_table(doc: &mut HwpDocument, para: usize, float: Float) {
    let table = inline_table(doc, para, float.offset, 5000, float.height);
    let properties = serde_json::json!({
        "treatAsChar": false, "textWrap": float.wrap, "vertRelTo": "Para", "horzRelTo": "Para",
        "horzOffset": float.left, "vertOffset": float.top,
    });
    doc.set_table_properties(0, para as u32, table, &properties.to_string())
        .unwrap();
}

/// 한 쪽의 글 조각 (위끝, 왼쪽 끝, 글). 표 칸의 글은 뺀다.
fn runs(doc: &HwpDocument, page: u32) -> Vec<(f64, f64, String)> {
    let layout = doc.get_page_text_layout_native(page).unwrap();
    let layout: serde_json::Value = serde_json::from_str(&layout).unwrap();
    layout["runs"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|run| run.get("parentParaIdx").is_none())
        .filter(|run| !run["text"].as_str().unwrap().trim().is_empty())
        .map(|run| {
            (
                run["y"].as_f64().unwrap(),
                run["x"].as_f64().unwrap(),
                run["text"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

/// `text`로 시작하는 글 조각이 `(위끝, 왼쪽 끝)`에 있는지 본다.
fn assert_at(doc: &HwpDocument, page: u32, text: &str, expected: (f64, f64)) {
    let runs = runs(doc, page);
    let found = runs
        .iter()
        .find(|run| run.2.trim_start().starts_with(text))
        .unwrap_or_else(|| panic!("{text}: 없음 {runs:?}"));
    assert!(
        (found.0 - expected.0).abs() < 1.0 && (found.1 - expected.1).abs() < 2.0,
        "{text}: {found:?}, 한글 {expected:?}"
    );
}

/// 편집 화면과 저장본에 같은 검사를 한다.
fn each_form(doc: &HwpDocument, check: impl Fn(&HwpDocument)) {
    check(doc);
    let hwp = HwpDocument::from_bytes(&doc.export_hwp_native().unwrap()).unwrap();
    check(&hwp);
    let hwpx = HwpDocument::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
    check(&hwpx);
    for page in 0..doc.page_count() {
        assert_eq!(runs(&hwp, page), runs(doc, page), "HWP {page}");
        assert_eq!(runs(&hwpx, page), runs(doc, page), "HWPX {page}");
    }
}

#[test]
fn text_fills_both_sides_of_a_square_table() {
    let first = format!("기본 {TEXT}");
    let mut doc = document(&[&first, "사이"]);
    floating_table(
        &mut doc,
        0,
        Float {
            offset: 10,
            wrap: "Square",
            left: 9000,
            top: 0,
            height: 1000,
        },
    );
    inline_table(&mut doc, 0, 20, 3000, 1000);
    each_form(&doc, |doc| {
        assert_at(doc, 0, "기본", (142.1, 113.0));
        assert_at(doc, 0, "하 거너더러", (142.1, 307.0));
        assert_at(doc, 0, "오조초코", (165.1, 113.0));
        assert_at(doc, 0, "사이", (186.4, 113.0));
    });
}

#[test]
fn a_square_table_below_the_first_line_splits_only_the_lines_it_meets() {
    let first = format!("내린 {TEXT}");
    let mut doc = document(&[&first, "사이"]);
    floating_table(
        &mut doc,
        0,
        Float {
            offset: 10,
            wrap: "Square",
            left: 9000,
            top: 2400,
            height: 1000,
        },
    );
    inline_table(&mut doc, 0, 20, 3000, 1000);
    each_form(&doc, |doc| {
        // 한글은 첫 줄을 단 전체에, 둘째 줄을 표의 양옆에 놓는다.
        assert_at(doc, 0, "내린", (142.1, 113.0));
        assert_at(doc, 0, "부수", (165.1, 307.0));
        assert_at(doc, 0, "사이", (186.4, 113.0));
    });
}

#[test]
fn a_tall_square_table_also_splits_the_next_paragraph() {
    let next = format!("사이 {TEXT}");
    let mut doc = document(&[&format!("높은 {SHORT}"), &next, "끝"]);
    floating_table(
        &mut doc,
        0,
        Float {
            offset: 6,
            wrap: "Square",
            left: 30000,
            top: 0,
            height: 6000,
        },
    );
    inline_table(&mut doc, 0, 4, 3000, 1000);
    each_form(&doc, |doc| {
        assert_at(doc, 0, "높은", (142.1, 113.0));
        assert_at(doc, 0, "사이", (165.1, 113.0));
        assert_at(doc, 0, "모보소", (165.1, 587.0));
    });
}

#[test]
fn lines_start_below_a_top_and_bottom_table() {
    let first = format!("섞음 {TEXT}");
    let mut doc = document(&[&first, "사이"]);
    floating_table(
        &mut doc,
        0,
        Float {
            offset: 12,
            wrap: "TopAndBottom",
            left: 36000,
            top: 0,
            height: 1000,
        },
    );
    floating_table(
        &mut doc,
        0,
        Float {
            offset: 10,
            wrap: "Square",
            left: 9000,
            top: 0,
            height: 1000,
        },
    );
    inline_table(&mut doc, 0, 20, 3000, 1000);
    each_form(&doc, |doc| {
        assert_at(doc, 0, "섞음", (166.7, 113.0));
        assert_at(doc, 0, "토포호", (189.7, 113.0));
        assert_at(doc, 0, "사이", (211.0, 113.0));
    });
}

#[test]
fn the_next_paragraph_starts_below_a_table_hanging_under_the_line() {
    let mut doc = document(&["함께 가나다라 마바사", "뒤", "끝"]);
    floating_table(
        &mut doc,
        0,
        Float {
            offset: 2,
            wrap: "TopAndBottom",
            left: 36000,
            top: 3000,
            height: 1000,
        },
    );
    inline_table(&mut doc, 0, 4, 3000, 1000);
    each_form(&doc, |doc| {
        assert_at(doc, 0, "함께", (142.1, 113.0));
        assert_at(doc, 0, "뒤", (197.1, 113.0));
    });
}

/// 표와 첫 줄이 쪽에 들어가면 그 쪽에 두고, 넘치는 줄만 다음 쪽으로 보낸다.
#[test]
fn only_the_lines_that_do_not_fit_move_to_the_next_page() {
    let long = "가나다라 마바사 아자차카 타파하 거너더러 머버서 어저처커 터퍼허 고노도로 모보소 오조초코 토포호 구누두루 무부수 우주추쿠 ".repeat(2);
    for (wrap, before, first_on_next) in [
        ("TopAndBottom", 37, "서 어저처커"),
        ("TopAndBottom", 38, "오조초코"),
        ("TopAndBottom", 39, "가나"),
        ("Square", 37, "다음"),
        ("Square", 38, "너더러"),
        ("Square", 39, "도로"),
        ("Square", 40, "가나"),
    ] {
        let filler: Vec<String> = (0..before).map(|index| format!("채움{index}")).collect();
        let mut paragraphs: Vec<&str> = filler.iter().map(String::as_str).collect();
        paragraphs.push(&long);
        paragraphs.push("다음");
        let mut doc = document(&paragraphs);
        floating_table(
            &mut doc,
            before,
            Float {
                offset: 10,
                wrap,
                left: 9000,
                top: 0,
                height: 1000,
            },
        );
        inline_table(&mut doc, before, 4, 3000, 1000);
        each_form(&doc, |doc| {
            assert_eq!(doc.page_count(), 2, "{wrap} {before}");
            let next = runs(doc, 1);
            assert!(
                next[0].2.starts_with(first_on_next),
                "{wrap} {before}: {:?}",
                next[0]
            );
            let count: usize = (0..2)
                .flat_map(|page| runs(doc, page))
                .map(|run| run.2.chars().filter(|ch| !ch.is_whitespace()).count())
                .sum();
            let written: usize = paragraphs
                .iter()
                .map(|text| text.chars().filter(|ch| !ch.is_whitespace()).count())
                .sum();
            assert_eq!(
                count, written,
                "{wrap} {before}: 글이 한 번씩 그려져야 한다"
            );
        });
    }
}
