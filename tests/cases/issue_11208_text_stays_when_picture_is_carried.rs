//! 검사 유형: 관계형·고정형.
//! 주석 갱신 2027-01-01T20:36:38+09:00. 직전 변경 83bd0cf610 2027-01-01 19:15:55 +0900.
//! 2027-01-01 한글 독립 Print(주 문서 2024), 96 DPI, 2px 보정 전 실루엣 일치율(Native / fresh WASM).
//! text-above-carried-picture 5쪽 전쪽 최저 98.30/98.38%.
//! 1쪽 98.30/98.38% · 2쪽 99.52/99.99% · 3쪽 99.76/100.00% · 4쪽 100.00/100.00% · 5쪽 100.00/100.00%
//! 한글 2020 원본 대조군 #10404 7쪽 전쪽 최저 95.44/99.99%.
//! 3쪽 99.81/100.00% · 4쪽 99.85/100.00% · 5쪽 99.75/100.00% · 6쪽 100.00/100.00% · 7쪽 100.00/100.00%
//! 독립 인쇄본과 편집 조건, 페이지별 원값은 mydocs/pr/assets/edit-flow-11228/README.md 참조.
//!
//! 앞에 넣은 내용 때문에 자리차지 그림이 쪽 끝에 들어가지 않을 때, 그림만 다음 쪽으로 가고
//! 그림 아래에 있던 설명 글은 앞 글에 이어지는지 본다. 기대값은 같은 편집을 저장해 한글 2024로 인쇄한 쪽수와
//! 글줄 가운데다.

use rhwp::wasm_api::HwpDocument;

const SAMPLE: &str = "samples/issue10404/donghae-report-p17-22.hwp";

fn reopen(bytes: &[u8]) -> HwpDocument {
    HwpDocument::from_bytes(bytes).unwrap()
}

