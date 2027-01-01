//! 관계형·고정형. #10643 쪽 영역의 읽기 순서와 본문·셀 소속을 검사한다.
//! 주석 갱신 2027-01-01T23:08:58+09:00. 직전 파일 변경 2026-12-31T23:23:13+09:00 (2fe0d3bd916bb3ea2915ecb316146f35c2b1258f).
//! - samples/2025 행정업무운영 편람(최종).hwp — 1쪽부터 16쪽 간격으로 영역 키의 유일성,
//!   전달 순서, 앵커와 셀 경로를 확인한다. 모든 쪽을 읽는 검사는 아니다.
//! - samples/issue5599_oracle/3191107_leave_request_form.hwpx — 1쪽의 ‘생년월일’ 노드 두 개가
//!   각각 중첩 셀 안에 있고 미주로 잘못 분류되지 않는지 검사한다.
//!
//! 합성 문서에서는 머리말·본문·주석·꼬리말의 순서와 노드 수, 수식과 캡션의 소속, 제목·목록 수준을 본다.
//! 이 검사는 전달된 영역과 고정한 노드 구조를 비교한다. 인쇄 좌표나 전쪽 실루엣 점수를 고정하지 않는다.
//! 통합 검토 기록 mydocs/pr/archives/pr_10922_review.md.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::queries::page_text::{
    PageText, PageTextLimits, PageTextRegion, PageTextRegionKind as Kind,
};
use rhwp::model::control::Control;
use rhwp::model::document::Document;
use rhwp::model::paragraph::Paragraph;
use rhwp::model::shape::Caption;
use rhwp::model::style::HeadType;
use rhwp::native_host::accessibility::{
    NativeAccessibilityLimitation as Limit, NativeAccessibilityRequest,
};
use rhwp::native_host::NativeDocumentSession;
use rhwp::DocumentCore;

const GUIDE: &str = "samples/2025 행정업무운영 편람(최종).hwp";

fn blank(text: &str) -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, text).unwrap();
    core
}

fn read(core: &DocumentCore, page: u32) -> PageText {
    core.page_text_ranges(
        page,
        &PageTextLimits {
            semantics: true,
            ..Default::default()
        },
    )
    .unwrap()
}

fn edit(core: &mut DocumentCore, change: impl FnOnce(&mut Document)) {
    let mut document = core.document().clone();
    change(&mut document);
    core.set_document(document);
}

fn caption(text: &str) -> Option<Caption> {
    let mut paragraph = Paragraph::new_empty();
    paragraph.insert_text_at(0, text);
    Some(Caption {
        max_width: 20_000,
        paragraphs: vec![paragraph],
        ..Default::default()
    })
}

fn region(page: &PageText, kind: Kind) -> &PageTextRegion {
    let mut found = page.regions.iter().filter(|region| region.kind == kind);
    let region = found.next().unwrap_or_else(|| panic!("{kind:?}: {page:?}"));
    assert!(found.next().is_none(), "{kind:?}가 둘 이상이다");
    region
}

/// 엔진이 준 순서로 읽은 글. 영역은 종류를 앞에 붙인다.
fn spoken(page: &PageText) -> Vec<String> {
    let mut lines = Vec::new();
    let mut regions = page.regions.iter().peekable();
    let say = |region: &PageTextRegion| {
        let texts = region.items.iter().map(|item| item.text.as_str());
        let text: Vec<_> = region.label.as_deref().into_iter().chain(texts).collect();
        format!("{:?}:{}", region.kind, text.join("|"))
    };
    for (index, node) in page.nodes.iter().enumerate() {
        while let Some(region) = regions.next_if(|region| region.node_index <= index) {
            lines.push(say(region));
        }
        if !node.text.is_empty() {
            lines.push(node.text.clone());
        }
    }
    lines.extend(regions.map(say));
    lines
}

fn add_picture(core: &mut DocumentCore, paragraph: usize, offset: usize, description: &str) {
    let mut png = Vec::new();
    image::DynamicImage::new_rgb8(2, 2)
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .unwrap();
    core.insert_picture_native(
        0,
        paragraph,
        offset,
        &[],
        &png,
        6_000,
        6_000,
        2,
        2,
        "png",
        description,
        None,
        None,
    )
    .unwrap();
}

