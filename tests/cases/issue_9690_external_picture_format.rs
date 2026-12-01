use rhwp::wasm_api::HwpDocument;
use std::io::{Cursor, Read, Write};

const MANIFEST: &str = "Contents/content.hpf";

fn image_bytes(format: image::ImageFormat) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    image::DynamicImage::new_rgb8(2, 3)
        .write_to(&mut bytes, format)
        .unwrap();
    bytes.into_inner()
}

fn replacements() -> [(Vec<u8>, &'static str, &'static str); 6] {
    let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" width="2" height="3"><rect width="2" height="3" fill="red"/></svg>"#;
    [
        (image_bytes(image::ImageFormat::Png), "png", "image/png"),
        (image_bytes(image::ImageFormat::Bmp), "bmp", "image/bmp"),
        (image_bytes(image::ImageFormat::Gif), "gif", "image/gif"),
        (image_bytes(image::ImageFormat::Jpeg), "jpg", "image/jpeg"),
        (image_bytes(image::ImageFormat::Tiff), "tiff", "image/tiff"),
        (svg.to_vec(), "svg", "image/svg+xml"),
    ]
}

fn document_with_png_link() -> Vec<u8> {
    let mut doc = HwpDocument::create_empty();
    doc.create_blank_document().unwrap();
    doc.insert_picture(
        0,
        0,
        0,
        "",
        &image_bytes(image::ImageFormat::Png),
        3000,
        3000,
        2,
        3,
        "png",
        "fixture",
        None,
        None,
    )
    .unwrap();

    let mut source = zip::ZipArchive::new(Cursor::new(doc.export_hwpx().unwrap())).unwrap();
    let mut output = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let mut relinked = false;
    for index in 0..source.len() {
        let mut entry = source.by_index(index).unwrap();
        let name = entry.name().unwrap().to_string();
        if entry.is_dir() || name.starts_with("BinData/") {
            continue;
        }
        let options =
            zip::write::SimpleFileOptions::default().compression_method(entry.compression());
        output.start_file(&name, options).unwrap();
        if name == MANIFEST {
            let mut xml = String::new();
            entry.read_to_string(&mut xml).unwrap();
            assert!(xml.contains(r#"href="BinData/image1.png""#));
            let linked = xml.replace(
                r#"href="BinData/image1.png" media-type="image/png" isEmbeded="1""#,
                r#"href="C:/fixtures/missing.png" media-type="image/png" isEmbeded="0""#,
            );
            assert_ne!(linked, xml);
            output.write_all(linked.as_bytes()).unwrap();
            relinked = true;
        } else {
            std::io::copy(&mut entry, &mut output).unwrap();
        }
    }
    assert!(relinked);
    output.finish().unwrap().into_inner()
}

fn rendered_picture_bytes(doc: &HwpDocument) -> Vec<u8> {
    let layout: serde_json::Value =
        serde_json::from_str(&doc.get_page_control_layout(0).unwrap()).unwrap();
    let pictures: Vec<_> = layout["controls"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|item| item["type"] == "image")
        .collect();
    assert_eq!(pictures.len(), 1);
    let picture = pictures[0];
    let index = |key: &str| picture[key].as_u64().unwrap() as u32;
    doc.get_control_image_data(index("secIdx"), index("paraIdx"), "", index("controlIdx"))
        .unwrap()
}

fn inject_picture(source: &[u8], replacement: &[u8], by_key: bool) -> HwpDocument {
    let mut doc = HwpDocument::from_bytes(source).unwrap();
    let injected = if by_key {
        doc.inject_external_image_by_key("binData:1", replacement, "")
    } else {
        doc.inject_external_image("missing.png", replacement, "")
    };
    assert_eq!(injected, 1);
    doc
}

#[test]
fn external_injection_persists_replacement_extension_and_mime() {
    let source = document_with_png_link();
    for (replacement, extension, mime) in replacements() {
        for by_key in [false, true] {
            let doc = inject_picture(&source, &replacement, by_key);
            let saved = doc.export_hwpx().unwrap();
            let mut zip = zip::ZipArchive::new(Cursor::new(&saved)).unwrap();
            let mut manifest = String::new();
            zip.by_name(MANIFEST)
                .unwrap()
                .read_to_string(&mut manifest)
                .unwrap();
            let href = format!("BinData/image1.{extension}");
            let expected = format!(r#"href="{href}" media-type="{mime}" isEmbeded="1""#);
            assert!(
                manifest.contains(&expected),
                "{extension}, by key: {by_key}"
            );
            if extension != "png" {
                assert!(!manifest.contains("BinData/image1.png"));
            }

            let mut bytes = Vec::new();
            zip.by_name(&href).unwrap().read_to_end(&mut bytes).unwrap();
            assert_eq!(bytes, replacement);
            let reopened = HwpDocument::from_bytes(&saved).unwrap();
            assert_eq!(rendered_picture_bytes(&reopened), replacement);
        }
    }
}

#[test]
fn hwp_reopen_after_hwpx_embedding_preserves_replacement_format() {
    let source = document_with_png_link();
    for (replacement, extension, _) in replacements() {
        for by_key in [false, true] {
            let doc = inject_picture(&source, &replacement, by_key);

            // HWP export does not convert a Link DocInfo record into an embedding.
            let embedded = HwpDocument::from_bytes(&doc.export_hwpx().unwrap()).unwrap();
            let saved = embedded.export_hwp().unwrap();
            let parsed = rhwp::parse_document(&saved).unwrap();
            let contents = &parsed.bin_data_content;
            assert_eq!(contents.len(), 1);
            assert_eq!(contents[0].data.load(), replacement);
            assert!(
                contents[0].extension.eq_ignore_ascii_case(extension),
                "{extension}, by key: {by_key}"
            );
            let reopened = HwpDocument::from_bytes(&saved).unwrap();
            assert_eq!(rendered_picture_bytes(&reopened), replacement);
        }
    }
}
