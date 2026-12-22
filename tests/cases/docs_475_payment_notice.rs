//! 고정형(쪽수와 레코드에 저장된 전진) 및 관계형(표·그림의 소속과 글자 순서).
//! 주석 갱신 2026-12-22 09:15 KST (+0900). 이전 변경은 새 파일이므로 없다.
//! 2026-12-22에 notice-emf.hwp와 한컴 2024 인쇄본을 96 DPI Visual Sweep으로 대조했다.
//! 2px, 색상 경계 보정 전 silhouette_raw_match_percent. 양쪽 모두 1쪽이다.
//! 1쪽 및 전쪽 최저 Native 99.02%, fresh WASM 98.97%.
//! mydocs/pr/assets/ole-payment-notice/native.tsv 및 mydocs/pr/assets/ole-payment-notice/wasm.tsv.

use base64::Engine;
use rhwp::DocumentCore;
use roxmltree::{Document, Node};

const NOTICE: &[u8] = include_bytes!("../../samples/ole-payment-notice/notice-emf.hwp");

fn preview() -> String {
    let core = DocumentCore::from_bytes(NOTICE).unwrap();
    assert_eq!(core.page_count(), 1);
    let page = core.render_page_svg_native(0).unwrap();
    let svg = Document::parse(&page).unwrap();
    let data = svg
        .descendants()
        .filter(|n| n.has_tag_name("image"))
        .flat_map(|n| n.attributes())
        .find_map(|a| a.value().strip_prefix("data:image/svg+xml;base64,"))
        .expect("납입고지서 EMF 그림");
    String::from_utf8(
        base64::engine::general_purpose::STANDARD
            .decode(data)
            .unwrap(),
    )
    .unwrap()
}

fn content(node: Node<'_, '_>) -> String {
    node.descendants()
        .filter(Node::is_text)
        .filter_map(|n| n.text())
        .collect()
}

#[test]
fn notice_keeps_grid_and_pattern_without_a_covering_bitmap() {
    let s = preview();
    let doc = Document::parse(&s).unwrap();
    assert!(doc.descendants().any(|n| n.has_tag_name("path")));
    let mut patterns = 0;
    for image in doc.descendants().filter(|n| n.has_tag_name("image")) {
        assert!(
            image.ancestors().any(|a| a.has_tag_name("pattern")),
            "끝의 검은 SRCPAINT가 서식을 덮음"
        );
        patterns += 1;
    }
    assert!(patterns > 0);
    let titles = doc
        .descendants()
        .filter(|n| n.has_tag_name("text") && content(*n) == "납입통지서");
    assert_eq!(titles.count(), 4);
}

#[test]
fn notice_retains_the_space_for_a_handwritten_number() {
    let s = preview();
    let doc = Document::parse(&s).unwrap();
    let mut labels = 0;
    for text in doc
        .descendants()
        .filter(|n| n.has_tag_name("text") && content(*n) == "제      호")
    {
        let positions: Vec<i32> = text
            .children()
            .filter(|n| n.has_tag_name("tspan"))
            .map(|span| span.attribute("x").unwrap().parse().unwrap())
            .collect();
        // 원본 OutputDx의 ‘제’ 전진 16과 공백 6개의 전진 각 5. 화면 px가 아닌 EMF 논리 단위다.
        assert_eq!(positions.len(), 2);
        assert_eq!(positions[1] - positions[0], 16 + 6 * 5);
        labels += 1;
    }
    assert_eq!(labels, 4);
}

