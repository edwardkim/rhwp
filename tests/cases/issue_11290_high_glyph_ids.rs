//! 관계형. #11290: 글꼴 cmap이 32768 이상의 글리프로 정한 글자도 작은 번호로 정한 글꼴과 같은 윤곽으로 인쇄한다.
//! 주석 갱신: 2027-01-02 23:05 KST.
//! 합성 글꼴과 합성 WMF만 쓴다. 실물 쪽의 배치나 일치율을 고정하지 않는다.
//! 같은 결함이 있던 실물 `samples/issue11290/general_aviation.hwp`를 2027-01-02에 한컴 2020(11.0.0.9172) Print PDF
//! 192쪽과 96 DPI raw로 쟀다. 그림에 「合從連橫」이 든 14·42쪽은 Native 99.65·99.55, fresh WASM 99.89·99.61이고
//! 전쪽 최저는 Native 98.98, fresh WASM 99.05다. 증거: `mydocs/pr/assets/issue_11290/`.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::paint::{LayerNode, LayerNodeKind, PaintOp, RenderProfile};
use rhwp::renderer::pdf::{svgs_to_pdf_with_options, PdfExportOptions};
use std::path::Path;

const FIXTURE: &[u8] = include_bytes!("../fixtures/fonts/RHWPHostFixture-Regular.ttf");
const GLYPHS: u16 = 37_000;

/// 「漢」(U+6F22)을 `glyph`번에 둔 글꼴. 윤곽과 폭은 fixture의 `A`(1번)와 같다.
fn font(glyph: u16) -> Vec<u8> {
    let word = |at: usize| usize::from(u16::from_be_bytes([FIXTURE[at], FIXTURE[at + 1]]));
    let long = |at: usize| word(at) << 16 | word(at + 2);
    let mut tables: Vec<([u8; 4], Vec<u8>)> = (0..word(4))
        .map(|index| 12 + index * 16)
        .map(|record| {
            let (offset, length) = (long(record + 8), long(record + 12));
            (
                FIXTURE[record..record + 4].try_into().unwrap(),
                FIXTURE[offset..offset + length].to_vec(),
            )
        })
        .filter(|(tag, _)| tag != b"post")
        .collect();
    let table = |tables: &[([u8; 4], Vec<u8>)], tag: &[u8; 4]| {
        tables.iter().position(|(name, _)| name == tag).expect("표")
    };
    let (maxp, loca, glyf, hmtx, cmap) = (
        table(&tables, b"maxp"),
        table(&tables, b"loca"),
        table(&tables, b"glyf"),
        table(&tables, b"hmtx"),
        table(&tables, b"cmap"),
    );
    tables[maxp].1[4..6].copy_from_slice(&GLYPHS.to_be_bytes());

    let offsets: Vec<usize> = tables[loca]
        .1
        .chunks(2)
        .map(|pair| usize::from(u16::from_be_bytes([pair[0], pair[1]])) * 2)
        .collect();
    let outline = tables[glyf].1[offsets[1]..offsets[2]].to_vec();
    tables[glyf].1.truncate(offsets[2]);
    tables[glyf].1.extend(&outline);
    tables[loca].1 = (0..=GLYPHS)
        .flat_map(|index| {
            let offset = match index {
                0..=2 => offsets[usize::from(index)],
                _ if index <= glyph => offsets[2],
                _ => offsets[2] + outline.len(),
            };
            ((offset / 2) as u16).to_be_bytes()
        })
        .collect();
    let bearings = 4 + (usize::from(GLYPHS) - 1) * 2;
    tables[hmtx].1.resize(bearings, 0);
    let bearing = [tables[hmtx].1[4], tables[hmtx].1[5]];
    let own = 4 + (usize::from(glyph) - 1) * 2;
    tables[hmtx].1[own..own + 2].copy_from_slice(&bearing);

    // 굴림·바탕과 같이 (3, 1) format 4 하나뿐이고, 한자는 glyphIdArray로 글리프를 정한다.
    let subtable: [u16; 21] = [
        4,
        42,
        0,
        6,
        4,
        1,
        2, // 머리
        0x41,
        0x6F22,
        0xFFFF,
        0, // 구간 끝
        0x41,
        0x6F22,
        0xFFFF, // 구간 시작
        1u16.wrapping_sub(0x41),
        0,
        1, // idDelta
        0,
        4,
        0, // idRangeOffset
        glyph,
    ];
    tables[cmap].1 = [0u16, 1, 3, 1, 0, 12]
        .into_iter()
        .chain(subtable)
        .flat_map(u16::to_be_bytes)
        .collect();

    let count = tables.len();
    let mut out = vec![0, 1, 0, 0];
    for value in [count as u16, 128, 3, (count * 16 - 128) as u16] {
        out.extend(value.to_be_bytes());
    }
    let mut offset = 12 + count * 16;
    for (tag, data) in &tables {
        out.extend(tag);
        for value in [0, offset as u32, data.len() as u32] {
            out.extend(value.to_be_bytes());
        }
        offset += data.len().next_multiple_of(4);
    }
    for (_, data) in &tables {
        out.extend(data);
        out.resize(out.len().next_multiple_of(4), 0);
    }
    out
}