#[test]
fn issue_10643_page_regions_surround_the_body_in_reading_order() {
    let mut core = blank("앞글😀뒷글");
    for (header, text) in [(true, "문서 머리말"), (false, "문서 꼬리말")] {
        core.create_header_footer_native(0, header, 0).unwrap();
        core.insert_text_in_header_footer_native(0, header, 0, 0, 0, text)
            .unwrap();
    }
    core.insert_footnote_native(0, 0, 3).unwrap();
    let control = core.document().sections[0].paragraphs[0]
        .controls
        .iter()
        .position(|control| matches!(control, Control::Footnote(_)))
        .unwrap();
    // 각주 문단은 자동 번호로 시작한다. 글은 그 뒤에 넣는다.
    core.insert_text_in_footnote_native(0, 0, control, 0, 1, "주석 글")
        .unwrap();

    let page = read(&core, 0);
    assert!(page.complete, "{:?}", page.limitations);
    let lines = spoken(&page);
    assert_eq!(lines.len(), 5, "{lines:?}");
    assert_eq!(lines[0], "Header:문서 머리말");
    assert_eq!(lines[1], "앞글😀뒷글");
    let reference = region(&page, Kind::NoteReference);
    let anchor = reference.anchor.as_ref().unwrap();
    assert!(anchor.inline);
    assert_eq!(anchor.position.scalar_offset, 3);
    assert_eq!(anchor.control as usize, control);
    let number = reference.label.as_deref().unwrap();
    assert!(number.contains('1'), "{number}");
    let note = &region(&page, Kind::Footnotes).items;
    assert_eq!(note.len(), 1);
    assert!(
        note[0].text.contains('1') && note[0].text.find('1') < note[0].text.find("주석 글"),
        "{note:?}"
    );
    assert_eq!(lines[4], "Footer:문서 꼬리말");
    assert!(page
        .regions
        .iter()
        .all(|region| !region.page_bounds.is_empty()));
}

#[test]
fn issue_10643_semantics_are_opt_in_and_only_on_the_first_response() {
    let mut core = blank("본문");
    core.create_header_footer_native(0, true, 0).unwrap();
    core.insert_text_in_header_footer_native(0, true, 0, 0, 0, "머리말")
        .unwrap();
    core.create_table_ex_native(0, 0, 2, 2, 2, false, None, None)
        .unwrap();
    let session = NativeDocumentSession::from_core(core);
    let mut request = NativeAccessibilityRequest {
        page: Some(0),
        ..Default::default()
    };
    let plain = session.accessibility_snapshot(&request, None).unwrap();
    assert_eq!(plain.limitations, [Limit::HeadersFooters]);
    let json = serde_json::to_value(&plain).unwrap();
    assert!(json.get("regions").is_none());
    assert!(json["nodes"][0].get("headingLevel").is_none());

    request.include_semantics = true;
    let whole = session.accessibility_snapshot(&request, None).unwrap();
    assert!(whole.complete, "{:?}", whole.limitations);
    assert_eq!(whole.nodes, plain.nodes, "본문 노드와 주소는 그대로다");
    request.max_nodes = 2;
    let first = session.accessibility_snapshot(&request, None).unwrap();
    assert_eq!(first.regions, whole.regions);
    request.node_offset = first.next_node_offset.unwrap();
    let second = session.accessibility_snapshot(&request, None).unwrap();
    assert!(second.regions.is_empty());

    // 문서 조회는 쪽에 그린 내용을 읽지 않으므로 계속 누락을 알린다.
    let document = NativeAccessibilityRequest {
        include_semantics: true,
        ..Default::default()
    };
    let document = session.accessibility_snapshot(&document, None).unwrap();
    assert_eq!(document.limitations, [Limit::HeadersFooters]);
}

