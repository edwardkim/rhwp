//! 관계형. #10269 합성 문서에서 쪽별 세대와 공유 트리의 보존 범위를 확인한다.
//! 주석 갱신 2026-12-13 19:13 KST.
//! 같은 편집 상태에서 캐시를 비우기 전후의 JSON을 비교한다. 인쇄본 좌표 판정은 없다.

use rhwp::paint::RenderProfile;
use rhwp::DocumentCore;
use std::sync::Arc;

mod pages {
    include!("../support/raster_page_core.rs");
}

fn generations(core: &DocumentCore) -> [u64; 3] {
    [0, 1, 2].map(|page| core.page_generation(page))
}

fn page_outputs(core: &DocumentCore, profile: RenderProfile) -> [String; 3] {
    [0, 1, 2].map(|page| {
        core.get_page_layer_tree_with_profile_native(page, profile)
            .unwrap()
    })
}

#[test]
fn releasing_render_storage_preserves_content_and_page_generations() {
    let core = pages::core(3, "ABC");
    let profile = RenderProfile::Screen;
    let original = page_outputs(&core, profile);
    let before = generations(&core);
    let first = core
        .build_page_layer_tree_shared_with_profile(0, profile)
        .unwrap();
    let second = core
        .build_page_layer_tree_shared_with_profile(1, profile)
        .unwrap();
    core.release_page_cache(0);
    let recreated = core
        .build_page_layer_tree_shared_with_profile(0, profile)
        .unwrap();
    assert!(!Arc::ptr_eq(&first, &recreated));
    assert!(Arc::ptr_eq(
        &second,
        &core
            .build_page_layer_tree_shared_with_profile(1, profile)
            .unwrap()
    ));
    core.set_render_cache_limit(1);
    let first = core
        .build_page_layer_tree_shared_with_profile(0, profile)
        .unwrap();
    core.build_page_layer_tree_shared_with_profile(1, profile)
        .unwrap();
    assert!(!Arc::ptr_eq(
        &first,
        &core
            .build_page_layer_tree_shared_with_profile(0, profile)
            .unwrap()
    ));
    core.clear_render_caches();
    assert_eq!(page_outputs(&core, profile), original);
    assert_eq!(generations(&core), before);
}

#[test]
fn local_edit_keeps_sibling_screen_trees_but_rechecks_print_history() {
    let mut core = pages::core(3, "ABC");
    let before = generations(&core);
    let profiles = [
        RenderProfile::Screen,
        RenderProfile::FastPreview,
        RenderProfile::HighQuality,
        RenderProfile::Print,
    ];
    let trees = profiles.map(|profile| {
        [0, 1, 2].map(|page| {
            core.build_page_layer_tree_shared_with_profile(page, profile)
                .unwrap()
        })
    });
    let original = profiles.map(|profile| page_outputs(&core, profile));
    core.replace_body_text_local_native(0, 3, 1, 0, "Z")
        .unwrap();
    let after = generations(&core);
    assert_eq!(after[0], before[0]);
    assert!(after[1] > before[1]);
    assert_eq!(after[2], before[2]);
    for (profile, old) in profiles.into_iter().zip(trees) {
        for (page, tree) in old.iter().enumerate() {
            let now = core
                .build_page_layer_tree_shared_with_profile(page as u32, profile)
                .unwrap();
            let reused = page == 0 || (page == 2 && profile != RenderProfile::Print);
            assert_eq!(Arc::ptr_eq(tree, &now), reused, "{profile:?} page {page}");
        }
    }
    let warm = profiles.map(|profile| page_outputs(&core, profile));
    for (old, new) in original.iter().zip(&warm) {
        assert_eq!(old[0], new[0]);
        assert_ne!(old[1], new[1]);
        assert_eq!(old[2], new[2]);
    }
    core.clear_render_caches();
    assert_eq!(generations(&core), after);
    assert_eq!(profiles.map(|profile| page_outputs(&core, profile)), warm);
}

