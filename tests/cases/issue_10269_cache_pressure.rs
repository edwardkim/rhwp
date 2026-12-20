//! 관계형. 같은 세션에서 명시적인 캐시 회수가 문서와 이전 스냅샷을 바꾸지 않는지 검사한다.
//! 주석 갱신 2026-12-13. 합성 입력의 캐시 보유 여부를 확인하므로 실물 인쇄본 비교는 비해당이다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::native_host::{runtime::NativeRuntimeCommand, NativeDocumentSession};
use rhwp::paint::RenderProfile;
use std::sync::Arc;

#[test]
fn clear_releases_cached_trees_but_preserves_live_snapshot_and_identity() {
    let session = NativeDocumentSession::new_blank().unwrap();
    let before = session.render_snapshot(0, RenderProfile::Screen).unwrap();
    let page = session.document();
    let tree = || {
        page.build_page_layer_tree_shared_with_profile(0, RenderProfile::Screen)
            .unwrap()
    };
    assert!(Arc::ptr_eq(before.tree(), &tree()));
    let revision = session.revision();
    let fonts = session.font_generation();
    session.clear_caches();
    assert!(session.is_frame_current(revision, fonts));
    let rebuilt = tree();
    assert!(!Arc::ptr_eq(before.tree(), &rebuilt));
    let weak = Arc::downgrade(&rebuilt);
    drop(rebuilt);
    assert!(weak.upgrade().is_some());
    session.clear_caches();
    assert!(weak.upgrade().is_none());
    assert_eq!(before.tree().page_width, tree().page_width);
}

#[test]
fn clear_caches_worker_command_requires_a_target() {
    let decode = |json| serde_json::from_str::<NativeRuntimeCommand>(json).is_ok();
    assert!(!decode(r#"{"op":"clearCaches"}"#));
    assert!(!decode(
        r#"{"op":"clearCaches","target":{"documentId":1,"revision":0},"extra":true}"#
    ));
    assert!(decode(
        r#"{"op":"clearCaches","target":{"documentId":1,"revision":0}}"#
    ));
}
