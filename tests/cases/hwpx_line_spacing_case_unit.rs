//! 관계형 회귀. 단독 탭 위치의 단위를 두 번 저장한 뒤에도 확인한다.
//! 주석 갱신 2026-12-29T01:20:13+09:00. 직전 변경 2026-12-22T15:48:56+09:00 aa48eda171f00e41910882e43202cd948a2b3451.
//! 고정형·관계형 회귀. 문서 #1295의 분기별 고정 줄 간격과 #1281의 탭 위치 단위와 홀수 정밀도를 확인한다.
//! 주석 갱신 2026-12-22T15:46:22+09:00. 직전 변경 2026-12-22T14:21:34+09:00 9b7c012f3606d8de0a572bc8383e9f599e4b7980.
//! 2026-12-22 원본 20556445·21364165의 탭 정의 4는 case 200 CHAR와 default 401을 포함한 다섯 쌍이다.
//! 2026-12-22 통영시 21914167의 원본 header.xml에서 문단 모양 34~37의 case는
//! 390 CHAR, default는 781 HWPUNIT이다. XML 저장 계약만 검사하며 화면 줄 높이를 고정하지 않는다.
//! HTML 붙여넣기 때 정렬이 바뀐 문단과 줄 간격을 지정한 문단의 단위를 재열기 후 구분한다.
//! 20556445의 탭 정의 4를 첫 문단에 선택하고 앞에 새 탭을 삽입한 사본에서 원래 다섯 위치의 단위를 대조한다.

use rhwp::model::style::{LineSpacingType, ParaShape, ParaShapeMods};
use rhwp::parser::hwpx::header::parse_hwpx_header;
use rhwp::DocumentCore;
use std::io::Read;

fn header_xml(bytes: &[u8]) -> String {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut xml = String::new();
    archive
        .by_name("Contents/header.xml")
        .unwrap()
        .read_to_string(&mut xml)
        .unwrap();
    xml
}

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
        let saved = header_xml(&bytes);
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

