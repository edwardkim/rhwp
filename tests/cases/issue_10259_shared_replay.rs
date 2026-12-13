//! 관계형·고정형. #10259 읽기 전용 출력 소비자가 캐시된 레이어 트리를 다시 복제하지 않는지 검사한다.
//! 주석 갱신 2026-12-13T11:22:11+09:00.
//! 합성 빈 문서에서 작업량과 같은 요청의 결과를 비교하므로 인쇄본 위치 판정은 없다.
use rhwp::diagnostics::perf_counters::{thread_layer_tree_copies, WorkCounters};
use rhwp::paint::RenderProfile;
use rhwp::DocumentCore;

#[test]
fn owned_api_is_independent_but_output_consumers_share_both_profiles() {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    for profile in [RenderProfile::Screen, RenderProfile::Print] {
        let shared = core
            .build_page_layer_tree_shared_with_profile(0, profile)
            .unwrap();
        let before = thread_layer_tree_copies();
        let mut owned = core.build_page_layer_tree_with_profile(0, profile).unwrap();
        assert_eq!(thread_layer_tree_copies() - before, 1);
        owned.page_width = -1.0;
        assert!(shared.page_width > 0.0);
        assert_ne!(owned.page_width, shared.page_width);
        let copies = thread_layer_tree_copies();
        let work = WorkCounters::current();
        let json = core
            .get_page_layer_tree_with_profile_native(0, profile)
            .unwrap();
        assert!(!json.is_empty());
        let svg = core
            .render_page_svg_layer_with_profile_native(0, profile)
            .unwrap();
        assert!(svg.contains("<svg"));
        assert_eq!(
            core.render_page_svg_layer_with_profile_native(0, profile)
                .unwrap(),
            svg
        );
        assert!(core.page_hyperlinks_native(0, profile).unwrap().is_empty());
        core.get_canvaskit_replay_plan_with_profile_native(0, "default", profile)
            .unwrap();
        core.get_canvaskit_document_preflight_native("default", profile)
            .unwrap();
        if profile == RenderProfile::Screen {
            core.render_page_canvas_native(0).unwrap();
        }
        let delta = WorkCounters::current().since(work);
        assert_eq!(delta.page_tree_copies, 0);
        assert_eq!(delta.layer_tree_builds, 0);
        assert_eq!(thread_layer_tree_copies(), copies);
    }
}
