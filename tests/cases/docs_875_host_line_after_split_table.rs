//! 고정형·관계형. 문서 #875의 자리차지 표가 여러 쪽에 걸친 뒤 같은 문단의 글줄만 새 쪽 맨 위로 넘어가는 자리를 검사한다.
//! 주석 갱신 2026-12-29T07:41:27+09:00 (새 파일).
//! 표 행의 쪽 소속과 글줄의 순서는 관계형이고, 전체 쪽수는 한글 2020 인쇄본의 고정형이다.
//! 측정 2026-12-29, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! leave-substitute-staffing.hwp: 전체 208쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 28쪽 99.98 / 99.99, 33쪽 99.99 / 100.00, 65쪽 99.94 / 99.92, 71쪽 99.97 / 99.99, 72쪽 99.87 / 99.79.
//!   전쪽 최저: Native 98.47(41쪽), fresh WASM 98.45(189쪽).
//! 증거: mydocs/pr/assets/issue_875_host_line_after_table/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use base64::Engine;
use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, PageRenderTree, RenderNode, RenderNodeType};

const REPORT: &str = "samples/docs875/leave-substitute-staffing.hwp";

fn open() -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(REPORT);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).expect("open")
}

fn page(core: &DocumentCore, number: u32) -> PageRenderTree {
    core.build_page_render_tree(number - 1)
        .expect("render tree")
}

/// `keep` 이 고른 노드를 그리는 순서로 모은다.
fn pick<'a, T>(root: &'a RenderNode, keep: impl Fn(&'a RenderNode) -> Option<T>) -> Vec<T> {
    let (mut found, mut stack) = (Vec::new(), vec![root]);
    while let Some(node) = stack.pop() {
        found.extend(keep(node));
        stack.extend(node.children.iter().rev());
    }
    found
}

/// 두 열 표(그림 Ⅳ-6)의 이 쪽 조각에 있는 행 번호와 표 상자.
fn chart_rows(root: &RenderNode) -> Option<(Vec<u16>, BoundingBox)> {
    pick(root, |node| match &node.node_type {
        RenderNodeType::Table(table) if (table.row_count, table.col_count) == (8, 2) => Some(node),
        _ => None,
    })
    .first()
    .map(|table| {
        let mut rows = pick(table, |node| match &node.node_type {
            RenderNodeType::TableCell(cell) => Some(cell.row),
            _ => None,
        });
        rows.sort_unstable();
        rows.dedup();
        (rows, table.bbox)
    })
}

/// 쪽 본문의 글줄을 (윗변, 글) 로 늘어놓는다.
fn text_lines(root: &RenderNode) -> Vec<(f64, String)> {
    pick(root, |node| {
        matches!(node.node_type, RenderNodeType::TextLine(_)).then(|| {
            let text = pick(node, |child| match &child.node_type {
                RenderNodeType::TextRun(run) => {
                    Some(run.display_text.as_deref().unwrap_or(run.text.as_str()))
                }
                _ => None,
            });
            (node.bbox.y, text.concat())
        })
    })
}

/// 표는 제목 아래 남은 자리에서 시작하고, 행은 빠지거나 겹치지 않고 세 쪽에 나뉜다.
#[test]
fn docs_875_split_table_starts_in_the_room_left_under_its_title() {
    let core = open();
    assert_eq!(core.page_count(), 208);
    let first = page(&core, 69);
    let (_, table) = chart_rows(&first.root).expect("69쪽 표");
    let title = text_lines(&first.root)
        .into_iter()
        .find(|(_, text)| text.contains("연도별 시도별 육아휴직"))
        .expect("69쪽 그림 제목");
    assert!(title.0 < table.y, "표가 제목 위에 있다");
    let rows: Vec<Vec<u16>> = (69..=71)
        .map(|number| chart_rows(&page(&core, number).root).expect("표 조각").0)
        .collect();
    assert_eq!(rows, [vec![0, 1], vec![2, 3, 4], vec![5, 6, 7]]);
}

/// 표가 끝난 다음 쪽은 표 문단의 글줄로 시작하고 자료 줄이 바로 잇는다.
#[test]
fn docs_875_host_line_opens_the_page_after_its_table() {
    let core = open();
    let next = page(&core, 72);
    assert!(chart_rows(&next.root).is_none(), "72쪽에 표가 남았다");
    let lines = text_lines(&next.root);
    let at = |word: &str| {
        lines
            .iter()
            .position(|(_, text)| text.contains(word))
            .unwrap_or_else(|| panic!("72쪽 {word} 없음"))
    };
    let (host, source) = (at("교육행정직 포함"), at("행정자치부(2005"));
    assert_eq!(source, host + 1);
    assert!(lines[host].0 < lines[source].0);
    let count = (69..=72)
        .flat_map(|number| text_lines(&page(&core, number).root))
        .filter(|(_, text)| text.contains("교육행정직 포함"))
        .count();
    assert_eq!(count, 1, "글줄이 겹쳐 그려졌다");
}

