//! 관계형: 글자처럼 취급 표에 줄을 넣은 뒤 표가 놓인 저장 줄(글자 높이)이 새 표 외곽 높이를 따르고,
//! 뒤 문단의 저장 세로 위치가 표 높이가 바뀐 만큼 옮겨져, 편집 중 쪽 수와 HWP 로 저장했다 다시 연 쪽 수가
//! 같은지 검사한다(#8853). 넣은 줄을 지우면 저장 줄·뒤 문단 위치·쪽 수가 처음으로 돌아오는지, 수식과 함께
//! 쓰는 저장 줄은 표 높이만으로 바꾸지 않는지(#9095 의 지우기 조건과 같은 규칙)도 본다.
//! 주석 갱신: 2026-12-19 11:40 KST (+09:00). 새 파일이다.
//! 시각 측정: 비해당. 저장 줄 메트릭·문단 세로 위치·쪽 수의 관계만 검사하며 화면 좌표는 고정하지 않는다.
//!
//! 입력: 시험이 만드는 합성 문서 — 이슈 본문의 재현과 같다(빈 문서에 짧은 문단 4개, 첫 문단에 45×2
//! 글자처럼 취급 표, 칸은 비움, HWP 로 저장했다 다시 연 뒤 줄 43 아래에 줄 넣기).
//! 수정 전 devel 은 표 높이(sz)만 바뀌고 저장 줄과 뒤 문단 vpos 가 옛 높이로 남아, 편집 중 1쪽이던 문서가
//! 저장 → 다시 열기 뒤 2쪽이 됐다(`exportHwpVerify` 의 `recovered: false`).
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::{Control, Equation};
use rhwp::model::shape::CommonObjAttr;
use rhwp::model::table::Table;
use rhwp::wasm_api::HwpDocument;

/// 이슈 재현과 같은 문서를 만들어 HWP 로 저장했다 다시 연다. (문서, 표 문단, 표 컨트롤)
fn fixture() -> (HwpDocument, usize, usize) {
    let mut made = HwpDocument::create_empty();
    made.create_blank_document().unwrap();
    made.insert_text(0, 0, 0, "x").unwrap();
    made.split_paragraph(0, 0, 1, None).unwrap();
    for p in 1..4 {
        made.split_paragraph(0, p, 0, None).unwrap();
    }
    made.delete_text(0, 0, 0, 1).unwrap();
    for p in 1..=4 {
        made.insert_text(0, p, 0, &format!("closing line {p}"))
            .unwrap();
    }
    let created = made
        .create_table_ex(
            r#"{"sectionIdx":0,"paraIdx":0,"charOffset":0,"rowCount":45,"colCount":2,"treatAsChar":true}"#,
        )
        .unwrap();
    let field = |key: &str| -> usize {
        let at = created.find(&format!("\"{key}\":")).expect(key) + key.len() + 3;
        created[at..]
            .chars()
            .take_while(char::is_ascii_digit)
            .collect::<String>()
            .parse()
            .expect(key)
    };
    let (para, ctrl) = (field("paraIdx"), field("controlIdx"));
    let doc = HwpDocument::new(&made.export_hwp().unwrap()).unwrap();
    (doc, para, ctrl)
}

fn table(doc: &HwpDocument, para: usize, ctrl: usize) -> &Table {
    match &doc.document().sections[0].paragraphs[para].controls[ctrl] {
        Control::Table(table) => table,
        _ => panic!("표가 아니다"),
    }
}

/// (표 외곽 높이, 표가 놓인 저장 줄의 글자 높이, 표 뒤 문단 첫 줄의 저장 세로 위치)
fn host_state(doc: &HwpDocument, para: usize, ctrl: usize) -> (i64, i32, i32) {
    let t = table(doc, para, ctrl);
    let band = i64::from(t.common.height)
        + i64::from(t.outer_margin_top)
        + i64::from(t.outer_margin_bottom);
    let paragraphs = &doc.document().sections[0].paragraphs;
    let host = paragraphs[para]
        .line_segs
        .first()
        .expect("표 문단의 저장 줄");
    let next = paragraphs[para + 1]
        .line_segs
        .first()
        .expect("표 뒤 문단의 저장 줄");
    (band, host.text_height, next.vertical_pos)
}

