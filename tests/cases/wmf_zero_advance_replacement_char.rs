//! 관계형 검사로 실제 WMF의 원문과 전진 폭을 바꾸어 문자와 원점을 대조한다.
//! 주석 갱신 2026-12-13 18:12:34 KST (직전 변경 83c3e501762 2026-12-13 15:33:00 +0900)
//! 한컴 2020 독립 Print와 96 DPI로 렌더링한 2px 실루엣 원값을 비교했다.
//! - 156793334 (한컴 PDF와 같은 쪽 번호)
//!   2026-12-13 17:30 KST Native Skia 11쪽 99.73%, 전체 66쪽 최저 98.18%.
//!   `mydocs/pr/assets/wmf-zero-advance-replacement-char/head/native/334_silhouette.tsv`
//!   2026-12-13 17:53 KST fresh WASM Canvas2D 11쪽 99.75%, 전체 66쪽 최저 98.17%.
//!   `mydocs/pr/assets/wmf-zero-advance-replacement-char/head/wasm/334_silhouette.tsv`
//!
//! WMF의 Dx는 글자 원점 간 거리이다. 원본 EMF가 같은 위치의 U+200B를 입증한
//! 경우에만 대체 물음표를 생략한다. korea.kr 보도자료 156793334의 11쪽
//! 차트 원본과 해당 레코드를 바꾼 대조군으로 확인한다.
#![cfg(not(target_arch = "wasm32"))]

use std::io::Read;

use base64::Engine;
use rhwp::renderer::{svg::SvgRenderer, Renderer};

const SAMPLE: &str =
    "samples/wmf-zero-advance-replacement-char/156793334-jobs-admin-stats-chart.hwpx";
// BinData/image13.wmf의 META_EXTTEXTOUT 레코드와 WMFC 내 EMR_EXTTEXTOUTW의 문자열.
const NEW: usize = 0xdfadc;
const LOST: usize = 0xdfcde;
const NEW_EMF_STRING: usize = 0x6ec2a;

fn chart() -> Vec<u8> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let mut zip = zip::ZipArchive::new(std::fs::File::open(path).unwrap()).unwrap();
    let mut wmf = Vec::new();
    zip.by_name("BinData/image13.wmf")
        .unwrap()
        .read_to_end(&mut wmf)
        .unwrap();
    for offset in [NEW, LOST] {
        assert_eq!(&wmf[offset + 4..offset + 6], &0x0a32u16.to_le_bytes());
        assert_eq!(&wmf[offset + 14..offset + 18], b"?\0\0\0");
    }
    assert_eq!(
        &wmf[NEW_EMF_STRING..NEW_EMF_STRING + 2],
        &0x200bu16.to_le_bytes()
    );
    wmf
}

/// 실물 그림을 공통 WMF 경로로 내보내고 글자와 해당 셀의 장치 원점을 함께 읽는다.
fn cells(wmf: &[u8]) -> Vec<(String, i32)> {
    let mut renderer = SvgRenderer::new();
    renderer.draw_image(wmf, 0.0, 0.0, 100.0, 100.0);
    let image = roxmltree::Document::parse(renderer.output()).unwrap();
    let data = image
        .root_element()
        .attribute("href")
        .unwrap()
        .strip_prefix("data:image/svg+xml;base64,")
        .unwrap();
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(data)
        .unwrap();
    let svg = roxmltree::Document::parse(std::str::from_utf8(&bytes).unwrap()).unwrap();
    svg.descendants()
        .filter(|n| n.has_tag_name("tspan"))
        .map(|n| {
            (
                n.text().unwrap().to_owned(),
                n.attribute("x").unwrap().parse().unwrap(),
            )
        })
        .collect()
}

fn x(wmf: &[u8], record: usize) -> i32 {
    i16::from_le_bytes(wmf[record + 8..record + 10].try_into().unwrap()).into()
}

#[test]
fn zero_advance_question_mark_is_not_drawn_for_confirmed_emf_spaces() {
    let mut wmf = chart();
    let actual = cells(&wmf);
    // WMFC의 첫 청크를 무효화하면 원문을 복구할 수 없으므로 두 물음표를 유지한다.
    assert_eq!(&wmf[28..32], b"WMFC");
    wmf[28] = b'X';
    let mut raw = cells(&wmf);
    let text: String = raw.iter().map(|(s, _)| s.as_str()).collect();
    assert!(text.contains("신규일자리?") && text.contains("소멸일자리?"));
    raw.retain(|(s, _)| s != "?");
    assert_eq!(actual, raw, "두 대체 문자만 빠지고 나머지 셀과 원점은 같다");
}

#[test]
fn literal_question_mark_and_different_device_origin_are_preserved() {
    let mut wmf = chart();
    // 원문이 실제 물음표이거나 WMF가 해당 공백과 다른 위치이면 삭제하지 않는다.
    wmf[NEW_EMF_STRING..NEW_EMF_STRING + 2].copy_from_slice(&u16::from(b'?').to_le_bytes());
    wmf[LOST + 8] ^= 1;
    let actual = cells(&wmf);
    for offset in [NEW, LOST] {
        assert!(actual.contains(&("?".into(), x(&wmf, offset))));
    }
}

#[test]
fn positive_advance_and_other_zero_advance_cells_keep_their_origins() {
    let mut wmf = chart();
    wmf[NEW + 16] = 50;
    wmf[LOST + 14] = b'!';
    // 기존 4바이트 숫자 라벨을 폭 0의 물음표를 포함한 문자열로 바꾼다.
    const LABEL: usize = 0xdfb7c;
    assert_eq!(&wmf[LABEL + 14..LABEL + 18], b"280 ");
    wmf[LABEL + 14..LABEL + 18].copy_from_slice(b"A?BC");
    wmf[LABEL + 18..LABEL + 26].copy_from_slice(&[20, 0, 0, 0, 30, 0, 40, 0]);
    let actual = cells(&wmf);
    assert!(actual.contains(&("?".into(), x(&wmf, NEW))));
    assert!(actual.contains(&("!".into(), x(&wmf, LOST))));
    let start = x(&wmf, LABEL);
    let expected: [(String, i32); 4] = [
        ("A".into(), start),
        ("?".into(), start + 20),
        ("B".into(), start + 20),
        ("C".into(), start + 50),
    ];
    assert!(actual
        .windows(expected.len())
        .any(|cells| cells == expected));
}
