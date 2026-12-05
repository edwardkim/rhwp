//! 관계형: HWP5 OLE 테두리를 고친 뒤 HWP 저장본의 OLE 레코드와 다시 연 테두리를 검사한다.
//! 주석 갱신: 2026-12-05 (KST). 렌더러·조판 코드는 바꾸지 않아 새 시각 측정은 없다.
//!
//! [#9893] HWP5 파서는 26바이트 `HWPTAG_SHAPE_COMPONENT_OLE` 를 속성·extent 뒤
//! BinData ID(UINT16)·테두리 색·두께·속성으로 읽는다. 저장기는 raw 봉인이 테두리를
//! 보지 않아 옛 레코드를 그대로 썼고, 봉인이 깨질 때 만드는 레코드는 BinData ID 를
//! UINT32 로 써 테두리 자리를 0 으로 채웠다. 그래서 테두리 편집이 저장에서 사라졌다.
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::shape::{OleShape, ShapeObject};

/// 본문 문단 0 컨트롤 2가 OLE 차트, 30바이트 OLE 레코드 (#7406 표본)
const OLE_CHART: &str = "samples/issue7406/7406_OLE__CHART.hwp";

const BORDER: &str = r#"{"borderColor":204,"borderWidth":62,"lineType":2,"lineEndShape":1}"#;

fn open(rel: &str) -> DocumentCore {
    let bytes = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(rel))
        .unwrap_or_else(|e| panic!("read {rel}: {e}"));
    DocumentCore::from_bytes(&bytes).expect("표본 열기")
}

fn ole(core: &DocumentCore) -> OleShape {
    match &core.document().sections[0].paragraphs[0].controls[2] {
        Control::Shape(shape) => match &**shape {
            ShapeObject::Ole(ole) => (**ole).clone(),
            other => panic!("OLE 아님: {other:?}"),
        },
        other => panic!("도형 아님: {other:?}"),
    }
}

/// (색, 두께, 속성)
fn border(ole: &OleShape) -> (u32, i32, u32) {
    let b = &ole.drawing.border_line;
    (b.color, b.width, b.attr)
}

fn bordered() -> DocumentCore {
    let mut core = open(OLE_CHART);
    core.set_shape_properties_native(0, 0, 2, BORDER)
        .expect("테두리 쓰기");
    core
}

#[test]
fn ole_border_edit_survives_hwp_save() {
    let core = bordered();
    let edited = ole(&core);
    assert_eq!(border(&edited).0, 204);
    assert_eq!(border(&edited).1, 62);

    for (label, saved) in [
        ("native", core.export_hwp_native().expect("HWP 저장")),
        (
            "adapter",
            core.export_hwp_with_adapter().expect("adapter 저장"),
        ),
    ] {
        let reopened = ole(&DocumentCore::from_bytes(&saved).expect("다시 열기"));
        assert_eq!(border(&reopened), border(&edited), "{label}");
        assert_eq!(
            reopened.bin_data_id, edited.bin_data_id,
            "{label} BinData ID"
        );
        assert_eq!(
            (reopened.extent_x, reopened.extent_y),
            (edited.extent_x, edited.extent_y),
            "{label} extent"
        );
    }
}

#[test]
fn ole_border_edit_survives_a_second_save() {
    let saved = bordered().export_hwp_native().expect("HWP 저장");
    let first = DocumentCore::from_bytes(&saved).expect("다시 열기");
    let twice = DocumentCore::from_bytes(&first.export_hwp_native().expect("다시 저장"))
        .expect("두 번째 다시 열기");
    assert_eq!(border(&ole(&twice)), border(&ole(&first)));
}

#[test]
fn untouched_ole_record_is_written_as_read() {
    let core = open(OLE_CHART);
    let before = ole(&core);
    assert_eq!(before.raw_tag_data.len(), 30);
    let reopened =
        DocumentCore::from_bytes(&core.export_hwp_native().expect("HWP 저장")).expect("다시 열기");
    assert_eq!(ole(&reopened).raw_tag_data, before.raw_tag_data);
}