fn open() -> HwpDocument {
    reopen(&std::fs::read(format!("{}/{SAMPLE}", env!("CARGO_MANIFEST_DIR"))).unwrap())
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

/// 그림이 남은 자리에 들어가지 않으면 한글은 그림만 다음 쪽 맨 위로 넘기고 설명 글을 앞 쪽에 이어 놓는다.
/// 설명 글이 옛 자리, 곧 그림 아래의 자리를 지니면 그림과 함께 넘어가 쪽마다 빈자리가 남고 8쪽이 된다.
#[test]
fn captions_stay_on_the_page_their_pictures_leave() {
    let mut doc = open();
    doc.create_table_native(0, 2, 1, 2, 2).unwrap();
    assert_captions(
        &mut doc,
        5,
        &[
            (3, "1-2", 373.0),
            (3, "1-3", 565.0),
            (3, "1-4", 819.0),
            (3, "1-5", 974.0),
            (4, "1-6", 980.0),
        ],
    );
}

/// 그림이 넘어간 쪽에 설명 글이 둘 더 있으면, 뒤의 글도 옛 쪽의 자리를 지니지 않고 앞 글에 이어진다.
/// 옛 자리를 지니면 편집 화면만 마지막 설명 글을 다음 쪽 그림 아래에 그리고, 저장해 다시 연 화면과 달라진다.
#[test]
fn text_after_the_returned_caption_follows_it() {
    let mut doc = open();
    for _ in 0..3 {
        doc.split_paragraph_native(0, 0, 0, None).unwrap();
    }
    assert_captions(
        &mut doc,
        7,
        &[
            (3, "1-2", 968.0),
            (4, "1-3", 948.0),
            (6, "1-4", 101.0),
            (6, "1-5", 256.0),
            (6, "1-6", 377.0),
        ],
    );
}

/// 그림이 든 문단의 맨 앞에서 Enter를 치면 그림과 글줄을 뒤쪽 문단이 가져간다. 글줄이 그림 높이를 잃으면
/// 첫 설명 글이 그림 위로 올라가고, 뒤 쪽의 설명 글도 그만큼 어긋난다.
#[test]
fn enter_before_a_picture_keeps_its_text_below_it() {
    // 글줄이 그림 아래에 있는 문단, 그림만 다음 쪽에 있던 문단 둘. 편집 화면은 쪽 아래쪽으로 내려간 자리도 받아들이고,
    // 여러 쪽을 이어 센 줄 위치를 쪽 안의 자리로 읽어 용지 밖에 그리지 않아야 한다.
    for (para, enters, pages, hancom) in [
        (
            10,
            1,
            7,
            [(3, 857.0), (4, 815.0), (5, 877.0), (6, 920.0), (7, 923.0)],
        ),
        (
            10,
            2,
            7,
            [(3, 898.0), (4, 881.0), (5, 944.0), (6, 987.0), (7, 989.0)],
        ),
        (
            10,
            7,
            5,
            [(3, 453.0), (3, 645.0), (3, 899.0), (4, 870.0), (4, 991.0)],
        ),
        (
            10,
            8,
            6,
            [(3, 493.0), (3, 686.0), (3, 940.0), (4, 903.0), (5, 913.0)],
        ),
        (
            15,
            1,
            7,
            [(3, 816.0), (4, 815.0), (5, 877.0), (6, 920.0), (7, 923.0)],
        ),
        (
            22,
            3,
            7,
            [(3, 816.0), (4, 774.0), (5, 944.0), (6, 987.0), (7, 989.0)],
        ),
    ] {
        let mut doc = open();
        for _ in 0..enters {
            doc.split_paragraph_native(0, para, 0, None).unwrap();
        }
        let names = ["1-2", "1-3", "1-4", "1-5", "1-6"];
        let hancom: Vec<_> = names
            .iter()
            .zip(hancom)
            .map(|(name, (page, y))| (page, *name, y))
            .collect();
        assert_captions(&mut doc, pages, &hancom);
    }
}

/// 그림은 들어가고 그 아래 설명 글만 들어가지 않으면 한글은 둘을 함께 다음 쪽으로 넘긴다.
#[test]
fn caption_that_does_not_fit_below_its_picture_takes_the_picture_along() {
    let mut doc = open();
    doc.create_table_native(0, 5, 2, 2, 2).unwrap();
    assert_captions(
        &mut doc,
        8,
        &[
            (4, "1-2", 767.0),
            (4, "1-3", 959.0),
            (5, "1-4", 961.0),
            (6, "1-5", 903.0),
            (7, "1-6", 913.0),
        ],
    );
}

/// Enter로 만든 빈 문단을 지우면 앞 쪽으로 돌아온 그림 아래에 설명 글이 다시 놓인다. 그림이 든 문단을 빈 문단에
/// 이어 붙일 때 그림 높이를 잃으면 설명 글이 그림 위로 올라간다.
#[test]
fn joining_the_blank_paragraphs_returns_the_captions_below_their_pictures() {
    let opened = captions(&open());
    for (para, enters) in [(0, 3), (10, 2), (22, 3)] {
        let mut doc = open();
        for _ in 0..enters {
            doc.split_paragraph_native(0, para, 0, None).unwrap();
        }
        for _ in 0..enters {
            doc.merge_paragraph_native(0, para + 1).unwrap();
        }
        let hwp = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
        for (screen, doc) in [("편집 화면", &doc), ("다시 열기", &hwp)] {
            assert_eq!(doc.page_count(), 7, "{screen}");
            let drawn = captions(doc);
            assert_eq!(drawn.len(), opened.len(), "{screen}: {drawn:?}");
            for (before, after) in opened.iter().zip(&drawn) {
                assert!(
                    (before.0, &before.1) == (after.0, &after.1)
                        && (before.2 - after.2).abs() < 1.6,
                    "{para}번 문단 {screen}: 처음 {before:?}, 지운 뒤 {after:?}"
                );
            }
        }
    }
}

/// 그림이 든 문단 앞에 쪽 나눔을 넣어도 그림과 글줄이 함께 새 쪽으로 가고, 글줄은 그림 아래에 놓인다.
#[test]
fn page_break_before_a_picture_keeps_its_text_below_it() {
    let mut doc = open();
    doc.insert_page_break_native(0, 10, 0).unwrap();
    assert_captions(
        &mut doc,
        8,
        &[
            (4, "1-2", 767.0),
            (4, "1-3", 959.3),
            (5, "1-4", 960.6),
            (6, "1-5", 903.4),
            (7, "1-6", 913.3),
        ],
    );
}