#[test]
fn issue_10643_inline_equation_keeps_its_place_in_body_and_cell() {
    let mut core = blank("앞글😀뒷글");
    core.insert_equation_native(0, 0, 3, "x over y", 1_000, 0)
        .unwrap();
    let page = read(&core, 0);
    assert!(page.complete, "{:?}", page.limitations);
    let equation = region(&page, Kind::Equation);
    let anchor = equation.anchor.as_ref().unwrap();
    assert_eq!(equation.label.as_deref(), Some("x over y"));
    assert_eq!((anchor.position.scalar_offset, anchor.inline), (3, true));
    assert_eq!(page.nodes[0].text, "앞글😀뒷글");

    // 같은 수식 문단을 표 셀에 옮기면 셀 주소를 갖는다.
    let source = core.document().sections[0].paragraphs[0].clone();
    let mut core = blank("표");
    core.create_table_ex_native(0, 0, 1, 1, 2, false, None, None)
        .unwrap();
    edit(&mut core, |document| {
        let table = document.sections[0]
            .paragraphs
            .iter_mut()
            .flat_map(|paragraph| paragraph.controls.iter_mut())
            .find_map(|control| match control {
                Control::Table(table) => Some(table),
                _ => None,
            })
            .unwrap();
        let mut paragraph = source;
        paragraph
            .controls
            .retain(|control| matches!(control, Control::Equation(_)));
        table.cells[1].paragraphs = vec![paragraph];
    });
    let page = read(&core, 0);
    let equation = region(&page, Kind::Equation);
    let anchor = equation.anchor.as_ref().unwrap();
    assert_eq!(anchor.position.cell_path.len(), 1, "{anchor:?}");
    assert_eq!(anchor.position.cell_path[0].cell, 1);
    assert_eq!(
        (anchor.cell_layouts[0].row, anchor.cell_layouts[0].column),
        (0, 1)
    );
}

#[test]
fn issue_10643_captions_follow_their_picture_and_table() {
    let mut core = blank("본문");
    add_picture(&mut core, 0, 1, "그림입니다.\r\n원본 그림의 이름: a.png");
    add_picture(&mut core, 0, 2, "월별 매출");
    core.create_table_ex_native(0, 0, 0, 1, 1, false, None, None)
        .unwrap();
    edit(&mut core, |document| {
        for paragraph in &mut document.sections[0].paragraphs {
            for control in &mut paragraph.controls {
                match control {
                    Control::Picture(picture) if picture.common.description == "월별 매출" => {
                        picture.caption = caption("그림 1. 매출");
                    }
                    Control::Table(table) => {
                        table.caption = caption("표 1. 요약");
                        table.common.description = "요약 표".to_owned();
                        table.cells[0].paragraphs[0].insert_text_at(0, "셀 글");
                    }
                    _ => {}
                }
            }
        }
    });
    let page = read(&core, 0);
    assert!(page.complete, "{:?}", page.limitations);
    let labels: Vec<_> = page
        .regions
        .iter()
        .filter(|region| region.kind == Kind::Picture)
        .map(|region| region.label.as_deref())
        .collect();
    assert_eq!(labels.len(), 2, "{:?}", page.regions);
    assert!(labels.contains(&None) && labels.contains(&Some("월별 매출")));
    let owner = |region: &PageTextRegion| {
        let anchor = region.anchor.clone().unwrap();
        (anchor.position, anchor.control)
    };
    for (text, kind, label) in [
        ("그림 1. 매출", Kind::Picture, "월별 매출"),
        ("표 1. 요약", Kind::Table, "요약 표"),
    ] {
        let found: Vec<_> = page
            .regions
            .iter()
            .enumerate()
            .filter(|(_, region)| region.items.iter().any(|item| item.text == text))
            .collect();
        assert_eq!(found.len(), 1, "{text}: {:?}", page.regions);
        let (index, caption) = found[0];
        assert_eq!(caption.kind, Kind::Caption);
        let object = &page.regions[index - 1];
        assert_eq!(
            (object.kind, object.label.as_deref()),
            (kind, Some(label)),
            "캡션은 자기 개체 바로 뒤에 온다"
        );
        assert_eq!(owner(object), owner(caption));
    }
    assert!(page.nodes.iter().all(|node| !node.text.contains("요약")));
}

#[test]
fn issue_10643_outline_and_number_paragraphs_have_levels() {
    let mut core = blank("제목항목");
    core.split_paragraph_native(0, 0, 2, None).unwrap();
    edit(&mut core, |document| {
        for (index, (head_type, para_level)) in [(HeadType::Outline, 1), (HeadType::Bullet, 0)]
            .into_iter()
            .enumerate()
        {
            let paragraph = &mut document.sections[0].paragraphs[index];
            let mut shape = document.doc_info.para_shapes[paragraph.para_shape_id as usize].clone();
            shape.head_type = head_type;
            shape.para_level = para_level;
            paragraph.para_shape_id = document.doc_info.para_shapes.len() as u16;
            document.doc_info.para_shapes.push(shape);
        }
    });
    let page = read(&core, 0);
    let first = &page.nodes[0].structure;
    assert_eq!((first.heading_level, first.list_level), (Some(2), None));
    assert!(first.marker.is_some(), "화면에 그린 개요 번호: {first:?}");
    assert_eq!(page.nodes[0].text, "제목", "번호는 문단 글에 섞이지 않는다");
    let second = &page.nodes[1].structure;
    assert_eq!((second.heading_level, second.list_level), (None, Some(1)));
}

