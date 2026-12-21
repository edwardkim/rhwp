//! 고정형·관계형 회귀. 문서 #1297·#1298의 HWPX 도형 링크와 글 편집 속성을 두 번 저장해 대조한다.
//! 주석 갱신 2026-12-22T01:59:04+09:00 (새 파일).
//! 2026-12-22 공정위 156672384와 156686456의 첫 hp:container는 주소 뒤에 ;1;0;0;을 갖는다.
//! 3177360에서는 전체 17개 중 두 번째 구역의 3·5번째 drawText(다각형)만 editable="1"이다.
//! 원본 XML 속성이 기준이다. 합성 구역에서 저장값만 검사하고 링크 실행이나 화면 배치는 다루지 않는다.

use rhwp::parser::hwpx::{parse_hwpx, section::parse_hwpx_section};
use rhwp::serializer::hwpx::serialize_hwpx;
use rhwp::DocumentCore;
use std::io::Read;

fn check_two_saves(xml: &str, check: impl Fn(&roxmltree::Document<'_>)) {
    let mut blank = DocumentCore::new_empty();
    blank.create_blank_document_native().unwrap();
    let mut doc = blank.document().clone();
    doc.sections = vec![parse_hwpx_section(xml).unwrap()];
    for _ in 0..2 {
        let bytes = serialize_hwpx(&doc).unwrap();
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(&bytes)).unwrap();
        let mut saved = String::new();
        archive
            .by_name("Contents/section0.xml")
            .unwrap()
            .read_to_string(&mut saved)
            .unwrap();
        let tree = roxmltree::Document::parse(&saved).unwrap();
        check(&tree);
        doc = parse_hwpx(&bytes).unwrap();
    }
}

#[test]
fn group_and_children_keep_independent_links_on_repeated_save() {
    let xml = r#"<hs:sec xmlns:hp="http://www.hancom.co.kr/hwpml/2011/paragraph"
        xmlns:hs="http://www.hancom.co.kr/hwpml/2011/section">
        <hp:p id="0" paraPrIDRef="0" styleIDRef="0"><hp:run charPrIDRef="0">
        <hp:container id="10" href="http://www.korea.kr;1;0;0;">
            <hp:container id="11" href="" groupLevel="1">
                <hp:rect id="12" href="https://example.org/?a=1&amp;b=한글;0;1;0;" groupLevel="2"></hp:rect>
                <hp:line id="13" href="선;0;0;0;" groupLevel="2"></hp:line>
            </hp:container>
            <hp:polygon id="14" href="a&amp;b&quot;c&#10;d" groupLevel="1"></hp:polygon>
            <hp:rect id="15" groupLevel="1"></hp:rect>
        </hp:container>
        <hp:ole id="16" instid="16" href="문서;1;0;0;"></hp:ole>
        <hp:t/></hp:run></hp:p></hs:sec>"#;
    check_two_saves(xml, |tree| {
        let links: Vec<_> = tree
            .descendants()
            .filter_map(|el| {
                let tag = el.tag_name().name();
                matches!(tag, "container" | "rect" | "line" | "polygon" | "ole")
                    .then(|| (tag, el.attribute("href").unwrap()))
            })
            .collect();
        assert_eq!(
            links,
            [
                ("container", "http://www.korea.kr;1;0;0;"),
                ("container", ""),
                ("rect", "https://example.org/?a=1&b=한글;0;1;0;"),
                ("line", "선;0;0;0;"),
                ("polygon", "a&b\"c\nd"),
                ("rect", ""),
                ("ole", "문서;1;0;0;"),
            ]
        );
    });
}

#[test]
fn editable_is_local_to_each_text_box() {
    let mut xml = String::from(
        r#"<hs:sec xmlns:hp="http://www.hancom.co.kr/hwpml/2011/paragraph"
        xmlns:hs="http://www.hancom.co.kr/hwpml/2011/section">
        <hp:p id="0" paraPrIDRef="0" styleIDRef="0"><hp:run charPrIDRef="0">"#,
    );
    for (id, (tag, attr)) in [
        ("polygon", r#"editable="1""#),
        ("polygon", r#"editable="0""#),
        ("rect", r#"editable="true""#),
        ("rect", ""),
        ("polygon", r#"editable="false""#),
    ]
    .iter()
    .enumerate()
    {
        xml.push_str(&format!(
            r#"<hp:{tag} id="{id}"><hp:drawText {attr}>
            <hp:subList><hp:p id="1" paraPrIDRef="0" styleIDRef="0">
              <hp:run charPrIDRef="0"><hp:t>글{id}</hp:t></hp:run>
            </hp:p></hp:subList></hp:drawText></hp:{tag}>"#
        ));
    }
    xml.push_str("<hp:t/></hp:run></hp:p></hs:sec>");
    check_two_saves(&xml, |tree| {
        let values: Vec<_> = tree
            .descendants()
            .filter(|el| el.tag_name().name() == "drawText")
            .map(|el| {
                (
                    el.parent_element().unwrap().tag_name().name(),
                    el.descendants()
                        .find(|n| n.has_tag_name("t"))
                        .unwrap()
                        .text()
                        .unwrap(),
                    el.attribute("editable").unwrap(),
                )
            })
            .collect();
        assert_eq!(
            values,
            [
                ("polygon", "글0", "1"),
                ("polygon", "글1", "0"),
                ("rect", "글2", "1"),
                ("rect", "글3", "0"),
                ("polygon", "글4", "0"),
            ]
        );
    });
}
