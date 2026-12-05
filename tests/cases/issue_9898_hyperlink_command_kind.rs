//! #9898: 하이퍼링크 Command의 종류 필드와 책갈피 이름 공백.
//!
//! 주소가 `?`로 시작해도 종류 필드가 `1`(웹·파일 목적지)이면 책갈피 링크가 아니다.
//! 책갈피 링크의 이름은 앞뒤 공백까지 그대로 읽는다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::hyperlink::HyperlinkTarget;
use rhwp::document_core::DocumentCore;
use rhwp::model::hyperlink::{
    classify_destination, command_bookmark, command_uri, LinkDestinationKind,
};
use rhwp::paint::RenderProfile;

/// 0번 문단은 링크를 걸 글, 1번 문단은 책갈피 두 개를 담는다.
fn doc_with_bookmarks(names: [&str; 2]) -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, "링크 문단책갈피 문단")
        .unwrap();
    core.split_paragraph_native(0, 0, 5, None).unwrap();
    for (offset, name) in [(0, names[0]), (3, names[1])] {
        let result = core.add_bookmark_native(0, 1, offset, name).unwrap();
        assert!(result.contains("\"ok\":true"), "{result}");
    }
    core
}

fn roundtrips(core: &DocumentCore) -> Vec<DocumentCore> {
    [
        core.export_hwp_native().unwrap(),
        core.export_hwpx_native().unwrap(),
    ]
    .iter()
    .map(|bytes| DocumentCore::from_bytes(bytes).unwrap())
    .collect()
}

fn only_link(core: &DocumentCore) -> (u32, Option<String>, String) {
    let links = core
        .hyperlinks_native(&HyperlinkTarget::body(0, 0))
        .unwrap();
    assert_eq!(links.len(), 1, "{links:?}");
    let l = &links[0];
    (l.field_id, l.bookmark.clone(), l.uri.clone())
}

/// 첫 쪽에 그린 링크가 PDF에서 가리키는 주소.
fn pdf_targets(core: &DocumentCore) -> Vec<String> {
    core.page_hyperlinks_native(0, RenderProfile::Print)
        .unwrap()
        .iter()
        .map(|link| link.pdf_link().uri)
        .collect()
}

#[test]
fn a_query_address_link_stays_a_web_link() {
    let body = HyperlinkTarget::body(0, 0);
    let mut core = doc_with_bookmarks(["하나", "둘째"]);
    core.insert_hyperlink_native(&body, 0, 2, "?q").unwrap();
    let (_, bookmark, uri) = only_link(&core);
    assert_eq!((bookmark, uri.as_str()), (None, "?q"));
    assert_eq!(pdf_targets(&core), ["?q"]);

    for mut reopened in roundtrips(&core) {
        let (id, bookmark, uri) = only_link(&reopened);
        assert_eq!((bookmark, uri.as_str()), (None, "?q"));
        assert!(reopened.update_hyperlink_native(&body, id, "?r").unwrap());
        assert_eq!(only_link(&reopened).2, "?r");
    }
}

#[test]
fn a_bookmark_link_keeps_the_spaces_of_its_bookmark_name() {
    let body = HyperlinkTarget::body(0, 0);
    let mut core = doc_with_bookmarks(["  가 ", "가"]);
    core.insert_bookmark_hyperlink_native(&body, 0, 2, "  가 ")
        .unwrap();
    let expected = (Some("  가 ".to_string()), "?  가 ".to_string());
    let (_, bookmark, uri) = only_link(&core);
    assert_eq!((bookmark, uri), expected);
    assert_eq!(pdf_targets(&core), ["#  가 "]);
    assert_eq!(
        classify_destination("#  가 "),
        Some(LinkDestinationKind::DocumentAnchor)
    );
    assert_eq!(classify_destination("#  "), None);
    assert_eq!(classify_destination("https://example.com/ "), None);

    for mut reopened in roundtrips(&core) {
        let (id, bookmark, uri) = only_link(&reopened);
        assert_eq!((bookmark, uri), expected);
        // 앞뒤 공백이 있는 이름의 UTF-8 바이트는 PDF 이름 대상에 그대로 반영된다.
        let pdf = reopened.render_pages_pdf_native(&[0]).unwrap();
        assert!(String::from_utf8_lossy(&pdf).contains("/D /rhwp-anchor-2020eab08020"));
        #[cfg(feature = "native-skia")]
        {
            let pdf = reopened.render_pages_pdf_direct_native(&[0]).unwrap();
            assert!(String::from_utf8_lossy(&pdf).contains("/Dest /rhwp-anchor-2020eab08020"));
        }
        // 공백만 다른 다른 책갈피로 바꾸는 것은 변경이다.
        assert!(reopened
            .update_bookmark_hyperlink_native(&body, id, "가")
            .unwrap());
        assert_eq!(only_link(&reopened).1.as_deref(), Some("가"));
    }
}

#[test]
fn commands_without_a_web_kind_read_as_before() {
    assert_eq!(command_bookmark("?이름;0;0;0;").as_deref(), Some("이름"));
    assert_eq!(command_bookmark("?이름").as_deref(), Some("이름"));
    assert_eq!(command_bookmark("?q;1;0;0;"), None);
    assert_eq!(command_bookmark("?;0;0;0;"), None);
    assert_eq!(command_bookmark("?  ;0;0;0;"), None);
    assert_eq!(
        command_uri(r"https\://a.example ;1;0;0;"),
        "https://a.example"
    );
}
