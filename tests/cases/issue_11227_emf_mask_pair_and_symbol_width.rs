//! 관계형·고정형(전체 쪽수, 98% 이상 쪽의 ±2px 좌표). EMF 마스크 그림 짝과 글꼴에 없는 기호의 폭을 검사한다
//! (#11227).
//! 주석 갱신: 2026-12-31 14:43 KST (새 파일)
//! 측정: 2026-12-31, 한/글 2020 Print PDF와 96 DPI `silhouette_raw_match_percent`(색상 경계
//! 보정 전 2px 실루엣)로 비교했다. `Native / fresh WASM` 순서다.
//! - `missing-divides-glyph.hwpx`(문서 #31, 전체 2쪽) 전쪽 최저 100.00 / 99.83,
//!   대표 2쪽 100.00 / 99.83 (수정 전 Native 97.75)
//! - `missing-triangle-glyph.hwp`(문서 #327, 전체 2쪽) 전쪽 최저 100.00 / 100.00,
//!   대표 2쪽 100.00 / 100.00 (수정 전 Native 95.56)
//! - 합성 EMF는 `SRCPAINT`·`SRCAND`의 픽셀 연산 계약만 보며 시각 측정 대상이 아니다.
//!   같은 레코드를 쓰는 문서 #265의 12쪽은 Native 99.96 / fresh WASM 99.98이다(수정 전 Native 95.24).
//!
//! 증거: `mydocs/pr/assets/issue_11225/`
//!
//! 견본은 공공 문서에서 문제가 난 문단만 남기고 글을 중립 문자로, 그림을 단색으로 바꾼 것이다.
//! 저장 줄과 개체 속성은 그대로다. 기준 PDF는 한/글 2020(11.0.0.9172)으로 Print했다.
//! 고정 좌표는 그 PDF의 괘선과 글자 원점에서 읽었다.
#![cfg(not(target_arch = "wasm32"))]

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use rhwp::DocumentCore;

const DIR: &str = "samples/issue11227";

fn open(name: &str, pages: u32) -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(DIR)
        .join(name);
    let core = DocumentCore::from_bytes(&std::fs::read(path).expect("견본 읽기")).expect("파싱");
    assert_eq!(
        core.page_count(),
        pages,
        "{name}: 한/글 2020 Print 전체 쪽수"
    );
    core
}

fn near(actual: f64, printed: f64, what: &str) {
    assert!(
        (actual - printed).abs() <= 2.0,
        "{what}: {actual} (인쇄본 {printed})"
    );
}

/// 쪽의 글자를 (기준선, 왼쪽, 글자)로 읽어 위에서 아래, 왼쪽에서 오른쪽으로 늘어놓는다.
fn glyphs(core: &DocumentCore, page: u32) -> Vec<(f64, f64, String)> {
    let svg = core.render_page_svg_native(page - 1).expect("SVG");
    let doc = roxmltree::Document::parse(&svg).expect("XML");
    let number = |text: &str| text.parse::<f64>().expect("좌표");
    let mut out: Vec<_> = doc
        .descendants()
        .filter(|node| node.has_tag_name("text"))
        .filter_map(|node| {
            let text = node.text()?.trim();
            let (x, y) = match (node.attribute("x"), node.attribute("y")) {
                (Some(x), Some(y)) => (number(x), number(y)),
                _ => {
                    let moved = node.attribute("transform")?.strip_prefix("translate(")?;
                    let (x, y) = moved.split_once(')')?.0.split_once(',')?;
                    (number(x), number(y))
                }
            };
            (!text.is_empty()).then(|| (y, x, text.to_owned()))
        })
        .collect();
    out.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    out
}

/// 인쇄본의 기준선에 놓인 글줄.
fn line(glyphs: &[(f64, f64, String)], baseline: f64) -> Vec<(f64, &str)> {
    glyphs
        .iter()
        .filter(|glyph| (glyph.0 - baseline).abs() <= 2.0)
        .map(|glyph| (glyph.1, glyph.2.as_str()))
        .collect()
}

