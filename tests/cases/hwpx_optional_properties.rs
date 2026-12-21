//! 관계형·고정형 회귀. 그림·구역·필드·표의 HWPX 자식 소유 관계와 원본 설정값을 비교한다.
//! 주석 갱신 2026-12-22T04:50:00+09:00.
//! 2026-12-22 문서 #1284·#1283·#1282·#1274·#1272의 원본 13건에서 XML의 요소 순서·속성과 값을 확인했다.
//! 156643287의 광선 반경은 500, 156563143의 반사 거리는 39.370079, 3234393의 라벨은 2열 4행이다.
//! 저장과 재열기 검사로 화면이나 인쇄의 위치·색상은 판정하지 않는다.

use rhwp::parser::hwpx::{parse_hwpx, section::parse_hwpx_section};
use rhwp::serializer::hwpx::serialize_hwpx;
use rhwp::DocumentCore;
use std::io::Read;

fn section(items: &str) -> rhwp::model::document::Document {
    let xml = format!(
        r#"<hs:sec xmlns:hp="http://www.hancom.co.kr/hwpml/2011/paragraph"
        xmlns:hc="http://www.hancom.co.kr/hwpml/2011/core"
        xmlns:hs="http://www.hancom.co.kr/hwpml/2011/section">
      <hp:p id="0" paraPrIDRef="0" styleIDRef="0"><hp:run charPrIDRef="0">
        {items}<hp:t/></hp:run></hp:p></hs:sec>"#
    );
    let mut blank = DocumentCore::new_empty();
    blank.create_blank_document_native().unwrap();
    let mut doc = blank.document().clone();
    doc.sections = vec![parse_hwpx_section(&xml).unwrap()];
    doc
}

fn save_twice(items: &str, check: impl Fn(&roxmltree::Document<'_>)) {
    let mut doc = section(items);
    for _ in 0..2 {
        let bytes = serialize_hwpx(&doc).unwrap();
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(&bytes)).unwrap();
        let mut xml = String::new();
        archive
            .by_name("Contents/section0.xml")
            .unwrap()
            .read_to_string(&mut xml)
            .unwrap();
        check(&roxmltree::Document::parse(&xml).unwrap());
        doc = parse_hwpx(&bytes).unwrap();
    }
}

fn picture(id: u32, children: &str) -> String {
    format!(
        r#"<hp:pic id="{id}" instid="{id}">{children}<hc:img binaryItemIDRef=""/>
        <hp:sz width="900" height="400" widthRelTo="ABSOLUTE" heightRelTo="ABSOLUTE"/></hp:pic>"#
    )
}

fn child<'a, 'b>(parent: roxmltree::Node<'a, 'b>, tag: &str) -> roxmltree::Node<'a, 'b> {
    let mut matching = parent.children().filter(|x| x.has_tag_name(tag));
    let found = matching.next().unwrap_or_else(|| panic!("missing {tag}"));
    assert!(matching.next().is_none(), "duplicate {tag}");
    found
}

#[test]
fn effects_keep_color_transform_and_reflection_ranges_separate_from_picture_position() {
    let glow = r#"<hp:effects><hp:shadow style="OUTSIDE" alpha="0.5"/>
    <hp:glow alpha="0.5" radius="500"><hp:effectsColor type="RGB" schemeIdx="-1">
    <hp:rgb r="157" g="92" b="187"/><hp:effect type="SAT_MOD" value="1.75"/></hp:effectsColor></hp:glow>
    <hp:softEdge radius="120"/></hp:effects>"#;
    let reflection = r#"<hp:effects><hp:reflection alignStyle="BOTTOM_LEFT" radius="100"
        direction="90" distance="39.370079" rotationStyle="0" fadeDirection="90">
        <hp:skew x="0" y="0"/><hp:scale x="1" y="-1"/><hp:alpha start="0.62" end="1"/>
        <hp:pos start="0" end="0.28"/></hp:reflection></hp:effects>"#;
    let xml = picture(1, glow) + &picture(2, reflection) + &picture(3, "");
    save_twice(&xml, |doc| {
        let pics: Vec<_> = doc
            .descendants()
            .filter(|n| n.has_tag_name("pic"))
            .collect();
        assert_eq!(pics.len(), 3);
        let fx = child(pics[0], "effects");
        let order: Vec<_> = fx
            .children()
            .filter(|n| n.is_element())
            .map(|n| n.tag_name().name())
            .collect();
        assert_eq!(order, ["shadow", "glow", "softEdge"]);
        let glow = child(fx, "glow");
        assert_eq!(glow.attribute("radius"), Some("500"));
        let color = child(glow, "effectsColor");
        assert_eq!(child(color, "rgb").attribute("g"), Some("92"));
        let transform = child(color, "effect");
        assert_eq!(
            (transform.attribute("type"), transform.attribute("value")),
            (Some("SAT_MOD"), Some("1.75"))
        );
        let reflect = child(child(pics[1], "effects"), "reflection");
        assert_eq!(reflect.attribute("distance"), Some("39.370079"));
        assert_eq!(child(reflect, "scale").attribute("y"), Some("-1"));
        assert_eq!(child(reflect, "alpha").attribute("start"), Some("0.62"));
        assert_eq!(child(reflect, "pos").attribute("end"), Some("0.28"));
        assert!(!child(pics[1], "pos").has_attribute("end"));
        assert!(!child(pics[2], "effects").children().any(|n| n.is_element()));
    });
}