/// 새 번호로 시작이 뒤에 있는 구역도 앞 구역의 쪽 번호를 잇는다.
#[test]
fn docs_875_section_continues_page_numbers_before_its_new_number() {
    let core = open();
    for (number, printed) in [(28, "20"), (31, "23")] {
        let lines = text_lines(&page(&core, number).root);
        assert!(
            lines
                .iter()
                .take(2)
                .any(|(_, text)| text.split_whitespace().any(|word| word == printed)),
            "{number}쪽 머리말 번호 {printed}: {:?}",
            lines.first()
        );
    }
}

/// 이 쪽 WMF 그림들을 변환한 SVG.
fn pictures(core: &DocumentCore, number: u32) -> Vec<String> {
    let svg = core
        .render_page_svg_native(number - 1)
        .expect("쪽 SVG 내보내기");
    let page = roxmltree::Document::parse(&svg).expect("쪽 SVG");
    page.descendants()
        .filter(|node| node.has_tag_name("image"))
        .filter_map(|node| {
            let href = node.attributes().find(|a| a.name() == "href")?.value();
            let data = href.strip_prefix("data:image/svg+xml;base64,")?;
            let bytes = base64::engine::general_purpose::STANDARD
                .decode(data)
                .expect("base64");
            Some(String::from_utf8(bytes).expect("UTF-8"))
        })
        .collect()
}

/// 창 안에 있는 글자는 창을 늘리지 않는다. 늘리면 그림 전체가 세로로 눌린다.
#[test]
fn docs_875_text_inside_the_window_keeps_the_picture_scale() {
    let core = open();
    // 두 WMF의 META_SETWINDOWEXT.
    for (number, window) in [(28, "0 0 5197 2791"), (31, "0 0 4615 4042")] {
        let views: Vec<String> = pictures(&core, number)
            .iter()
            .map(|svg| {
                let doc = roxmltree::Document::parse(svg).expect("그림 SVG");
                doc.root_element()
                    .attribute("viewBox")
                    .expect("viewBox")
                    .to_owned()
            })
            .collect();
        assert_eq!(views, [window], "{number}쪽");
    }
}

/// 세로로 돌린 축 제목은 레코드가 적은 글자 칸 위끝을 중심으로 돈다.
#[test]
fn docs_875_rotated_axis_title_turns_about_its_record_point() {
    let core = open();
    let mut seen = 0;
    for svg in pictures(&core, 65) {
        let doc = roxmltree::Document::parse(&svg).expect("그림 SVG");
        for text in doc.descendants().filter(|n| n.has_tag_name("text")) {
            let Some(turn) = text.attribute("transform") else {
                continue;
            };
            let pivot: Vec<f64> = turn
                .trim_start_matches("rotate(")
                .trim_end_matches(')')
                .split([',', ' '])
                .filter(|part| !part.is_empty())
                .map(|part| part.parse().expect("회전 값"))
                .collect();
            let y: f64 = text.attribute("y").expect("y").parse().expect("y 값");
            assert_eq!(pivot[0], -90.0);
            assert!(y > pivot[2], "기준선 {y}을 중심으로 돈다: {turn}");
            seen += 1;
        }
    }
    assert!(seen > 0, "65쪽에 돌린 글자가 없다");
}

/// 쪽 기준 오른쪽 정렬 자리차지 표는 본문 오른끝에서 오른쪽 바깥 여백만큼 안쪽에 선다.
#[test]
fn docs_875_right_aligned_page_table_keeps_its_outer_margin() {
    let core = open();
    let tree = page(&core, 33);
    let body = pick(&tree.root, |node| {
        matches!(node.node_type, RenderNodeType::Body { .. }).then_some(node.bbox)
    })[0];
    let table = pick(&tree.root, |node| match &node.node_type {
        RenderNodeType::Table(table) if (table.row_count, table.col_count) == (1, 3) => {
            Some(node.bbox)
        }
        _ => None,
    })[0];
    let margin = 140.0 * 96.0 / 7200.0;
    let gap = body.x + body.width - (table.x + table.width);
    assert!((gap - margin).abs() < 0.05, "오른쪽 간격 {gap}");
}

