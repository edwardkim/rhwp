//! Page ownership and render contracts for local body text editing.

use rhwp::model::paragraph::{ColumnBreakType, LineSeg};
use rhwp::paint::RenderProfile;
use rhwp::renderer::render_tree::RenderNodeType;
use rhwp::DocumentCore;
use serde_json::Value;

fn three_page_body() -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    let paragraphs = [
        "첫째 쪽",
        "가나다라",
        "둘째 쪽",
        "마바사아",
        "셋째 쪽",
        "자차카타",
    ];
    for (index, paragraph) in paragraphs.iter().enumerate() {
        if index > 0 {
            let previous_end = paragraphs[index - 1].chars().count();
            if index % 2 == 0 {
                core.insert_page_break_native(0, index - 1, previous_end)
                    .unwrap();
            } else {
                core.split_paragraph_native(0, index - 1, previous_end, None)
                    .unwrap();
            }
        }
        core.insert_text_native(0, index, 0, paragraph).unwrap();
    }
    assert_eq!(core.page_count(), 3);
    core
}

fn edit(
    core: &mut DocumentCore,
    paragraph: usize,
    offset: usize,
    count: usize,
    text: &str,
) -> Value {
    let result = core
        .replace_body_text_local_native(0, paragraph, offset, count, text)
        .unwrap();
    let result: Value = serde_json::from_str(&result).unwrap();
    assert_eq!(result["ok"], true);
    assert_eq!(result["charOffset"], offset + text.chars().count());
    result
}

fn assert_page_local(result: &Value, page: u32) {
    assert_eq!(result["affectedPageIndex"], page);
    assert_eq!(result["documentPaginationPending"], false);
    assert_eq!(result["flowChanged"], false);
}

fn assert_no_page_hint(result: &Value) {
    assert!(result.get("affectedPageIndex").is_none(), "{result}");
}

fn paragraph_text(core: &DocumentCore, index: usize) -> &str {
    &core.document().sections[0].paragraphs[index].text
}

fn text_layouts(core: &DocumentCore) -> Vec<String> {
    (0..core.page_count())
        .map(|page| core.get_page_text_layout_native(page).unwrap())
        .collect()
}

#[test]
fn successive_local_edits_report_their_own_pages() {
    let mut core = three_page_body();
    let original = text_layouts(&core);
    let mut items = core.dump_page_items_json(None);
    assert_page_local(&edit(&mut core, 3, 2, 0, "한"), 1);
    assert_page_local(&edit(&mut core, 5, 2, 0, "글"), 2);
    assert_page_local(&edit(&mut core, 3, 3, 0, "글"), 1);

    assert_eq!(paragraph_text(&core, 3), "마바한글사아");
    assert_eq!(paragraph_text(&core, 5), "자차글카타");
    items[1]["columns"][0]["items"][1]["textPreview"] = "마바한글사아".into();
    items[2]["columns"][0]["items"][1]["textPreview"] = "자차글카타".into();
    assert_eq!(core.dump_page_items_json(None), items);
    let edited = text_layouts(&core);
    assert_eq!(edited[0], original[0]);
    assert_ne!(edited[1], original[1]);
    assert_ne!(edited[2], original[2]);
}

#[test]
fn equal_height_replacement_and_deletion_keep_the_middle_page() {
    let mut core = three_page_body();
    assert_page_local(&edit(&mut core, 3, 1, 2, "한글"), 1);
    assert_eq!(paragraph_text(&core, 3), "마한글아");
    assert_page_local(&edit(&mut core, 3, 2, 1, ""), 1);
    assert_eq!(paragraph_text(&core, 3), "마한아");
    assert_eq!(core.page_count(), 3);
}

#[test]
fn batch_defers_the_page_decision_until_all_edits_are_applied() {
    let mut core = three_page_body();
    let mut eager = three_page_body();
    core.begin_batch_native().unwrap();
    for (paragraph, text) in [(3, "한"), (5, "글")] {
        let result = edit(&mut core, paragraph, 2, 0, text);
        assert_no_page_hint(&result);
        assert_eq!(result["documentPaginationPending"], true);
        eager.insert_text_native(0, paragraph, 2, text).unwrap();
    }
    core.end_batch_native().unwrap();
    assert_eq!(
        core.dump_page_items_json(None),
        eager.dump_page_items_json(None)
    );
    assert_eq!(text_layouts(&core), text_layouts(&eager));
    assert_page_local(&edit(&mut core, 3, 3, 0, "글"), 1);
}

#[test]
fn empty_replacement_does_not_report_page_damage_or_create_text_events() {
    let mut core = three_page_body();
    let events = core.serialize_event_log();
    let original = text_layouts(&core);
    let result = edit(&mut core, 3, 2, 0, "");
    assert_no_page_hint(&result);
    assert_eq!(result["flowChanged"], false);
    assert_eq!(core.serialize_event_log(), events);
    core.repaginate_if_needed();
    assert_eq!(text_layouts(&core), original);
}

