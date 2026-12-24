//! 고정형·관계형. 문서 #1278의 그림 꼭짓점이 명시적인 영 좌표와 생략을 구별해 저장되는지 검사한다.
//! 주석 갱신 2026-12-24T19:46:54+09:00.
//! 원본 XML에는 네 꼭짓점이 모두 (0, 0)인 imgRect가 3068005에 6개, 3248143에 40개, 3197903에 1개 있다.
//! 저장 필드만 검사하며 화면 좌표나 쪽수를 고정하지 않는다.

use rhwp::parser::hwpx::{parse_hwpx, section::parse_hwpx_section};
use rhwp::serializer::hwpx::{
    roundtrip::{diff_documents, IrDifference},
    serialize_hwpx,
};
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
        let xml = first_section(&bytes);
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

#[test]
fn explicit_zero_rect_differs_from_missing_geometry() {
    let zero = r#"<hp:imgRect><hc:pt0 x="0" y="0"/><hc:pt1 x="0" y="0"/>
        <hc:pt2 x="0" y="0"/><hc:pt3 x="0" y="0"/></hp:imgRect>"#;
    let nonzero = zero.replace(r#"pt2 x="0" y="0""#, r#"pt2 x="71" y="83""#);
    let missing = zero.replace(r#"pt3 x="0" y="0""#, r#"pt3 x="0""#);
    let malformed = zero.replace(r#"pt1 x="0""#, r#"pt1 x="bad""#);
    let items = picture(1, zero)
        + &picture(2, "")
        + &picture(3, &nonzero)
        + &picture(4, &missing)
        + &picture(5, &malformed);
    save_twice(&items, |tree| {
        let rects: Vec<_> = tree
            .descendants()
            .filter(|el| el.has_tag_name("imgRect"))
            .map(|rect| {
                rect.children()
                    .filter(|el| el.is_element())
                    .map(|pt| (pt.attribute("x").unwrap(), pt.attribute("y").unwrap()))
                    .collect::<Vec<_>>()
            })
            .collect();
        let fallback = [("0", "0"), ("900", "0"), ("900", "400"), ("0", "400")];
        let corners = [("0", "0"), ("0", "0"), ("71", "83"), ("0", "0")];
        assert_eq!(
            rects,
            [[("0", "0"); 4], fallback, corners, fallback, fallback]
        );
    });
    let edited = section(&picture(1, &nonzero));
    let original = section(&picture(1, zero));
    assert!(diff_documents(&original, &edited)
        .differences
        .iter()
        .any(|d| matches!(d, IrDifference::PictureSize {detail,..} if detail.contains("imgRect"))));
}

fn first_section(bytes: &[u8]) -> String {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let mut xml = String::new();
    archive
        .by_name("Contents/section0.xml")
        .unwrap()
        .read_to_string(&mut xml)
        .unwrap();
    xml
}

type Rect = Vec<(String, String)>;

// 파서와 저장기가 같은 값을 빠뜨려도 검출하도록 XML에서 직접 읽는다.
fn rects(bytes: &[u8]) -> Vec<Rect> {
    let xml = first_section(bytes);
    let tree = roxmltree::Document::parse(&xml).unwrap();
    tree.descendants()
        .filter(|node| node.has_tag_name("imgRect"))
        .map(|rect| {
            rect.children()
                .filter(|node| node.is_element())
                .map(|pt| {
                    let value = |key| pt.attribute(key).unwrap().to_string();
                    (value("x"), value("y"))
                })
                .collect()
        })
        .collect()
}

#[test]
fn original_picture_corners_survive_two_saves() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("samples");
    for (name, total, zero) in [
        ("pr10736/3068005.hwpx", 29, 6),
        ("pr10736/3248143.hwpx", 169, 40),
        ("docs1278/3197903.hwpx", 12, 1),
    ] {
        let bytes = std::fs::read(root.join(name)).unwrap();
        let original = rects(&bytes);
        let is_zero = |rect: &&Rect| rect.iter().all(|(x, y)| x == "0" && y == "0");
        assert_eq!(original.len(), total, "{name}");
        assert_eq!(original.iter().filter(is_zero).count(), zero, "{name}");
        let mut doc = parse_hwpx(&bytes).unwrap();
        for pass in 1..=2 {
            let saved = serialize_hwpx(&doc).unwrap();
            assert_eq!(rects(&saved), original, "{name} {pass}");
            doc = parse_hwpx(&saved).unwrap();
        }
    }
}
