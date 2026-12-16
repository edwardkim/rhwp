//! 관계형 검사 — 가운데 선과 독립 취소선을 따로 편집하고 HWP·HWPX로 두 번 저장한다.
//! 주석 갱신 2026-12-16 20:30:42 KST.
//! 2026-12-16 한/글 2024 Print와 96 DPI에서 색상 경계 보정 전 2px 실루엣 일치율
//! (silhouette_raw_match_percent)을 측정했다. character-lines.hwpx 전 1쪽 중 1쪽과
//! 전쪽 최저는 Native Skia 100.00%, fresh WASM Canvas 100.00%다.
//! 원본 samples/issue10416/character-lines.hwpx, 인쇄본 pdf/issue10416/character-lines-2024.pdf.
//! 측정표 mydocs/report/assets/issue10416/pages.tsv 및 mydocs/report/task_m100_10416_report.md.
//! 같은 입력을 한/글 2024가 저장한 HWP에서 글자 모양 레코드만 발췌해 복제 필드와 대조한다.

use rhwp::document_core::DocumentCore;
use rhwp::model::style::{CharShape, UnderlineType};
use rhwp::parser::hwpx::header::parse_hwpx_header;
use rhwp::serializer::hwpx::char_shapes::char_pr_xml;

const BLUE: u32 = 0xff0000; // COLORREF
const RED: u32 = 0x0000ff;

fn at(d: &DocumentCore, p: usize, pos: usize) -> &CharShape {
    let doc = d.document();
    let para = &doc.sections[0].paragraphs[p];
    let id = para.char_shape_id_at(pos).unwrap();
    &doc.doc_info.char_shapes[id as usize]
}

fn reopen(d: &DocumentCore, hwpx: bool) -> DocumentCore {
    let data = if hwpx {
        d.export_hwpx_native()
    } else {
        d.export_hwp_native()
    }
    .unwrap();
    DocumentCore::from_bytes(&data).unwrap()
}

