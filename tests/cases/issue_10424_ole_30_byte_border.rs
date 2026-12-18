//! 고정형·관계형: 한글 2022 가 저장한 30바이트 OLE 레코드(`HWPTAG_SHAPE_COMPONENT_OLE`)에서 BinData ID
//! 와 테두리 선을 26바이트 레코드와 같은 배치로 읽어, HWPX 로 저장한 `<hp:ole>` 의 테두리 색·굵기·종류가
//! 한글 2022 저장본과 같고(고정형) 개체 참조가 저장한 BinData 를 가리키는지, HWP 로 다시 저장해도 원래
//! 레코드와 값이 그대로인지(관계형) 검사한다.
//! 주석 갱신: 2026-12-18 19:05 KST (+09:00). 새 파일이다.
//! 시각 측정: 비해당. 저장한 HWPX 의 속성과 모델 값만 검사하며 화면 좌표는 고정하지 않는다. 렌더러의
//! OLE 바깥 테두리 그리기(`raw_tag_data.len() == 26` 조건)는 바꾸지 않았다.
//!
//! 입력: `tests/fixtures/issue_10424/ole_border.hwp` — 한글 2022 로 만든 합성 문서(한셀 OLE 1개, 테두리
//! 빨강 `#FF0000`·283HU·실선, 작성자 정보 지움). OLE 레코드는 30바이트
//! `01000100 2f750000 d30f0000 0100 ff000000 1b010000 01000000 efc2a03f` 이다.
//!
//! 고정형 기대값: 2026-12-16 같은 문서를 한글 2022 가 직접 HWPX 로 저장한 `<hp:ole>` 의
//! `<hp:lineShape color="#FF0000" width="283" style="SOLID">` 와 BinData 1개(`binaryItemIDRef="ole1"`)다.
//! 수정 전 devel 은 BinData ID 를 `0x00FF_0001` 로 읽어 `binaryItemIDRef=""`, 테두리
//! `#000000`·0·`NONE` 으로 저장했다(#10424).
#![cfg(not(target_arch = "wasm32"))]

use std::io::Read;

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::shape::{OleShape, ShapeObject};

fn open_fixture() -> DocumentCore {
    let path = format!(
        "{}/tests/fixtures/issue_10424/ole_border.hwp",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    DocumentCore::from_bytes(&bytes).expect("open fixture")
}

fn only_ole(core: &DocumentCore) -> &OleShape {
    let oles: Vec<&OleShape> = core
        .document()
        .sections
        .iter()
        .flat_map(|section| &section.paragraphs)
        .flat_map(|para| &para.controls)
        .filter_map(|control| match control {
            Control::Shape(shape) => match shape.as_ref() {
                ShapeObject::Ole(ole) => Some(ole.as_ref()),
                _ => None,
            },
            _ => None,
        })
        .collect();
    assert_eq!(oles.len(), 1, "견본의 OLE 는 1개다");
    oles[0]
}

fn zip_text(archive: &mut zip::ZipArchive<std::io::Cursor<&[u8]>>, name: &str) -> String {
    let mut text = String::new();
    archive
        .by_name(name)
        .unwrap_or_else(|e| panic!("{name}: {e}"))
        .read_to_string(&mut text)
        .expect("utf-8 part");
    text
}

/// `tag` 의 첫 요소에서 `name` 속성 값.
fn attr<'a>(xml: &'a str, tag: &str, name: &str) -> &'a str {
    let start = xml
        .find(&format!("<{tag} "))
        .unwrap_or_else(|| panic!("{tag}"));
    let element = &xml[start..start + xml[start..].find('>').expect("tag end")];
    let key = format!(" {name}=\"");
    let at = element.find(&key).unwrap_or_else(|| panic!("{tag} {name}")) + key.len();
    &element[at..at + element[at..].find('"').expect("attr end")]
}

#[test]
fn thirty_byte_record_reads_bin_data_id_and_border() {
    let core = open_fixture();
    let ole = only_ole(&core);
    assert_eq!(
        ole.raw_tag_data.len(),
        30,
        "견본은 한글 2022 의 30바이트 레코드다"
    );
    let bin_ids: Vec<u16> = core
        .document()
        .doc_info
        .bin_data_list
        .iter()
        .map(|bin| bin.storage_id)
        .collect();
    assert_eq!(bin_ids, vec![1]);
    assert_eq!(
        ole.bin_data_id, 1,
        "u16 BinData ID — 테두리 색이 섞이면 안 된다"
    );
    // COLORREF 0x00BBGGRR: 빨강
    assert_eq!(ole.drawing.border_line.color, 0x0000_00ff);
    assert_eq!(ole.drawing.border_line.width, 283);
    assert_eq!(ole.drawing.border_line.attr & 0x3f, 1, "선 종류 실선");
}

