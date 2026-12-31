//! 검사 유형: 관계형. 자리차지 표가 든 문단에 글자를 넣어도 그 문단과 다음 문단이 열었을 때의 자리에 있는지 본다.
//! 주석 갱신 2026-12-31T06:00:00+09:00. 넘어간 표 아래의 글 자리를 한글 인쇄 값으로 고정했다.
//! 기대값은 한글이 저장한 줄 위치다. 글자 하나로 줄 수가 바뀌지 않으면 다음 문단은 움직이지 않아야 한다.
//! 견본은 저장소에 있는 `samples/docs1273/3121597.hwpx`(표가 글줄 아래)와
//! `samples/issue8156/titled-host-hancom2020-saved.hwp`(글줄이 표 아래)다.

use rhwp::wasm_api::HwpDocument;

const BELOW_TEXT: &str = "samples/docs1273/3121597.hwpx";
const ABOVE_TEXT: &str = "samples/issue8156/titled-host-hancom2020-saved.hwp";

fn open(path: &str) -> HwpDocument {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    HwpDocument::from_bytes(&std::fs::read(path).unwrap()).unwrap()
}

/// `para`부터 일곱 문단까지 본문 글이 시작하는 자리 (문단, 쪽, 위끝).
fn positions(doc: &HwpDocument, para: usize) -> Vec<(usize, u32, i64)> {
    let mut found: Vec<(usize, u32, i64)> = Vec::new();
    for page in 0..doc.page_count() {
        let layout = doc.get_page_text_layout_native(page).unwrap();
        let layout: serde_json::Value = serde_json::from_str(&layout).unwrap();
        for run in layout["runs"].as_array().unwrap() {
            let Some(index) = run["paraIdx"].as_u64().map(|index| index as usize) else {
                continue;
            };
            if run.get("parentParaIdx").is_none()
                && (para..para + 7).contains(&index)
                && !run["text"].as_str().unwrap().trim().is_empty()
                && !found.iter().any(|(known, ..)| *known == index)
            {
                found.push((index, page, run["y"].as_f64().unwrap().round() as i64));
            }
        }
    }
    found
}

/// 글자를 넣은 편집 화면과 두 형식의 저장본이 열었을 때와 같은지 본다.
fn assert_typing_keeps_positions(path: &str, para: usize) {
    let mut doc = open(path);
    let opened = positions(&doc, para);
    assert!(opened.len() > 2, "{path} {para}: {opened:?}");
    let pages = doc.page_count();
    doc.insert_text_native(0, para, 1, "가").unwrap();
    assert_eq!(doc.page_count(), pages, "{path} {para}");
    assert_eq!(positions(&doc, para), opened, "{path} {para} 편집 화면");
    for (form, bytes) in [
        ("HWP", doc.export_hwp_native().unwrap()),
        ("HWPX", doc.export_hwpx_native().unwrap()),
    ] {
        let saved = HwpDocument::from_bytes(&bytes).unwrap();
        assert_eq!(positions(&saved, para), opened, "{path} {para} {form}");
    }
}

#[test]
fn typing_above_a_float_keeps_the_next_paragraph_below_it() {
    for para in [11, 14, 16, 18] {
        assert_typing_keeps_positions(BELOW_TEXT, para);
    }
}

#[test]
fn typing_below_own_float_keeps_the_line_below_it() {
    for para in [5, 15, 21, 27] {
        assert_typing_keeps_positions(ABOVE_TEXT, para);
    }
}

/// 글이 늘어 표에 걸리는 줄은 표 아래로 내려가고 다음 문단을 그 줄만큼만 민다.
#[test]
fn a_line_that_no_longer_fits_above_moves_the_next_paragraph_by_one_line() {
    let mut doc = open(BELOW_TEXT);
    let opened = positions(&doc, 11);
    doc.insert_text_native(0, 11, 1, &"가나다라마바사 아자차카타파하 ".repeat(5))
        .unwrap();
    let grown = positions(&doc, 11);
    let y = |list: &[(usize, u32, i64)], para: usize| {
        list.iter().find(|(index, ..)| *index == para).unwrap().2
    };
    let next = opened[1].0;
    let moved = y(&grown, next) - y(&opened, next);
    assert_eq!(y(&grown, 11), y(&opened, 11));
    assert!((20..=26).contains(&moved), "{opened:?} → {grown:?}");
}

/// 글이 한 줄 늘어 뒤 문단의 글줄은 앞 쪽에 남고 표만 다음 쪽으로 넘어가도, 저장본이 편집 화면과 같다.
#[test]
fn a_float_pushed_to_the_next_page_keeps_its_text_on_the_saved_page() {
    let mut doc = open(BELOW_TEXT);
    let opened = positions(&doc, 14);
    doc.insert_text_native(0, 11, 1, &"가나다라마바사 아자차카타파하 ".repeat(5))
        .unwrap();
    let edited = positions(&doc, 14);
    assert_eq!((opened[0].0, opened[0].1), (14, 0), "{opened:?}");
    // 한/글 2024 인쇄: 넘어간 표 아래에 빈 줄을 하나 두고 다음 글줄이 온다.
    assert_eq!(
        edited,
        [(14, 0, 1040), (16, 1, 367), (18, 1, 712), (20, 1, 1029)],
        "편집 화면"
    );
    for (form, bytes) in [
        ("HWP", doc.export_hwp_native().unwrap()),
        ("HWPX", doc.export_hwpx_native().unwrap()),
    ] {
        let saved = HwpDocument::from_bytes(&bytes).unwrap();
        assert_eq!(positions(&saved, 14), edited, "{form}");
    }
}

/// 쪽을 거의 채운 표 위의 글줄이 커져 표 아래로 내려가면 다음 문단은 바로 다음 쪽으로 간다.
/// 저장한 문서를 한글 2024로 인쇄하면 5쪽이다.
#[test]
fn a_line_pushed_to_the_page_end_moves_the_next_paragraph_one_page() {
    let mut doc = open("samples/issue8877/36317264_approval.hwpx");
    assert_eq!(doc.page_count(), 4);
    let options = serde_json::json!({
        "sectionIdx": 1, "paraIdx": 0, "charOffset": 1, "rowCount": 1, "colCount": 1,
        "treatAsChar": true, "colWidths": [3000], "rowHeights": [1000],
    });
    doc.create_table_ex(&options.to_string()).unwrap();
    assert_eq!(doc.page_count(), 5, "편집 화면");
    for bytes in [
        doc.export_hwp_native().unwrap(),
        doc.export_hwpx_native().unwrap(),
    ] {
        assert_eq!(HwpDocument::from_bytes(&bytes).unwrap().page_count(), 5);
    }
}