#[test]
fn both_wave_spellings_use_the_hancom_token_on_output() {
    for token in ["DOUBLEWAVE", "DOUBLE_WAVE"] {
        let xml = format!(
            r##"<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head">
        <hh:refList><hh:charProperties itemCnt="1"><hh:charPr id="0" height="1000">
        <hh:underline shape="{token}" color="#0000FF" type="CENTER"/>
        <hh:strikeout shape="{token}" color="#FF0000"/>
        </hh:charPr></hh:charProperties></hh:refList></hh:head>"##
        );
        let (info, _) = parse_hwpx_header(&xml).unwrap();
        let s = &info.char_shapes[0];
        assert_eq!(s.underline_type, UnderlineType::Center);
        assert_eq!((s.underline_shape, s.underline_color), (12, BLUE));
        assert!(s.strikethrough);
        assert_eq!((s.strike_shape, s.strike_color), (12, RED));
        let saved = char_pr_xml(0, s).unwrap();
        assert!(saved.contains(r#"type="CENTER""#));
        assert_eq!(saved.matches(r#"shape="DOUBLEWAVE""#).count(), 2);
    }
}

#[test]
fn editing_either_line_preserves_the_other_and_adjacent_text() {
    for hwpx in [true, false] {
        let mut d = DocumentCore::from_bytes(include_bytes!(
            "../../samples/issue10416/character-lines.hwpx"
        ))
        .unwrap();
        d.apply_char_format_native(0, 2, 0, 5, r#"{"underlineType":"None"}"#)
            .unwrap();
        d.apply_char_format_native(
            0,
            3,
            0,
            5,
            r##"{"underlineType":"Center","underlineShape":12,"underlineColor":"#0000ff"}"##,
        )
        .unwrap();
        d.apply_char_format_native(0, 6, 0, 5, r#"{"strikethrough":false}"#)
            .unwrap();
        for _ in 0..2 {
            d = reopen(&d, hwpx);
            let off = at(&d, 2, 0);
            assert_eq!(off.underline_type, UnderlineType::None);
            assert!(off.strikethrough);
            assert_eq!((off.strike_shape, off.strike_color), (2, RED));
            let adjacent = at(&d, 2, 5);
            assert_eq!(
                (adjacent.underline_type, adjacent.underline_color),
                (UnderlineType::Center, BLUE)
            );
            assert!(adjacent.strikethrough);
            assert_eq!((adjacent.strike_shape, adjacent.strike_color), (2, RED));
            let added = at(&d, 3, 0);
            assert_eq!(added.underline_type, UnderlineType::Center);
            assert_eq!((added.underline_shape, added.underline_color), (12, BLUE));
            assert!(added.strikethrough);
            assert_eq!((added.strike_shape, added.strike_color), (0, RED));
            let wave = at(&d, 6, 0);
            assert_eq!(
                (
                    wave.underline_type,
                    wave.underline_shape,
                    wave.underline_color
                ),
                (UnderlineType::Bottom, 12, BLUE)
            );
            assert!(!wave.strikethrough);
            assert!(at(&d, 6, 5).strikethrough);
            assert_eq!(at(&d, 6, 5).strike_shape, 12);
            assert_eq!(at(&d, 7, 0).underline_type, UnderlineType::Top);
            assert_eq!(at(&d, 7, 0).underline_shape, 7);
            assert!(!at(&d, 9, 0).strikethrough);
        }
    }
}

#[test]
fn hancom_character_records_distinguish_center_and_mirrored_strikes() {
    // 한/글 2024가 시험 HWPX를 HWP로 변환한 DocInfo의 원시 CHAR_SHAPE 7..=16.
    let records = include_bytes!("../fixtures/char_shapes/issue_10416_hancom_records.bin");
    let (info, _) = rhwp::parser::doc_info::parse_doc_info(records).unwrap();
    let shapes = &info.char_shapes;
    assert_eq!(shapes.len(), 10);
    assert_eq!(shapes[1].underline_type, UnderlineType::Center);
    assert!(!shapes[1].strikethrough);
    assert_eq!(shapes[2].underline_type, UnderlineType::Center);
    assert_eq!(shapes[2].underline_color, BLUE);
    assert!(shapes[2].strikethrough);
    assert_eq!((shapes[2].strike_shape, shapes[2].strike_color), (2, RED));
    for i in [3, 5] {
        assert_eq!(shapes[i].underline_type, UnderlineType::None);
        assert!(shapes[i].strikethrough);
    }
    assert_eq!(shapes[9].underline_type, UnderlineType::None);
    assert!(!shapes[9].strikethrough);
}

#[test]
fn hwp_export_keeps_explicit_identical_lines_independent() {
    let mut d = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue10416/character-lines.hwpx"
    ))
    .unwrap();
    d.apply_char_format_native(
        0,
        1,
        0,
        5,
        r##"{"strikethrough":true,"strikeShape":0,"strikeColor":"#0000ff"}"##,
    )
    .unwrap();
    for hwpx in [false, true] {
        let mut saved = reopen(&d, hwpx);
        let both = at(&saved, 1, 0);
        assert!(both.strikethrough);
        assert_eq!(both.underline_type, UnderlineType::Center);
        assert_eq!(both.strike_color, BLUE);
        saved
            .apply_char_format_native(0, 1, 0, 5, r#"{"strikethrough":false}"#)
            .unwrap();
        let twice = reopen(&saved, hwpx);
        assert!(!at(&twice, 1, 0).strikethrough);
        assert_eq!(at(&twice, 1, 0).underline_type, UnderlineType::Center);
    }
}

#[test]
fn dash_and_dot_follow_hancom_character_line_ids() {
    use rhwp::serializer::hwpx::char_shape_tables::{line_shape_id, line_shape_str};
    for (id, token) in [(1, "DOT"), (2, "DASH")] {
        assert_eq!(line_shape_id(token), Some(id));
        assert_eq!(line_shape_str(id), token);
    }
}
