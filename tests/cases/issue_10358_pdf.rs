//! 관계형. 합성 33쪽 문서의 범위·완료 진행률과 타일 수신, 바이트 한도를 확인한다.
#![cfg(not(target_arch = "wasm32"))]
use rhwp::native_host::runtime::{
    NativeRuntime, NativeRuntimeCommand as Cmd, NativeRuntimeCompletion, NativeRuntimeError,
    NativeRuntimeOutput as Out, NativeRuntimeTarget,
};
use std::time::Duration;

fn next(runtime: &mut NativeRuntime) -> NativeRuntimeCompletion {
    runtime
        .recv_timeout(Duration::from_secs(60))
        .unwrap()
        .expect("worker completion")
}
fn pdf(target: NativeRuntimeTarget, pages: u32, max_output_bytes: usize) -> Cmd {
    Cmd::ExportPdfBackground {
        target,
        font_generation: 0,
        first_page: 0,
        page_count: pages,
        max_output_bytes,
        tagged: false,
    }
}
#[test]
fn invalid_background_ranges_and_budgets_do_not_consume_a_slot() {
    let mut runtime = NativeRuntime::spawn(Default::default()).unwrap();
    runtime.try_submit(Cmd::New { replace: None }).unwrap();
    let Out::Info(info) = next(&mut runtime).result.unwrap() else {
        panic!()
    };
    for (pages, limit) in [(0, 1), (1, 0), (1, (32 << 20) + 1)] {
        assert!(matches!(
            runtime
                .try_submit(pdf(info.target(), pages, limit))
                .unwrap_err()
                .error,
            NativeRuntimeError::InvalidArgument
        ));
    }
    runtime.try_submit(pdf(info.target(), 1, 1)).unwrap();
    assert_eq!(
        next(&mut runtime).result.unwrap_err().code,
        if cfg!(feature = "native-skia") {
            "limitExceeded"
        } else {
            "featureDisabled"
        }
    );
}

#[cfg(feature = "native-skia")]
#[test]
fn export_over_32_pages_with_a_separate_tile_completion() {
    use rhwp::native_host::runtime::NativeRuntimeRegion;
    use rhwp::DocumentCore;
    let mut source = DocumentCore::new_empty();
    source.create_blank_document_native().unwrap();
    for n in 0..33 {
        if n != 0 {
            source.insert_page_break_native(0, n - 1, 1).unwrap();
        }
        source.insert_text_native(0, n, 0, "x").unwrap();
    }
    let mut runtime = NativeRuntime::spawn(Default::default()).unwrap();
    runtime
        .try_submit(Cmd::Open {
            replace: None,
            bytes: source.export_hwpx_native().unwrap(),
            password: None,
            pdf_layout: None,
        })
        .unwrap();
    let Out::Info(info) = next(&mut runtime).result.unwrap() else {
        panic!()
    };
    assert_eq!(info.page_count, 33);
    let target = info.target();
    let export = runtime.try_submit(pdf(target, 33, 8 << 20)).unwrap();
    let progress = runtime.export_progress(export).unwrap();
    assert!(progress.is_pdf());
    let tile = runtime
        .try_submit(Cmd::RenderTiledRegion {
            target,
            font_generation: 0,
            page: 0,
            region: NativeRuntimeRegion {
                x: 0.,
                y: 0.,
                width: 16.,
                height: 16.,
            },
            scale: 1.,
        })
        .unwrap();
    for _ in 0..2 {
        let receipt = next(&mut runtime);
        if receipt.request_id == tile {
            assert!(matches!(receipt.result.unwrap(), Out::Frame { .. }));
        } else {
            assert_eq!(receipt.request_id, export);
            let Out::ExportedPdf {
                page_count, bytes, ..
            } = receipt.result.unwrap()
            else {
                panic!()
            };
            assert_eq!(page_count, 33);
            assert!(bytes.starts_with(b"%PDF-"));
            assert!(bytes.windows(5).any(|part| part == b"%%EOF"));
            #[cfg(feature = "pdf-import")]
            {
                let document = pdf_oxide::PdfDocument::from_bytes_with_limits(
                    bytes.into_vec(),
                    Default::default(),
                )
                .unwrap();
                assert_eq!(document.page_count().unwrap(), 33);
            }
        }
    }
    assert_eq!(progress.units(), Some((33, 33)));
}
