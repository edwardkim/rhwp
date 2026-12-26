//! 관계형·고정형. 쪽을 넘는 한 칸짜리 자식 표와 부모 조각의 상자 (#10862).
//! 주석 갱신: @@DATE@@ KST (새 파일)
//! 측정: @@MDATE@@, 한/글 2020 Print PDF와 96 DPI `silhouette_raw_match_percent`(색상 경계
//! 보정 전 2px 실루엣)로 비교했다. 전체 71쪽이고 `Native / fresh WASM` 순서다.
//! - 전쪽 최저: @@MIN@@ (수정 전 Native 72쪽)
//! @@ROWS@@
//! 반례 `samples/86712_regulatory_analysis.hwp`(전체 64쪽, 한/글 2024 Print)는 29쪽 관계만 본다.
//! - 29쪽 @@P29@@ (28쪽 @@P28@@는 수정 전부터 낮으며 이 검사에 쓰지 않는다)
//!
//! 증거: `mydocs/pr/assets/issue_10862/{native,wasm,base}/`.
//!
//! 견본은 공개된 규제영향분석서(49308)에서 작성자 정보와 그림을 자리표시로 바꾼 것이고 기준
//! PDF는 한/글 2020(11.0.0.9172)으로 Print했다. 바닥 기대값은 저장 줄 끝과 안·바깥 여백의 합이다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::model::paragraph::Paragraph;
use rhwp::wasm_api::HwpDocument;
use serde_json::Value;

const HU: f64 = 96.0 / 7200.0;
const SAMPLE: &str = "samples/issue10862/fugitive-dust-impact-analysis.hwp";

struct Node {
    kind: String,
    /// 이 노드를 감싼 표의 수
    depth: usize,
    text: String,
    top: f64,
    bottom: f64,
}

fn bytes() -> Vec<u8> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    std::fs::read(&path).expect("견본 읽기")
}

fn load() -> HwpDocument {
    HwpDocument::from_bytes(&bytes()).expect("견본 파싱")
}

/// `page`는 1부터 센다.
fn nodes(doc: &HwpDocument, page: u32) -> Vec<Node> {
    fn text(node: &Value) -> String {
        if node["type"] == "TextRun" {
            return node["text"].as_str().unwrap_or_default().to_string();
        }
        let children = node["children"].as_array().into_iter().flatten();
        children
            .filter(|c| c["type"] == "TextRun")
            .map(text)
            .collect()
    }
    fn walk(node: &Value, depth: usize, out: &mut Vec<Node>) {
        let edge = |key: &str| node["bbox"][key].as_f64().unwrap_or_default();
        let kind = node["type"].as_str().unwrap_or_default().to_string();
        let inner = depth + usize::from(kind == "Table");
        out.push(Node {
            kind,
            depth,
            text: text(node),
            top: edge("y"),
            bottom: edge("y") + edge("h"),
        });
        for child in node["children"].as_array().into_iter().flatten() {
            walk(child, inner, out);
        }
    }
    let tree = doc.get_page_render_tree(page - 1).expect("렌더 트리");
    let mut out = Vec::new();
    walk(&serde_json::from_str(&tree).expect("JSON"), 0, &mut out);
    out
}

fn line<'a>(page: &'a [Node], needle: &str) -> &'a Node {
    page.iter()
        .find(|n| n.kind == "TextLine" && n.text.contains(needle))
        .unwrap_or_else(|| panic!("「{needle}」 줄이 없다"))
}

/// 쪽에서 가장 아래에 있는 본문 표의 칸 아래끝.
fn frame_bottom(page: &[Node]) -> f64 {
    let cells = page.iter().filter(|n| n.kind == "Cell" && n.depth == 1);
    cells.map(|n| n.bottom).fold(0.0, f64::max)
}

/// 표 안에서 첫 줄이 `origin`에 저장된 문단을 찾는다.
fn after_closing_child(para: &mut Paragraph, origin: i32) -> Option<&mut Paragraph> {
    let tables = para
        .controls
        .iter_mut()
        .filter_map(|control| match control {
            Control::Table(table) => Some(table),
            _ => None,
        });
    for para in tables
        .flat_map(|table| &mut table.cells)
        .flat_map(|cell| &mut cell.paragraphs)
    {
        if para
            .line_segs
            .first()
            .is_some_and(|line| line.vertical_pos == origin)
        {
            return Some(para);
        }
        if let Some(found) = after_closing_child(para, origin) {
            return Some(found);
        }
    }
    None
}

