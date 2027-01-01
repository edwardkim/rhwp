//! 검사 유형: 고정형. 쪽 끝에 걸린 「나눔」 표에서, 글이 남은 높이에 들어가는 행을 한글처럼 그 쪽에 두고 들어가지
//! 않는 행부터 다음 쪽으로 보내는지 본다. 기대값은 같은 문서를 한글 2024로 인쇄한 쪽과 글줄 가운데다.
//! 주석 갱신 2027-01-01T19:01:00+09:00. 새 파일.

use rhwp::wasm_api::HwpDocument;

fn read(path: &str) -> HwpDocument {
    let bytes = std::fs::read(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    HwpDocument::from_bytes(&bytes).unwrap()
}

/// `first`쪽부터 찾은, `text`로 시작하는 글줄의 쪽과 가운데. 한 글줄이 낱말마다 나뉘어 나오므로 이어서 본다.
fn drawn_at(doc: &HwpDocument, first: u32, text: &str) -> (u32, f64) {
    for page in first - 1..doc.page_count() {
        let layout: serde_json::Value =
            serde_json::from_str(&doc.get_page_text_layout_native(page).unwrap()).unwrap();
        let mut lines: Vec<(f64, String)> = Vec::new();
        for run in layout["runs"].as_array().unwrap() {
            let y = run["y"].as_f64().unwrap() + run["h"].as_f64().unwrap() / 2.0;
            let text = run["text"].as_str().unwrap();
            match lines.iter_mut().find(|line| (line.0 - y).abs() < 0.5) {
                Some(line) => line.1.push_str(text),
                None => lines.push((y, text.to_string())),
            }
        }
        if let Some((y, _)) = lines
            .iter()
            .find(|line| line.1.trim_start().starts_with(text))
        {
            return (page + 1, *y);
        }
    }
    panic!("{text} 없음");
}

fn assert_lines(doc: &HwpDocument, first: u32, hancom: &[(&str, u32, f64)]) {
    let hwp = HwpDocument::from_bytes(&doc.export_hwp_with_adapter_snapshot().unwrap()).unwrap();
    let hwpx = HwpDocument::from_bytes(&doc.export_hwpx_native().unwrap()).unwrap();
    for (screen, doc) in [
        ("처음 화면", doc),
        ("HWP로 다시 열기", &hwp),
        ("HWPX로 다시 열기", &hwpx),
    ] {
        for &(text, page, y) in hancom {
            let drawn = drawn_at(doc, first, text);
            assert!(
                drawn.0 == page && (drawn.1 - y).abs() < 1.6,
                "{screen} {text}: 화면 {drawn:?}, 한글 {page}쪽 {y}"
            );
        }
    }
}

/// 행의 선언 높이는 6.9mm다. 남은 높이가 6.0mm면 행을 줄여 쪽 끝에 두고, 5.6mm면 다음 쪽으로 보낸다
/// (1번부터 4번까지, 첫 행은 9번과 10번). 5번부터 8번까지는 걸린 행이 더 높다. 줄이고 남은 높이가 1282HWPUNIT보다
/// 크면 다음 쪽에 빈 칸으로 이어지고(5, 6, 8번), 그보다 작으면 쪽 끝에서 끝난다(7번). 11번과 12번은 첫 행의 글자가
/// 16pt라 경계가 8mm 근처로 옮겨 간다. 13번과 14번은 칸에 세 줄이 든 한 행짜리 표다. 첫 줄이 들어가면 칸 안에서 나뉘고,
/// 들어가지 않으면 표가 통째로 넘어간다.
#[test]
fn rows_whose_text_fits_stay_at_the_page_end() {
    let doc = read("samples/row-at-page-end/row-at-page-end.hwpx");
    assert_eq!(doc.page_count(), 28);
    assert_lines(
        &doc,
        1,
        &[
            ("1번 표 첫째 행", 1, 972.6),
            ("1번 표 둘째 행", 1, 994.5),
            ("1번 표 셋째 행", 2, 149.4),
            ("1번 표 다음 문단", 2, 172.9),
            ("2번 표 첫째 행", 3, 973.9),
            ("2번 표 둘째 행", 4, 149.4),
            ("2번 표 셋째 행", 4, 175.4),
            ("2번 표 다음 문단", 4, 199.1),
            ("3번 표 첫째 행", 5, 946.4),
            ("3번 표 둘째 행", 5, 972.6),
            ("3번 표 셋째 행", 5, 994.5),
            ("3번 표 다음 문단", 6, 139.1),
            ("4번 표 첫째 행", 7, 947.7),
            ("4번 표 둘째 행", 7, 973.9),
            ("4번 표 셋째 행", 8, 149.4),
            ("4번 표 다음 문단", 8, 172.9),
            ("5번 표 첫째 행", 9, 965.9),
            ("5번 표 둘째 행", 9, 991.2),
            ("5번 표 셋째 행", 10, 183.7),
            ("5번 표 다음 문단", 10, 207.2),
            ("6번 표 첫째 행", 11, 939.7),
            ("6번 표 둘째 행", 11, 965.9),
            ("6번 표 다음 문단", 12, 181.0),
            ("7번 표 첫째 행", 13, 939.7),
            ("7번 표 둘째 행", 13, 965.9),
            ("7번 표 셋째 행", 13, 991.2),
            ("7번 표 다음 문단", 14, 139.1),
            ("8번 표 첫째 행", 15, 939.7),
            ("8번 표 둘째 행", 15, 965.9),
            ("8번 표 셋째 행", 15, 991.2),
            ("8번 표 다음 문단", 16, 165.2),
            ("9번 표 첫째 행", 17, 994.5),
            ("9번 표 둘째 행", 18, 149.4),
            ("9번 표 셋째 행", 18, 175.4),
            ("9번 표 다음 문단", 18, 199.1),
            ("10번 표 다음 문단", 19, 991.5),
            ("10번 표 첫째 행", 20, 149.4),
            ("10번 표 둘째 행", 20, 175.4),
            ("10번 표 셋째 행", 20, 201.6),
            ("11번 표 첫째 행", 21, 990.5),
            ("11번 표 둘째 행", 22, 149.4),
            ("11번 표 셋째 행", 22, 175.4),
            ("11번 표 다음 문단", 22, 199.1),
            ("12번 표 다음 문단", 23, 991.5),
            ("12번 표 첫째 행", 24, 153.8),
            ("12번 표 둘째 행", 24, 183.9),
            ("12번 표 셋째 행", 24, 210.1),
            ("13번 표 첫째 행", 25, 994.5),
            ("이어지는 줄", 26, 146.7),
            ("13번 표 다음 문단", 26, 188.9),
            ("14번 표 다음 문단", 27, 991.5),
            ("14번 표 첫째 행", 28, 144.7),
        ],
    );
}

/// 글줄 기록이 없고 세로 오프셋이 0인 표. 네 가지씩 남은 높이가 첫 줄과 안 여백보다 60, 90, 110, 140HWPUNIT 크다.
/// 한글은 칸의 줄 수(1번부터 8번까지 한 줄, 9번부터 세 줄)와 행 수(1행과 3행)에 상관없이 100HWPUNIT보다 클 때만
/// 첫 줄을 쪽 끝에 둔다. 3번과 4번 표 뒤의 문단은 표가 차지한 자리를 따로 다루므로 여기서 보지 않는다.
#[test]
fn opening_line_needs_the_same_rest_without_line_records() {
    let doc = read("samples/row-at-page-end/opening-line-without-line-records.hwpx");
    assert_lines(
        &doc,
        1,
        &[
            ("1번 표 다음 문단", 1, 991.5),
            ("1번 표 첫째 행", 2, 159.0),
            ("2번 표 다음 문단", 3, 991.5),
            ("2번 표 첫째 행", 4, 158.8),
            ("3번 표 첫째 행", 5, 985.3),
            ("4번 표 첫째 행", 7, 985.3),
            ("5번 표 다음 문단", 9, 991.5),
            ("5번 표 첫째 행", 10, 159.0),
            ("5번 표 둘째 행", 10, 185.2),
            ("5번 표 셋째 행", 10, 211.4),
            ("6번 표 다음 문단", 11, 991.5),
            ("6번 표 첫째 행", 12, 158.8),
            ("6번 표 둘째 행", 12, 185.0),
            ("6번 표 셋째 행", 12, 211.1),
            ("7번 표 첫째 행", 13, 985.3),
            ("7번 표 둘째 행", 14, 158.6),
            ("7번 표 셋째 행", 14, 184.9),
            ("7번 표 다음 문단", 14, 217.8),
            ("8번 표 첫째 행", 15, 985.3),
            ("8번 표 둘째 행", 16, 158.5),
            ("8번 표 셋째 행", 16, 184.7),
            ("8번 표 다음 문단", 16, 217.3),
            ("9번 표 다음 문단", 17, 991.5),
            ("9번 표 첫째 행", 18, 154.5),
            ("10번 표 다음 문단", 19, 991.5),
            ("10번 표 첫째 행", 20, 154.3),
            ("11번 표 첫째 행", 21, 985.3),
            ("11번 표 다음 문단", 22, 207.9),
            ("12번 표 첫째 행", 23, 985.3),
            ("12번 표 다음 문단", 24, 207.1),
            ("13번 표 다음 문단", 25, 991.5),
            ("13번 표 첫째 행", 26, 154.5),
            ("13번 표 둘째 행", 26, 218.7),
            ("13번 표 셋째 행", 26, 244.8),
            ("14번 표 다음 문단", 27, 991.5),
            ("14번 표 첫째 행", 28, 154.3),
            ("14번 표 둘째 행", 28, 218.4),
            ("14번 표 셋째 행", 28, 244.6),
            ("15번 표 첫째 행", 29, 985.3),
            ("15번 표 둘째 행", 30, 201.2),
            ("15번 표 셋째 행", 30, 227.4),
            ("15번 표 다음 문단", 30, 260.1),
            ("16번 표 첫째 행", 31, 985.3),
            ("16번 표 둘째 행", 32, 200.5),
            ("16번 표 셋째 행", 32, 226.7),
            ("16번 표 다음 문단", 32, 259.3),
        ],
    );
}

/// Enter로 밀려 쪽 끝에 걸린 표. 13번이면 두 행이 모두 4쪽에 남고, 14번이면 첫 행의 첫 줄만 남는다.
#[test]
fn edited_table_is_divided_where_hancom_divides_it() {
    let mut doc = read("samples/issue8742/36483048_approval_body.hwpx");
    let end = doc.get_paragraph_length_native(0, 41).unwrap();
    for _ in 0..13 {
        doc.split_paragraph_native(0, 41, end, None).unwrap();
    }
    assert_lines(&doc, 4, &[("기관명", 4, 977.7), ("강동구", 4, 1011.6)]);
    doc.split_paragraph_native(0, 41, end, None).unwrap();
    assert_lines(
        &doc,
        4,
        &[
            ("기관명", 4, 1007.4),
            ("책임자 성명", 5, 108.5),
            ("강동구", 5, 131.3),
        ],
    );
}

/// 첫 문단에서 Enter를 세 번 치면 글이 없는 둘째 행이 쪽 끝에 걸린다. 한글은 남은 높이 2,850HWPUNIT쯤을 2쪽에 잇고,
/// 쪽 나누기가 있는 다음 문단은 3쪽에서 시작한다.
#[test]
fn rest_of_a_blank_row_continues_on_the_next_page() {
    let mut doc = read("samples/issue3587/c-transport-cli-block-from-hwp.hwp");
    for _ in 0..3 {
        let end = doc.get_paragraph_length_native(0, 0).unwrap();
        doc.split_paragraph_native(0, 0, end, None).unwrap();
    }
    assert_eq!(doc.page_count(), 5);
    assert_eq!(drawn_at(&doc, 2, "실험").0, 3);
    let svg = doc.render_page_svg_native(1).unwrap();
    let mut rules: Vec<f64> = svg
        .split("<line ")
        .skip(1)
        .filter_map(|line| {
            let y = |name: &str| -> Option<f64> {
                line.split(&format!("{name}=\""))
                    .nth(1)?
                    .split('"')
                    .next()?
                    .parse()
                    .ok()
            };
            (y("y1")? == y("y2")?).then(|| y("y1"))?
        })
        .collect();
    rules.dedup();
    assert_eq!(rules.len(), 2, "2쪽 가로 괘선 {rules:?}");
    assert!((rules[0] - 39.5).abs() < 1.6 && (rules[1] - 77.5).abs() < 1.6);
}
