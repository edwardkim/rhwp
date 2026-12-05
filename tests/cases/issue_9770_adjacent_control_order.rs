//! 불연속·동률인 개체 사이에서도 한 단계 명령은 선택한 개체만 한 칸 옮긴다.

use rhwp::document_core::DocumentCore;
use serde_json::{json, Value};

fn sample(ranks: [i32; 3]) -> (DocumentCore, [usize; 3]) {
    sample_with_wrapping(ranks, ["InFrontOfText"; 3])
}

fn sample_with_wrapping(ranks: [i32; 3], wraps: [&str; 3]) -> (DocumentCore, [usize; 3]) {
    let mut doc = DocumentCore::new_empty();
    doc.create_blank_document_native().unwrap();
    doc.insert_text_native(0, 0, 0, "Sample").unwrap();
    let controls = [0, 1, 2].map(|offset| {
        let created = doc
            .create_shape_control_native(
                0,
                0,
                offset,
                3000,
                2800,
                0,
                0,
                false,
                wraps[offset],
                "rectangle",
                false,
                false,
                &[],
            )
            .unwrap();
        serde_json::from_str::<Value>(&created).unwrap()["controlIdx"]
            .as_u64()
            .unwrap() as usize
    });
    let pairs: Vec<_> = controls
        .iter()
        .zip(ranks)
        .map(|(&ci, z)| json!({"ppi": 0, "ci": ci, "z": z}))
        .collect();
    doc.apply_shape_z_order_pairs_native(0, &serde_json::to_string(&pairs).unwrap())
        .unwrap();
    (doc, controls)
}

fn visible_order(document: &DocumentCore) -> Vec<usize> {
    let layout = document.get_page_control_layout_native(0).unwrap();
    let page: Value = serde_json::from_str(&layout).unwrap();
    page["controls"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|control| control["type"] == "shape")
        .map(|control| control["controlIdx"].as_u64().unwrap() as usize)
        .collect()
}

