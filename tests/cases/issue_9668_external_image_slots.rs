//! 관계형: 저장·재열기와 스냅샷 복원 뒤 그림 데이터와 링크의 대응을 대조한다.
//! 주석 갱신: 2026-12-01T03:52:58+09:00.
//! 2026-12-01 기준 Native에서 합성 외부 링크와 공개 HWPX의 OLE 슬롯 불일치를 재현했다.
//! 검사 입력은 이 파일에서 만든 합성 문서와 공개 #1283 표본이다. 그림 자원 주소와 바이트를
//! 검사하며 OLE 표본에서는 기존 차트 출력의 존재를 확인한다. 페이지 일치율은 측정하지 않는다.
//! 근거: https://github.com/edwardkim/rhwp/issues/9668 및 `samples/hwpx/143E433F503322BD33.hwpx`.

use rhwp::document_core::DocumentCore;
use rhwp::model::bin_data::{BinData, BinDataBytes, BinDataContent, BinDataType};
use rhwp::model::control::Control;
use serde_json::Value;

const PNG: &[u8] = &[
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 4, 0,
    0, 0, 181, 28, 12, 2, 0, 0, 0, 11, 73, 68, 65, 84, 120, 218, 99, 252, 255, 31, 0, 3, 3, 2, 0,
    239, 191, 151, 217, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
];
const GIF: &[u8] = b"GIF89a\x01\x00\x01\x00\x80\x00\x00\x00\x00\x00\xff\xff\xff!\xf9\x04\x01\x00\x00\x00\x00,\x00\x00\x00\x00\x01\x00\x01\x00\x00\x02\x02D\x01\x00;";
const UNUSED: &str = "C:/fixtures/retained/unused.png";
const EXTERNAL: [&str; 2] = ["C:/fixtures/a/same.png", "C:/fixtures/b/same.png"];

fn assert_unresolved(core: &DocumentCore, para: usize, control: usize, path: &str) {
    let Control::Picture(picture) = &core.document().sections[0].paragraphs[para].controls[control]
    else {
        panic!("expected linked picture");
    };
    assert_eq!(picture.image_attr.external_path.as_deref(), Some(path));
    assert_ne!(
        core.get_control_image_data_native(0, para, &[], control)
            .ok()
            .as_deref(),
        Some(GIF)
    );
    assert_ne!(
        core.get_control_image_data_native(0, para, &[], control)
            .ok()
            .as_deref(),
        Some(PNG)
    );
}

fn linked_picture_fixture(with_unused_link: bool) -> (DocumentCore, Vec<(usize, usize)>) {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    let mut addresses = Vec::new();
    for para in 1..=3 {
        core.insert_paragraph_native(0, para).unwrap();
        let result = core
            .insert_picture_native(
                0,
                para,
                0,
                &[],
                PNG,
                3000,
                3000,
                1,
                1,
                "png",
                "sample",
                None,
                None,
            )
            .unwrap();
        let result: Value = serde_json::from_str(&result).unwrap();
        addresses.push((
            result["paraIdx"].as_u64().unwrap() as usize,
            result["controlIdx"].as_u64().unwrap() as usize,
        ));
    }
    // Make the first two pictures unresolved links while keeping their original manifest positions.
    let model = core.document_mut();
    for (slot, path) in EXTERNAL.into_iter().enumerate() {
        let record = &mut model.doc_info.bin_data_list[slot];
        record.data_type = BinDataType::Link;
        record.abs_path = Some(path.to_string());
        let content = &mut model.bin_data_content[slot];
        content.id = 0;
        content.extension.clear();
        content.data = BinDataBytes::Loaded(Vec::new());
    }
    if with_unused_link {
        model.doc_info.bin_data_list.push(BinData {
            storage_id: 4,
            data_type: BinDataType::Link,
            abs_path: Some(UNUSED.to_string()),
            extension: Some("png".into()),
            ..Default::default()
        });
        model.bin_data_content.push(BinDataContent {
            id: 0,
            data: BinDataBytes::Loaded(Vec::new()),
            extension: String::new(),
        });
    }
    let document = model.clone();
    core.set_document(document);
    (core, addresses)
}