fn reopened_pages(doc: &HwpDocument) -> u32 {
    HwpDocument::new(&doc.export_hwp().unwrap())
        .unwrap()
        .page_count()
}

#[test]
fn fixture_line_belongs_to_table_and_fits_one_page() {
    let (doc, para, ctrl) = fixture();
    let (band, text_height, _) = host_state(&doc, para, ctrl);
    assert_eq!(i64::from(text_height), band, "표가 저장 줄을 소유한다");
    assert_eq!(doc.page_count(), 1);
    assert_eq!(reopened_pages(&doc), 1);
}

#[test]
fn inserted_row_moves_host_line_and_following_paragraphs() {
    let (mut doc, para, ctrl) = fixture();
    let (band_before, _, next_before) = host_state(&doc, para, ctrl);
    doc.insert_table_row(0, para as u32, ctrl as u32, 43, true)
        .unwrap();
    let (band_after, text_height, next_after) = host_state(&doc, para, ctrl);
    assert!(band_after > band_before, "줄을 넣으면 표가 커진다");
    assert_eq!(
        i64::from(text_height),
        band_after,
        "저장 줄 글자 높이 = 새 표 외곽 높이"
    );
    assert_eq!(
        i64::from(next_after - next_before),
        band_after - band_before,
        "뒤 문단은 표가 커진 만큼 내려간다"
    );

    let edited_pages = doc.page_count();
    assert_eq!(edited_pages, 2, "행을 넣으면 편집 즉시 두 쪽이 된다");
    let verify = doc.serialize_hwp_with_verify().unwrap();
    assert_eq!(
        (verify.page_count_before, verify.page_count_after),
        (edited_pages, edited_pages),
        "편집 중 쪽 수 = 저장 → 다시 연 쪽 수"
    );
    assert_eq!(reopened_pages(&doc), edited_pages);
}

/// 반례: 넣은 줄을 지우면 저장 줄·뒤 문단 위치·쪽 수가 처음 그대로다.
#[test]
fn deleting_inserted_row_restores_host_line() {
    let (mut doc, para, ctrl) = fixture();
    let before = host_state(&doc, para, ctrl);
    doc.insert_table_row(0, para as u32, ctrl as u32, 43, true)
        .unwrap();
    doc.delete_table_row(0, para as u32, ctrl as u32, 44)
        .unwrap();
    assert_eq!(host_state(&doc, para, ctrl), before);
    assert_eq!(doc.page_count(), 1);
    assert_eq!(reopened_pages(&doc), 1);
}

/// 반례: 표가 다른 글자처럼 취급 개체(수식)와 저장 줄을 함께 쓰면 표 높이만 바뀌고 저장 줄은 그대로다.
#[test]
fn line_shared_with_an_inline_equation_is_left_alone() {
    let (mut doc, para, ctrl) = fixture();
    let paragraph = &mut doc.document_mut().sections[0].paragraphs[para];
    assert_eq!(paragraph.line_segs.len(), 1);
    let line_before = paragraph.line_segs[0].clone();
    paragraph
        .controls
        .push(Control::Equation(Box::new(Equation {
            common: CommonObjAttr {
                treat_as_char: true,
                width: 900,
                height: 1_000,
                ..Default::default()
            },
            script: "1 over 2".to_string(),
            font_size: 1000,
            ..Default::default()
        })));
    let (band_before, _, _) = host_state(&doc, para, ctrl);
    doc.insert_table_row(0, para as u32, ctrl as u32, 43, true)
        .unwrap();
    let (band_after, _, _) = host_state(&doc, para, ctrl);
    assert!(band_after > band_before, "표 높이는 바뀐다");
    let line_after = &doc.document().sections[0].paragraphs[para].line_segs[0];
    assert_eq!(
        (
            line_after.line_height,
            line_after.text_height,
            line_after.baseline_distance
        ),
        (
            line_before.line_height,
            line_before.text_height,
            line_before.baseline_distance
        ),
        "수식과 함께 쓰는 저장 줄 보존"
    );
}
