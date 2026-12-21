//! 고정형·관계형 회귀. 문서 #1295의 분기별 고정 줄 간격 단위와 홀수 정밀도를 확인한다.
//! 주석 갱신 2026-12-22T02:08:27+09:00 (새 파일).
//! 2026-12-22 통영시 21914167의 원본 header.xml에서 문단 모양 34~37의 case는
//! 390 CHAR, default는 781 HWPUNIT다. XML 저장 계약만 검사하며 화면 줄 높이를 고정하지 않는다.

use rhwp::model::style::{LineSpacingType, ParaShape, ParaShapeMods};
use rhwp::parser::hwpx::header::parse_hwpx_header;
use rhwp::DocumentCore;
use std::io::Read;

fn spacing(unit: &str) -> ParaShape {
    let xml = format!(
        r#"<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head"
        xmlns:hp="http://www.hancom.co.kr/hwpml/2011/paragraph">
        <hh:paraPr id="0" borderFillIDRef="1"><hp:switch>
          <hp:case hp:required-namespace="http://www.hancom.co.kr/hwpml/2016/HwpUnitChar">
            <hh:lineSpacing type="FIXED" value="390" unit="{unit}"/>
          </hp:case>
          <hp:default><hh:lineSpacing type="FIXED" value="781" unit="HWPUNIT"/></hp:default>
        </hp:switch></hh:paraPr></hh:head>"#
    );
    parse_hwpx_header(&xml).unwrap().0.para_shapes.remove(0)
}

fn check_units(shape: ParaShape, expected: [(&str, &str); 2]) {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.document_mut().doc_info.para_shapes[0] = shape;
    for _ in 0..2 {
        let bytes = core.export_hwpx_native().unwrap();
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(&bytes)).unwrap();
        let mut saved = String::new();
        archive
            .by_name("Contents/header.xml")
            .unwrap()
            .read_to_string(&mut saved)
            .unwrap();
        let tree = roxmltree::Document::parse(&saved).unwrap();
        let para = tree
            .descendants()
            .find(|p| p.has_tag_name("paraPr") && p.attribute("id") == Some("0"))
            .unwrap();
        for (branch, (value, unit)) in ["case", "default"].into_iter().zip(expected) {
            let item = para
                .descendants()
                .find(|el| el.has_tag_name(branch))
                .unwrap()
                .children()
                .find(|el| el.has_tag_name("lineSpacing"))
                .unwrap();
            assert_eq!(item.attribute("type"), Some("FIXED"));
            assert_eq!(item.attribute("value"), Some(value));
            assert_eq!(item.attribute("unit"), Some(unit));
        }
        core = DocumentCore::from_bytes(&bytes).unwrap();
    }
}

#[test]
fn case_unit_is_independent_of_default_precision() {
    let chars = spacing("CHAR");
    let physical = spacing("HWPUNIT");
    assert_eq!(chars.line_spacing_type, LineSpacingType::Fixed);
    assert_eq!(chars.line_spacing, 781);
    assert_eq!(chars.line_spacing, physical.line_spacing);
    check_units(chars.clone(), [("390", "CHAR"), ("781", "HWPUNIT")]);
    check_units(physical.clone(), [("390", "HWPUNIT"), ("781", "HWPUNIT")]);
    assert_ne!(chars, physical);
}

#[test]
fn only_changing_spacing_resets_the_saved_case_unit() {
    let original = spacing("CHAR");
    let changed = ParaShapeMods {
        indent: Some(200),
        ..Default::default()
    }
    .apply_to(&original);
    check_units(changed, [("390", "CHAR"), ("781", "HWPUNIT")]);
    let changed = ParaShapeMods {
        line_spacing: Some(920),
        ..Default::default()
    }
    .apply_to(&original);
    check_units(changed, [("460", "HWPUNIT"), ("920", "HWPUNIT")]);
}