#[test]
fn section_and_picture_parameters_keep_their_own_nested_values() {
    let sec = r#"<hp:secPr><hp:parameterset name="539" cnt="1"><hp:listParam name="537" cnt="2">
    <hp:arrayParam name="614" cnt="2"><hp:integerParam name="4">-1</hp:integerParam>
    <hp:unsignedintegerParam name="5">16777215</hp:unsignedintegerParam></hp:arrayParam>
    <hp:bindataParam name="6"/></hp:listParam></hp:parameterset></hp:secPr>"#;
    let props = r#"<hp:parameterset name="539" cnt="1"><hp:listParam name="623" cnt="1">
    <hp:stringParam name="613" xml:space="preserve">링크&amp;&lt;한글&gt;<![CDATA[...]]></hp:stringParam></hp:listParam></hp:parameterset>"#;
    let items = sec.to_owned() + &picture(8, props) + &picture(9, "");
    save_twice(&items, |doc| {
        let root = doc.descendants().find(|n| n.has_tag_name("secPr")).unwrap();
        let set = child(root, "parameterset");
        assert!(set.range().end <= child(root, "grid").range().start);
        let list = child(set, "listParam");
        assert_eq!(list.attribute("name"), Some("537"));
        let array = child(list, "arrayParam");
        assert_eq!(child(array, "integerParam").text(), Some("-1"));
        assert_eq!(
            child(array, "unsignedintegerParam").text(),
            Some("16777215")
        );
        assert_eq!(child(list, "bindataParam").attribute("name"), Some("6"));
        let pics: Vec<_> = doc
            .descendants()
            .filter(|n| n.has_tag_name("pic"))
            .collect();
        let data = child(pics[0], "parameterset");
        let s = child(child(data, "listParam"), "stringParam");
        assert_eq!(s.text(), Some("링크&<한글>..."));
        assert_eq!(
            s.attribute(("http://www.w3.org/XML/1998/namespace", "space")),
            Some("preserve")
        );
        assert!(!pics[1].children().any(|n| n.has_tag_name("parameterset")));
    });
}

#[test]
fn presentation_gradient_stays_in_the_section_and_out_of_page_borders() {
    let src = r##"<hp:secPr><hp:presentation applyto="WholeDoc" invertText="1" soundIDRef="">
      <hc:fillBrush><hc:gradation type="LINEAR" colorNum="2">
      <hc:color value="#0000FF"/><hc:color value="#000000"/>
      </hc:gradation></hc:fillBrush></hp:presentation></hp:secPr>"##;
    save_twice(src, |doc| {
        let sec = doc.descendants().find(|n| n.has_tag_name("secPr")).unwrap();
        let show = child(sec, "presentation");
        assert_eq!(show.attribute("invertText"), Some("1"));
        assert_eq!(show.attribute("soundIDRef"), Some(""));
        let brush = child(show, "fillBrush");
        assert_eq!(
            brush.tag_name().namespace(),
            Some("http://www.hancom.co.kr/hwpml/2011/core")
        );
        let gradient = child(brush, "gradation");
        let colors: Vec<_> = gradient
            .children()
            .filter_map(|n| n.attribute("value"))
            .collect();
        assert_eq!(colors, ["#0000FF", "#000000"]);
        assert!(sec
            .children()
            .filter(|n| n.has_tag_name("pageBorderFill"))
            .all(|n| n.range().end <= show.range().start));
    });
}

