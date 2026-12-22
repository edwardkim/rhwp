//! 관계형·고정형: 검사 대상 — 각주·미주 삭제 후 번호와 저장 결과.
//! 주석 갱신: 2026-11-01T05:57:53+09:00; 직전 파일 커밋: 2026-10-07T21:38:25+09:00 (`c8f9e7c65519d37c652ae41396f193af25e6e47c`).
//! 입력·기준: 이 파일의 합성 주석 및 저장·재열기 입력.
//! 모델·API·직렬화 계약을 검사하며 화면 시각 일치율은 측정하지 않는다.
#![cfg(not(target_arch = "wasm32"))]
//! 각주와 미주는 번호를 따로 매긴다. `deleteFootnote`로 주석을 지운 뒤에도 각주는 각주끼리,
//! 미주는 미주끼리 이어지고, 미주는 구역의 미주 시작 번호에서 시작한다. HWP·HWPX로 저장해
//! 다시 열어도 같다.
use rhwp::model::control::Control;
use rhwp::wasm_api::HwpDocument;

/// 첫 문단의 (각주 번호, 미주 번호)
fn numbers(doc: &HwpDocument) -> (Vec<u16>, Vec<u16>) {
    let mut footnotes = Vec::new();
    let mut endnotes = Vec::new();
    for ctrl in &doc.document().sections[0].paragraphs[0].controls {
        match ctrl {
            Control::Footnote(note) => footnotes.push(note.number),
            Control::Endnote(note) => endnotes.push(note.number),
            _ => {}
        }
    }
    (footnotes, endnotes)
}

fn assert_numbers(doc: &HwpDocument, footnotes: &[u16], endnotes: &[u16]) {
    let expected = (footnotes.to_vec(), endnotes.to_vec());
    assert_eq!(numbers(doc), expected, "편집한 문서의 (각주, 미주) 번호");
    for (format, bytes) in [
        ("HWP", doc.export_hwp().unwrap()),
        ("HWPX", doc.export_hwpx().unwrap()),
    ] {
        let reopened = HwpDocument::new(&bytes).unwrap();
        assert_eq!(
            numbers(&reopened),
            expected,
            "{format}로 저장해 다시 연 문서의 (각주, 미주) 번호"
        );
    }
}

/// `가나다라마`의 글자 사이에 `kinds` 차례대로 주석을 넣는다. `F`는 각주, `E`는 미주다.
fn doc_with_notes(kinds: &str) -> HwpDocument {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document().unwrap();
    doc.insert_text(0, 0, 0, "가나다라마").unwrap();
    for (offset, kind) in (1..).zip(kinds.chars()) {
        match kind {
            'F' => doc.insert_footnote(0, 0, offset).unwrap(),
            _ => doc.insert_endnote(0, 0, offset).unwrap(),
        };
    }
    doc
}

/// 첫 문단에서 `nth`번째 각주(`F`)나 미주(`E`)의 컨트롤 번호
fn note_control(doc: &HwpDocument, kind: char, nth: usize) -> u32 {
    doc.document().sections[0].paragraphs[0]
        .controls
        .iter()
        .enumerate()
        .filter(|(_, ctrl)| match kind {
            'F' => matches!(ctrl, Control::Footnote(_)),
            _ => matches!(ctrl, Control::Endnote(_)),
        })
        .nth(nth)
        .map(|(index, _)| index as u32)
        .unwrap()
}

#[test]
fn deleting_the_first_footnote_makes_the_next_footnote_1() {
    let mut doc = doc_with_notes("FEF");
    assert_numbers(&doc, &[1, 2], &[1]);
    doc.delete_footnote(0, 0, note_control(&doc, 'F', 0))
        .unwrap();
    assert_numbers(&doc, &[1], &[1]);
}

#[test]
fn deleting_one_kind_leaves_the_other_kind_numbers() {
    let mut doc = doc_with_notes("FEFE");
    doc.delete_footnote(0, 0, note_control(&doc, 'F', 1))
        .unwrap();
    assert_numbers(&doc, &[1], &[1, 2]);
    doc.delete_footnote(0, 0, note_control(&doc, 'E', 0))
        .unwrap();
    assert_numbers(&doc, &[1], &[1]);
}

#[test]
fn deleting_a_footnote_keeps_the_endnote_start_number() {
    let mut doc = doc_with_notes("");
    doc.apply_endnote_shape(0, r#"{"startNumber":3}"#).unwrap();
    doc.insert_endnote(0, 0, 1).unwrap();
    doc.insert_footnote(0, 0, 2).unwrap();
    doc.delete_footnote(0, 0, note_control(&doc, 'F', 0))
        .unwrap();
    assert_numbers(&doc, &[], &[3]);
}

/// [#9662] 원본의 문단 머리 미주 번호는 본문 글자 삭제와 저장을 거쳐 앞에 남는다.
#[test]
fn deleting_first_body_space_keeps_leading_endnote_number() {
    use rhwp::model::control::AutoNumberType;

    fn check(doc: &HwpDocument, text: &str) {
        let para = &doc.document().sections[0].paragraphs[0];
        assert_eq!(para.text, text);
        assert_eq!(para.control_text_positions(), vec![0, 0, 0]);
        let Control::AutoNumber(number) = &para.controls[2] else {
            panic!("미주 번호가 없어졌습니다");
        };
        assert_eq!(number.number_type, AutoNumberType::Endnote);
        assert_eq!(number.number, 11);
    }

    let mut doc = HwpDocument::new(include_bytes!("../../samples/eq-002.hwp")).unwrap();
    check(&doc, "  ②");
    doc.delete_text(0, 0, 0, 1).unwrap();
    check(&doc, " ②");
    check(&HwpDocument::new(&doc.export_hwp().unwrap()).unwrap(), " ②");
}
