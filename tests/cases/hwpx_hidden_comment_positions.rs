//! 관계형·고정형. 숨은 설명 앞뒤의 제어 순서, 글자 모양 경계와 누름틀 범위를 검사한다.
//! 주석 갱신 2026-12-22T05:00:29+09:00.
//! 2026-12-22 문서 #1279의 3085409 HWPX는 표와 공백의 글자 모양 경계가 0과 8이고,
//! 2775407 HWPX는 두 구역의 첫 문단 모두 구역·단 설정과 숨은 설명 사이 본문에 한 줄이 있다.
//! 원본 구역 XML과 #5154의 tcmt 레코드에 근거해 보존을 검사한다. 두 원본의 수정 전후 SVG는
//! 각각 2쪽과 4쪽 모두 동일했다. 인쇄 위치나 화소 일치율을 고정하지 않는다.

use rhwp::model::control::Control;
use rhwp::parser::hwpx::{parse_hwpx, section::parse_hwpx_section};
use rhwp::serializer::hwpx::serialize_hwpx;
use rhwp::DocumentCore;

const HIDDEN: &str = r#"<hp:ctrl><hp:hiddenComment><hp:subList>
<hp:p paraPrIDRef="0" styleIDRef="0"><hp:run charPrIDRef="0"><hp:t>설명</hp:t></hp:run></hp:p>
</hp:subList></hp:hiddenComment></hp:ctrl>"#;

fn source(items: &str) -> rhwp::model::document::Document {
    let xml = format!(
        r#"<hs:sec xmlns:hp="http://www.hancom.co.kr/hwpml/2011/paragraph"
        xmlns:hs="http://www.hancom.co.kr/hwpml/2011/section">
        <hp:p id="0" paraPrIDRef="0" styleIDRef="0"><hp:run charPrIDRef="0"><hp:t>앞</hp:t></hp:run></hp:p>
        <hp:p id="1" paraPrIDRef="0" styleIDRef="0">{items}
        <hp:linesegarray><hp:lineseg textpos="0" vertpos="8072" vertsize="1200" textheight="1200"
           baseline="1020" spacing="0" horzpos="0" horzsize="48188" flags="393216"/></hp:linesegarray>
        </hp:p></hs:sec>"#
    );
    let mut blank = DocumentCore::new_empty();
    blank.create_blank_document_native().unwrap();
    let mut doc = blank.document().clone();
    doc.sections = vec![parse_hwpx_section(&xml).unwrap()];
    doc
}

#[test]
fn table_stays_in_its_run_before_space_and_hidden_comments() {
    let table = r#"<hp:tbl rowCnt="1" colCnt="1" borderFillIDRef="1">
        <hp:tr><hp:tc borderFillIDRef="1"><hp:subList>
        <hp:p paraPrIDRef="0" styleIDRef="0"><hp:run charPrIDRef="0"><hp:t>표</hp:t></hp:run></hp:p>
        </hp:subList><hp:cellAddr colAddr="0" rowAddr="0"/><hp:cellSpan colSpan="1" rowSpan="1"/>
        <hp:cellSz width="900" height="400"/></hp:tc></hp:tr></hp:tbl>"#;
    let empty = HIDDEN.replace("<hp:t>설명</hp:t>", "");
    let mut doc = source(&format!(
        r#"<hp:run charPrIDRef="0">{table}</hp:run>
        <hp:run charPrIDRef="1"><hp:t> </hp:t>{empty}{HIDDEN}</hp:run>"#
    ));
    let lines = doc.sections[0].paragraphs[1].line_segs.clone();
    assert_eq!(lines.len(), 1);
    for _ in 0..2 {
        let saved = serialize_hwpx(&doc).unwrap();
        doc = parse_hwpx(&saved).unwrap();
        let p = &doc.sections[0].paragraphs[1];
        assert_eq!(p.text, " ");
        assert_eq!(
            p.char_shapes
                .iter()
                .map(|c| (c.start_pos, c.char_shape_id))
                .collect::<Vec<_>>(),
            [(0, 0), (8, 1)]
        );
        assert_eq!(p.char_offsets, [8]);
        assert_eq!(p.line_segs, lines);
        let [Control::Table(_), Control::HiddenComment(first), Control::HiddenComment(second)] =
            p.controls.as_slice()
        else {
            panic!("표와 두 설명의 원본 순서")
        };
        assert_eq!(first.paragraphs[0].text, "");
        assert_eq!(second.paragraphs[0].text, "설명");
    }
}

#[test]
fn hidden_comment_consumes_a_control_position_but_no_visible_characters() {
    let body = format!(
        r#"<hp:run charPrIDRef="0"><hp:t>가</hp:t>{HIDDEN}
        <hp:ctrl><hp:fieldBegin id="81" type="CLICK_HERE" name="칸" fieldid="81"/></hp:ctrl>
        <hp:t>나</hp:t><hp:ctrl><hp:fieldEnd beginIDRef="81"/></hp:ctrl><hp:t>다</hp:t></hp:run>"#
    );
    for (xml, field_idx) in [(&body, 1), (&body.replace(HIDDEN, ""), 0)] {
        let mut doc = source(xml);
        for _ in 0..2 {
            let p = &doc.sections[0].paragraphs[1];
            assert_eq!(p.text, "가나다");
            let [range] = p.field_ranges.as_slice() else {
                panic!("누름틀 범위")
            };
            assert_eq!(
                (range.control_idx, range.start_char_idx, range.end_char_idx),
                (field_idx, 1, 2)
            );
            assert!(matches!(p.controls[range.control_idx], Control::Field(_)));
            doc = parse_hwpx(&serialize_hwpx(&doc).unwrap()).unwrap();
        }
    }
}

#[test]
fn trailing_hidden_comment_keeps_the_outer_paragraph_line() {
    let mut doc = source(&format!(
        r#"<hp:run charPrIDRef="0"><hp:secPr></hp:secPr>
        <hp:ctrl><hp:colPr type="NEWSPAPER" layout="LEFT" colCount="1" sameSz="1" sameGap="0"/></hp:ctrl></hp:run>
        <hp:run charPrIDRef="0"><hp:t>하기결과보고서</hp:t>{HIDDEN}<hp:t/></hp:run>"#
    ));
    doc.sections[0].paragraphs.remove(0);
    let original = doc.sections[0].paragraphs[0].line_segs.clone();
    assert_eq!(original.len(), 1);
    for _ in 0..2 {
        doc = parse_hwpx(&serialize_hwpx(&doc).unwrap()).unwrap();
        let p = &doc.sections[0].paragraphs[0];
        assert_eq!(p.line_segs, original);
        assert_eq!(p.text, "하기결과보고서");
        assert_eq!(p.control_text_positions(), [0, 0, p.text.chars().count()]);
    }
}