#[test]
fn replacing_one_external_picture_preserves_unresolved_and_embedded_neighbors() {
    let (core, addresses) = linked_picture_fixture(true);
    let input = rhwp::serializer::hwpx::serialize_hwpx(core.document()).unwrap();
    let mut loaded = DocumentCore::from_bytes(&input).unwrap();
    let (a_para, a_ctrl) = addresses[0];
    let (b_para, b_ctrl) = addresses[1];
    let (c_para, c_ctrl) = addresses[2];
    assert_unresolved(&loaded, a_para, a_ctrl, EXTERNAL[0]);
    assert_unresolved(&loaded, b_para, b_ctrl, EXTERNAL[1]);
    assert_eq!(
        loaded
            .get_control_image_data_native(0, c_para, &[], c_ctrl)
            .unwrap(),
        PNG
    );

    loaded
        .assign_picture_image_native(0, a_para, &[], a_ctrl, GIF, 1, 1, "gif")
        .unwrap();
    for bytes in [
        loaded.export_hwpx_native().unwrap(),
        loaded.export_hwp_with_adapter_snapshot().unwrap(),
    ] {
        let saved = DocumentCore::from_bytes(&bytes).unwrap();
        if bytes.starts_with(b"PK") {
            let paths: Vec<_> = saved
                .document()
                .doc_info
                .bin_data_list
                .iter()
                .filter_map(|record| record.abs_path.as_deref())
                .collect();
            assert_eq!(
                paths,
                [EXTERNAL[1], UNUSED],
                "retain the neighbor and original unused entry"
            );
        }
        assert_eq!(
            saved
                .get_control_image_data_native(0, a_para, &[], a_ctrl)
                .unwrap(),
            GIF
        );
        assert_unresolved(&saved, b_para, b_ctrl, EXTERNAL[1]);
        assert_eq!(
            saved
                .get_control_image_data_native(0, c_para, &[], c_ctrl)
                .unwrap(),
            PNG
        );
    }
}

#[test]
fn replacing_hwp_link_preserves_other_picture_addresses_in_hwpx() {
    check_hwp_links(false);
    check_hwp_links(true);
}

fn check_hwp_links(with_unused_link: bool) {
    let (mut core, addresses) = linked_picture_fixture(with_unused_link);
    for link in core
        .document_mut()
        .doc_info
        .bin_data_list
        .iter_mut()
        .filter(|record| record.data_type == BinDataType::Link)
    {
        // HWP Link records store paths instead of embedded storage IDs.
        link.attr = 0;
        link.raw_data = None;
        link.storage_id = 0;
    }
    let source = core.export_hwp_with_adapter_snapshot().unwrap();
    let mut loaded = DocumentCore::from_bytes(&source).unwrap();
    let (target_para, target_ctrl) = addresses[0];
    let (neighbor_para, neighbor_ctrl) = addresses[1];
    let (embedded_para, embedded_ctrl) = addresses[2];
    assert_unresolved(&loaded, target_para, target_ctrl, EXTERNAL[0]);
    assert_unresolved(&loaded, neighbor_para, neighbor_ctrl, EXTERNAL[1]);
    loaded
        .assign_picture_image_native(0, target_para, &[], target_ctrl, GIF, 1, 1, "gif")
        .unwrap();
    let saved = DocumentCore::from_bytes(&loaded.export_hwpx_native().unwrap()).unwrap();
    assert_eq!(
        saved
            .get_control_image_data_native(0, target_para, &[], target_ctrl)
            .unwrap(),
        GIF
    );
    assert_unresolved(&saved, neighbor_para, neighbor_ctrl, EXTERNAL[1]);
    assert_eq!(
        saved
            .get_control_image_data_native(0, embedded_para, &[], embedded_ctrl)
            .unwrap(),
        PNG
    );
    let links: Vec<_> = saved
        .document()
        .doc_info
        .bin_data_list
        .iter()
        .filter_map(|record| record.abs_path.as_deref())
        .collect();
    if with_unused_link {
        assert_eq!(links, [EXTERNAL[1], UNUSED]);
    } else {
        assert_eq!(links, [EXTERNAL[1]]);
    }
}

#[test]
fn extracting_a_page_drops_unused_links_but_undo_restores_their_retention() {
    let (source, _) = linked_picture_fixture(true);
    let bytes = rhwp::serializer::hwpx::serialize_hwpx(source.document()).unwrap();
    let mut document = DocumentCore::from_bytes(&bytes).unwrap();
    let snapshot = document.save_snapshot_native();
    let count_unused = |document: &DocumentCore| {
        let exported = DocumentCore::from_bytes(&document.export_hwpx_native().unwrap()).unwrap();
        exported
            .document()
            .doc_info
            .bin_data_list
            .iter()
            .filter(|record| record.abs_path.as_deref() == Some(UNUSED))
            .count()
    };
    assert_eq!(count_unused(&document), 1);
    document.extract_page_range(1, 1).unwrap();
    let extracted = document.save_snapshot_native();
    assert_eq!(count_unused(&document), 0);
    document.restore_snapshot_native(snapshot).unwrap();
    assert_eq!(count_unused(&document), 1);
    document.restore_snapshot_native(extracted).unwrap();
    assert_eq!(count_unused(&document), 0);
}

