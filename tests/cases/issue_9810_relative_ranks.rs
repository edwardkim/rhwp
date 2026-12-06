//! 32비트 경계의 도형 상대 이동과 저장·실행 취소를 검증한다.
use rhwp::document_core::DocumentCore;
use serde_json::{json, Value};

fn add_shape(doc: &mut DocumentCore, position: usize, kind: &str) -> usize {
    let shape: Value = serde_json::from_str(
        &doc.create_shape_control_native(
            0,
            0,
            position,
            2000,
            1600,
            0,
            0,
            false,
            "Square",
            kind,
            false,
            false,
            &[],
        )
        .unwrap(),
    )
    .unwrap();
    shape["controlIdx"].as_u64().unwrap() as usize
}

#[test]
fn relative_ranks_move_in_the_requested_direction_at_both_integer_limits() {
    for (operation, before, target) in [
        ("front", [0, i32::MAX], 0),
        ("back", [i32::MIN, 0], 1),
        ("forward", [i32::MAX, i32::MAX], 0),
        ("backward", [i32::MIN, i32::MIN], 1),
    ] {
        let mut source = DocumentCore::new_empty();
        source.create_blank_document_native().unwrap();
        source.insert_text_native(0, 0, 0, "Shapes").unwrap();
        let ids = [
            add_shape(&mut source, 0, "rectangle"),
            add_shape(&mut source, 1, "ellipse"),
        ];
        let ranks = |doc: &DocumentCore| {
            ids.map(|id| {
                let shape: Value =
                    serde_json::from_str(&doc.get_shape_properties_native(0, 0, id).unwrap())
                        .unwrap();
                shape["zOrder"].as_i64().unwrap() as i32
            })
        };
        let pairs = ids
            .iter()
            .zip(before)
            .map(|(ci, z)| json!({"ppi":0,"ci":ci,"z":z}))
            .collect::<Vec<_>>();
        source
            .apply_shape_z_order_pairs_native(0, &json!(pairs).to_string())
            .unwrap();
        for save in [
            DocumentCore::export_hwp_native,
            DocumentCore::export_hwpx_native,
        ] {
            let mut doc = DocumentCore::from_bytes(&save(&source).unwrap()).unwrap();
            assert_eq!(ranks(&doc), before);
            let response: Value = serde_json::from_str(
                &doc.change_shape_z_order_native(0, 0, ids[target], operation)
                    .unwrap(),
            )
            .unwrap();
            let after = ranks(&doc);
            assert!(after[0] > after[1], "{operation} {before:?} -> {after:?}");
            assert_eq!(
                ranks(&DocumentCore::from_bytes(&save(&doc).unwrap()).unwrap()),
                after
            );
            for (key, expected) in [("before", before), ("after", after)] {
                let pairs = response["moves"].as_array().unwrap().iter().map(|movement| {
                    json!({"ppi":movement["ppi"],"ci":movement["ci"],"z":movement[key]})
                }).collect::<Vec<_>>();
                doc.apply_shape_z_order_pairs_native(0, &json!(pairs).to_string())
                    .unwrap();
                assert_eq!(ranks(&doc), expected, "{operation} {key}");
            }
        }
    }
}

#[test]
fn a_single_step_in_a_boundary_tie_preserves_every_other_relative_position() {
    for (before, selected, operation, expected_order) in [
        (
            [5, i32::MAX, i32::MAX, i32::MAX],
            1,
            "forward",
            [0, 2, 1, 3],
        ),
        (
            [i32::MIN, i32::MIN, i32::MIN, 5],
            2,
            "backward",
            [0, 2, 1, 3],
        ),
    ] {
        let mut source = DocumentCore::new_empty();
        source.create_blank_document_native().unwrap();
        source.insert_text_native(0, 0, 0, "Four shapes").unwrap();
        let ids = std::array::from_fn::<_, 4, _>(|i| add_shape(&mut source, i, "rectangle"));
        let pairs = ids
            .iter()
            .zip(before)
            .map(|(ci, z)| json!({"ppi":0,"ci":ci,"z":z}))
            .collect::<Vec<_>>();
        source
            .apply_shape_z_order_pairs_native(0, &json!(pairs).to_string())
            .unwrap();
        source
            .change_shape_z_order_native(0, 0, ids[selected], operation)
            .unwrap();
        let ranks = ids.map(|id| {
            let shape: Value =
                serde_json::from_str(&source.get_shape_properties_native(0, 0, id).unwrap())
                    .unwrap();
            shape["zOrder"].as_i64().unwrap() as i32
        });
        let mut actual_order = [0, 1, 2, 3];
        actual_order.sort_by_key(|&index| (ranks[index], ids[index]));
        assert_eq!(actual_order, expected_order);
        let isolated = if operation == "forward" { 0 } else { 3 };
        assert_eq!(ranks[isolated], before[isolated]);
    }
}
