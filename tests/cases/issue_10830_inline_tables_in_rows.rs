//! 검사 유형: 관계형. 글자처럼 취급한 표가 한 문단의 여러 줄에 있을 때 다음 문단의 위치를 본다.
//! 주석 갱신 2026-12-26T17:30:00+09:00. 새 파일.
//! 입력은 합성 문서 `samples/inline-tables-in-rows`의 두 파일이고, `-sizes`는 줄마다 글자 크기가
//! 다르다. 기대값은 문서에 저장된 마지막 줄의 끝(`vertical_pos + line_height + line_spacing`)이고,
//! 한글 2024 인쇄본의 다음 문단도 그 자리에 있다.
//! 실루엣 일치율 1쪽: 첫 파일은 수정 전 Native 30.85%, WASM 31.29%, 수정 후 둘 다 100.00%다.
//! `-sizes`는 수정 전 Native 46.51%, WASM 46.49%, 수정 후 100.00%, 99.98%다.
//! 근거: `pdf/inline-tables-in-rows/`, `mydocs/pr/assets/inline-tables-in-rows/`.

use rhwp::wasm_api::HwpDocument;

const SAMPLE: &[u8] =
    include_bytes!("../../samples/inline-tables-in-rows/inline-tables-in-rows.hwpx");
/// 줄마다 글자 크기가 달라 줄간격도 다른 문단과, 표가 둘째 줄을 여는 문단.
const SIZES: &[u8] =
    include_bytes!("../../samples/inline-tables-in-rows/inline-tables-in-rows-sizes.hwpx");

/// 한 쪽에서 문단마다 첫 글자 줄의 상단(px).
fn paragraph_tops(doc: &HwpDocument, page: u32) -> Vec<(usize, f64)> {
    let layout = doc.get_page_text_layout_native(page).unwrap();
    let layout: serde_json::Value = serde_json::from_str(&layout).unwrap();
    let mut tops: Vec<(usize, f64)> = Vec::new();
    for run in layout["runs"].as_array().unwrap() {
        let Some(para) = run["paraIdx"].as_u64().map(|para| para as usize) else {
            continue;
        };
        let y = run["y"].as_f64().unwrap();
        match tops.iter_mut().find(|(index, _)| *index == para) {
            Some((_, top)) => *top = top.min(y),
            None => tops.push((para, y)),
        }
    }
    tops
}

/// 다음 문단이 이 문단의 저장된 마지막 줄 바로 뒤에서 시작하는지 본다. 어긋난 문단을 돌려준다.
fn misplaced(doc: &HwpDocument) -> Vec<String> {
    let paragraphs = &doc.document().sections[0].paragraphs;
    let mut checked = 0;
    let mut wrong = Vec::new();
    for page in 0..doc.page_count() {
        let tops = paragraph_tops(doc, page);
        for pair in tops.windows(2) {
            let ((index, top), (next, next_top)) = (pair[0], pair[1]);
            if next != index + 1 {
                continue;
            }
            let lines = &paragraphs[index].line_segs;
            let (first, last) = (lines.first().unwrap(), lines.last().unwrap());
            let height =
                last.vertical_pos + last.line_height + last.line_spacing - first.vertical_pos;
            let expected = top + f64::from(height) / 75.0;
            checked += 1;
            if (next_top - expected).abs() > 1.0 {
                wrong.push(format!(
                    "{next}번 문단: 기대 {expected:.1}px, 실제 {next_top:.1}px"
                ));
            }
        }
    }
    assert!(checked >= 13, "확인한 문단 {checked}개");
    wrong
}

#[test]
fn the_next_paragraph_starts_after_the_last_row() {
    for sample in [SAMPLE, SIZES] {
        let doc = HwpDocument::new(sample).unwrap();
        assert_eq!(misplaced(&doc), Vec::<String>::new());
    }
}

#[test]
fn saving_and_reopening_keeps_the_next_paragraph_in_place() {
    for sample in [SAMPLE, SIZES] {
        let doc = HwpDocument::new(sample).unwrap();
        for (label, bytes) in [
            ("HWPX", doc.export_hwpx().unwrap()),
            ("HWP", doc.export_hwp().unwrap()),
        ] {
            let reopened = HwpDocument::new(&bytes).unwrap();
            assert_eq!(misplaced(&reopened), Vec::<String>::new(), "{label}");
        }
    }
}

/// 첫 글자가 큰 문단에서도 작은 글자 줄은 자기 줄 상자 안에 있다. 다음 문단이 바로 뒤에서
/// 시작하므로, 줄이 아래로 밀리면 두 문단의 글이 겹친다.
#[test]
fn small_rows_stay_inside_their_own_line() {
    let doc = HwpDocument::new(SIZES).unwrap();
    let mut checked = 0;
    for page in 0..doc.page_count() {
        let layout = doc.get_page_text_layout_native(page).unwrap();
        let layout: serde_json::Value = serde_json::from_str(&layout).unwrap();
        let runs: Vec<_> = layout["runs"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|run| !run["text"].as_str().unwrap().trim().is_empty())
            .map(|run| {
                let value = |key: &str| run[key].as_f64().unwrap();
                (run["paraIdx"].as_u64(), value("y"), value("y") + value("h"))
            })
            .collect();
        for pair in runs.windows(2).filter(|pair| pair[0].0 != pair[1].0) {
            checked += 1;
            assert!(
                pair[0].2 <= pair[1].1 + 0.1,
                "{page}쪽: 앞 문단 끝 {:.1}, 다음 문단 {:.1}",
                pair[0].2,
                pair[1].1
            );
        }
    }
    assert!(checked >= 14, "확인한 경계 {checked}개");
}
