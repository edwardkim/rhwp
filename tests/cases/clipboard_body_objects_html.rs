//! 관계형: 본문 선택을 HTML 로 내보낼 때 글 사이의 표·그림과 그 순서를 보존하는지 검사한다.
//! 메모리에서 만든 문서의 공개 API 계약이며 px 좌표나 쪽수를 고정하지 않는다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;

const PNG: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR4nGP4z8DwHwAFAAH/iZk9HQAAAABJRU5ErkJggg==";

fn document(html: &str) -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.paste_html_native(0, 0, 0, html).unwrap();
    core
}

fn length(core: &DocumentCore, para: usize) -> usize {
    core.document().sections[0].paragraphs[para]
        .text
        .chars()
        .count()
}

fn export(core: &DocumentCore, start: (usize, usize), end: (usize, usize)) -> String {
    core.export_selection_html_native(0, start.0, start.1, end.0, end.1)
        .unwrap()
}

/// `needles` 가 `html` 에 적힌 순서대로 한 번씩만 나온다.
fn assert_order(html: &str, needles: &[&str]) {
    let mut from = 0;
    for needle in needles {
        assert_eq!(html.matches(needle).count(), 1, "{needle}: {html}");
        from += html[from..]
            .find(needle)
            .unwrap_or_else(|| panic!("{needle} 순서: {html}"));
    }
}

#[test]
fn body_selection_exports_table_and_picture_between_text() {
    let core = document(&format!(
        "<p>머리글</p><table border=\"1\"><tr><td>칸하나</td><td>칸둘</td></tr></table>\
         <p>앞<img src=\"data:image/png;base64,{PNG}\" width=\"20\" height=\"20\">뒤</p><p>꼬리글</p>"
    ));
    let last = core.document().sections[0].paragraphs.len() - 1;
    let html = export(&core, (0, 0), (last, length(&core, last)));
    assert_order(
        &html,
        &[
            "머리글",
            "<table",
            "칸하나",
            "칸둘",
            "</table>",
            ">앞<",
            "<img ",
            ">뒤<",
            "꼬리글",
        ],
    );
}

#[test]
fn partial_selection_exports_only_pictures_inside_the_range() {
    let core = document(&format!(
        "<p>가나<img src=\"data:image/png;base64,{PNG}\" width=\"20\" height=\"20\">다라</p>"
    ));
    assert_eq!(length(&core, 0), 4);
    for (start, end, has_picture) in [(0, 1, false), (3, 4, false), (0, 2, false), (1, 3, true)] {
        let html = export(&core, (0, start), (0, end));
        assert_eq!(
            html.contains("<img "),
            has_picture,
            "{start}..{end}: {html}"
        );
    }
}

#[test]
fn objects_at_the_end_of_the_range_are_exported() {
    let core = document(&format!(
        "<p>끝<img src=\"data:image/png;base64,{PNG}\" width=\"20\" height=\"20\"></p>"
    ));
    assert_order(&export(&core, (0, 0), (0, 1)), &[">끝<", "<img "]);

    // 글자가 없는 표 문단에서 끝나는 선택
    let core = document("<p>앞</p><table border=\"1\"><tr><td>칸</td></tr></table>");
    let table = core.document().sections[0]
        .paragraphs
        .iter()
        .position(|paragraph| {
            paragraph
                .controls
                .iter()
                .any(|c| matches!(c, Control::Table(_)))
        })
        .unwrap();
    assert_eq!(length(&core, table), 0);
    assert_order(
        &export(&core, (0, 0), (table, 0)),
        &[">앞<", "<table", ">칸<"],
    );
}

#[test]
fn control_without_html_does_not_split_the_paragraph() {
    let mut core = document("<p>가나다</p>");
    core.insert_footnote_native(0, 0, 1).unwrap();
    let html = export(&core, (0, 0), (0, length(&core, 0)));
    assert_eq!(html.matches("<p ").count(), 1, "{html}");
    assert_order(&html, &["가나다"]);
}
