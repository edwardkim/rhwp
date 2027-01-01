//! 검사 유형: 관계형·고정형.
//! 주석 갱신 2027-01-01T20:36:38+09:00. 직전 변경 e9ef9a2e68 2027-01-01 19:16:05 +0900.
//! 2027-01-01 한글 독립 Print(주 문서 2024), 96 DPI, 2px 보정 전 실루엣 일치율(Native / fresh WASM).
//! page-below-carried-picture 8쪽 전쪽 최저 98.50/98.70%.
//! 1쪽 98.50/98.70% · 2쪽 99.62/99.99% · 3쪽 100.00/100.00% · 4쪽 100.00/100.00% · 5쪽 100.00/100.00% · 6쪽 100.00/100.00% · 7쪽 100.00/100.00% · 8쪽 100.00/100.00%
//! saved-six-pages 6쪽 전쪽 최저 93.10/98.99%.
//! 1쪽 93.10/99.49% · 2쪽 96.85/98.99% · 3쪽 93.36/100.00% · 4쪽 99.88/100.00% · 5쪽 100.00/100.00% · 6쪽 100.00/100.00%
//! 한글 2020 원본 대조군 #10404 7쪽 전쪽 최저 95.44/99.99%.
//! 3쪽 99.81/100.00% · 4쪽 99.85/100.00% · 5쪽 99.75/100.00% · 6쪽 100.00/100.00% · 7쪽 100.00/100.00%
//! 독립 인쇄본과 편집 조건, 페이지별 원값은 mydocs/pr/assets/edit-flow-11228/README.md 참조.
//!
//! 앞 쪽에서 넘어온 그림 아래에서 시작하는 쪽의 줄 자리와, 그런 쪽을 저장한 파일의 쪽 시작을
//! 본다. 기대값은 같은 편집을 저장해 한글 2024로 인쇄한 쪽수와 글줄 가운데다.

use rhwp::wasm_api::HwpDocument;

const SAMPLE: &str = "samples/issue10404/donghae-report-p17-22.hwp";

fn reopen(bytes: &[u8]) -> HwpDocument {
    HwpDocument::from_bytes(bytes).unwrap()
}

fn read(path: &str) -> HwpDocument {
    reopen(&std::fs::read(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).unwrap())
}

/// `<그림 1-N>`으로 시작하는 설명 글의 쪽과 글줄 가운데.
fn captions(doc: &HwpDocument) -> Vec<(u32, String, f64)> {
    let mut found = Vec::new();
    for page in 0..doc.page_count() {
        let layout: serde_json::Value =
            serde_json::from_str(&doc.get_page_text_layout_native(page).unwrap()).unwrap();
        // 한 글줄이 글꼴마다 나뉘어 나온다.
        let mut lines: Vec<(f64, String)> = Vec::new();
        for run in layout["runs"].as_array().unwrap() {
            let y = run["y"].as_f64().unwrap() + run["h"].as_f64().unwrap() / 2.0;
            let text = run["text"].as_str().unwrap();
            match lines.iter_mut().find(|line| (line.0 - y).abs() < 0.5) {
                Some(line) => line.1.push_str(text),
                None => lines.push((y, text.to_string())),
            }
        }
        lines.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (y, text) in lines {
            if let Some(name) = text.trim_start().strip_prefix("<그림 ") {
                found.push((page + 1, name.chars().take(3).collect(), y));
            }
        }
    }
    found
}

fn assert_captions(doc: &mut HwpDocument, pages: u32, hancom: &[(u32, &str, f64)]) {
    let hwp = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    let hwpx = reopen(&doc.export_hwpx_native().unwrap());
    for (screen, doc) in [
        ("편집 화면", &*doc),
        ("HWP로 다시 열기", &hwp),
        ("HWPX로 다시 열기", &hwpx),
    ] {
        assert_eq!(doc.page_count(), pages, "{screen}");
        let drawn = captions(doc);
        assert_eq!(drawn.len(), hancom.len(), "{screen}: {drawn:?}");
        for (drawn, &(page, name, y)) in drawn.iter().zip(hancom) {
            assert!(
                (drawn.0, drawn.1.as_str()) == (page, name) && (drawn.2 - y).abs() < 1.6,
                "{screen}: 화면 {drawn:?}, 한글 {page}쪽 {name} {y}"
            );
        }
    }
}

