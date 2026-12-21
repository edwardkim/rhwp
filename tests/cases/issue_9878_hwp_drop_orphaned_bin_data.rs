//! 관계형: HWP 저장본의 `BinData` 스트림·레코드와 본문 참조의 관계를 검사한다.
//! 주석 갱신: 2026-12-05 (KST). 렌더러·조판 코드는 바꾸지 않아 새 시각 측정은 없다.
//!
//! [#9878] 편집으로 참조가 끊긴 `BinData` 는 HWPX 저장에서 빠지지만(#8941), HWP 저장
//! (`export_hwp_native`, `export_hwp_with_adapter`)에는 그대로 남았다. 그림을 지우거나
//! (`delete_picture_control_native`), 그림을 바꾸거나(`assign_picture_image_native`),
//! 레거시 OLE 수식을 native 수식으로 바꾸면(`promote_ole_equation_native`) 지운 바이트가
//! HWP 파일 안에 그대로 남는다. 불러올 때부터 참조가 없던 자원은 #8941 처럼 남긴다.
#![cfg(not(target_arch = "wasm32"))]

use std::io::Cursor;
use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::shape::ShapeObject;

/// 1x1 빨강 PNG
const RED_PNG: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x90, 0x77, 0x53,
    0xde, 0x00, 0x00, 0x00, 0x0c, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0xf8, 0xcf, 0xc0, 0x00,
    0x00, 0x03, 0x01, 0x01, 0x00, 0xc9, 0xfe, 0x92, 0xef, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e,
    0x44, 0xae, 0x42, 0x60, 0x82,
];

/// 1x1 파랑 PNG
const BLUE_PNG: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x90, 0x77, 0x53,
    0xde, 0x00, 0x00, 0x00, 0x0c, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0x60, 0x60, 0xf8, 0x0f,
    0x00, 0x01, 0x03, 0x01, 0x00, 0x08, 0x89, 0xc2, 0xec, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e,
    0x44, 0xae, 0x42, 0x60, 0x82,
];

/// 레거시 OLE 수식이 든 HWP (#7105 표본)
const OLE_EQUATION_HWP: &str = "tests/fixtures/issue_7105/transistor-mosfet.hwp";
/// 그림 2개 중 하나만 본문이 참조하는 원본 (#8941 표본)
const LOADED_UNREFERENCED_HWPX: &str = "samples/issue7816/odd_spacing_prev.hwpx";

#[derive(Clone, Copy, Debug)]
enum Save {
    Native,
    Adapter,
}

const SAVES: [Save; 2] = [Save::Native, Save::Adapter];

fn save(core: &DocumentCore, save: Save) -> Vec<u8> {
    match save {
        Save::Native => core.export_hwp_native().expect("native HWP 저장"),
        Save::Adapter => core.export_hwp_with_adapter().expect("adapter HWP 저장"),
    }
}

fn read_repo(rel: &str) -> Vec<u8> {
    std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(rel))
        .unwrap_or_else(|e| panic!("read {rel}: {e}"))
}

fn blank() -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().expect("빈 문서");
    core
}

fn insert_picture(core: &mut DocumentCore, png: &[u8]) {
    core.insert_picture_native(0, 0, 0, &[], png, 7500, 7500, 1, 1, "png", "", None, None)
        .expect("그림 넣기");
}

/// 첫 문단의 그림 컨트롤 위치
fn picture_controls(core: &DocumentCore) -> Vec<usize> {
    core.document().sections[0].paragraphs[0]
        .controls
        .iter()
        .enumerate()
        .filter(|(_, control)| matches!(control, Control::Picture(_)))
        .map(|(index, _)| index)
        .collect()
}

/// 저장 파일 `/BinData` 바로 아래 항목 수. OLE 자료는 그 안에 CFB 저장소로 들어가므로
/// 아래 단계는 세지 않는다.
fn bin_data_entries(hwp: &[u8]) -> usize {
    let file = cfb::CompoundFile::open(Cursor::new(hwp)).expect("CFB");
    file.read_storage("/BinData")
        .map_or(0, |entries| entries.count())
}

/// 다시 연 문서의 그림이 가리키는 바이트
fn picture_bytes(core: &DocumentCore) -> Vec<Vec<u8>> {
    let document = core.document();
    picture_controls(core)
        .into_iter()
        .map(|index| {
            let Control::Picture(picture) = &document.sections[0].paragraphs[0].controls[index]
            else {
                unreachable!()
            };
            document.bin_data_content[picture.image_attr.bin_data_id as usize - 1]
                .data
                .load()
                .to_vec()
        })
        .collect()
}

