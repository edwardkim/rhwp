//! 관계형: 신규 IR의 내장 이미지 종류와 표 행별 셀 개수는 파일 기록과 일치한다.
use rhwp::model::bin_data::{BinData, BinDataContent, BinDataType};
use rhwp::model::control::Control;
use rhwp::model::image::Picture;
use rhwp::model::paragraph::Paragraph;
use rhwp::model::shape::{CommonObjAttr, HorzRelTo, TextWrap, VertRelTo};
use rhwp::model::table::{Cell, Table};
use rhwp::parser::parse_document;
use rhwp::serializer::serialize_document;

const MM: f64 = 7200.0 / 25.4;
const IMAGE: &[u8] = include_bytes!("../../samples/issue8114/synthetic-image.png");

fn picture(width: f64, height: f64, z_order: i32) -> Picture {
    Picture::from_embedded_image(
        CommonObjAttr {
            treat_as_char: true,
            flow_with_text: true,
            vert_rel_to: VertRelTo::Para,
            horz_rel_to: HorzRelTo::Para,
            text_wrap: TextWrap::TopAndBottom,
            width: (width * MM) as u32,
            height: (height * MM) as u32,
            z_order,
            ..Default::default()
        },
        1,
        827,
        1169,
    )
}

#[test]
fn synthesized_bin_data_and_table_rows_use_typed_fields() {
    let mut document =
        parse_document(include_bytes!("../../samples/hwpx/blank_hwpx.hwpx")).unwrap();
    document.bin_data_content.push(BinDataContent {
        id: 1,
        data: IMAGE.to_vec().into(),
        extension: "png".into(),
    });
    document.doc_info.bin_data_list.push(BinData {
        storage_id: 1,
        data_type: BinDataType::Embedding,
        extension: Some("png".into()),
        ..Default::default()
    });
    document.sections[0].paragraphs[0]
        .controls
        .push(Control::Picture(Box::new(picture(30.0, 42.4, 50))));
    let cell = Cell {
        width: (50.0 * MM) as u32,
        height: (24.0 * MM) as u32,
        row_span: 1,
        col_span: 1,
        paragraphs: vec![Paragraph {
            controls: vec![Control::Picture(Box::new(picture(15.0, 21.2, 60)))],
            ..Default::default()
        }],
        ..Default::default()
    };
    let table = Table {
        row_count: 1,
        col_count: 1,
        // Reporter populated a height instead of the number of cells.
        row_sizes: vec![cell.height as i16],
        common: CommonObjAttr {
            width: cell.width,
            height: cell.height,
            treat_as_char: true,
            vert_rel_to: VertRelTo::Para,
            horz_rel_to: HorzRelTo::Column,
            flow_with_text: true,
            ..Default::default()
        },
        cells: vec![cell],
        cell_grid: vec![Some(0)],
        ..Default::default()
    };
    document.sections[0].paragraphs.push(Paragraph {
        controls: vec![Control::Table(Box::new(table))],
        ..Default::default()
    });
    let bytes = serialize_document(&document).unwrap();
    let reopened = parse_document(&bytes).unwrap();
    assert_eq!(
        reopened.doc_info.bin_data_list[0].data_type,
        BinDataType::Embedding
    );
    assert_eq!(reopened.doc_info.bin_data_list[0].storage_id, 1);
    assert_eq!(reopened.bin_data_content[0].data.load(), IMAGE);
    let Control::Table(table) = &reopened.sections[0].paragraphs[1].controls[0] else {
        panic!("expected table")
    };
    assert_eq!(table.row_sizes, vec![1]);
    let Control::Picture(picture) = &table.cells[0].paragraphs[0].controls[0] else {
        panic!("expected picture")
    };
    assert_eq!(picture.image_attr.bin_data_id, 1);
    assert_eq!(picture.img_dim, (827 * 75, 1169 * 75));
    let Control::Table(original) = &document.sections[0].paragraphs[1].controls[0] else {
        panic!("expected source table")
    };
    assert_eq!(original.row_sizes, vec![original.cells[0].height as i16]);
    // The independently printed reference was produced from the same valid
    // frame by supplying the previously necessary kind and row-size bits.
    let canonical = parse_document(include_bytes!(
        "../../samples/issue8114/serializer-visible-source.hwp"
    ))
    .unwrap();
    assert_eq!(
        canonical.doc_info.bin_data_list[0].data_type,
        reopened.doc_info.bin_data_list[0].data_type
    );
    assert_eq!(
        canonical.bin_data_content[0].data.load(),
        reopened.bin_data_content[0].data.load()
    );
}

// #8114. 제보 코드처럼 내장 이미지의 픽셀 수와 공통 크기만 설정한 경우.
#[test]
fn generated_picture_and_single_cell_table_receive_missing_geometry() {
    let mut document =
        parse_document(include_bytes!("../../samples/hwpx/blank_hwpx.hwpx")).unwrap();
    document.bin_data_content.push(BinDataContent {
        id: 1,
        data: IMAGE.to_vec().into(),
        extension: "png".into(),
    });
    document.doc_info.bin_data_list.push(BinData {
        storage_id: 1,
        data_type: BinDataType::Embedding,
        extension: Some("png".into()),
        ..Default::default()
    });
    let mut generated = Picture {
        common: picture(189.0, 267.0, 50).common,
        img_dim: (827, 1169),
        ..Default::default()
    };
    generated.common.treat_as_char = false;
    generated.image_attr.bin_data_id = 1;
    document.sections[0].paragraphs[0]
        .controls
        .push(Control::Picture(Box::new(generated)));
    let cell = Cell {
        row_span: 1,
        col_span: 1,
        width: (180.0 * MM) as u32,
        height: (30.0 * MM) as u32,
        paragraphs: vec![Paragraph::default()],
        ..Default::default()
    };
    let table = Table {
        row_count: 1,
        col_count: 1,
        row_sizes: vec![1],
        cells: vec![cell],
        cell_grid: vec![Some(0)],
        ..Default::default()
    };
    document.sections[0].paragraphs.push(Paragraph {
        controls: vec![Control::Table(Box::new(table))],
        ..Default::default()
    });
    let serialized = serialize_document(&document).unwrap();
    let reopened = parse_document(&serialized).unwrap();
    let paragraphs = &reopened.sections[0].paragraphs;
    let picture = paragraphs[0]
        .controls
        .iter()
        .find_map(|c| match c {
            Control::Picture(pic) => Some(pic),
            _ => None,
        })
        .unwrap();
    assert_eq!(picture.img_dim, (827 * 75, 1169 * 75));
    assert_eq!(picture.shape_attr.original_width, picture.common.width);
    assert_eq!(picture.shape_attr.original_height, picture.common.height);
    assert_eq!(picture.crop.right, 827 * 75);
    assert_eq!(picture.crop.bottom, 1169 * 75);
    let Control::Table(table) = &paragraphs[1].controls[0] else {
        panic!("expected table")
    };
    assert_eq!(table.common.width, table.cells[0].width);
    assert_eq!(table.common.height, table.cells[0].height);
}