fn put(bytes: &mut [u8], offset: usize, value: u32) {
    bytes[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

// 재현본의 EMF 헤더와 EOF 사이에 앞 레코드와 검사할 레코드 한 개만 둔다.
fn test_emf(first: [u32; 6], mut record: Vec<u8>) -> Vec<u8> {
    let doc = rhwp::parse_document(NOTICE).unwrap();
    let src = doc.bin_data_content[0]
        .data
        .load_limited(rhwp::model::bin_data::MAX_BIN_DATA_BYTES)
        .unwrap();
    let header = u32::from_le_bytes(src[4..8].try_into().unwrap()) as usize;
    let mut emf = src[..header].to_vec();
    let size = record.len() as u32;
    put(&mut record, 4, size);
    emf.extend(first.into_iter().flat_map(u32::to_le_bytes));
    emf.extend(record);
    emf.extend_from_slice(&src[src.len() - 20..]);
    let total = emf.len() as u32;
    put(&mut emf, 48, total);
    put(&mut emf, 52, 4);
    emf
}

fn replay(record: Vec<u8>) -> String {
    let emf = test_emf([43, 24, 0, 0, 200, 128], record); // EMR_RECTANGLE
    String::from_utf8(rhwp::emf::convert_to_standalone_svg(&emf).unwrap()).unwrap()
}

const SRCPAINT: u32 = 0x00ee0086;
const SRCAND: u32 = 0x008800c6;
const SRCCOPY: u32 = 0x00cc0020;

fn bitmap(rop: u32, depth: u16, height: i32, pixels: &[u8]) -> Vec<u8> {
    // EMR_STRETCHDIBITS, BITMAPINFOHEADER, 폭 1의 BI_RGB 스캔라인.
    let mut record = vec![0; 120];
    for (at, n) in [
        (0, 81),
        (16, 199),
        (20, 127),
        (40, 1),
        (44, 2),
        (48, 80),
        (52, 40),
        (56, 120),
        (60, pixels.len() as u32),
        (68, rop),
        (72, 200),
        (76, 128),
        (80, 40),
        (84, 1),
        (88, height as u32),
        (92, 1 | (u32::from(depth) << 16)),
    ] {
        put(&mut record, at, n);
    }
    record.extend_from_slice(pixels);
    record
}

fn bitmap_visible(rop: u32, depth: u16, height: i32, pixels: &[u8]) -> bool {
    let s = replay(bitmap(rop, depth, height, pixels));
    let doc = Document::parse(&s).unwrap();
    assert!(doc
        .descendants()
        .any(|n| n.has_tag_name("rect") || n.has_tag_name("path")));
    doc.descendants().any(|n| n.has_tag_name("image"))
}

#[test]
fn only_neutral_dib_operations_leave_the_background_untouched() {
    // 네 번째 바이트는 24비트 행의 패딩 또는 32비트 픽셀의 예약 바이트다.
    let black = [0, 0, 0, 255, 0, 0, 0, 33];
    let white = [255, 255, 255, 0, 255, 255, 255, 33];
    for depth in [24, 32] {
        for height in [-2, 2] {
            let visible = |rop, pixels: &[u8]| bitmap_visible(rop, depth, height, pixels);
            assert!(!visible(SRCPAINT, &black));
            assert!(!visible(SRCAND, &white));
            assert!(visible(SRCCOPY, &black));
            assert!(visible(SRCPAINT, &white));
            assert!(visible(SRCAND, &black));
            assert!(visible(SRCPAINT, &[0, 0, 0, 0, 0, 1, 0, 0]));
            assert!(visible(SRCPAINT, &black[..4]));
        }
    }
}

#[test]
fn a_neutral_transfer_alone_cannot_salvage_a_damaged_emfplus_preview() {
    // #5637의 EMF+ 복구 경로는 손상 전 그릴 수 있는 내용이 있었을 때만 처리한다.
    let parse = |rop| {
        let comment = [70, 24, 12, u32::from_le_bytes(*b"EMF+"), 0, 0];
        let mut emf = test_emf(comment, bitmap(rop, 32, 2, &[0; 8]));
        let eof = emf.len() - 20;
        emf[eof..].fill(0xbf);
        rhwp::emf::parse_emf(&emf)
    };
    assert!(parse(SRCPAINT).is_err());
    assert!(parse(SRCCOPY).is_ok());
}

fn text_record(s: &str, dx: &[i32], flags: u32) -> Vec<u8> {
    let mut b = vec![0; 76];
    for (at, n) in [
        (0, 84),
        (24, 1),
        (28, 1.0f32.to_bits()),
        (32, 1.0f32.to_bits()),
        (36, 18),
        (40, 35),
        (44, s.encode_utf16().count() as u32),
        (48, 76),
        (52, flags),
    ] {
        put(&mut b, at, n);
    }
    b.extend(s.encode_utf16().flat_map(u16::to_le_bytes));
    b.resize(b.len().next_multiple_of(4), 0);
    let offset = b.len() as u32;
    put(&mut b, 72, offset);
    b.extend(dx.iter().flat_map(|n| n.to_le_bytes()));
    b
}

#[test]
fn utf16_advances_position_words_without_splitting_graphemes() {
    let s = replay(text_record("가💧e\u{301} &", &[8, 3, 5, 2, 1, 4, 7], 0));
    let doc = Document::parse(&s).unwrap();
    let words: Vec<_> = doc
        .descendants()
        .filter(|n| n.has_tag_name("tspan"))
        .map(|span| {
            (
                span.text().unwrap(),
                span.attribute("x").unwrap().parse::<i32>().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        words,
        [("가💧e\u{301} ", 18), ("&", 18 + 8 + 3 + 5 + 2 + 1 + 4)]
    );
}

#[test]
fn incomplete_or_inapplicable_advances_keep_the_original_text() {
    let mut overlap = text_record("a b", &[3, 4, 6], 0);
    put(&mut overlap, 72, 76);
    for (label, record) in [
        ("a b", overlap),
        ("a b", text_record("a b", &[3], 0)),
        ("a b", text_record("a b", &[3, 4, 6, 8, 5, 4], 0x2000)),
        ("22.5 ", text_record("22.5 ", &[6, 6, 3, 6, 3], 0)),
    ] {
        let s = replay(record);
        let doc = Document::parse(&s).unwrap();
        let text = doc.descendants().find(|n| n.has_tag_name("text")).unwrap();
        assert_eq!(text.text(), Some(label));
        assert!(!text.children().any(|n| n.has_tag_name("tspan")));
    }
}
