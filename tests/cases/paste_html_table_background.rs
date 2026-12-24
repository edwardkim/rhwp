//! 관계형: HTML 표의 칸 배경이 표 전체 배경으로 번지지 않는지 저장 형식별로 검사한다.
//! 메모리에서 만든 문서의 공개 API 계약이며 px 좌표나 쪽수를 고정하지 않는다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::style::FillType;

const HTML: &str =
    "<table><tr><td style=\"background-color:#ffcc00;border:1px solid #000\">가</td>\
    <td style=\"border:1px solid #000\">나</td></tr></table>";

/// 표마다 (표 배경, 칸 배경들)
fn fills(core: &DocumentCore) -> Vec<(FillType, Vec<FillType>)> {
    let document = core.document();
    let fill = |id: u16| {
        document.doc_info.border_fills[id as usize - 1]
            .fill
            .fill_type
    };
    document.sections[0]
        .paragraphs
        .iter()
        .flat_map(|paragraph| &paragraph.controls)
        .filter_map(|control| match control {
            Control::Table(table) => Some((
                fill(table.border_fill_id),
                table.cells.iter().map(|c| fill(c.border_fill_id)).collect(),
            )),
            _ => None,
        })
        .collect()
}

#[test]
fn first_cell_background_does_not_become_the_table_background() {
    let expected = (FillType::None, vec![FillType::Solid, FillType::None]);
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.paste_html_native(0, 0, 0, HTML).unwrap();
    assert_eq!(fills(&core), std::slice::from_ref(&expected));

    // 색을 칠한 BorderFill 이 이미 있는 문서에 다시 붙여도 같다.
    core.paste_html_native(0, 0, 0, HTML).unwrap();
    assert_eq!(fills(&core), [expected.clone(), expected.clone()]);

    // 편집 → 저장 → 열기 → 재저장 → 열기
    for save in [
        DocumentCore::export_hwp_native,
        DocumentCore::export_hwpx_native,
    ] {
        let mut reopened = DocumentCore::from_bytes(&save(&core).unwrap()).unwrap();
        for _ in 0..2 {
            assert_eq!(fills(&reopened), [expected.clone(), expected.clone()]);
            reopened = DocumentCore::from_bytes(&save(&reopened).unwrap()).unwrap();
        }
    }
}

/// 칠이 없는 3번 BorderFill 은 전처럼 표에 쓴다. HWP 는 "색 없음"도 단색 채우기로 저장한다.
#[test]
fn transparent_third_border_fill_is_still_used_for_the_table() {
    let mut core =
        DocumentCore::from_bytes(include_bytes!("../../samples/hwp_table_test-m.hwp")).unwrap();
    let third = &core.document().doc_info.border_fills[2].fill;
    assert_eq!(third.fill_type, FillType::Solid);
    assert_eq!(third.solid.unwrap().background_color, 0xFFFF_FFFF);

    core.paste_html_native(0, 0, 0, HTML).unwrap();
    let pasted = core.document().sections[0]
        .paragraphs
        .iter()
        .flat_map(|paragraph| &paragraph.controls)
        .find_map(|control| match control {
            Control::Table(table) if table.cells[0].paragraphs[0].text == "가" => Some(table),
            _ => None,
        })
        .expect("pasted table");
    assert_eq!(pasted.border_fill_id, 3);
}
