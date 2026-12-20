//! 관계형 — [#10093] 용지 크기가 2^31 이상이면 조판에서 A4 로 대신하고 저장값은 그대로 둔다.
//! 주석 갱신: 2026-12-11 KST (새 파일)
//!
//! 입력
//! - `samples/issue10093/pagepr_height_beyond_signed.hwpx`: 공개 샘플
//!   `samples/hwp3-sample14-hwp5.hwpx`(A4 세로, 11쪽)의 `Contents/section0.xml` 에서 첫
//!   `<hp:pagePr>` 의 `height` 만 `3000000000` 으로 바꾼 것. 다른 ZIP 항목은 내용과 순서가 같다.
//! - 같은 방법으로 `width` 또는 `height` 한 속성만 바꾼 HWPX 를 테스트 안에서 더 만든다.
//!
//! 용지 크기는 부호 없는 32비트 HWPUNIT 이지만 조판 좌표는 부호 있는 32비트다. 2^31 이상을
//! 그대로 옮기면 음수가 된다. 수정 전 devel b18356dd5f 는 위 입력을 342쪽으로 조판했고,
//! 첫 쪽 SVG 를 `height="-17266230.613333333"` 로 내보냈으며, PDF 내보내기는
//! `SVG has an invalid size` 로 실패했다.
//! 한/글 2020·2024 는 이 입력을 인쇄하지 못한다(변환 도구의 인쇄 단계가 Int32 범위 오류로
//! 끝난다). 따라 맞출 기준 출력이 없으므로, 용지 크기 0 과 같은 손상값 규칙(A4 대체)을
//! 따르는지를 고정한다.
//!
//! - 관계형: 2^31 이상인 변형의 모든 쪽 SVG = 원본(A4)의 모든 쪽 SVG.
//! - 관계형: 용지 폭을 따로 읽어 본문 폭을 계산하는 어울림 문단 판정도 같은 규칙을 따른다.
//!   공개 A4 HWPX 샘플 509개의 폭만 바꿔 본 결과, 그 코드가 저장값을 그대로 읽으면 아래 두
//!   샘플이 원본과 다르게 조판됐다(`WRAP_SAMPLES`). 전부터 A4 로 대신하던 폭 0 도 같다.
//! - 고정형: 저장값은 바뀌지 않는다.
//! - 고정형: 2^31-1 은 그대로 쓴다(대체하지 않는다).
//! - 고정형: 어울림 문단 판정처럼 가로 방향으로 바꾸기 전의 폭·높이를 읽는 조판 코드가 쓰는
//!   `PageDef::layout_stored_size` 도 같은 규칙을 따른다.
#![cfg(not(target_arch = "wasm32"))]

use std::io::{Cursor, Read, Write};
use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::model::page::PageDef;

const ORIGINAL: &str = "samples/hwp3-sample14-hwp5.hwpx";
const ATTACHED: &str = "samples/issue10093/pagepr_height_beyond_signed.hwpx";
const SECTION: &str = "Contents/section0.xml";
/// 용지 폭을 따로 읽는 조판 코드(어울림 문단 판정)를 지나는 공개 샘플. 둘 다 A4 세로다.
const WRAP_SAMPLES: [&str; 2] = [
    "samples/issue5543_carried_anchor_ladder.hwpx",
    "samples/hwpx/143E433F503322BD33.hwpx",
];
/// 부호 있는 32비트로 읽으면 음수가 되는 값들.
const BEYOND_SIGNED: [u32; 3] = [2_147_483_648, 3_000_000_000, u32::MAX];

fn read_sample(path: &str) -> Vec<u8> {
    let full = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    std::fs::read(&full).unwrap_or_else(|e| panic!("read {path}: {e}"))
}