/// 칸 안 어울림 로고는 문단 왼쪽 여백 안에서 자리를 잡아 좌우로 갈라진 글줄과 겹치지 않는다.
#[test]
fn docs_875_cell_logo_sits_between_the_lines_it_splits() {
    let core = open();
    let tree = page(&core, 183);
    let cells = pick(&tree.root, |node| {
        matches!(node.node_type, RenderNodeType::TableCell(_)).then_some(node)
    });
    let mut seen = 0;
    for cell in cells {
        let logos = pick(cell, |node| {
            matches!(node.node_type, RenderNodeType::Image(_)).then_some(node.bbox)
        });
        let runs = pick(cell, |node| match &node.node_type {
            RenderNodeType::TextRun(run) if !run.text.trim().is_empty() => Some(node.bbox),
            _ => None,
        });
        for logo in logos {
            for run in &runs {
                let covered = run.x + 0.5 < logo.x + logo.width
                    && logo.x + 0.5 < run.x + run.width
                    && run.y + 0.5 < logo.y + logo.height
                    && logo.y + 0.5 < run.y + run.height;
                assert!(!covered, "글자 {run:?} 와 그림 {logo:?} 가 겹친다");
                seen += 1;
            }
        }
    }
    assert!(seen > 0, "183쪽에 로고가 든 칸이 없다");
}

/// 29·91·96·106쪽 참조 번호 앞 괄호와 목록 하이픈의 폭을 결정하는 언어 슬롯.
/// 글꼴이 달라도 같은 경계가 유지돼야 한다. 인쇄 좌표는 전체 글꼴 검증에서 대조한다.
#[test]
fn docs_875_reference_brackets_keep_symbol_slot_before_korean_text() {
    use rhwp::model::paragraph::Paragraph;
    use rhwp::renderer::composer::compose_paragraph;

    for (text, prefix, lang) in [
        ("<그림 Ⅱ-2>", "<", 5),
        ("(<표 Ⅴ-1>)", "(<", 5),
        ("- 냉․온수기", "- 냉", 0),
    ] {
        let mut paragraph = Paragraph::default();
        paragraph.text = text.to_owned();
        let composed = compose_paragraph(&paragraph);
        let runs = &composed.lines[0].runs;
        assert_eq!(
            (runs[0].text.as_str(), runs[0].lang_index),
            (prefix, lang),
            "{text}"
        );
        assert_eq!(runs[1].lang_index, if lang == 5 { 0 } else { 5 }, "{text}");
    }
}

/// 34쪽부터의 OLE 차트와 같은 단일 그림 표기 및 WMF 브러시 구조를 검사한다.
/// 8×8 검은 RGB 무늬와 문자만 합성했다. 실제 차트의 색과 위치는 Studio에서 대조한다.
#[test]
fn docs_875_canvaskit_admits_only_bounded_chart_images() {
    use rhwp::paint::{LayerNode, PageLayerTree, PaintOp};
    use rhwp::renderer::canvaskit_policy::{
        analyze_canvaskit_replay_plan, CanvasKitReplayMode, CanvasKitReplayStatus,
    };
    use rhwp::renderer::render_tree::RawSvgNode;
    let bounds = BoundingBox::new(0.0, 0.0, 100.0, 50.0);
    let direct = |fragment: String| {
        let op = PaintOp::raw_svg(bounds, RawSvgNode::new(fragment));
        let tree = PageLayerTree::new(100.0, 50.0, LayerNode::leaf(bounds, None, vec![op]));
        let plan = analyze_canvaskit_replay_plan(&tree, CanvasKitReplayMode::Default);
        plan.items[0].status == CanvasKitReplayStatus::Direct
    };
    let wrap = |svg: &str| {
        let data = base64::engine::general_purpose::STANDARD.encode(svg);
        format!(
            r#"<image x="0.00" y="0.00" width="100.00" height="50.00" preserveAspectRatio="none" xlink:href="data:image/svg+xml;base64,{data}" href="data:image/svg+xml;base64,{data}"/>"#
        )
    };
    let tile = r#"<image height="8" href="data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAgAAAAICAIAAABLbSncAAAADElEQVR4nGNgGB4AAADIAAGtQHYiAAAAAElFTkSuQmCC" width="8" x="0" y="0"></image>"#;
    let svg = format!(
        r#"<svg height="50" width="100" xmlns="http://www.w3.org/2000/svg"><defs><pattern id="a">{tile}</pattern></defs><text font-family="&apos;돋움&apos;"><tspan x="7">&amp;</tspan></text></svg>"#
    );
    assert!(direct(wrap(&svg)));
    assert!(!direct(wrap(&svg).replace(" href=", " transform=")));
    assert!(!direct(wrap(&svg).replace("/>", "/><path/>")));
    for invalid in [
        svg.replace("data:image/png", "data:image/svg+xml"),
        svg.replace("iVBOR", "aVBOR"),
        svg.replace(tile, &tile.repeat(65)),
        svg.replace(tile, r#"<image href="https://example.invalid/a"/>"#),
        svg.replace("&apos;", "&#39;"),
        svg.replace("&amp;", "&#x41;"),
        svg.replace("&amp;", "<script/>"),
    ] {
        assert!(!direct(wrap(&invalid)));
    }
}
