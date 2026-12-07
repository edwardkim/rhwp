use rhwp::wasm_api::HwpDocument;

fn control_index(json: &str, key: &str) -> usize {
    serde_json::from_str::<serde_json::Value>(json).unwrap()[key]
        .as_u64()
        .unwrap() as usize
}

#[test]
fn picture_lock_survives_hwp_and_hwpx_with_exact_cell_address() {
    let png = [
        0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44,
        0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x04, 0x00, 0x00, 0x00, 0xb5,
        0x1c, 0x0c, 0x02, 0x00, 0x00, 0x00, 0x0b, 0x49, 0x44, 0x41, 0x54, 0x78, 0xda, 0x63, 0xfc,
        0xff, 0x1f, 0x00, 0x03, 0x03, 0x02, 0x00, 0xef, 0x9a, 0x4b, 0x57, 0x00, 0x00, 0x00, 0x00,
        0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
    ];
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document().expect("blank document");
    let body = doc
        .insert_picture_native(
            0,
            0,
            0,
            &[],
            &png,
            2500,
            1800,
            1,
            1,
            "png",
            "body",
            None,
            None,
        )
        .expect("body picture");
    let body_control = control_index(&body, "controlIdx");
    let table = doc.create_table_native(0, 0, 1, 1, 1).expect("outer table");
    let parent = control_index(&table, "paraIdx");
    let table_control = control_index(&table, "controlIdx");
    let outer =
        serde_json::json!([{ "controlIndex": table_control, "cellIndex": 0, "cellParaIndex": 0 }]);
    let nested = doc
        .create_table_in_cell_by_path(
            0,
            parent as u32,
            &outer.to_string(),
            0,
            r#"{"rowCount":1,"colCount":2}"#,
        )
        .expect("nested table");
    let nested: serde_json::Value = serde_json::from_str(&nested).unwrap();
    let mut cell = nested["cellPath"].clone();
    let cell_path = cell.to_string();
    let target = doc
        .insert_picture_in_cell(
            0,
            parent as u32,
            0,
            &cell_path,
            &png,
            2300,
            1800,
            1,
            1,
            "png",
            "target",
            None,
            None,
        )
        .unwrap();
    let target_control = control_index(&target, "controlIdx");
    cell[1]["cellIndex"] = serde_json::json!(1);
    let sibling_path = cell.to_string();
    let sibling = doc
        .insert_picture_in_cell(
            0,
            parent as u32,
            0,
            &sibling_path,
            &png,
            2100,
            1800,
            1,
            1,
            "png",
            "sibling",
            None,
            None,
        )
        .unwrap();
    let sibling_control = control_index(&sibling, "controlIdx");
    let check = |doc: &HwpDocument, locked: bool| {
        let controls: Vec<serde_json::Value> = serde_json::from_str(&doc.get_controls()).unwrap();
        for (width, expected) in [(2500, locked), (2300, locked), (2100, false)] {
            let picture = controls
                .iter()
                .find(|control| control["userDesc"] == "그림" && control["props"]["Width"] == width)
                .expect("picture with matching geometry");
            assert_eq!(
                picture["props"]["Lock"],
                u8::from(expected),
                "width {width}"
            );
        }
        let body: serde_json::Value = serde_json::from_str(
            &doc.get_picture_properties_native(0, 0, body_control)
                .unwrap(),
        )
        .unwrap();
        assert_eq!(body["locked"], locked, "body picture");
        assert_eq!(body["width"], 2500, "body picture width");
        assert_eq!(
            doc.get_control_image_data(0, 0, "[]", body_control as u32)
                .unwrap(),
            png
        );
        for (path, control, expected, width) in [
            (&cell_path, target_control, locked, 2300),
            (&sibling_path, sibling_control, false, 2100),
        ] {
            let props: serde_json::Value = serde_json::from_str(
                &doc.get_cell_picture_properties_by_path_native(0, parent, path, control)
                    .unwrap(),
            )
            .unwrap();
            assert_eq!(props["locked"], expected, "{path}");
            assert_eq!(props["width"], width, "{path}");
            assert_eq!(
                doc.get_control_image_data(0, parent as u32, path, control as u32)
                    .unwrap(),
                png
            );
        }
    };
    check(&doc, false);
    // 중첩 메타데이터에만 들어 있는 값은 그림 잠금을 바꾸지 않는다.
    for props in [
        r#"{"metadata":{"locked":true}}"#,
        r#"{"metadata":{"locked":true},"locked":false}"#,
    ] {
        doc.set_cell_picture_properties_by_path_native(
            0,
            parent,
            &cell_path,
            target_control,
            props,
        )
        .unwrap();
        check(&doc, false);
    }
    let unlocked_svg = doc.render_page_svg(0).unwrap();
    doc.set_control_lock(Some(0), Some(body_control), true)
        .unwrap();
    doc.set_cell_picture_properties_by_path_native(
        0,
        parent,
        &cell_path,
        target_control,
        r#"{"locked":true}"#,
    )
    .unwrap();
    check(&doc, true);
    assert_eq!(doc.render_page_svg(0).unwrap(), unlocked_svg);

    for bytes in [
        doc.export_hwp_with_adapter_snapshot().unwrap(),
        doc.export_hwpx_native().unwrap(),
    ] {
        let mut reopened = HwpDocument::from_bytes(&bytes).unwrap();
        check(&reopened, true);
        for locked in [
            reopened.export_hwp_with_adapter_snapshot().unwrap(),
            reopened.export_hwpx_native().unwrap(),
        ] {
            check(&HwpDocument::from_bytes(&locked).unwrap(), true);
        }
        reopened
            .set_control_lock(Some(0), Some(body_control), false)
            .unwrap();
        reopened
            .set_cell_picture_properties_by_path_native(
                0,
                parent,
                &cell_path,
                target_control,
                r#"{"metadata":{"locked":true},"locked":false}"#,
            )
            .unwrap();
        check(&reopened, false);
        for unlocked in [
            reopened.export_hwp_with_adapter_snapshot().unwrap(),
            reopened.export_hwpx_native().unwrap(),
        ] {
            check(&HwpDocument::from_bytes(&unlocked).unwrap(), false);
        }
    }
}