fn assert_near(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= 0.5,
        "{what}: {actual:.2}, 기대 {expected:.2}"
    );
}

/// 전체 쪽수와 함께, 쪽 경계 앞뒤의 글이 한/글 Print와 같은 쪽에 한 번씩만 나온다.
#[test]
fn page_count_and_boundary_texts_match_hancom() {
    let doc = load();
    assert_eq!(doc.page_count(), 71, "한/글 2020 Print 전체 쪽수");
    for (page, last, first) in [
        (11, "건축물의 대수선공사 건수 및 금액", "연구자료 활용"),
        (14, "종합건설업의 농지정리", "건수를 적용(신고대상"),
        (16, "1.규제사무명", "14.원칙허용"),
        (
            26,
            "해당 규모 이상의 공동주택 수를 추정",
            "<층수별 동수 현황>",
        ),
        (30, "1.규제사무명", "14.원칙허용"),
        (40, "추정하여 배출 저감량 계산", "배출저감량(PM2.5, 추정치)"),
        (69, "지게차 4톤 가격을", "10,086,324천원"),
    ] {
        let (here, next) = (nodes(&doc, page), nodes(&doc, page + 1));
        let count = |nodes: &[Node], needle: &str| {
            let lines = nodes.iter().filter(|n| n.kind == "TextLine");
            lines.filter(|n| n.text.contains(needle)).count()
        };
        assert_eq!(
            (count(&here, last), count(&next, last)),
            (1, 0),
            "{page}쪽 「{last}」"
        );
        assert_eq!(
            (count(&here, first), count(&next, first)),
            (0, 1),
            "{page}쪽 다음 「{first}」"
        );
    }
}

/// 열린 조각의 상자는 마지막 줄 끝에 자식과 부모의 아래 안 여백을 모두 더한 데서 닫힌다.
/// 표만 다음 쪽으로 넘어간 문단은 자기 줄을 앞 조각에 남긴다(26·40쪽).
#[test]
fn opening_fragment_owns_both_bottom_paddings() {
    let doc = load();
    for (page, last, after_last, child_pad, parent_pad) in [
        (11, "건축물의 대수선공사 건수 및 금액", 0, 141, 223),
        (14, "종합건설업의 농지정리", 0, 141, 510),
        // 뒤따르는 빈 줄(360 + 1200)과 호스트 줄(360 + 1200)
        (26, "해당 규모 이상의 공동주택 수를 추정", 3120, 141, 223),
        // 빈 줄과 호스트 줄(각각 780 + 1300)
        (40, "추정하여 배출 저감량 계산", 4160, 141, 510),
    ] {
        let page_nodes = nodes(&doc, page);
        let expected =
            line(&page_nodes, last).bottom + f64::from(after_last + child_pad + parent_pad) * HU;
        assert_near(
            frame_bottom(&page_nodes),
            expected,
            &format!("{page}쪽 조각 바닥"),
        );
    }
}

/// 쪽을 채운 첫 조각은 저장된 개체 높이에서 닫히고, 다음 행의 글줄을 더 받지 않는다.
/// 바닥은 한/글 2020 Print 괘선(1042.7px)과 같다.
#[test]
fn declared_first_fragment_keeps_the_next_text_line_out() {
    let doc = load();
    for page in [16, 30] {
        let page_nodes = nodes(&doc, page);
        let bottom = frame_bottom(&page_nodes);
        assert!((bottom - 1042.7).abs() <= 2.0, "{page}쪽 바닥 {bottom:.2}");
        let mut lines = page_nodes
            .iter()
            .filter(|n| n.kind == "TextLine" && n.depth > 0);
        assert!(
            lines.all(|n| n.bottom <= bottom + 0.5),
            "{page}쪽 줄은 상자 안에 있다"
        );
    }
}