#[test]
fn restoring_edit_snapshots_does_not_rebind_pictures_with_the_same_name() {
    let (source, addresses) = linked_picture_fixture(true);
    let bytes = rhwp::serializer::hwpx::serialize_hwpx(source.document()).unwrap();
    let mut core = DocumentCore::from_bytes(&bytes).unwrap();
    let (target_para, target_ctrl) = addresses[0];
    let (neighbor_para, neighbor_ctrl) = addresses[1];
    let (embedded_para, embedded_ctrl) = addresses[2];
    let before = core.save_snapshot_native();
    core.assign_picture_image_native(0, target_para, &[], target_ctrl, GIF, 1, 1, "gif")
        .unwrap();
    let after = core.save_snapshot_native();
    for (id, embedded) in [
        (before, false),
        (after, true),
        (before, false),
        (after, true),
    ] {
        core.restore_snapshot_native(id).unwrap();
        for bytes in [
            core.export_hwpx_native().unwrap(),
            core.export_hwp_with_adapter_snapshot().unwrap(),
        ] {
            let saved = DocumentCore::from_bytes(&bytes).unwrap();
            if embedded {
                assert_eq!(
                    saved
                        .get_control_image_data_native(0, target_para, &[], target_ctrl)
                        .unwrap(),
                    GIF
                );
            } else {
                assert_unresolved(&saved, target_para, target_ctrl, EXTERNAL[0]);
            }
            assert_unresolved(&saved, neighbor_para, neighbor_ctrl, EXTERNAL[1]);
            assert_eq!(
                saved
                    .get_control_image_data_native(0, embedded_para, &[], embedded_ctrl)
                    .unwrap(),
                PNG
            );
            if bytes.starts_with(b"PK") {
                let paths: Vec<_> = saved
                    .document()
                    .doc_info
                    .bin_data_list
                    .iter()
                    .filter_map(|record| record.abs_path.as_deref())
                    .collect();
                let expected = if embedded {
                    vec![EXTERNAL[1], UNUSED]
                } else {
                    vec![EXTERNAL[0], EXTERNAL[1], UNUSED]
                };
                assert_eq!(paths, expected);
            }
        }
    }
}

#[test]
fn external_manifest_slot_does_not_displace_an_internal_ole_marked_non_embedded() {
    use std::fs;
    use std::io::{Cursor, Read, Write};
    use std::path::Path;

    // Known public legacy chart package from the #1283 regression.
    let fixture =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/hwpx/143E433F503322BD33.hwpx");
    let original = fs::read(fixture).unwrap();
    let source = DocumentCore::from_bytes(&original).unwrap();
    assert!(source
        .render_page_svg_native(0)
        .unwrap()
        .contains("hwp-ole-chart-rust-svg"));
    let mut input = zip::ZipArchive::new(Cursor::new(original)).unwrap();
    let mut output = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let mut inserted = false;
    for index in 0..input.len() {
        let mut entry = input.by_index(index).unwrap();
        let name = entry.name().unwrap().into_owned();
        if entry.is_dir() {
            continue;
        }
        let mut bytes = Vec::new();
        entry.read_to_end(&mut bytes).unwrap();
        if name == "Contents/content.hpf" {
            let manifest = String::from_utf8(bytes).unwrap();
            let ole = r#"<opf:item id="ole3" href="BinData/ole3.ole""#;
            assert_eq!(manifest.matches(ole).count(), 1);
            bytes = manifest.replacen(ole, &format!(
                r#"<opf:item id="externalFixture" href="{UNUSED}" media-type="image/png" isEmbeded="0"/>{ole}"#
            ), 1).into_bytes();
            inserted = true;
        }
        let options =
            zip::write::SimpleFileOptions::default().compression_method(entry.compression());
        output.start_file(name, options).unwrap();
        output.write_all(&bytes).unwrap();
    }
    assert!(inserted);
    let bytes = output.finish().unwrap().into_inner();
    let core = DocumentCore::from_bytes(&bytes).unwrap();
    let model = core.document();
    let link_slot = model
        .doc_info
        .bin_data_list
        .iter()
        .position(|record| record.abs_path.as_deref() == Some(UNUSED))
        .unwrap();
    let ole_slot = model
        .doc_info
        .bin_data_list
        .iter()
        .position(|record| {
            record.data_type == BinDataType::Storage && record.extension.as_deref() == Some("OLE")
        })
        .unwrap();
    assert_eq!(ole_slot, link_slot + 1);
    assert!(model.bin_data_content[link_slot].data.load().is_empty());
    let ole = &model.bin_data_content[ole_slot];
    assert_eq!(ole.id, model.doc_info.bin_data_list[ole_slot].storage_id);
    assert!(matches!(ole.data, BinDataBytes::Lazy { .. }));
    assert!(ole.data.load().starts_with(&[0xd0, 0xcf, 0x11, 0xe0]));
    for bytes in [
        core.export_hwp_with_adapter_snapshot().unwrap(),
        core.export_hwpx_native().unwrap(),
    ] {
        let reloaded = DocumentCore::from_bytes(&bytes).unwrap();
        assert!(reloaded
            .render_page_svg_native(0)
            .unwrap()
            .contains("hwp-ole-chart-rust-svg"));
    }
}