/// 첫 `<hp:pagePr>` 여는 태그 안의 `attr` 값만 바꾼다.
fn patch_page_pr(xml: &str, attr: &str, value: u32) -> String {
    let tag_start = xml.find("<hp:pagePr ").expect("pagePr 태그");
    let tag_end = tag_start + xml[tag_start..].find('>').expect("pagePr 태그 끝");
    let needle = format!(" {attr}=\"");
    let value_start =
        tag_start + xml[tag_start..tag_end].find(&needle).expect("pagePr 속성") + needle.len();
    let value_end = value_start + xml[value_start..tag_end].find('"').expect("속성 값 끝");
    format!("{}{}{}", &xml[..value_start], value, &xml[value_end..])
}

fn with_page_pr(source: &str, attr: &str, value: u32) -> Vec<u8> {
    let mut archive = zip::ZipArchive::new(Cursor::new(read_sample(source))).expect("HWPX ZIP");
    let mut output = Cursor::new(Vec::new());
    {
        let mut writer = zip::ZipWriter::new(&mut output);
        for index in 0..archive.len() {
            let mut entry = archive.by_index(index).expect("ZIP 엔트리");
            let name = entry.name().expect("ZIP 엔트리 이름").to_string();
            let method = entry.compression();
            let mut data = Vec::new();
            entry.read_to_end(&mut data).expect("ZIP 엔트리 읽기");
            if name == SECTION {
                let xml = String::from_utf8(data).expect("구역 XML");
                data = patch_page_pr(&xml, attr, value).into_bytes();
            }
            writer
                .start_file(
                    name,
                    zip::write::SimpleFileOptions::default().compression_method(method),
                )
                .expect("ZIP 엔트리 시작");
            writer.write_all(&data).expect("ZIP 엔트리 쓰기");
        }
        writer.finish().expect("ZIP 마무리");
    }
    output.into_inner()
}

fn open(bytes: &[u8]) -> DocumentCore {
    DocumentCore::from_bytes(bytes).expect("HWPX 를 열 수 있어야 한다")
}

/// 저장된 용지 크기 `(가로, 세로)`.
fn stored_size(core: &DocumentCore) -> (u32, u32) {
    let page_def = &core.document().sections[0].section_def.page_def;
    (page_def.width, page_def.height)
}

/// 첫 쪽의 `(가로, 세로)` px.
fn first_page_size(core: &DocumentCore) -> (f64, f64) {
    let tree = core.build_page_render_tree(0).expect("render tree");
    (tree.root.bbox.width, tree.root.bbox.height)
}

fn all_pages_svg(core: &DocumentCore) -> Vec<String> {
    (0..core.page_count())
        .map(|page| core.render_page_svg_native(page).expect("SVG"))
        .collect()
}

/// 서로 다른 첫 쪽을 찾는다. 통째로 비교하면 실패 메시지가 SVG 전체가 된다.
fn first_different_page(left: &[String], right: &[String]) -> Option<usize> {
    if left.len() != right.len() {
        return Some(left.len().min(right.len()));
    }
    left.iter().zip(right).position(|(a, b)| a != b)
}

#[test]
fn attached_sample_renders_like_the_a4_original() {
    let original = open(&read_sample(ORIGINAL));
    let attached = open(&read_sample(ATTACHED));
    assert_eq!(stored_size(&original), (59_528, 84_188), "원본은 A4 세로다");
    assert_eq!(
        stored_size(&attached),
        (59_528, 3_000_000_000),
        "저장값은 그대로 둔다"
    );
    assert_eq!(attached.page_count(), original.page_count(), "쪽 수");
    assert_eq!(
        first_different_page(&all_pages_svg(&attached), &all_pages_svg(&original)),
        None,
        "모든 쪽의 SVG 가 원본과 같아야 한다"
    );
}

#[test]
fn page_size_beyond_signed_range_lays_out_as_a4() {
    let original = open(&read_sample(ORIGINAL));
    let original_stored = stored_size(&original);
    let original_pages = all_pages_svg(&original);
    for attr in ["height", "width"] {
        for value in BEYOND_SIGNED {
            let variant = open(&with_page_pr(ORIGINAL, attr, value));
            let label = format!("{attr}={value}");
            let expected_stored = match attr {
                "height" => (original_stored.0, value),
                _ => (value, original_stored.1),
            };
            assert_eq!(
                stored_size(&variant),
                expected_stored,
                "{label}: 저장값은 그대로 둔다"
            );
            assert_eq!(
                variant.page_count(),
                original.page_count(),
                "{label}: 쪽 수"
            );
            assert_eq!(
                first_different_page(&all_pages_svg(&variant), &original_pages),
                None,
                "{label}: 모든 쪽의 SVG 가 원본과 같아야 한다"
            );
        }
    }
}