fn reopen(hwp: &[u8]) -> DocumentCore {
    DocumentCore::from_bytes(hwp).expect("저장본 다시 열기")
}

fn move_picture_to_last_master(core: &mut DocumentCore, index: usize) {
    core.create_master_page_native(0, r#"{"kind":"last"}"#)
        .expect("마지막 바탕쪽 만들기");
    let section = &mut core.document_mut().sections[0];
    let picture = section.paragraphs[0].controls.remove(index);
    section.section_def.master_pages[0].paragraphs[0]
        .controls
        .push(picture);
}

fn master_picture_bytes(core: &DocumentCore) -> Vec<u8> {
    let document = core.document();
    let control = &document.sections[0].section_def.master_pages[0].paragraphs[0].controls[0];
    let id = match control {
        Control::Picture(picture) => picture.image_attr.bin_data_id,
        Control::Shape(shape) => match shape.as_ref() {
            ShapeObject::Picture(picture) => picture.image_attr.bin_data_id,
            _ => panic!("바탕쪽 그림 도형"),
        },
        _ => panic!("바탕쪽 그림 컨트롤"),
    };
    document.bin_data_content[usize::from(id) - 1].data.load()
}

#[test]
fn deleted_picture_is_not_saved_in_hwp() {
    for mode in SAVES {
        let mut core = blank();
        insert_picture(&mut core, RED_PNG);
        let picture = picture_controls(&core)[0];
        core.delete_picture_control_native(0, 0, picture)
            .expect("그림 지우기");

        let hwp = save(&core, mode);
        assert_eq!(bin_data_entries(&hwp), 0, "{mode:?}: BinData 항목");
        assert!(
            reopen(&hwp).document().bin_data_content.is_empty(),
            "{mode:?}: 다시 연 BinData"
        );
    }
}

#[test]
fn remaining_picture_keeps_its_own_bytes_across_two_hwp_saves() {
    for mode in SAVES {
        let mut core = blank();
        insert_picture(&mut core, RED_PNG);
        insert_picture(&mut core, BLUE_PNG);
        let red = picture_controls(&core)
            .into_iter()
            .find(|&index| {
                let Control::Picture(picture) =
                    &core.document().sections[0].paragraphs[0].controls[index]
                else {
                    unreachable!()
                };
                picture.image_attr.bin_data_id == 1
            })
            .expect("빨강 그림");
        core.delete_picture_control_native(0, 0, red)
            .expect("빨강 그림 지우기");

        let first = save(&core, mode);
        assert_eq!(
            bin_data_entries(&first),
            1,
            "{mode:?}: 첫 저장 BinData 항목"
        );
        let reopened = reopen(&first);
        assert_eq!(
            picture_bytes(&reopened),
            vec![BLUE_PNG.to_vec()],
            "{mode:?}"
        );

        let second = save(&reopened, mode);
        assert_eq!(
            bin_data_entries(&second),
            1,
            "{mode:?}: 다시 저장 BinData 항목"
        );
        assert_eq!(
            picture_bytes(&reopen(&second)),
            vec![BLUE_PNG.to_vec()],
            "{mode:?}: 다시 저장"
        );
    }
}

#[test]
fn picture_referenced_only_by_a_master_page_survives_hwp_save() {
    for mode in SAVES {
        let mut core = blank();
        insert_picture(&mut core, BLUE_PNG);
        let index = picture_controls(&core)[0];
        move_picture_to_last_master(&mut core, index);

        for _ in 0..2 {
            let hwp = save(&core, mode);
            assert_eq!(bin_data_entries(&hwp), 1, "{mode:?}: 바탕쪽 그림 자원");
            core = reopen(&hwp);
            assert_eq!(master_picture_bytes(&core), BLUE_PNG, "{mode:?}");
        }
    }
}

#[test]
fn preserved_raw_master_list_keeps_its_picture_slot_when_body_picture_is_deleted() {
    let mut seed = blank();
    insert_picture(&mut seed, RED_PNG);
    insert_picture(&mut seed, BLUE_PNG);
    let blue = picture_controls(&seed)
        .into_iter()
        .find(|&index| {
            matches!(
                &seed.document().sections[0].paragraphs[0].controls[index],
                Control::Picture(picture) if picture.image_attr.bin_data_id == 2
            )
        })
        .expect("파랑 그림");
    move_picture_to_last_master(&mut seed, blue);
    let original = rhwp::serializer::serialize_document(seed.document()).expect("HWP 원본 생성");
    for mode in SAVES {
        let mut core = reopen(&original);
        assert_eq!(master_picture_bytes(&core), BLUE_PNG, "{mode:?}: 원본");
        let red = picture_controls(&core)[0];
        core.delete_picture_control_native(0, 0, red)
            .expect("본문 그림 지우기");
        for _ in 0..2 {
            let hwp = save(&core, mode);
            assert_eq!(bin_data_entries(&hwp), 1, "{mode:?}: 삭제한 앞 슬롯");
            core = reopen(&hwp);
            assert!(
                picture_controls(&core).is_empty(),
                "{mode:?}: 지운 본문 그림"
            );
            assert_eq!(
                master_picture_bytes(&core),
                BLUE_PNG,
                "{mode:?}: 원본 바탕쪽"
            );
        }
    }
}

#[test]
fn replaced_picture_image_is_not_saved_in_hwp() {
    for mode in SAVES {
        let mut core = blank();
        insert_picture(&mut core, RED_PNG);
        let picture = picture_controls(&core)[0];
        core.assign_picture_image_native(0, 0, &[], picture, BLUE_PNG, 1, 1, "png")
            .expect("그림 바꾸기");

        let hwp = save(&core, mode);
        assert_eq!(bin_data_entries(&hwp), 1, "{mode:?}: BinData 항목");
        assert_eq!(
            picture_bytes(&reopen(&hwp)),
            vec![BLUE_PNG.to_vec()],
            "{mode:?}"
        );
    }
}

#[test]
fn promoted_ole_equation_does_not_leave_its_ole_data_in_hwp() {
    for mode in SAVES {
        let mut core = DocumentCore::from_bytes(&read_repo(OLE_EQUATION_HWP)).expect("표본");
        let before = core.document().bin_data_content.len();
        // 표본은 DocInfo 목록 밖의 `/BinData` 스트림도 지니고, 저장은 그것을 그대로 옮긴다.
        // 그래서 항목 수는 편집 전 저장본과 견준다.
        let entries_before = bin_data_entries(&save(&core, mode));
        let ole = core
            .document()
            .sections
            .iter()
            .enumerate()
            .flat_map(|(s, section)| {
                section.paragraphs.iter().enumerate().flat_map(move |(p, para)| {
                    para.controls.iter().enumerate().filter_map(move |(c, control)| {
                        matches!(control, Control::Shape(shape) if matches!(**shape, ShapeObject::Ole(_)))
                            .then_some((s, p, c))
                    })
                })
            })
            .collect::<Vec<_>>();
        let (s, p, c) = ole
            .into_iter()
            .find(|&(s, p, c)| core.promote_ole_equation_native(s, p, c).is_ok())
            .expect("본문 레거시 OLE 수식");
        assert!(matches!(
            core.document().sections[s].paragraphs[p].controls[c],
            Control::Equation(_)
        ));

        let hwp = save(&core, mode);
        assert_eq!(
            reopen(&hwp).document().bin_data_content.len(),
            before - 1,
            "{mode:?}: 다시 연 BinData"
        );
        assert_eq!(
            bin_data_entries(&hwp),
            entries_before - 1,
            "{mode:?}: BinData 항목"
        );
    }
}

#[test]
fn saving_leaves_the_live_document_and_undo_intact() {
    for mode in SAVES {
        let mut core = blank();
        insert_picture(&mut core, RED_PNG);
        let before_delete = core.save_snapshot_native();
        let picture = picture_controls(&core)[0];
        core.delete_picture_control_native(0, 0, picture)
            .expect("그림 지우기");

        let _ = save(&core, mode);
        assert_eq!(
            core.document().bin_data_content.len(),
            1,
            "{mode:?}: 저장은 편집 문서의 자원을 지우지 않는다"
        );

        core.restore_snapshot_native(before_delete)
            .expect("되돌리기");
        let hwp = save(&core, mode);
        assert_eq!(
            bin_data_entries(&hwp),
            1,
            "{mode:?}: 되돌린 그림 BinData 항목"
        );
        assert_eq!(
            picture_bytes(&reopen(&hwp)),
            vec![RED_PNG.to_vec()],
            "{mode:?}: 되돌린 그림"
        );
    }
}

#[test]
fn bin_data_unreferenced_since_load_is_kept_in_hwp() {
    for mode in SAVES {
        let core = DocumentCore::from_bytes(&read_repo(LOADED_UNREFERENCED_HWPX)).expect("표본");
        assert_eq!(core.document().bin_data_content.len(), 2);
        let hwp = save(&core, mode);
        assert_eq!(bin_data_entries(&hwp), 2, "{mode:?}: BinData 항목");
    }
}