#[test]
fn pictures_with_the_same_external_name_stay_in_their_table_cells() {
    let (mut source, addresses) = linked_picture_fixture(true);
    let picture_paragraphs: Vec<_> = addresses
        .iter()
        .map(|&(para, _)| source.document().sections[0].paragraphs[para].clone())
        .collect();
    source.create_table_native(0, 0, 0, 1, 3).unwrap();
    let mut model = source.document().clone();
    let paragraphs = &mut model.sections[0].paragraphs;
    let table_para_index = paragraphs
        .iter()
        .position(|para| {
            para.controls
                .iter()
                .any(|ctrl| matches!(ctrl, Control::Table(_)))
        })
        .unwrap();
    let mut table_para = paragraphs[table_para_index].clone();
    let table = table_para
        .controls
        .iter_mut()
        .find_map(|ctrl| match ctrl {
            Control::Table(table) => Some(table),
            _ => None,
        })
        .unwrap();
    for (cell, paragraph) in table.cells.iter_mut().zip(picture_paragraphs) {
        cell.paragraphs = vec![paragraph];
    }
    paragraphs.truncate(usize::from(table_para_index > 0));
    paragraphs.push(table_para);
    let hwpx = rhwp::serializer::hwpx::serialize_hwpx(&model).unwrap();
    for record in &mut model.doc_info.bin_data_list {
        if record.data_type == BinDataType::Link {
            record.attr = 0;
            record.raw_data = None;
            record.storage_id = 0;
        }
    }
    source.set_document(model);
    let hwp = source.export_hwp_with_adapter_snapshot().unwrap();
    for input in [hwp, hwpx] {
        let mut opened = DocumentCore::from_bytes(&input).unwrap();
        let table_location = |doc: &DocumentCore| {
            doc.document().sections[0]
                .paragraphs
                .iter()
                .enumerate()
                .find_map(|(para, p)| {
                    p.controls
                        .iter()
                        .position(|ctrl| matches!(ctrl, Control::Table(_)))
                        .map(|table| (para, table))
                })
                .unwrap()
        };
        let (para, table) = table_location(&opened);
        opened
            .assign_picture_image_native(
                0,
                para,
                &[(table, 1, 0)],
                addresses[1].1,
                GIF,
                1,
                1,
                "gif",
            )
            .unwrap();
        for bytes in [
            opened.export_hwp_with_adapter_snapshot().unwrap(),
            opened.export_hwpx_native().unwrap(),
        ] {
            let saved = DocumentCore::from_bytes(&bytes).unwrap();
            let (para, table) = table_location(&saved);
            let Control::Table(body_table) =
                &saved.document().sections[0].paragraphs[para].controls[table]
            else {
                panic!("expected table");
            };
            let Control::Picture(other) =
                &body_table.cells[0].paragraphs[0].controls[addresses[0].1]
            else {
                panic!("expected unresolved picture");
            };
            let slot = usize::from(other.image_attr.bin_data_id.checked_sub(1).unwrap());
            let record = &saved.document().doc_info.bin_data_list[slot];
            assert_eq!(record.data_type, BinDataType::Link);
            assert_eq!(record.abs_path.as_deref(), Some(EXTERNAL[0]));
            for (cell, expected) in [(1, GIF), (2, PNG)] {
                assert_eq!(
                    saved
                        .get_control_image_data_native(
                            0,
                            para,
                            &[(table, cell, 0)],
                            addresses[cell].1
                        )
                        .unwrap(),
                    expected
                );
            }
        }
    }
}
