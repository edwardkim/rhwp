//! 관계형. 같은 공개 문서의 태그 선택 전후 및 직접 입력한 표와 그림의 PDF 구조를 비교한다.
//! 조판 위치나 시스템 글꼴과 무관하게 구조 사전과 실제 표시 콘텐츠 참조를 검사한다.
#![cfg(all(
    not(target_arch = "wasm32"),
    feature = "native-skia",
    feature = "pdf-import"
))]

use pdf_oxide::{object::Object, PdfDocument};
use rhwp::model::control::Control;
use rhwp::paint::RenderProfile;
use rhwp::renderer::pdf::{layer_trees_to_pdf_with_options, DirectPdfExportOptions};
use rhwp::DocumentCore;

fn open(name: &str, pdf: Vec<u8>) -> PdfDocument {
    if let Some(dir) = std::env::var_os("RHWP_10362_OUTPUT") {
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(std::path::PathBuf::from(dir).join(name), &pdf).unwrap();
    }
    PdfDocument::from_bytes_with_limits(pdf, Default::default()).unwrap()
}

fn role(node: &Object) -> &str {
    node.as_dict().unwrap()["S"].as_name().unwrap()
}

// A single /K child is allowed to be a reference instead of an array.
fn children(pdf: &PdfDocument, parent: &Object) -> Vec<Object> {
    let kids = pdf.resolve_object(&parent.as_dict().unwrap()["K"]).unwrap();
    match kids {
        Object::Array(list) => list
            .iter()
            .map(|kid| pdf.resolve_object(kid).unwrap())
            .collect(),
        child => vec![child],
    }
}

fn blocks(pdf: &PdfDocument) -> Vec<Object> {
    let catalog = pdf.catalog().unwrap();
    let Some(tree) = catalog.as_dict().unwrap().get("StructTreeRoot") else {
        return Vec::new();
    };
    let tree = pdf.resolve_object(tree).unwrap();
    assert!(tree.as_dict().unwrap().contains_key("ParentTree"));
    let roots = children(pdf, &tree);
    assert_eq!(roots.len(), 1);
    assert_eq!(role(&roots[0]), "Document");
    children(pdf, &roots[0])
}

fn marked(pdf: &PdfDocument, node: &Object) {
    let refs = children(pdf, node);
    assert!(!refs.is_empty());
    for item in refs {
        let id = item
            .as_integer()
            .or_else(|| item.as_dict()?.get("MCID")?.as_integer())
            .unwrap();
        assert!(id >= 0);
    }
}

fn tagged() -> DirectPdfExportOptions {
    let mut options = DirectPdfExportOptions::default();
    assert!(!options.tagged_content);
    options.tagged_content = true;
    options
}

#[test]
fn public_hwpx_has_marked_paragraphs_only_when_requested() {
    let doc = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue2470/36382471_masked.hwpx"
    ))
    .unwrap();
    let trees: Vec<_> = (0..doc.page_count())
        .map(|page| {
            doc.build_page_layer_tree_with_profile(page, RenderProfile::Print)
                .unwrap()
        })
        .collect();
    let plain = open(
        "tags-plain.pdf",
        layer_trees_to_pdf_with_options(&trees, &Default::default()).unwrap(),
    );
    assert!(blocks(&plain).is_empty());
    let pdf = open(
        "tags-public.pdf",
        layer_trees_to_pdf_with_options(&trees, &tagged()).unwrap(),
    );
    let content = blocks(&pdf);
    let paragraphs: Vec<_> = content.iter().filter(|node| role(node) == "P").collect();
    assert!(paragraphs.len() > 1);
    for paragraph in paragraphs {
        marked(&pdf, paragraph);
    }
    // Raw layer trees have no authored picture descriptions.
    assert!(!content.iter().any(|node| role(node) == "Figure"));
}

fn blank() -> DocumentCore {
    let mut doc = DocumentCore::new_empty();
    doc.create_blank_document_native().unwrap();
    doc
}

#[test]
fn complete_table_preserves_rows_cells_and_paragraphs() {
    let mut doc = blank();
    doc.create_table_native(0, 0, 0, 2, 2).unwrap();
    let (parent, control) = doc.document().sections[0]
        .paragraphs
        .iter()
        .enumerate()
        .find_map(|(p, para)| {
            para.controls
                .iter()
                .position(|c| matches!(c, Control::Table(_)))
                .map(|c| (p, c))
        })
        .unwrap();
    for (cell, value) in ["Alpha", "Bravo", "Charlie", "Delta"].iter().enumerate() {
        doc.insert_text_in_cell_native(0, parent, control, cell, 0, 0, value)
            .unwrap();
        if cell == 2 {
            let partial = open(
                "tags-incomplete.pdf",
                doc.render_document_pdf_direct_native_with_options(&tagged())
                    .unwrap(),
            );
            // 빈 칸도 자리를 지켜야 열이 밀리지 않는다.
            let table = blocks(&partial)
                .into_iter()
                .find(|node| role(node) == "Table")
                .unwrap();
            for row in children(&partial, &table) {
                assert_eq!(children(&partial, &row).len(), 2);
            }
        }
    }
    let pdf = open(
        "tags-table.pdf",
        doc.render_document_pdf_direct_native_with_options(&tagged())
            .unwrap(),
    );
    let table = blocks(&pdf)
        .into_iter()
        .find(|node| role(node) == "Table")
        .unwrap();
    let rows = children(&pdf, &table);
    assert_eq!(rows.len(), 2);
    for row in rows {
        assert_eq!(role(&row), "TR");
        let cells = children(&pdf, &row);
        assert_eq!(cells.len(), 2);
        for cell in cells {
            assert_eq!(role(&cell), "TD");
            let children = children(&pdf, &cell);
            assert_eq!(children.len(), 1);
            assert_eq!(role(&children[0]), "P");
            marked(&pdf, &children[0]);
        }
    }
    let stream = pdf.get_page_content_data(0).unwrap();
    assert!(String::from_utf8_lossy(&stream).matches("/MCID").count() >= 4);
}

#[test]
fn only_the_authored_picture_description_becomes_alt_text() {
    let mut png = std::io::Cursor::new(Vec::new());
    image::RgbaImage::from_pixel(8, 8, image::Rgba([0, 0, 255, 255]))
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
    for (name, description) in [
        ("tags-figure.pdf", "Blue square"),
        ("tags-path.pdf", "/tmp/private.png"),
        ("tags-empty.pdf", ""),
    ] {
        let mut doc = blank();
        doc.insert_picture_native(
            0,
            0,
            0,
            &[],
            png.get_ref(),
            2400,
            2400,
            8,
            8,
            "png",
            description,
            Some(9000),
            Some(9000),
        )
        .unwrap();
        let pdf = open(
            name,
            doc.render_document_pdf_direct_native_with_options(&tagged())
                .unwrap(),
        );
        let figures: Vec<_> = blocks(&pdf)
            .into_iter()
            .filter(|node| role(node) == "Figure")
            .collect();
        if description == "Blue square" {
            assert_eq!(figures.len(), 1);
            assert_eq!(
                figures[0].as_dict().unwrap()["Alt"].as_string().unwrap(),
                description.as_bytes()
            );
            marked(&pdf, &figures[0]);
        } else {
            assert!(figures.is_empty());
        }
    }
}