#[test]
fn an_authored_page_opening_row_stays_on_the_full_pagination_path() {
    let mut core = three_page_body();
    let mut document = core.document().clone();
    // Move a plain text paragraph to the physical page opening without
    // giving it an explicit break or an inline section control.
    let paragraphs = &mut document.sections[0].paragraphs;
    paragraphs.remove(0);
    let first = &mut paragraphs[0];
    assert_eq!(first.column_type, ColumnBreakType::None);
    assert!(first.controls.is_empty());
    assert_eq!(first.line_segs.len(), 1);
    first.line_segs[0].tag &= !LineSeg::TAG_IMPLEMENTATION_PROPERTY;
    first.layout_space_metrics.clear();
    core.set_document(document);

    let result = edit(&mut core, 0, 2, 0, "한");
    assert_no_page_hint(&result);
    core.repaginate_if_needed();
    assert_eq!(paragraph_text(&core, 0), "가나한다라");
    assert_eq!(core.page_count(), 3);
}

#[test]
fn a_shifted_source_origin_uses_the_normalization_path() {
    let mut core = three_page_body();
    let mut document = core.document().clone();
    let target = &mut document.sections[0].paragraphs[3];
    assert_eq!(target.line_segs.len(), 1);
    let original_y = target.line_segs[0].vertical_pos + 120;
    target.layout_stored_first_origin = Some(original_y);
    core.set_document(document);
    assert_eq!(
        core.document().sections[0].paragraphs[3].layout_stored_first_origin,
        Some(original_y)
    );

    let result = edit(&mut core, 3, 2, 0, "한");
    assert_no_page_hint(&result);
    core.repaginate_if_needed();
    assert_eq!(paragraph_text(&core, 3), "마바한사아");
    assert_eq!(core.page_count(), 3);
}

#[test]
fn the_control_fallback_preserves_the_bookmark() {
    let mut core = three_page_body();
    core.add_bookmark_native(0, 3, 3, "본문 위치").unwrap();
    core.repaginate_if_needed();
    let result = edit(&mut core, 3, 2, 0, "한");
    assert_no_page_hint(&result);
    core.repaginate_if_needed();

    let bookmarks: Value = serde_json::from_str(&core.get_bookmarks_native().unwrap()).unwrap();
    assert_eq!(bookmarks.as_array().unwrap().len(), 1);
    assert_eq!(bookmarks[0]["name"], "본문 위치");
    assert_eq!(bookmarks[0]["para"], 3);
    assert_eq!(bookmarks[0]["charPos"], 4);
    assert_eq!(paragraph_text(&core, 3), "마바한사아");
}

#[test]
fn warm_print_and_screen_output_match_a_full_batch_pass() {
    let mut local = three_page_body();
    let mut batched = three_page_body();
    let profiles = [RenderProfile::Screen, RenderProfile::Print];
    for profile in profiles {
        for page in 0..local.page_count() {
            local
                .render_page_svg_layer_with_profile_native(page, profile)
                .unwrap();
        }
    }
    assert_page_local(&edit(&mut local, 3, 2, 0, "한"), 1);
    batched.begin_batch_native().unwrap();
    assert_no_page_hint(&edit(&mut batched, 3, 2, 0, "한"));
    batched.end_batch_native().unwrap();

    assert_eq!(local.page_count(), batched.page_count());
    for profile in profiles {
        for page in 0..local.page_count() {
            assert_eq!(
                local
                    .render_page_svg_layer_with_profile_native(page, profile)
                    .unwrap(),
                batched
                    .render_page_svg_layer_with_profile_native(page, profile)
                    .unwrap(),
                "page {page} in {profile:?}",
            );
        }
    }
}

// 2026-12-09 관계형 검사. 10쪽 raw 실루엣 Native 99.96% (76f7a6713d).
// 한컴 2024 Print와 글자 전진의 대조 근거는 pr10094/cause.md에 있다.
#[test]
fn poppy_heading_keeps_the_following_hangul_at_the_print_advance() {
    let mut core = DocumentCore::from_bytes(include_bytes!(
        "../../pdf/middle-text-insertion/2024work-middle-edited.hwpx"
    ))
    .unwrap();
    core.set_hangul2024_compat(true);
    let page = core.build_page_render_tree(9).unwrap();
    let mut pending = vec![&page.root];
    while let Some(node) = pending.pop() {
        for pair in node.children.windows(2) {
            let (latin, following) = (&pair[0], &pair[1]);
            let (RenderNodeType::TextRun(run), RenderNodeType::TextRun(next)) =
                (&latin.node_type, &following.node_type)
            else {
                continue;
            };
            if run.text != "KOSIS) " || next.text != "서비스 확대" {
                continue;
            }
            assert_eq!(run.para_index, next.para_index);
            // 한컴 2024 Print의 F8 /Widths와 TJ에서 산출한 영문 3.224em + 빈칸 0.5em.
            // 절대 좌표 없이 영문 시작에서 같은 문단의 후속 한글까지 전진을 확인한다.
            let advance = (following.bbox.x - latin.bbox.x) / run.style.font_size;
            assert!((advance - 3.724).abs() < 0.004, "{advance}em");
            return;
        }
        pending.extend(&node.children);
    }
    panic!("10쪽 통계포털 제목의 영문과 후속 한글 누락");
}