/// 어울림 문단 판정을 지나는 샘플의 폭만 `widths` 로 바꿔도 모든 쪽이 원본과 같은지 본다.
fn assert_wrap_layout_kept(widths: &[u32]) {
    for path in WRAP_SAMPLES {
        let original = open(&read_sample(path));
        assert_eq!(
            stored_size(&original),
            (59_528, 84_188),
            "{path}: 원본은 A4 세로다"
        );
        let original_pages = all_pages_svg(&original);
        for &value in widths {
            let variant = open(&with_page_pr(path, "width", value));
            let label = format!("{path} width={value}");
            assert_eq!(
                stored_size(&variant),
                (value, 84_188),
                "{label}: 저장값은 그대로 둔다"
            );
            assert_eq!(
                first_different_page(&all_pages_svg(&variant), &original_pages),
                None,
                "{label}: 모든 쪽의 SVG 가 원본과 같아야 한다"
            );
        }
    }
}

#[test]
fn width_beyond_signed_range_keeps_wrap_layout() {
    assert_wrap_layout_kept(&BEYOND_SIGNED);
}

/// 폭 0 은 전부터 A4 로 대신 조판했지만, 어울림 문단 판정은 저장값 0 을 그대로 읽어 본문 폭이
/// 음수였다. 같은 규칙을 따르게 한 뒤에는 원본과 같다.
#[test]
fn zero_width_keeps_wrap_layout() {
    assert_wrap_layout_kept(&[0]);
}

#[test]
fn largest_signed_page_height_is_kept() {
    let original = open(&read_sample(ORIGINAL));
    let variant = open(&with_page_pr(ORIGINAL, "height", i32::MAX as u32));
    assert_eq!(stored_size(&variant), (59_528, i32::MAX as u32));
    let (original_width, _) = first_page_size(&original);
    let (width, height) = first_page_size(&variant);
    assert_eq!(width, original_width, "가로는 그대로다");
    let expected_height = f64::from(i32::MAX) * 96.0 / 7200.0;
    assert_eq!(height, expected_height, "세로는 저장값을 그대로 쓴다");
}

#[test]
fn stored_orientation_size_follows_the_same_rule() {
    let a4 = (59_528, 84_188);
    let page = |width, height, landscape| PageDef {
        width,
        height,
        landscape,
        ..Default::default()
    };
    // 쓸 수 있는 크기는 저장값 그대로이고, 조판용 크기는 가로 방향일 때만 두 변을 바꾼다.
    for (width, height) in [(59_528, 84_188), (84_188, 59_528), (1, i32::MAX as u32)] {
        let portrait = page(width, height, false);
        let landscape = page(width, height, true);
        assert_eq!(portrait.layout_stored_size(), (width, height));
        assert_eq!(landscape.layout_stored_size(), (width, height));
        assert_eq!(portrait.layout_paper_size(), (width, height));
        assert_eq!(landscape.layout_paper_size(), (height, width));
    }
    // 못 쓰는 크기는 조판이 쓰는 A4 를 저장 방향으로 되돌린 값이다.
    for unusable in [0, 2_147_483_648, u32::MAX] {
        for (width, height) in [(unusable, 84_188), (59_528, unusable)] {
            let portrait = page(width, height, false);
            let landscape = page(width, height, true);
            assert_eq!(portrait.layout_paper_size(), a4, "{width}x{height}");
            assert_eq!(portrait.layout_stored_size(), a4, "{width}x{height}");
            assert_eq!(landscape.layout_paper_size(), a4, "{width}x{height} 가로");
            assert_eq!(
                landscape.layout_stored_size(),
                (a4.1, a4.0),
                "{width}x{height} 가로"
            );
        }
    }
}