#[test]
fn issue_11227_missing_symbols_advance_one_em() {
    let core = open("missing-divides-glyph.hwpx", 2);
    let text = glyphs(&core, 2);
    let row = line(&text, 686.3);
    assert_eq!(row.len(), 15);
    assert_eq!((row[1].1, row[5].1), ("∣", "∣"));
    for (at, x) in [(1, 313.0), (2, 327.7), (5, 371.6), (6, 386.4), (14, 489.0)] {
        near(row[at].0, x, "`∣` 줄의 글자");
    }

    let core = open("missing-triangle-glyph.hwp", 2);
    let text = glyphs(&core, 2);
    let row = line(&text, 489.4);
    assert_eq!(row.len(), 30);
    assert_eq!((row[1].1, row[6].1), ("\u{f02f0}", "\u{f02f0}"));
    for (at, x) in [(0, 85.9), (1, 115.5), (2, 133.8), (6, 219.7), (7, 238.1)] {
        near(row[at].0, x, "작은 세모 줄의 글자");
    }
}

const SRCPAINT: u32 = 0x00EE_0086;
const SRCAND: u32 = 0x0088_00C6;

fn record(out: &mut Vec<u8>, kind: u32, values: &[u32], tail: &[u8]) {
    out.extend(kind.to_le_bytes());
    out.extend((8 + 4 * values.len() as u32 + tail.len() as u32).to_le_bytes());
    out.extend(values.iter().flat_map(|value| value.to_le_bytes()));
    out.extend(tail);
}

/// 24비트 2×1 DIB를 `(rop, 왼쪽, 두 픽셀 BGR)`마다 한 번씩 찍는 EMF.
fn masks(blits: [(u32, u32, [u8; 6]); 2]) -> Vec<u8> {
    let mut emf = Vec::new();
    let signature = u32::from_le_bytes(*b" EMF");
    record(
        &mut emf,
        1,
        &[
            0, 0, 100, 50, 0, 0, 2646, 1323, signature, 0x10000, 0, 4, 1, 0, 0, 0, 1920, 1080, 508,
            286,
        ],
        &[],
    );
    for (rop, left, pixels) in blits {
        let values = [
            0,
            0,
            99,
            49,
            left,
            5,
            0,
            0,
            2,
            1,
            80,
            40,
            120,
            8,
            0,
            rop,
            40,
            20,
            40,
            2,
            1,
            1 | (24 << 16),
            0,
            8,
            0,
            0,
            0,
            0,
        ];
        let mut row = pixels.to_vec();
        row.extend([0, 0]);
        record(&mut emf, 81, &values, &row);
    }
    record(&mut emf, 14, &[0, 16, 20], &[]);
    let total = emf.len() as u32;
    emf[48..52].copy_from_slice(&total.to_le_bytes());
    emf
}

/// 그려진 그림을 RGBA로 푼다.
fn images(emf: &[u8]) -> Vec<image::RgbaImage> {
    let svg = rhwp::emf::convert_to_svg(emf, (0.0, 0.0, 100.0, 50.0)).expect("EMF");
    svg.split("data:image/")
        .skip(1)
        .map(|part| {
            let data = part.split_once("base64,").unwrap().1;
            let bytes = STANDARD
                .decode(data.split_once('"').unwrap().0)
                .expect("base64");
            image::load_from_memory(&bytes).expect("그림").to_rgba8()
        })
        .collect()
}

#[test]
fn issue_11227_emf_mask_pair_becomes_one_transparent_picture() {
    // 목적 픽셀 D에 대해 (D | 흰색) & 색 = 색, (D | 검은색) & 흰색 = D 이다.
    let mask = [255, 255, 255, 0, 0, 0];
    let color = [30, 20, 10, 255, 255, 255];
    let drawn = images(&masks([(SRCPAINT, 10, mask), (SRCAND, 10, color)]));
    assert_eq!(drawn.len(), 1, "두 레코드는 그림 하나다");
    assert_eq!(drawn[0].dimensions(), (2, 1));
    assert_eq!(drawn[0].get_pixel(0, 0).0, [10, 20, 30, 255]);
    assert_eq!(drawn[0].get_pixel(1, 0).0[3], 0, "목적 픽셀이 남는 자리");

    // 찍는 자리가 다르면 짝이 아니다.
    let apart = images(&masks([(SRCPAINT, 10, mask), (SRCAND, 11, color)]));
    assert_eq!(apart.len(), 2);
    // 목적에 따라 값이 달라지는 픽셀이 있으면 투명 그림으로 바꾸지 않는다.
    let gray = [30, 20, 10, 128, 128, 128];
    let mixed = images(&masks([(SRCPAINT, 10, mask), (SRCAND, 10, gray)]));
    assert_eq!(mixed.len(), 2);
}