#[test]
fn one_step_changes_visible_order_in_hwp_and_hwpx() {
    for ranks in [[2, 15, 90], [15, 2, 90], [5, 5, 9], [5, 8, 8], [1, 1, 1]] {
        let (source, controls) = sample(ranks);
        let mut expected = [0, 1, 2];
        expected.sort_by_key(|&index| (ranks[index], controls[index]));
        let [first, second, last] = expected.map(|index| controls[index]);
        for save in [
            DocumentCore::export_hwp_with_adapter_snapshot,
            DocumentCore::export_hwpx_native,
        ] {
            let mut doc = DocumentCore::from_bytes(&save(&source).unwrap()).unwrap();
            assert_eq!(visible_order(&doc), [first, second, last]);
            assert!(doc
                .set_control_z_order_at(0, first, "forward")
                .unwrap()
                .contains(r#""moved":true"#));
            assert_eq!(visible_order(&doc), [second, first, last]);
            let mut saved = DocumentCore::from_bytes(&save(&doc).unwrap()).unwrap();
            assert_eq!(visible_order(&saved), [second, first, last]);
            assert!(saved
                .set_control_z_order_at(0, first, "backward")
                .unwrap()
                .contains(r#""moved":true"#));
            assert_eq!(visible_order(&saved), [first, second, last]);
            let resaved = DocumentCore::from_bytes(&save(&saved).unwrap()).unwrap();
            assert_eq!(visible_order(&resaved), [first, second, last]);
        }
    }
}

#[test]
fn z_order_boundaries_keep_noop_bytes_and_allow_ties_at_signed_limits() {
    for rank in [i32::MIN, i32::MAX] {
        let (mut doc, [first, second, last]) = sample([rank; 3]);
        let before = doc.export_hwp_with_adapter_snapshot().unwrap();
        assert!(doc
            .set_control_z_order_at(0, first, "backward")
            .unwrap()
            .contains(r#""moved":false"#));
        assert!(doc
            .set_control_z_order_at(0, last, "forward")
            .unwrap()
            .contains(r#""moved":false"#));
        assert_eq!(doc.export_hwp_with_adapter_snapshot().unwrap(), before);
        doc.set_control_z_order_at(0, first, "forward").unwrap();
        assert_eq!(visible_order(&doc), [second, first, last]);
    }
}

#[test]
fn moving_to_either_end_changes_only_the_selected_tied_object() {
    for rank in [5, i32::MIN, i32::MAX] {
        let (mut doc, [first, middle, last]) = sample([rank; 3]);
        for (control, fill) in [first, middle, last]
            .into_iter()
            .zip([0x0011aa, 0x22bb00, 0xcc3300])
        {
            doc.set_shape_properties_native(
                0,
                0,
                control,
                &json!({
                    "fillType": "solid", "fillBgColor": fill,
                    "horzRelTo": "Paper", "horzAlign": "Left", "horzOffset": 3000,
                    "vertRelTo": "Paper", "vertAlign": "Top", "vertOffset": 3000,
                })
                .to_string(),
            )
            .unwrap();
        }
        for save in [
            DocumentCore::export_hwp_with_adapter_snapshot,
            DocumentCore::export_hwpx_native,
        ] {
            for (mode, selected, destination, expected) in [
                ("front", first, last, [middle, last, first]),
                ("back", last, first, [last, first, middle]),
            ] {
                let mut reopened = DocumentCore::from_bytes(&save(&doc).unwrap()).unwrap();
                let before = save(&reopened).unwrap();
                assert!(reopened
                    .set_control_z_order_at(0, destination, mode)
                    .unwrap()
                    .contains(r#""moved":false"#));
                assert_eq!(save(&reopened).unwrap(), before);
                assert!(reopened
                    .set_control_z_order_at(0, selected, mode)
                    .unwrap()
                    .contains(r#""moved":true"#));
                assert_eq!(visible_order(&reopened), expected);
                let saved = DocumentCore::from_bytes(&save(&reopened).unwrap()).unwrap();
                assert_eq!(visible_order(&saved), expected);
                let svg = saved
                    .render_page_svg_native(0)
                    .unwrap()
                    .to_ascii_lowercase();
                let colors = ["#aa1100", "#00bb22", "#0033cc"];
                let mut painted = [0, 1, 2];
                painted.sort_by_key(|&index| svg.find(colors[index]).unwrap());
                assert_eq!(painted.map(|index| [first, middle, last][index]), expected);
            }
        }
    }
}

#[test]
fn moving_within_a_plane_preserves_other_planes_in_hwp_and_hwpx() {
    let (mut source, [first, behind, last]) = sample_with_wrapping(
        [10, 20, 30],
        ["InFrontOfText", "BehindText", "InFrontOfText"],
    );
    for (control, color) in [first, behind, last]
        .into_iter()
        .zip([255, 0xff0000, 65280])
    {
        source
            .set_shape_properties_native(
                0,
                0,
                control,
                &json!({"fillType": "solid", "fillBgColor": color}).to_string(),
            )
            .unwrap();
    }
    for save in [
        DocumentCore::export_hwp_with_adapter_snapshot,
        DocumentCore::export_hwpx_native,
    ] {
        let original = save(&source).unwrap();
        for (mode, selected, boundary) in [
            ("forward", first, last),
            ("backward", last, first),
            ("front", first, last),
            ("back", last, first),
        ] {
            let mut doc = DocumentCore::from_bytes(&original).unwrap();
            let behind_props = doc.get_shape_properties_native(0, 0, behind).unwrap();
            let before = save(&doc).unwrap();
            for control in [behind, boundary] {
                assert!(doc
                    .set_control_z_order_at(0, control, mode)
                    .unwrap()
                    .contains(r#""moved":false"#));
            }
            assert_eq!(save(&doc).unwrap(), before);
            assert!(doc
                .set_control_z_order_at(0, selected, mode)
                .unwrap()
                .contains(r#""moved":true"#));
            let saved = DocumentCore::from_bytes(&save(&doc).unwrap()).unwrap();
            assert_eq!(
                saved.get_shape_properties_native(0, 0, behind).unwrap(),
                behind_props
            );
            let svg = saved
                .render_page_svg_native(0)
                .unwrap()
                .to_ascii_lowercase();
            let blue = svg.find("fill=\"#0000ff\"").unwrap();
            let green = svg.find("fill=\"#00ff00\"").unwrap();
            let red = svg.find("fill=\"#ff0000\"").unwrap();
            assert!(blue < green && green < red);
        }
    }
}