/// 「A漢」을 쓴 WMF. 창은 9000×3000이고 글꼴은 한글 문자 집합의 `RHWP High`다.
fn hanja_wmf() -> Vec<u8> {
    fn record(out: &mut Vec<u8>, function: u16, words: &[i16]) {
        out.extend((words.len() as u32 + 3).to_le_bytes());
        out.extend(function.to_le_bytes());
        words.iter().for_each(|word| out.extend(word.to_le_bytes()));
    }
    let pairs = |bytes: &[u8]| -> Vec<i16> {
        bytes
            .chunks(2)
            .map(|pair| i16::from_le_bytes([pair[0], pair.get(1).copied().unwrap_or(0)]))
            .collect()
    };
    let mut body = Vec::new();
    record(&mut body, 0x020B, &[0, 0]); // SetWindowOrg
    record(&mut body, 0x020C, &[3000, 9000]); // SetWindowExt
    record(&mut body, 0x0324, &[3, 0, 0, 9000, 0, 0, 3000]); // Polygon
    let mut font = [0i16; 25];
    font[0] = -400;
    font[4] = 400;
    font[6] = 0x8100u16 as i16; // HANGUL_CHARSET
    for (slot, pair) in font[9..].iter_mut().zip(pairs(b"RHWP High")) {
        *slot = pair;
    }
    record(&mut body, 0x02FB, &font); // CreateFontIndirect
    record(&mut body, 0x012D, &[0]); // SelectObject
    record(&mut body, 0x012E, &[24]); // SetTextAlign: 밑선
    let text = b"A\xF9\xD3"; // CP949 「A漢」
    let mut words = vec![1500, 1000, text.len() as i16, 0];
    words.extend(pairs(text));
    record(&mut body, 0x0A32, &words); // ExtTextOut
    record(&mut body, 0, &[]);

    let mut out = vec![0xD7, 0xCD, 0xC6, 0x9A];
    let placeable: [i16; 7] = [0, 0, 0, 9000, 3000, 1440, 0];
    placeable
        .iter()
        .for_each(|word| out.extend(word.to_le_bytes()));
    out.extend([0, 0]);
    let checksum = out.chunks(2).fold(0u16, |sum, pair| {
        sum ^ u16::from_le_bytes([pair[0], pair[1]])
    });
    out.extend(checksum.to_le_bytes());
    for word in [1u16, 9, 0x0300] {
        out.extend(word.to_le_bytes());
    }
    out.extend(((body.len() / 2 + 9) as u32).to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(28u32.to_le_bytes());
    out.extend(0u16.to_le_bytes());
    out.extend(body);
    out
}

fn pictures(node: &LayerNode, out: &mut Vec<String>) {
    match &node.kind {
        LayerNodeKind::Group { children, .. } => {
            children.iter().for_each(|child| pictures(child, out))
        }
        LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
            pictures(child, out)
        }
        LayerNodeKind::Leaf { ops } => out.extend(ops.iter().filter_map(|op| match op {
            PaintOp::Image {
                resolved: Some(payload),
                ..
            } => Some(std::str::from_utf8(&payload.data).ok()?.to_owned()),
            _ => None,
        })),
    }
}

/// 인쇄용 글자 묶음에 남은 윤곽들.
fn printed_outlines(glyph: u16) -> Vec<String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("mydocs/pr/assets/issue7445/metafile-primitives-8047/controls.hwpx");
    let mut core = DocumentCore::from_bytes(&std::fs::read(path).expect("표본")).expect("open");
    let mut document = core.document().clone();
    let content = &mut document.bin_data_content[0];
    content.data = hanja_wmf().into();
    content.extension = "wmf".into();
    core.set_document(document);
    core.register_metafile_font_native("RHWP High", &font(glyph), 0)
        .expect("글꼴 등록");
    let tree = core
        .build_page_layer_tree_with_profile(0, RenderProfile::Print)
        .expect("1쪽");
    let mut images = Vec::new();
    pictures(&tree.root, &mut images);
    images
        .iter()
        .filter(|svg| svg.contains("data-rhwp-print-wmf-text"))
        .flat_map(|svg| {
            let xml = roxmltree::Document::parse(svg).expect("SVG");
            xml.descendants()
                .filter(|node| node.has_attribute("data-rhwp-print-wmf-text"))
                .flat_map(|text| text.descendants())
                .filter_map(|node| node.attribute("d").map(str::to_owned))
                .collect::<Vec<_>>()
        })
        .collect()
}

#[test]
fn hanja_above_the_signed_glyph_range_prints_its_own_outline() {
    let low = printed_outlines(20_000);
    let contours: usize = low.iter().map(|path| path.matches('M').count()).sum();
    assert_eq!(contours, 2, "대조 글꼴의 「A漢」 윤곽: {low:?}");
    for glyph in [0x7FFF, 0x8000, 36_000] {
        assert_eq!(printed_outlines(glyph), low, "글리프 {glyph}");
    }
}

/// PDF 본문도 지정한 글꼴의 글리프를 쓴다. 32768을 넘지 않는 대조 글꼴과 글자 윤곽이 같다.
#[test]
fn hanja_above_the_signed_glyph_range_keeps_its_font_in_pdf() {
    let export = |glyph: u16| {
        let directory = tempfile::TempDir::with_prefix("rhwp-11290-").unwrap();
        std::fs::write(directory.path().join("high.ttf"), font(glyph)).unwrap();
        let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="60"><text x="10" y="40" font-size="30" font-family="RHWP Host Fixture">漢</text></svg>"#;
        let options = PdfExportOptions {
            font_paths: vec![directory.path().to_path_buf()],
            embed_text: false,
            ..Default::default()
        };
        svgs_to_pdf_with_options(&[svg.to_owned()], &options).expect("PDF")
    };
    let low = export(20_000);
    assert_eq!(export(0x7FFF), low);
    assert_eq!(export(0x8000), low);
    assert_eq!(export(36_000), low);
}