#[test]
fn hwpx_save_keeps_border_and_bin_data_reference_like_hancom_2022() {
    let hwpx = open_fixture().export_hwpx_native().expect("export hwpx");
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(hwpx.as_slice())).expect("zip");
    let section = zip_text(&mut archive, "Contents/section0.xml");
    let ole = &section[section.find("<hp:ole ").expect("hp:ole")..];
    let ole = &ole[..ole.find("</hp:ole>").expect("hp:ole end")];

    assert_eq!(attr(ole, "hp:lineShape", "color"), "#FF0000");
    assert_eq!(attr(ole, "hp:lineShape", "width"), "283");
    assert_eq!(attr(ole, "hp:lineShape", "style"), "SOLID");

    let item = attr(ole, "hp:ole", "binaryItemIDRef");
    assert!(
        !item.is_empty(),
        "개체 참조가 비면 한글이 BinData 를 버린다"
    );
    let manifest = zip_text(&mut archive, "Contents/content.hpf");
    let entry = &manifest[manifest
        .find(&format!("id=\"{item}\""))
        .unwrap_or_else(|| panic!("content.hpf 에 {item} 항목이 없다"))..];
    let href = attr(&format!("<opf:item {entry}"), "opf:item", "href").to_string();
    assert!(href.starts_with("BinData/"), "{href}");
    assert!(archive.by_name(&href).is_ok(), "{href} 가 저장돼야 한다");
}

#[test]
fn hwpx_reopen_keeps_border() {
    let hwpx = open_fixture().export_hwpx_native().expect("export hwpx");
    let reopened = DocumentCore::from_bytes(&hwpx).expect("reopen hwpx");
    let ole = only_ole(&reopened);
    assert_ne!(ole.bin_data_id, 0);
    assert_eq!(ole.drawing.border_line.color, 0x0000_00ff);
    assert_eq!(ole.drawing.border_line.width, 283);
    assert_eq!(ole.drawing.border_line.attr & 0x3f, 1);
}

#[test]
fn hwp_resave_keeps_the_record() {
    let original = open_fixture();
    let raw = only_ole(&original).raw_tag_data.clone();
    let hwp = original.export_hwp_native().expect("export hwp");
    let reopened = DocumentCore::from_bytes(&hwp).expect("reopen hwp");
    let ole = only_ole(&reopened);
    assert_eq!(
        ole.raw_tag_data, raw,
        "편집하지 않은 레코드는 30바이트 그대로 쓴다"
    );
    assert_eq!(ole.bin_data_id, 1);
    let (before, after) = (
        only_ole(&original).drawing.border_line,
        ole.drawing.border_line,
    );
    assert_eq!(
        (after.color, after.width, after.attr),
        (before.color, before.width, before.attr)
    );
}

// 한컴 2020 Print (ole_border-2020.pdf)에는 노란색 OLE 내용과 별도의 빨간 외곽선이 있다.
// 파싱한 30바이트 레코드의 선 속성이 기존 26바이트 미리보기와 같은 그리기 경로에 도달한다.
#[test]
fn thirty_byte_record_paints_its_outer_border() {
    use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

    fn has_preview_and_border(node: &RenderNode) -> bool {
        node.children.windows(2).any(|pair| {
            let [preview, border] = pair else {
                return false;
            };
            matches!(preview.node_type, RenderNodeType::RawSvg(_))
                && matches!(&border.node_type, RenderNodeType::Rectangle(rect)
                    if rect.style.stroke_color == Some(0x0000_00ff)
                        && rect.style.stroke_width > 0.0
                        && rect.style.fill_color.is_none())
                && preview.bbox.x == border.bbox.x
                && preview.bbox.y == border.bbox.y
                && preview.bbox.width == border.bbox.width
                && preview.bbox.height == border.bbox.height
        }) || node.children.iter().any(has_preview_and_border)
    }

    let core = open_fixture();
    let tree = core.build_page_render_tree(0).expect("OLE 1쪽 렌더 트리");
    assert!(
        has_preview_and_border(&tree.root),
        "미리보기와 같은 외곽의 빨간 테두리"
    );
}