#[test]
fn known_earlier_fill_keeps_a_later_print_without_transparent_images() {
    let mut core = pages::core(3, "ABC");
    core.apply_char_format_native(0, 0, 0, 1, r##"{"shadeColor":"#ffff00"}"##)
        .unwrap();
    let later = core
        .build_page_layer_tree_shared_with_profile(2, RenderProfile::Print)
        .unwrap();
    core.toggle_hide_header_footer_native(1, true).unwrap();
    let same = core
        .build_page_layer_tree_shared_with_profile(2, RenderProfile::Print)
        .unwrap();
    assert!(Arc::ptr_eq(&later, &same));
}

#[test]
fn hiding_one_header_is_local_but_repagination_and_reload_retire_prior_keys() {
    let mut core = pages::core(3, "ABC");
    let bytes = core.export_hwp_native().unwrap();
    let before = generations(&core);
    core.toggle_hide_header_footer_native(0, true).unwrap();
    let hidden = generations(&core);
    assert!(hidden[0] > before[0]);
    assert_eq!(&hidden[1..], &before[1..]);
    core.insert_page_break_native(0, 1, 1).unwrap();
    assert!(core.page_count() > 3);
    let moved = generations(&core);
    assert!(moved.into_iter().zip(hidden).all(|(new, old)| new > old));
    assert!(core.load_bytes(b"invalid document", None).is_err());
    assert_eq!(generations(&core), moved);
    core.load_bytes(&bytes, None).unwrap();
    let loaded = generations(&core);
    assert!(loaded.into_iter().zip(moved).all(|(new, old)| new > old));
    core.load_bytes(&bytes, None).unwrap();
    assert!(generations(&core)
        .into_iter()
        .zip(loaded)
        .all(|(new, old)| new > old));
}

#[test]
fn shared_headers_footers_and_page_numbers_refresh_all_affected_pages() {
    let mut core = pages::core(3, "ABC");
    for is_header in [true, false] {
        core.create_header_footer_native(0, is_header, 0).unwrap();
        let before = generations(&core);
        let old = page_outputs(&core, RenderProfile::Screen);
        core.insert_text_in_header_footer_native(0, is_header, 0, 0, 0, "XYZ")
            .unwrap();
        assert!(generations(&core)
            .into_iter()
            .zip(before)
            .all(|(a, b)| a > b));
        let edited = page_outputs(&core, RenderProfile::Screen);
        assert!(old.iter().zip(&edited).all(|(a, b)| a != b));
        core.clear_render_caches();
        assert_eq!(edited, page_outputs(&core, RenderProfile::Screen));
    }
    let before = generations(&core);
    let old = page_outputs(&core, RenderProfile::Print);
    core.set_page_number_position_native(0, 5, 1, true).unwrap();
    assert!(generations(&core)
        .into_iter()
        .zip(before)
        .all(|(a, b)| a > b));
    let numbered = page_outputs(&core, RenderProfile::Print);
    assert_ne!(old, numbered);
    core.clear_render_caches();
    assert_eq!(numbered, page_outputs(&core, RenderProfile::Print));
}

#[test]
fn repeat_title_needs_invalidation_even_when_only_one_page_is_cached() {
    use rhwp::document_core::TableCreationOptions;
    let mut doc = DocumentCore::new_empty();
    doc.create_blank_document_native().unwrap();
    let table: serde_json::Value = serde_json::from_str(
        &doc.create_table_with_options_native(
            0,
            0,
            0,
            80,
            1,
            &TableCreationOptions {
                repeat_header: Some(true),
                ..Default::default()
            },
        )
        .unwrap(),
    )
    .unwrap();
    let para = table["paraIdx"].as_u64().unwrap() as usize;
    let ctrl = table["controlIdx"].as_u64().unwrap() as usize;
    doc.insert_text_in_cell_native(0, para, ctrl, 0, 0, 0, "A")
        .unwrap();
    assert!(doc.page_count() >= 2);
    let second = doc.render_page_svg_native(1).unwrap();
    assert!(second.contains(">A</text>"));
    // Keep only the first fragment in the tree cache. The second can have an independent tile.
    doc.clear_render_caches();
    doc.render_page_svg_native(0).unwrap();
    let generation = doc.page_generation(1);
    let edit = doc
        .insert_text_in_cell_native_deferred_pagination(0, para, ctrl, 0, 0, 1, "V")
        .unwrap();
    let result: serde_json::Value = serde_json::from_str(&edit).unwrap();
    assert_ne!(result["focusedPageTreePatched"], true, "{edit}");
    assert_ne!(generation, doc.page_generation(1));
    assert_ne!(second, doc.render_page_svg_native(1).unwrap());
}
