//! #8701 저장된 부모 관계를 불러온 뒤의 스타일 재정의와 잘못된 연결의 격리.
//! 주석 갱신 2026-12-31T18:54:10+09:00 · 원 PR #10922의 비공개 맵 검사 대신 저장 스트림과 공개 편집 명령을 사용한다.
//! 합성 문서의 속성만 비교하므로 쪽 좌표와 인쇄본 판정은 해당하지 않는다.
use rhwp::model::style::UnderlineType;
use rhwp::DocumentCore;
use serde_json::{json, Value};

fn with_links(links: Value) -> (DocumentCore, [u32; 4]) {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    let ids = ["부모", "자식", "손자", "옆 스타일"].map(|name| {
        let id = core.create_style_native(&json!({"name":name}).to_string());
        u32::try_from(id).unwrap()
    });
    let streams = &mut core.document_mut().extra_streams;
    streams.retain(|(name, _)| name != "/RhwpStyleLinks");
    streams.push((
        "/RhwpStyleLinks".into(),
        serde_json::to_vec(&links).unwrap(),
    ));
    (core, ids)
}

fn link(parent: &str) -> Value {
    json!({"parent":parent, "character":[], "paragraph":[]})
}

#[test]
fn aliases_share_the_same_override_even_after_reading_an_older_link() {
    for fonts in [
        json!({"fontIds":[1,1,1,1,1,1,1]}),
        json!({"fontSlotIds":[1,null,null,null,null,null,null]}),
    ] {
        let mut old = link("부모");
        old["character"] = json!(["fontId"]);
        let (mut core, [parent, child, grandchild, _]) =
            with_links(json!({"자식":old,"손자":link("자식")}));
        assert!(core.update_style_shapes_native(child, r#"{"underline":false}"#, "{}"));
        let shape = |core: &DocumentCore, id: u32| {
            let info = &core.document().doc_info;
            info.char_shapes[info.styles[id as usize].char_shape_id as usize].clone()
        };
        let original = shape(&core, child).font_ids;
        let mut change = fonts;
        change["underlineType"] = json!("Top");
        change["bold"] = json!(true);
        assert!(core.update_style_shapes_native(parent, &change.to_string(), "{}"));
        assert_eq!(shape(&core, parent).underline_type, UnderlineType::Top);
        assert_eq!(shape(&core, parent).font_ids[0], 1);
        for id in [child, grandchild] {
            let style = shape(&core, id);
            assert!(style.bold);
            assert_eq!(style.underline_type, UnderlineType::None);
            assert_eq!(style.font_ids, original);
        }
    }
}

#[test]
fn invalid_links_do_not_propagate_or_hide_other_families() {
    let (mut core, [parent, child, grandchild, other]) = with_links(json!({
        "부모":link("자식"), "자식":link("부모"), "손자":link("옆 스타일"), "없는 자식":link("옆 스타일")
    }));
    let base = |core: &DocumentCore, id: u32| {
        let detail: Value = serde_json::from_str(&core.get_style_detail_native(id)).unwrap();
        detail["baseStyleId"].as_u64()
    };
    for id in [parent, child] {
        assert_eq!(base(&core, id), None);
    }
    assert_eq!(base(&core, grandchild), Some(u64::from(other)));
    core.document_mut().doc_info.styles[grandchild as usize].style_type = 1;
    assert_eq!(base(&core, grandchild), None);
    let (core, [_, child, _, _]) = with_links(json!({"자식":link("자식")}));
    assert_eq!(base(&core, child), None);
}
