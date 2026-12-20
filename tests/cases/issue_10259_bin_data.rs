//! 관계형·고정형. #10259 내장 글꼴·그림을 읽는 횟수, 크기 제한과 문서 교체를 검사한다.
//! 주석 갱신 2026-12-13T11:27:36+09:00.
//! 공개 문서 네 종은 컨테이너의 바이트만 확인한다. 실물 쪽의 좌표 판정은 없다.
//! 같은 입력의 전쪽 Native·fresh WASM 비교는 mydocs/report/task_m100_10259_report.md에 기록한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::bin_data::{
    BinData, BinDataBytes, BinDataContent, BinDataResolver, BinDataType, MAX_BIN_DATA_BYTES,
};
use rhwp::{parse_document, DocumentCore};
use std::fs;
use std::sync::{
    atomic::{AtomicUsize, Ordering::Relaxed},
    Arc,
};

#[derive(Debug)]
struct CountingFont {
    bytes: Vec<u8>,
    stable: bool,
    bounded: AtomicUsize,
    unbounded: AtomicUsize,
}

impl BinDataResolver for CountingFont {
    fn allows_document_cache(&self) -> bool {
        self.stable
    }

    fn resolve(&self, _: &str) -> Vec<u8> {
        self.unbounded.fetch_add(1, Relaxed);
        self.bytes.clone()
    }

    fn resolve_limited(&self, _: &str, max: usize) -> Option<Vec<u8>> {
        self.bounded.fetch_add(1, Relaxed);
        (self.bytes.len() <= max).then(|| self.bytes.clone())
    }
}

#[test]
fn bounded_container_reads_reuse_bytes_without_bypassing_smaller_limits() {
    let mut total = 0;
    for path in [
        "samples/hwpx/korean-public-institutions/kmcc-meeting-results-2026.hwpx",
        "samples/hwp/korean-public-institutions/nifs-fisheries-climate-2024-script-free.hwp",
        "samples/hwp/korean-public-institutions/seoul-south-program-form-2026-script-free.hwp",
        "samples/hwp/korean-public-institutions/seoul-west-delegation-rules-2023-script-free.hwp",
    ] {
        let doc = parse_document(&fs::read(path).unwrap()).unwrap();
        let other = parse_document(&fs::read(path).unwrap()).unwrap();
        let mut lazy = 0;
        for (item, independent) in doc.bin_data_content.iter().zip(&other.bin_data_content) {
            if !matches!(item.data, BinDataBytes::Lazy { .. }) {
                continue;
            }
            let load = || item.data.load_limited_shared(MAX_BIN_DATA_BYTES).unwrap();
            let first = load();
            assert!(!first.is_empty());
            let mut owned = item.data.load_limited(MAX_BIN_DATA_BYTES).unwrap();
            assert_eq!(owned, first.as_ref());
            owned[0] ^= 1;
            assert!(item.data.load_limited_shared(first.len() - 1).is_none());
            let second = load();
            assert!(Arc::ptr_eq(&first, &second), "{path} id {}", item.id);
            assert_ne!(owned, second.as_ref());
            let separate = independent
                .data
                .load_limited_shared(MAX_BIN_DATA_BYTES)
                .unwrap();
            assert_eq!(first, separate);
            assert!(!Arc::ptr_eq(&first, &separate));
            lazy += 1;
        }
        assert!(lazy > 0, "{path}");
        total += lazy;
    }
    assert!(total >= 14);
}

fn document_with_font(stable: bool) -> (DocumentCore, Arc<CountingFont>) {
    let font = Arc::new(CountingFont {
        stable,
        bytes: fs::read("tests/fixtures/fonts/RHWPHostFixture-Regular.ttf").unwrap(),
        bounded: AtomicUsize::new(0),
        unbounded: AtomicUsize::new(0),
    });
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, "ABC 가나다").unwrap();
    let mut doc = core.document().clone();
    for face in doc.doc_info.font_faces.iter_mut().flatten() {
        face.name = "RHWP Host Fixture".into();
        face.is_embedded = true;
        face.resolved_bin_data_id = Some(1);
    }
    doc.doc_info.bin_data_list.push(BinData {
        data_type: BinDataType::Embedding,
        storage_id: 1,
        extension: Some("ttf".into()),
        ..Default::default()
    });
    doc.bin_data_content.push(BinDataContent {
        id: 1,
        extension: "ttf".into(),
        data: BinDataBytes::Lazy {
            resolver: font.clone(),
            key: "fixture".into(),
        },
    });
    core.set_document(doc);
    (core, font)
}

#[test]
fn font_program_is_shared_until_the_document_or_its_bytes_change() {
    let (mut core, font) = document_with_font(true);
    let first = core.render_page_svg_native(0).unwrap();
    assert!(first.contains("data:font/ttf;base64,"));
    let reads = font.bounded.load(Relaxed);
    assert_eq!(reads, 1);
    assert_eq!(core.render_page_svg_native(0).unwrap(), first);
    assert_eq!(font.bounded.load(Relaxed), reads);

    let snapshot = core.save_snapshot_native();
    let (replacement, other) = document_with_font(true);
    let before = other.bounded.load(Relaxed);
    core.set_document(replacement.document().clone());
    assert_eq!(core.render_page_svg_native(0).unwrap(), first);
    assert_eq!(other.bounded.load(Relaxed), before + 1);

    core.restore_snapshot_native(snapshot).unwrap();
    assert_eq!(core.render_page_svg_native(0).unwrap(), first);
    assert_eq!(font.bounded.load(Relaxed), reads + 1);
    core.document_mut().bin_data_content.clear();
    assert!(!core
        .render_page_svg_native(0)
        .unwrap()
        .contains("data:font/ttf;base64,"));
    assert_eq!(font.unbounded.load(Relaxed), 0);
}

#[test]
fn custom_resolvers_can_require_a_fresh_check_on_every_read() {
    let (core, font) = document_with_font(false);
    let first = core.render_page_svg_native(0).unwrap();
    let before = font.bounded.load(Relaxed);
    assert_eq!(core.render_page_svg_native(0).unwrap(), first);
    assert_eq!(font.bounded.load(Relaxed), before + 1);
}

#[test]
fn edited_image_and_body_survive_two_saves_in_each_container() {
    let png = include_bytes!("../../assets/logo/logo-16.png");
    for save in [
        DocumentCore::export_hwp_native,
        DocumentCore::export_hwpx_native,
    ] {
        let mut core = DocumentCore::new_empty();
        core.create_blank_document_native().unwrap();
        core.insert_text_native(0, 0, 0, "보존").unwrap();
        core.insert_picture_native(
            0,
            0,
            2,
            &[],
            png,
            1500,
            1500,
            16,
            16,
            "png",
            "그림",
            None,
            None,
        )
        .unwrap();
        for _ in 0..2 {
            assert!(core.render_page_svg_native(0).unwrap().contains("<image"));
            core = DocumentCore::from_bytes(&save(&core).unwrap()).unwrap();
            assert!(core.document().sections[0].paragraphs[0]
                .text
                .contains("보존"));
            assert!(core
                .document()
                .bin_data_content
                .iter()
                .any(|c| { c.data.load_limited(MAX_BIN_DATA_BYTES).as_deref() == Some(&png[..]) }));
        }
    }
}
