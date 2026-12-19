//! 고정형: 차트 값축 눈금(시작·끝·간격)을 독립 한컴 2020 Print PDF 에서 읽은 값으로 고정한다.
//! 주석 갱신: 2026-12-20T12:00+09:00 (새 파일).
//! 2026-12-20 측정 raw(96dpi, Visual Sweep 2px 실루엣, PDFium 래스터, `--compat 2022`):
//! `samples/issue5447/누적세로막대형-계열삭제.hwp`·`.hwpx`(issue5652 사본 같음) 1쪽(전 1쪽)
//! Native 99.04% / fresh WASM 95.99%, 전쪽 최저값 같음. 수정 전 devel 은 73.75% / 69.13%.
//! 근거: mydocs/pr/assets/issue_10551_chart-axis-padding/README.md.
//! 직접 판독: 같은 쪽 PDF 의 값축 눈금 0·2·4·6·8·10 과 후보 Native·WASM 출력의 눈금이 같다.
//!
//! 0에서 시작하는 세로 값축의 끝은 최댓값에 범위의 5%를 더해 눈금 단위로 올린다.
//!
//! 공개 샘플 `samples/chart/세로막대형/누적세로막대형.hwpx` 에서 "계열 2" 를 지운 누적 세로
//! 막대(누적 최댓값 9.5)를 데스크톱 한컴 2020 은 0~10, 2 단위로 그린다
//! (`pdf/issue5447/누적세로막대형-계열삭제-hwpx-2020.pdf`, 계열을 지운 문서를 한컴이 인쇄한 PDF).
//! 여백을 10% 로 잡으면 10.45 가 12 로 올라가 2 단위 6칸이 칸 수 한도를 넘고 5 단위
//! (0~15)가 된다. `samples/issue5447` 은 회귀 코퍼스로 쓰지 않으므로 입력은 시험 안에서
//! 공개 샘플의 차트 XML 에서 둘째 계열만 지워 만든다. 이 XML 은 issue5447 표본의 차트 XML 과
//! 남은 계열의 `c:idx`·`c:order`(2→1)만 다르고 값축 계산에 쓰는 값은 같다. 대조군(지우지 않은
//! 문서, 누적 최댓값 12.3)은 같은 PDF 묶음의 `누적세로막대형-대조군-hwpx-2020.pdf` 대로 0~15, 5 단위다.
#![cfg(not(target_arch = "wasm32"))]

use std::io::{Cursor, Read, Write};
use std::path::Path;

use rhwp::document_core::DocumentCore;

const SAMPLE: &str = "samples/chart/세로막대형/누적세로막대형.hwpx";
const CHART_PART: &str = "Chart/chart1.xml";

fn sample_bytes() -> Vec<u8> {
    std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE)).expect("read sample")
}

/// 차트 XML 에서 `index` 번째(0부터) `<c:ser>` 묶음을 지운다.
fn drop_series(xml: &str, index: usize) -> String {
    let mut start = 0;
    for _ in 0..index {
        start = xml[start..].find("</c:ser>").expect("계열 끝") + start + "</c:ser>".len();
    }
    let open = xml[start..].find("<c:ser>").expect("계열 시작") + start;
    let close = xml[open..].find("</c:ser>").expect("계열 끝") + open + "</c:ser>".len();
    format!("{}{}", &xml[..open], &xml[close..])
}

/// HWPX zip 을 항목 순서·압축 방식을 그대로 두고 차트 XML 만 바꿔 다시 묶는다.
fn with_chart(bytes: &[u8], edit: impl Fn(&str) -> String) -> Vec<u8> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).expect("zip");
    let mut out = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for i in 0..archive.len() {
        let mut file = archive.by_index(i).expect("entry");
        let name = file.name().expect("name").to_string();
        let options =
            zip::write::SimpleFileOptions::default().compression_method(file.compression());
        let mut data = Vec::new();
        file.read_to_end(&mut data).expect("read entry");
        if name == CHART_PART {
            data = edit(std::str::from_utf8(&data).expect("utf8")).into_bytes();
        }
        out.start_file(name, options).expect("start");
        out.write_all(&data).expect("write");
    }
    out.finish().expect("finish").into_inner()
}

/// 첫 쪽 차트 묶음의 값축 눈금(숫자로만 된 글)을 정렬해 (시작, 끝, 간격) 으로.
fn value_axis(bytes: &[u8]) -> (f64, f64, f64) {
    let core = DocumentCore::from_bytes(bytes).expect("open");
    let svg = core.render_page_svg_native(0).expect("첫 쪽 SVG");
    let doc = roxmltree::Document::parse(&svg).expect("SVG 파싱");
    let chart = doc
        .descendants()
        .find(|n| n.attribute("class") == Some("hwp-ooxml-chart"))
        .expect("차트 묶음 없음");
    let mut labels: Vec<f64> = chart
        .descendants()
        .filter(|n| n.has_tag_name("text"))
        .filter_map(|n| n.text())
        .filter_map(|t| t.trim().parse::<f64>().ok())
        .collect();
    labels.sort_by(|a, b| a.partial_cmp(b).unwrap());
    labels.dedup();
    assert!(labels.len() >= 2, "눈금 부족 {labels:?}");
    (labels[0], *labels.last().unwrap(), labels[1] - labels[0])
}

/// 둘째 계열을 지운 누적 최댓값 9.5 → 0~10, 2 단위.
#[test]
fn stacked_column_axis_after_series_delete_matches_print() {
    let bytes = with_chart(&sample_bytes(), |xml| drop_series(xml, 1));
    assert_eq!(value_axis(&bytes), (0.0, 10.0, 2.0));
}

/// 지우지 않은 대조군(누적 최댓값 12.3) → 0~15, 5 단위.
#[test]
fn stacked_column_axis_control_matches_print() {
    assert_eq!(value_axis(&sample_bytes()), (0.0, 15.0, 5.0));
}
