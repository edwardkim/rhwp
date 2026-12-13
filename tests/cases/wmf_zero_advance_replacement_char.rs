//! WMF `META_EXTTEXTOUT` 의 전진 0인 `?`(0x3F) 셀은 그리지 않는다.
//!
//! GDI 가 EMF 를 WMF 로 내릴 때 선택 글꼴의 문자 집합(cp1252 등)으로 옮길 수 없는
//! 글자는 `?` 로 바뀌지만 Dx 에는 원래 글자의 전진이 남는다. Excel 차트가 라벨 뒤에
//! 붙이는 U+200B(ZERO WIDTH SPACE)는 그렇게 `?` + Dx 0 이 된다. 한/글 PDF 에는
//! 이 자리에 아무 글자도 없다(코퍼스 156793334 `198608421.hwpx` `BinData/image13.wmf`,
//! `소멸일자리`·`신규일자리` 뒤 레코드 @0xdfcde·@0xdfadc).
//!
//! 진짜 물음표는 GDI 전진이 양수이므로 그대로 그린다(음성 대조).

use rhwp::wmf::converter::{SVGPlayer, WMFConverter};

const META_EXTTEXTOUT: u16 = 0x0A32;
const META_CREATEFONTINDIRECT: u16 = 0x02FB;
const META_SELECTOBJECT: u16 = 0x012D;

fn push_header(b: &mut Vec<u8>) {
    b.extend_from_slice(&1u16.to_le_bytes()); // Type: memory metafile
    b.extend_from_slice(&9u16.to_le_bytes()); // HeaderSize (words)
    b.extend_from_slice(&0x0300u16.to_le_bytes()); // Version
    b.extend_from_slice(&0u16.to_le_bytes()); // SizeLow
    b.extend_from_slice(&0u16.to_le_bytes()); // SizeHigh
    b.extend_from_slice(&1u16.to_le_bytes()); // NumberOfObjects — 글꼴 한 개
    b.extend_from_slice(&0u32.to_le_bytes()); // MaxRecord
    b.extend_from_slice(&0u16.to_le_bytes()); // NumberOfMembers
}

fn push_eof(b: &mut Vec<u8>) {
    b.extend_from_slice(&3u32.to_le_bytes());
    b.extend_from_slice(&0u16.to_le_bytes());
}

fn push_create_font(b: &mut Vec<u8>) {
    // RecordSize(2) + Function(1) + Font(25 words) = 28 words, charset 0 (ANSI)
    b.extend_from_slice(&28u32.to_le_bytes());
    b.extend_from_slice(&META_CREATEFONTINDIRECT.to_le_bytes());
    b.extend_from_slice(&(-100i16).to_le_bytes()); // Height
    b.extend_from_slice(&0i16.to_le_bytes()); // Width
    b.extend_from_slice(&0i16.to_le_bytes()); // Escapement
    b.extend_from_slice(&0i16.to_le_bytes()); // Orientation
    b.extend_from_slice(&700i16.to_le_bytes()); // Weight
    b.extend_from_slice(&[0u8; 8]); // Italic..Quality, PitchAndFamily
    b.extend_from_slice(&[0u8; 32]); // Facename
}

fn push_select_object(b: &mut Vec<u8>, index: u16) {
    b.extend_from_slice(&4u32.to_le_bytes());
    b.extend_from_slice(&META_SELECTOBJECT.to_le_bytes());
    b.extend_from_slice(&index.to_le_bytes());
}

/// Dx 배열을 가진 `META_EXTTEXTOUT`(fwOpts = 0, Rectangle 없음).
fn push_ext_text_out(b: &mut Vec<u8>, x: i16, text: &[u8], dx: &[i16]) {
    assert_eq!(text.len(), dx.len());
    let string_words = text.len().div_ceil(2);
    let words = 3 + 4 + string_words + dx.len();
    b.extend_from_slice(&(words as u32).to_le_bytes());
    b.extend_from_slice(&META_EXTTEXTOUT.to_le_bytes());
    b.extend_from_slice(&100i16.to_le_bytes()); // Y
    b.extend_from_slice(&x.to_le_bytes()); // X
    b.extend_from_slice(&(text.len() as i16).to_le_bytes()); // StringLength
    b.extend_from_slice(&0u16.to_le_bytes()); // fwOpts
    b.extend_from_slice(text);
    if text.len() % 2 == 1 {
        b.push(0); // WORD 정렬 채움
    }
    for d in dx {
        b.extend_from_slice(&d.to_le_bytes());
    }
}

fn svg() -> String {
    let mut b = Vec::new();
    push_header(&mut b);
    push_create_font(&mut b);
    push_select_object(&mut b, 0);
    push_ext_text_out(&mut b, 100, b"AB", &[50, 50]);
    // GDI 가 U+200B 대신 쓴 `?` — 전진 0.
    push_ext_text_out(&mut b, 300, b"?", &[0]);
    // 진짜 물음표 — 전진 양수.
    push_ext_text_out(&mut b, 500, b"?", &[50]);
    // 라벨 가운데 낀 대체 문자.
    push_ext_text_out(&mut b, 700, b"A?B", &[50, 0, 50]);
    push_eof(&mut b);
    let out = WMFConverter::new(&*b, SVGPlayer::new())
        .run()
        .expect("WMF→SVG 변환");
    String::from_utf8_lossy(&out).into_owned()
}

/// 텍스트 노드에 담긴 글자만 모은다(마크업 제거).
fn text_nodes(svg: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = svg;
    while let Some(open) = rest.find("<text") {
        rest = &rest[open..];
        let Some(gt) = rest.find('>') else { break };
        let body = &rest[gt + 1..];
        let Some(close) = body.find("</text>") else {
            break;
        };
        let mut text = String::new();
        let mut in_tag = false;
        for c in body[..close].chars() {
            match c {
                '<' => in_tag = true,
                '>' => in_tag = false,
                _ if !in_tag => text.push(c),
                _ => {}
            }
        }
        out.push(text);
        rest = &body[close..];
    }
    out
}

#[test]
fn zero_advance_question_mark_is_not_drawn() {
    let nodes = text_nodes(&svg());
    assert_eq!(
        nodes.iter().filter(|t| t.contains('?')).count(),
        1,
        "전진 0인 `?` 는 그리지 않고 진짜 `?` 하나만 남아야 합니다: {nodes:?}"
    );
    assert!(
        nodes.iter().any(|t| t == "?"),
        "전진이 양수인 진짜 `?` 는 그대로 그려야 합니다: {nodes:?}"
    );
    assert_eq!(
        nodes.iter().filter(|t| t.as_str() == "AB").count(),
        2,
        "`AB` 와 `A?B` 의 나머지 글자는 그대로 남아야 합니다: {nodes:?}"
    );
}