#[test]
fn mixed_tab_units_follow_each_item_and_keep_odd_default_positions() {
    let xml = r#"<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head"
        xmlns:hp="http://www.hancom.co.kr/hwpml/2011/paragraph"><hh:tabPr id="0">
        <hp:switch><hp:case hp:required-namespace="http://www.hancom.co.kr/hwpml/2016/HwpUnitChar">
            <hh:tabItem pos="200" type="LEFT" leader="NONE" unit="CHAR"/>
        </hp:case><hp:default><hh:tabItem pos="401" type="LEFT" leader="NONE"/></hp:default></hp:switch>
        <hp:switch><hp:case hp:required-namespace="http://www.hancom.co.kr/hwpml/2016/HwpUnitChar">
            <hh:tabItem pos="400" type="RIGHT" leader="SOLID" unit="HWPUNIT"/>
        </hp:case><hp:default><hh:tabItem pos="801" type="RIGHT" leader="SOLID"/></hp:default></hp:switch>
        </hh:tabPr></hh:head>"#;
    let (info, _) = parse_hwpx_header(xml).unwrap();
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.document_mut().doc_info.tab_defs = info.tab_defs;
    for _ in 0..2 {
        let tabs = &core.document().doc_info.tab_defs[0].tabs;
        assert_eq!(
            tabs.iter().map(|t| t.position).collect::<Vec<_>>(),
            [401, 801]
        );
        let bytes = core.export_hwpx_native().unwrap();
        let saved = header_xml(&bytes);
        let tree = roxmltree::Document::parse(&saved).unwrap();
        let items = tree
            .descendants()
            .filter(|p| p.has_tag_name("tabItem"))
            .map(|e| {
                (
                    e.parent().unwrap().tag_name().name(),
                    e.attribute("pos").unwrap(),
                    e.attribute("type").unwrap(),
                    e.attribute("leader").unwrap(),
                    e.attribute("unit"),
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(
            items,
            [
                ("case", "200", "LEFT", "NONE", Some("CHAR")),
                ("default", "401", "LEFT", "NONE", None),
                ("case", "400", "RIGHT", "SOLID", Some("HWPUNIT")),
                ("default", "801", "RIGHT", "SOLID", None)
            ]
        );
        core = DocumentCore::from_bytes(&bytes).unwrap();
    }
}

/// 저장기의 모델 변환을 거치지 않고 원본 XML의 정의 ID와 분기별 순서로 대조한다.
fn unit_rows(bytes: &[u8], property: &str) -> Vec<(String, String, String, Option<String>)> {
    let (owner, value) = match property {
        "lineSpacing" => ("paraPr", "value"),
        "tabItem" => ("tabPr", "pos"),
        _ => unreachable!(),
    };
    let xml = header_xml(bytes);
    let tree = roxmltree::Document::parse(&xml).unwrap();
    tree.descendants()
        .filter(|node| node.has_tag_name(property))
        .map(|node| {
            let definition = node.ancestors().find(|p| p.has_tag_name(owner)).unwrap();
            (
                definition.attribute("id").unwrap().to_owned(),
                node.parent().unwrap().tag_name().name().to_owned(),
                node.attribute(value).unwrap().to_owned(),
                node.attribute("unit").map(str::to_owned),
            )
        })
        .collect()
}

#[test]
fn editing_the_original_forms_preserves_all_branch_units_twice() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("samples");
    for (file, property, count) in [
        ("docs1295/21914167.hwpx", "lineSpacing", 196),
        ("docs1281/20556445.hwpx", "tabItem", 182),
        ("docs1281/21364165.hwpx", "tabItem", 182),
    ] {
        let source = std::fs::read(root.join(file)).unwrap();
        let original = unit_rows(&source, property);
        assert_eq!(original.len(), count, "{file}");
        assert!(original
            .iter()
            .any(|(_, branch, _, unit)| { branch == "case" && unit.as_deref() == Some("CHAR") }));
        let mut core = DocumentCore::from_bytes(&source).unwrap();
        for pass in 1..=2 {
            core.insert_text_native(0, 0, 0, "검증").unwrap();
            let bytes = core.export_hwpx_native().unwrap();
            assert_eq!(unit_rows(&bytes, property), original, "{file} {pass}");
            core = DocumentCore::from_bytes(&bytes).unwrap();
            assert_eq!(
                core.get_text_range_native(0, 0, 0, pass * 2).unwrap(),
                "검증".repeat(pass),
                "{file} {pass}"
            );
        }
    }
}

#[test]
fn html_line_height_replaces_only_the_inherited_spacing_unit() {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.document_mut().doc_info.para_shapes[0] = spacing("CHAR");
    core.paste_html_native(
        0,
        0,
        0,
        r#"<p>앞</p><p style="text-align:center">정렬</p><p style="line-height:200%">비율</p><p style="line-height:20px">고정</p><p>뒤</p>"#,
    )
    .unwrap();

    for _ in 0..2 {
        let bytes = core.export_hwpx_native().unwrap();
        let xml = header_xml(&bytes);
        let tree = roxmltree::Document::parse(&xml).unwrap();
        core = DocumentCore::from_bytes(&bytes).unwrap();
        let paragraphs = &core.document().sections[0].paragraphs;
        for (text, kind, unit) in [
            ("정렬", "FIXED", "CHAR"),
            ("비율", "PERCENT", "HWPUNIT"),
            ("고정", "FIXED", "HWPUNIT"),
        ] {
            let para = paragraphs.iter().find(|p| p.text == text).unwrap();
            let id = para.para_shape_id.to_string();
            let owner = tree
                .descendants()
                .find(|node| {
                    node.has_tag_name("paraPr") && node.attribute("id") == Some(id.as_str())
                })
                .unwrap();
            let item = owner
                .descendants()
                .find(|node| {
                    node.has_tag_name("lineSpacing") && node.parent().unwrap().has_tag_name("case")
                })
                .unwrap();
            assert_eq!(item.attribute("type"), Some(kind), "{text}");
            assert_eq!(item.attribute("unit"), Some(unit), "{text}");
        }
    }
}

#[test]
fn inserting_a_tab_preserves_the_units_of_the_other_positions() {
    let source =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/docs1281/20556445.hwpx");
    let mut core = DocumentCore::from_bytes(&std::fs::read(source).unwrap()).unwrap();
    // 원본의 탭 정의 4를 참조하는 문단 모양을 선택한 뒤 맨 앞에 탭을 추가한다.
    let shape_id = core
        .document()
        .doc_info
        .para_shapes
        .iter()
        .position(|p| p.tab_def_id == 4)
        .unwrap();
    core.document_mut().sections[0].paragraphs[0].para_shape_id = shape_id as u16;
    core.apply_para_format_native(
        0,
        0,
        r#"{"tabStops":[
            {"position":100,"type":1,"fill":1},
            {"position":401,"type":0,"fill":0},
            {"position":801,"type":0,"fill":0},
            {"position":1201,"type":0,"fill":0},
            {"position":1601,"type":0,"fill":0},
            {"position":2001,"type":0,"fill":0}
        ]}"#,
    )
    .unwrap();

    for _ in 0..2 {
        let bytes = core.export_hwpx_native().unwrap();
        core = DocumentCore::from_bytes(&bytes).unwrap();
        let shape = core.document().sections[0].paragraphs[0].para_shape_id;
        let id = core.document().doc_info.para_shapes[shape as usize]
            .tab_def_id
            .to_string();
        let rows = unit_rows(&bytes, "tabItem");
        let active = rows
            .iter()
            .filter(|row| row.0 == id)
            .map(|row| (row.1.as_str(), row.2.as_str(), row.3.as_deref()))
            .collect::<Vec<_>>();
        assert_eq!(
            active,
            [
                ("case", "50", Some("HWPUNIT")),
                ("default", "100", None),
                ("case", "200", Some("CHAR")),
                ("default", "401", None),
                ("case", "400", Some("CHAR")),
                ("default", "801", None),
                ("case", "600", Some("CHAR")),
                ("default", "1201", None),
                ("case", "800", Some("CHAR")),
                ("default", "1601", None),
                ("case", "1000", Some("CHAR")),
                ("default", "2001", None),
            ]
        );
    }
}

#[test]
fn direct_right_tab_uses_document_units_once_across_saves() {
    let xml = r#"<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head">
      <hh:tabPr id="0"><hh:tabItem pos="15001" type="RIGHT" leader="CIRCLE"/></hh:tabPr>
    </hh:head>"#;
    let (info, _) = parse_hwpx_header(xml).unwrap();
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.document_mut().doc_info.tab_defs = info.tab_defs;
    for _ in 0..2 {
        let tabs = &core.document().doc_info.tab_defs[0].tabs;
        assert_eq!(tabs.len(), 1);
        assert_eq!(tabs[0].position, 15001 * 2);
        let bytes = core.export_hwpx_native().unwrap();
        let header = header_xml(&bytes);
        let tree = roxmltree::Document::parse(&header).unwrap();
        let item = tree
            .descendants()
            .find(|e| e.has_tag_name("tabItem"))
            .unwrap();
        assert_eq!(item.attribute("type"), Some("RIGHT"));
        assert_eq!(item.attribute("leader"), Some("CIRCLE"));
        core = DocumentCore::from_bytes(&bytes).unwrap();
    }
    assert_eq!(
        core.document().doc_info.tab_defs[0].tabs[0].position,
        15001 * 2
    );
}
