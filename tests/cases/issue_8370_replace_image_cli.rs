//! Existing picture replacement must preserve its anchoring frame and sibling image.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::{model::control::Control, wasm_api::HwpDocument};
use std::{fs, process::Command};

const ORIGINAL: &[u8] = include_bytes!("../../assets/logo/logo-16.png");

fn bin() -> String {
    std::env::var("CARGO_BIN_EXE_rhwp").unwrap_or_else(|_| env!("CARGO_BIN_EXE_rhwp").to_string())
}

#[test]
fn existing_body_and_cell_picture_replace_in_both_formats() {
    let dir = std::env::temp_dir().join(format!(
        "rhwp-replace-image-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&dir).unwrap();
    // The new bitmap has a different size and format. Its filename deliberately
    // has an unrelated extension to verify content-based BinData selection.
    let image_file = dir.join("replacement.dat");
    let replacement = image::RgbImage::from_pixel(5, 7, image::Rgb([20, 160, 240]));
    let mut jpeg = Vec::new();
    image::DynamicImage::ImageRgb8(replacement)
        .write_to(
            &mut std::io::Cursor::new(&mut jpeg),
            image::ImageFormat::Jpeg,
        )
        .unwrap();
    fs::write(&image_file, &jpeg).unwrap();
    for format in ["hwp", "hwpx"] {
        let mut doc = HwpDocument::create_empty();
        doc.create_blank_document().unwrap();
        let body: serde_json::Value = serde_json::from_str(
            &doc.insert_picture_native(
                0,
                0,
                0,
                &[],
                ORIGINAL,
                3000,
                2400,
                16,
                16,
                "png",
                "body",
                None,
                None,
            )
            .unwrap(),
        )
        .unwrap();
        let body_para = body["paraIdx"].as_u64().unwrap() as usize;
        let body_ctrl = body["controlIdx"].as_u64().unwrap() as usize;
        doc.set_picture_properties_native(
            0,
            body_para,
            body_ctrl,
            r#"{"transparency":25,"borderWidth":25,"borderColor":255}"#,
        )
        .unwrap();
        doc.split_paragraph(0, body_para as u32, 0, None).unwrap();
        // Put the cell picture in a separate table, leaving the body image as a control.
        let table: serde_json::Value = serde_json::from_str(
            &doc.create_table_ex(r#"{"sectionIdx":0,"paraIdx":0,"charOffset":0,"rowCount":1,"colCount":1,"treatAsChar":true}"#).unwrap(),
        ).unwrap();
        let tp = table["paraIdx"].as_u64().unwrap() as usize;
        let tc = table["controlIdx"].as_u64().unwrap() as usize;
        let path = [(tc, 0, 0)];
        let inserted: serde_json::Value = serde_json::from_str(
            &doc.insert_picture_in_cell_native(
                0,
                tp,
                0,
                &path,
                ORIGINAL,
                2250,
                1500,
                16,
                16,
                "png",
                "cell",
                Some(0),
                Some(0),
            )
            .unwrap(),
        )
        .unwrap();
        let cc = inserted["controlIdx"].as_u64().unwrap() as usize;
        let save = |doc: &HwpDocument| {
            if format == "hwp" {
                doc.export_hwp().unwrap()
            } else {
                doc.export_hwpx().unwrap()
            }
        };
        let source_bytes = save(&doc);
        let source = dir.join(format!("source.{format}"));
        fs::write(&source, &source_bytes).unwrap();
        let original = HwpDocument::from_bytes(&source_bytes).unwrap();
        let (bp, bc) = original.document().sections[0]
            .paragraphs
            .iter()
            .enumerate()
            .find_map(|(p, para)| {
                para.controls
                    .iter()
                    .position(|c| matches!(c, Control::Picture(_)))
                    .map(|c| (p, c))
            })
            .unwrap();
        let frame = |doc: &HwpDocument, para: usize, ctrl: usize, cell: bool| {
            let paragraph = &doc.document().sections[0].paragraphs[para];
            let Control::Picture(pic) = (if cell {
                let Control::Table(t) = &paragraph.controls[ctrl] else {
                    panic!("table")
                };
                &t.cells[0].paragraphs[0].controls[cc]
            } else {
                &paragraph.controls[ctrl]
            }) else {
                panic!("picture")
            };
            (
                pic.common.width,
                pic.common.height,
                pic.common.vertical_offset,
                pic.common.horizontal_offset,
                pic.common.treat_as_char,
                pic.common.z_order,
                pic.common.text_wrap as u8,
            )
        };
        let body_before = frame(&original, bp, bc, false);
        let cell_before = frame(&original, tp, tc, true);
        for is_cell in [false, true] {
            let output = dir.join(format!("{format}-{is_cell}.{format}"));
            let mut command = Command::new(bin());
            command
                .args(["edit", "replace-image"])
                .arg(&source)
                .arg("--image")
                .arg(&image_file);
            if is_cell {
                command.args([
                    "--table",
                    "0",
                    "--row",
                    "0",
                    "--col",
                    "0",
                    "--ctrl",
                    &cc.to_string(),
                ]);
            } else {
                command.args([
                    "--section",
                    "0",
                    "--para",
                    &bp.to_string(),
                    "--ctrl",
                    &bc.to_string(),
                ]);
            }
            let result = command
                .arg("-o")
                .arg(&output)
                .args(["--json", "--verify"])
                .output()
                .unwrap();
            assert!(
                result.status.success(),
                "{}",
                String::from_utf8_lossy(&result.stderr)
            );
            let mut reopened = HwpDocument::from_bytes(&fs::read(output).unwrap()).unwrap();
            for _ in 0..2 {
                assert_eq!(frame(&reopened, bp, bc, false), body_before);
                assert_eq!(frame(&reopened, tp, tc, true), cell_before);
                assert_eq!(
                    reopened
                        .get_control_image_data_native(0, bp, &[], bc)
                        .unwrap(),
                    if is_cell { ORIGINAL } else { &jpeg }
                );
                assert_eq!(
                    reopened
                        .get_control_image_data_native(0, tp, &path, cc)
                        .unwrap(),
                    if is_cell { &jpeg } else { ORIGINAL }
                );
                reopened = HwpDocument::from_bytes(&save(&reopened)).unwrap();
            }
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn replacement_is_exposed_to_mcp() {
    let result = Command::new(bin())
        .args(["capabilities", "--mcp"])
        .output()
        .unwrap();
    assert!(result.status.success());
    let value: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert!(
        value["tools"]
            .as_array()
            .unwrap()
            .iter()
            .any(|t| t["name"] == "hwp_replace_image")
    );
}