fn after_enters(para: usize, enters: usize) -> HwpDocument {
    let mut doc = read(SAMPLE);
    for _ in 0..enters {
        doc.split_paragraph_native(0, para, 0, None).unwrap();
    }
    doc
}

/// 넘어온 그림 아래의 첫 글줄은 문단 위 간격 없이 그림에 붙는다. 쪽을 나눌 때 그 간격을 더하면 5쪽 끝에
/// 들어갈 설명 글이 6쪽으로 넘어간다.
#[test]
fn last_line_fits_on_the_page_below_a_carried_picture() {
    assert_captions(
        &mut after_enters(24, 7),
        8,
        &[
            (3, "1-2", 816.0),
            (4, "1-3", 774.0),
            (5, "1-4", 986.0),
            (7, "1-5", 920.0),
            (8, "1-6", 923.0),
        ],
    );
}

/// 그림 아래의 빈 글줄들 뒤로 옮겨 온 설명 글이다. 편집 화면에서 앞 줄의 줄 간격을 한 번 더 세면 8px 내려간다.
#[test]
fn moved_line_follows_the_blank_lines_below_a_carried_picture() {
    assert_captions(
        &mut after_enters(29, 3),
        7,
        &[
            (3, "1-2", 816.0),
            (4, "1-3", 774.0),
            (5, "1-4", 837.0),
            (6, "1-5", 936.0),
            (7, "1-6", 956.0),
        ],
    );
}

/// 그림이 든 문단 뒤에도 앞 쪽에 글줄이 더 들어가면, 새 쪽을 여는 글줄은 그 그림 아래끝으로 되돌아가 저장된다.
/// 이 자리를 쪽의 시작으로 읽지 못하면 그 쪽의 글줄이 앞 쪽에 이어져 한 쪽이 사라진다.
#[test]
fn page_opened_below_a_picture_of_an_earlier_paragraph_is_read_back() {
    for (para, hancom) in [
        (
            29,
            [(3, 816.0), (4, 774.0), (5, 837.0), (7, 101.0), (8, 101.0)],
        ),
        (
            33,
            [(3, 816.0), (4, 774.0), (5, 837.0), (5, 991.0), (8, 101.0)],
        ),
    ] {
        let hancom: Vec<_> = ["1-2", "1-3", "1-4", "1-5", "1-6"]
            .into_iter()
            .zip(hancom)
            .map(|(name, (page, y))| (page, name, y))
            .collect();
        assert_captions(&mut after_enters(para, 6), 8, &hancom);
    }
}

/// 쪽을 여는 문단이 자기 그림도 가졌고, 앞 쪽을 다시 재면 저장된 높이와 조금 다른 파일이다. 줄 위치가 넘어간
/// 그림의 아래끝과 맞으면 그대로 쪽의 시작으로 읽는다. 같은 문서의 첫 문단 앞에서 Enter를 7번 치고 저장했다.
#[test]
fn saved_page_start_below_a_carried_picture_survives_remeasuring_the_page_above() {
    let doc = read("samples/page-below-carried-picture/saved-six-pages.hwp");
    let hwp = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    let hwpx = reopen(&doc.export_hwpx_native().unwrap());
    for opened in [doc, hwp, hwpx] {
        assert_eq!(opened.page_count(), 6);
        let lines = captions(&opened);
        // 3쪽의 글꼴 차이와 무관하게 세 설명이 같은 쪽에서 차례로 나와야 한다.
        let owners: Vec<_> = lines
            .iter()
            .map(|(p, name, _)| (*p, name.as_str()))
            .collect();
        assert_eq!(
            owners,
            [(3, "1-2"), (3, "1-3"), (3, "1-4"), (4, "1-5"), (5, "1-6")]
        );
        assert!(
            lines[0].2 < lines[1].2 && lines[1].2 < lines[2].2,
            "{lines:?}"
        );
        assert!(
            (lines[3].2 - 903.0).abs() < 1.6 && (lines[4].2 - 913.0).abs() < 1.6,
            "{lines:?}"
        );
    }
}
