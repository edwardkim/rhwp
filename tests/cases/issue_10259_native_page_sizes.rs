//! 관계형·고정형. 합성 문서의 구역별 화면 크기, 트리 작업량과 worker 예약 수명을 검사한다.
//! 주석 갱신 2026-12-13T11:14:03+09:00.
//! 실물 문서의 좌표를 고정하지 않으므로 한컴 PDF 대비 Native·fresh WASM raw 시각 측정은 비해당이다.
#![cfg(not(target_arch = "wasm32"))]

use std::time::Duration;

use rhwp::diagnostics::perf_counters::{
    thread_layer_tree_copies, thread_page_tree_builds, WorkCounters,
};
use rhwp::native_host::runtime::{
    NativeRuntime, NativeRuntimeCommand as Command, NativeRuntimeConfig, NativeRuntimeError,
    NativeRuntimeOutput as Output,
};
use rhwp::native_host::{NativeDocumentSession, NativeHostError, NativePageSize, MAX_PAGE_SIZES};
use rhwp::paint::RenderProfile;
use rhwp::DocumentCore;

#[test]
fn page_sizes_match_screen_across_sections_without_tree_work() {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    let mut document = core.document().clone();
    document.sections.push(document.sections[0].clone());
    document.sections.push(document.sections[0].clone());
    document.sections[1].section_def.page_def.landscape = true;
    document.sections[2].section_def.page_def.width += 7500;
    core.set_document(document);
    let session = NativeDocumentSession::from_core(core);
    assert_eq!(session.document().page_count(), 3);

    let before = WorkCounters::current();
    let pages = thread_page_tree_builds();
    let layers = thread_layer_tree_copies();
    let sizes = session.page_sizes(0, 3).unwrap();
    assert_eq!(sizes.len(), 3);
    assert_ne!(sizes[0], sizes[1]);
    assert_ne!(sizes[0], sizes[2]);
    assert_eq!(session.page_sizes(1, 2).unwrap().as_ref(), &sizes[1..]);
    for (index, size) in sizes.iter().enumerate() {
        assert_eq!(session.page_size(index as u32).unwrap(), *size);
    }
    for (first, count) in [(0, 0), (0, MAX_PAGE_SIZES + 1), (u32::MAX, 1), (2, 2)] {
        assert!(matches!(
            session.page_sizes(first, count),
            Err(NativeHostError::InvalidArgument(_))
        ));
    }
    assert_eq!(
        WorkCounters::current().since(before),
        WorkCounters::default()
    );
    assert_eq!(thread_page_tree_builds(), pages);
    assert_eq!(thread_layer_tree_copies(), layers);

    for (index, size) in sizes.iter().enumerate() {
        let tree = session
            .document()
            .build_page_layer_tree_shared_with_profile(index as u32, RenderProfile::Screen)
            .unwrap();
        assert_eq!(
            (size.width, size.height),
            (tree.page_width, tree.page_height)
        );
    }
}

#[cfg(feature = "native-skia")]
#[test]
fn warm_page_render_shares_the_cached_layer_tree() {
    let session = NativeDocumentSession::new_blank().unwrap();
    let cold = session.render_page(0, 0.25).unwrap();
    let before = WorkCounters::current();
    let layers = thread_layer_tree_copies();
    let warm = session.render_page(0, 0.25).unwrap();
    assert_eq!(warm.pixels, cold.pixels);
    assert_eq!(WorkCounters::current().since(before).layer_tree_builds, 0);
    assert_eq!(thread_layer_tree_copies(), layers);
}

#[test]
fn worker_charges_each_size_until_the_completion_is_received() {
    let mut runtime = NativeRuntime::spawn(NativeRuntimeConfig {
        max_outstanding: 2,
        max_pending_bytes: std::mem::size_of::<NativePageSize>(),
    })
    .unwrap();
    let receive = |runtime: &mut NativeRuntime| {
        runtime
            .recv_timeout(Duration::from_secs(30))
            .unwrap()
            .expect("worker completion")
    };
    runtime.try_submit(Command::New { replace: None }).unwrap();
    let Output::Info(info) = receive(&mut runtime).result.unwrap() else {
        panic!("expected document info");
    };
    let target = info.target();
    let query = |first_page, page_count| Command::PageSizes {
        target,
        first_page,
        page_count,
    };
    for (first, count) in [(0, 0), (0, MAX_PAGE_SIZES + 1), (u32::MAX, 1)] {
        assert_eq!(
            runtime.try_submit(query(first, count)).unwrap_err().error,
            NativeRuntimeError::InvalidArgument
        );
    }
    assert_eq!(
        runtime.try_submit(query(0, 2)).unwrap_err().error,
        NativeRuntimeError::ByteCapacity
    );
    let id = runtime.try_submit(query(0, 1)).unwrap();
    assert_eq!(
        runtime.try_submit(query(0, 1)).unwrap_err().error,
        NativeRuntimeError::ByteCapacity
    );
    let completion = receive(&mut runtime);
    assert_eq!(completion.request_id, id);
    let Output::PageSizes {
        target: actual,
        first_page,
        sizes,
    } = completion.result.unwrap()
    else {
        panic!("expected page sizes");
    };
    assert_eq!(actual, target);
    assert_eq!(first_page, 0);
    assert_eq!(sizes.len(), 1);
    runtime.try_submit(query(1, 1)).unwrap();
    assert_eq!(
        receive(&mut runtime).result.unwrap_err().code,
        "invalidArgument"
    );
}