/// 캡션이 있는 자리차지 표를 품은 문단의 글은 캡션과 표 아래에 놓인다.
#[test]
fn host_text_stays_below_its_captioned_table() {
    let page = nodes(&load(), 12);
    let caption = line(&page, "<종합건설업 계약실적 현황");
    let table = page
        .iter()
        .find(|n| n.kind == "Table" && n.depth == 2 && n.top >= caption.bottom)
        .expect("캡션 아래 표");
    let host = line(&page, "국토교통부. 국토교통통계");
    assert!(
        table.bottom <= host.top,
        "{:.1} / {:.1}",
        table.bottom,
        host.top
    );
}

/// 자식 표의 마지막 조각은 줄 끝에 안 여백과 바깥 여백(각 141HU)을 더한 데서 끝난다. 그 아래
/// 빈 줄(1300 + 392) 다음에 뒤 문단이 이어진다.
#[test]
fn text_after_the_closing_child_follows_its_frame() {
    let page = nodes(&load(), 13);
    let expected = line(&page, "규정을 준수하기 위한 시설").bottom + f64::from(282 + 1692) * HU;
    assert_near(
        line(&page, "2) 농지정리 공사").top,
        expected,
        "뒤 문단 위끝",
    );
}

/// 저장 좌표가 자식의 마지막 조각 끝과 같은 문단은 앞 간격을 더 갖지 않는다. 앞 간격이 있는
/// 원본(519쪽 상법 정비안 232쪽, 문단 앞 500HU)의 한/글 Print도 그 좌표에 이어진다.
#[test]
fn successor_spacing_is_not_added_below_the_closing_child() {
    let mut doc = load();
    let before = line(&nodes(&doc, 13), "2) 농지정리 공사").top;
    let mut document = doc.document().clone();
    let shape_id = document.doc_info.para_shapes.len() as u16;
    let next = document.sections[0]
        .paragraphs
        .iter_mut()
        .find_map(|para| after_closing_child(para, 25_988))
        .expect("저장된 마지막 조각 끝에서 이어지는 문단");
    let mut shape = document.doc_info.para_shapes[usize::from(next.para_shape_id)].clone();
    assert_eq!(shape.spacing_before, 0);
    shape.spacing_before = 2_000;
    next.para_shape_id = shape_id;
    document.doc_info.para_shapes.push(shape);
    doc.set_document(document);

    assert_near(
        line(&nodes(&doc, 13), "2) 농지정리 공사").top,
        before,
        "뒤 문단",
    );
}

/// 반례: 뒤 문단의 저장 좌표가 자식의 마지막 조각 끝보다 앞이면 그 되감김은 새 쪽의 경계다.
#[test]
fn successor_above_the_child_end_still_opens_a_page() {
    let mut doc = load();
    let mut document = doc.document().clone();
    let next = document.sections[0]
        .paragraphs
        .iter_mut()
        .find_map(|para| after_closing_child(para, 25_988))
        .expect("저장된 마지막 조각 끝에서 이어지는 문단");
    next.line_segs[0].vertical_pos = 0;
    doc.set_document(document);

    let page = nodes(&doc, 13);
    line(&page, "규정을 준수하기 위한 시설");
    let moved = page.iter().any(|n| n.text.contains("2) 농지정리 공사"));
    assert!(!moved, "뒤 문단은 다음 쪽에서 시작한다");
}

/// 반례: 되감긴 줄 앞의 손자 표가 쪽을 넘어 새 쪽을 먼저 차지하면, 저장된 끝 좌표는 되감긴
/// 줄부터 센 높이가 아니다. 그 높이를 더하면 뒤 표의 내용이 다음 쪽으로 밀린다.
#[test]
fn frame_opening_with_a_nested_table_keeps_the_following_page() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/86712_regulatory_analysis.hwp");
    let doc = HwpDocument::from_bytes(&std::fs::read(path).expect("견본 읽기")).expect("파싱");
    let page = nodes(&doc, 29);
    let first = page
        .iter()
        .find(|n| n.kind == "TextLine" && !n.text.trim().is_empty())
        .expect("29쪽 첫 글줄");
    assert!(
        first.text.contains("노후계획도시는 조성 후 최소 20년"),
        "29쪽 첫 줄: {}",
        first.text
    );
    line(&page, "주택부족심리를 해소하고");
}
