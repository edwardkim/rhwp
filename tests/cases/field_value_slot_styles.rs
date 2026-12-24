//! 관계형·고정형 검사. 누름틀 값을 교체한 뒤 글자 모양의 소유와 UTF-16 경계를 검사한다.
//! 주석 갱신 2026-12-22T04:16:38+09:00 (새 파일).
//! 2026-12-22 문서 #1287의 3066831.hwpx 원본 1쪽을 한컴 2020 Print와 96 DPI에서 대조했다.
//! 기준 2edbfad2c8의 보정 전 2px 실루엣 일치율은 1쪽과 전쪽 최저 모두 Native 99.93%, fresh WASM 100.00%다.
//! mydocs/pr/assets/issue_1287_field_styles/{native,wasm}.tsv. 실제 검사는 편집 모델과 저장 슬롯을 비교한다.

use rhwp::parser::hwpx::section::parse_hwpx_section;
use rhwp::DocumentCore;

fn sample(tail: &str, separate_value: bool) -> DocumentCore {
    let value = if separate_value {
        r#"</hp:run><hp:run charPrIDRef="4"><hp:t>첫</hp:t></hp:run><hp:run charPrIDRef="5"><hp:t>째</hp:t>"#
    } else {
        "<hp:t>0000.00.00.</hp:t>"
    };
    let xml = format!(
        r#"<hs:sec xmlns:hp="http://www.hancom.co.kr/hwpml/2011/paragraph"
        xmlns:hs="http://www.hancom.co.kr/hwpml/2011/section">
        <hp:p id="0" paraPrIDRef="0" styleIDRef="0"><hp:run charPrIDRef="0"><hp:t/></hp:run></hp:p>
        <hp:p id="1" paraPrIDRef="0" styleIDRef="0">
          <hp:run charPrIDRef="0"><hp:t>일시 </hp:t></hp:run>
          <hp:run charPrIDRef="1"><hp:ctrl><hp:fieldBegin id="11" type="CLICK_HERE" name="date" dirty="1" fieldid="11"/></hp:ctrl>{value}</hp:run>
          <hp:run charPrIDRef="2"><hp:ctrl><hp:fieldEnd beginIDRef="11" fieldid="11"/></hp:ctrl></hp:run>
          <hp:run charPrIDRef="3"><hp:t>{tail}</hp:t></hp:run>
        </hp:p></hs:sec>"#
    );
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    let doc = core.document_mut();
    doc.sections = vec![parse_hwpx_section(&xml).unwrap()];
    let shapes = &mut doc.doc_info.char_shapes;
    shapes.resize(6, shapes[0].clone());
    core
}

fn assert_styles(core: &DocumentCore, value: &str, tail: &str, separate_value: bool) {
    let para = &core.document().sections[0].paragraphs[1];
    assert_eq!(para.text, format!("일시 {value}{tail}"));
    let before = 3;
    let start = before + 8;
    let end = start + value.encode_utf16().count() as u32;
    assert_eq!(para.field_ranges.len(), 1);
    assert_eq!(para.field_ranges[0].start_char_idx, 3);
    assert_eq!(para.field_ranges[0].end_char_idx, 3 + value.chars().count());
    let mut expected = vec![(0, 0), (before, 1)];
    if separate_value {
        expected.push((start, 4));
        if value.chars().count() > 1 {
            expected.push((start + value.chars().next().unwrap().len_utf16() as u32, 5));
        }
    }
    expected.extend([(end, 2), (end + 8, 3)]);
    let got = para
        .char_shapes
        .iter()
        .map(|r| (r.start_pos, r.char_shape_id))
        .collect::<Vec<_>>();
    assert_eq!(got, expected);
    assert_eq!(para.char_offsets[3], start);
    assert_eq!(
        para.char_count,
        end + 8 + tail.encode_utf16().count() as u32 + 1
    );
}

#[test]
fn field_value_replaces_the_original_stream_span_before_the_end_marker() {
    for tail in ["", " ", "본문"] {
        let mut core = sample(tail, false);
        assert_styles(&core, "0000.00.00.", tail, false);
        for val in ["0000.00.00.", "검8", "가", "😀나", "2026년 12월 22일"] {
            core.set_field_value_by_id(11, val).unwrap();
            assert_styles(&core, val, tail, false);
            core = DocumentCore::from_bytes(&core.export_hwpx_native().unwrap()).unwrap();
            assert_styles(&core, val, tail, false);
        }
    }
}

#[test]
fn field_value_and_markers_can_each_have_their_own_style() {
    for tail in ["", "뒤"] {
        for val in ["첫째", "😀둘", "더긴값", "값"] {
            let mut core = sample(tail, true);
            assert_styles(&core, "첫째", tail, true);
            core.set_field_value_by_name("date", val).unwrap();
            assert_styles(&core, val, tail, true);
            let reopened = DocumentCore::from_bytes(&core.export_hwpx_native().unwrap()).unwrap();
            assert_styles(&reopened, val, tail, true);
        }
    }
}