#[test]
fn label_setup_follows_the_rows_of_the_owning_table() {
    let table = |label: &str| {
        format!(
            r#"<hp:tbl rowCnt="1" colCnt="1" borderFillIDRef="1"><hp:tr>
        <hp:tc borderFillIDRef="1"><hp:subList><hp:p><hp:run><hp:t>가</hp:t></hp:run></hp:p></hp:subList>
        <hp:cellAddr colAddr="0" rowAddr="0"/><hp:cellSpan colSpan="1" rowSpan="1"/>
        <hp:cellSz width="900" height="400"/></hp:tc></hp:tr>{label}</hp:tbl>"#
        )
    };
    let items = table("")
        + &table(r#"<hp:label topmargin="3908" boxwidth="28080" labelcols="2" labelrows="4"/>"#);
    save_twice(&items, |doc| {
        let tables: Vec<_> = doc
            .descendants()
            .filter(|n| n.has_tag_name("tbl"))
            .collect();
        assert_eq!(tables.len(), 2);
        assert!(!tables[0].children().any(|n| n.has_tag_name("label")));
        let label = child(tables[1], "label");
        assert!(child(tables[1], "tr").range().end <= label.range().start);
        assert_eq!(label.attribute("topmargin"), Some("3908"));
        assert_eq!(label.attribute("labelrows"), Some("4"));
    });
}

#[test]
fn parameter_set_nesting_respects_the_existing_list_limit() {
    let src = |n| {
        format!(
            r#"<hs:sec xmlns:hp="http://www.hancom.co.kr/hwpml/2011/paragraph" xmlns:hs="http://www.hancom.co.kr/hwpml/2011/section">
    <hp:p><hp:run><hp:secPr><hp:parameterset>{}{}</hp:parameterset></hp:secPr></hp:run></hp:p></hs:sec>"#,
            "<hp:arrayParam><hp:listParam>".repeat(n),
            "</hp:listParam></hp:arrayParam>".repeat(n)
        )
    };
    parse_hwpx_section(&src(16)).unwrap();
    assert!(parse_hwpx_section(&src(17)).is_err());
}

#[test]
fn field_meta_tag_follows_parameters_and_distinguishes_empty_from_missing() {
    let make = |id: u32, body: &str| {
        format!(
            r#"<hp:ctrl><hp:fieldBegin id="{id}" type="CLICK_HERE" name="본문" editable="1" dirty="1" fieldid="{id}">
            {body}</hp:fieldBegin></hp:ctrl><hp:t>가</hp:t><hp:ctrl><hp:fieldEnd beginIDRef="{id}"/></hp:ctrl>"#
        )
    };
    let command = r##"<hp:parameters cnt="1"><hp:integerParam name="Prop">9</hp:integerParam></hp:parameters><hp:metaTag>{"name":"#본문&amp;표"}</hp:metaTag>"##;
    let items = make(1, command) + &make(2, "<hp:metaTag/>") + &make(3, "");
    save_twice(&items, |doc| {
        let f: Vec<_> = doc
            .descendants()
            .filter(|n| n.has_tag_name("fieldBegin"))
            .collect();
        assert_eq!(f.len(), 3);
        assert_eq!(
            child(f[0], "metaTag").text(),
            Some(r##"{"name":"#본문&표"}"##)
        );
        assert!(child(f[0], "parameters").range().end <= child(f[0], "metaTag").range().start);
        assert_eq!(child(f[1], "metaTag").text(), None);
        assert!(!f[2].children().any(|n| n.has_tag_name("metaTag")));
    });
}

#[test]
fn verification_reports_changed_properties_without_exposing_their_contents() {
    use rhwp::serializer::hwpx::roundtrip::{diff_documents, IrDifference};
    let props = r#"<hp:parameterset><hp:stringParam name="613">민감한 링크</hp:stringParam></hp:parameterset>"#;
    let src = section(&picture(1, props));
    let dst = section(&picture(1, ""));
    let diff = diff_documents(&src, &dst);
    let found = diff
        .differences
        .iter()
        .find(|d| {
            matches!(
                d,
                IrDifference::HwpxProperty {
                    element: "parameterset",
                    ..
                }
            )
        })
        .unwrap();
    assert!(found.to_string().contains("pic"));
    assert!(!found.to_string().contains("민감한"));
}