/// 실제 문서의 모든 쪽에서 영역 이름은 유일하고 순서와 주소는 본문 노드와 맞는다.
#[test]
fn issue_10643_guide_regions_are_unique_and_ordered() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(GUIDE);
    let core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    let mut kinds = std::collections::HashSet::new();
    for index in (0..core.page_count()).step_by(16) {
        let page = read(&core, index);
        assert!(!page.truncated, "{index}: {:?}", page.limitations);
        let mut keys = std::collections::HashSet::new();
        let mut previous = 0;
        for region in &page.regions {
            assert!(keys.insert(&region.key), "{index}: {}", region.key);
            assert!(
                previous <= region.node_index && region.node_index <= page.nodes.len(),
                "{index}쪽 이전 {previous}, 노드 {} {region:?}",
                page.nodes.len()
            );
            previous = region.node_index;
            kinds.insert(format!("{:?}", region.kind));
            if let Some(anchor) = &region.anchor {
                assert_eq!(anchor.position.cell_path.len(), anchor.cell_layouts.len());
            }
        }
    }
    assert!(
        kinds.contains("MasterPage") && kinds.contains("TextBox"),
        "{kinds:?}"
    );
}

/// 셀 안의 표는 문단 순번이 셀 기준이다. 본문 뒤의 미주로 잘못 읽으면 안 된다.
#[test]
fn issue_10643_nested_tables_stay_in_the_body() {
    let path = "samples/issue5599_oracle/3191107_leave_request_form.hwpx";
    let core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    let page = read(&core, 0);
    assert!(!page
        .regions
        .iter()
        .any(|region| region.kind == Kind::Endnotes));
    let births = page
        .nodes
        .iter()
        .filter(|node| node.text.split_whitespace().collect::<String>() == "생년월일")
        .collect::<Vec<_>>();
    assert_eq!(births.len(), 2);
    assert!(births.iter().all(|node| node.cell_layouts.len() >= 2));
}

/// 영역의 순번은 이어받은 응답까지 합친 노드 목록 기준이다. 전달하지 않는 문단은 세지 않는다.
#[test]
fn issue_10643_region_index_counts_delivered_nodes() {
    let mut core = blank("첫째");
    core.split_paragraph_native(0, 0, 2, None).unwrap();
    core.create_table_native(0, 1, 0, 1, 1).unwrap();
    let last = core.document().sections[0].paragraphs.len() - 1;
    core.insert_text_native(0, last, 0, "끝글").unwrap();
    add_picture(&mut core, last, 1, "설명");

    let page = read(&core, 0);
    let end = page
        .nodes
        .iter()
        .position(|node| node.text == "끝글")
        .unwrap();
    assert_eq!(region(&page, Kind::Picture).node_index, end + 1);

    let limits = PageTextLimits {
        semantics: true,
        max_nodes: 1,
        ..Default::default()
    };
    let first = core.page_text_ranges(0, &limits).unwrap();
    assert_eq!(first.nodes.len(), 1);
    assert_eq!(region(&first, Kind::Picture).node_index, end + 1);
}

/// 한글이 채운 종류와 원본 파일 정보는 대체 텍스트가 아니다.
#[test]
fn issue_10643_only_authored_descriptions_become_labels() {
    let mut core = blank("본문");
    add_picture(&mut core, 0, 1, "");
    for (description, expected) in [
        ("", None),
        ("그림입니다.", None),
        (
            "그림입니다.\r\n원본 그림의 이름: C:\\사진.jpg\r\n원본 그림의 크기: 가로 1pixel",
            None,
        ),
        ("This is Rectangles.", None),
        ("일차함수 그래프", Some("일차함수 그래프")),
        (
            "그림입니다.\n월별 매출\n원본 그림의 이름: a.png",
            Some("월별 매출"),
        ),
    ] {
        edit(&mut core, |document| {
            for control in document.sections[0]
                .paragraphs
                .iter_mut()
                .flat_map(|paragraph| &mut paragraph.controls)
            {
                if let Control::Picture(picture) = control {
                    picture.common.description = description.to_owned();
                }
            }
        });
        let page = read(&core, 0);
        let label = region(&page, Kind::Picture).label.as_deref();
        assert_eq!(label, expected, "{description}");
    }
}
