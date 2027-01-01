//! 관계형. 문서 #767·#629·#617·#723·#568·#51·#242·#630의 저장 되감김에서 나뉜 행, 한 칸 표와 캡션, 쪽 첫 문단 간격, 나눔 정렬 표, 각주 머리 문자, 그림 칸 높이를 검사한다. 전체 쪽수만 한글 2020 인쇄본의 고정형이다.
//! 주석 갱신 2027-01-01T21:23:42+09:00. 직전 변경 c895d76894 (2026-12-31T23:27:30+09:00).
//! 측정 2026-12-31, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! #767 co2-policy-research-report.hwp: 전체 30쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 20쪽 99.99 / 99.99, 21쪽 100.00 / 100.00.
//!   전쪽 최저: Native 98.35(2쪽), fresh WASM 98.34(2쪽).
//! #629 heritage-science-summary.hwp: 전체 15쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 3쪽 100.00 / 100.00, 12쪽 99.97 / 99.98.
//!   전쪽 최저: Native 99.63(8쪽), fresh WASM 99.60(8쪽).
//! #630 livestock-heritage-survey-proposal.hwp: 전체 34쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 1쪽 91.52 / 91.65, 28쪽 99.89 / 99.87.
//!   전쪽 최저: Native 91.52(1쪽), fresh WASM 91.65(1쪽).
//! #617 vocational-curriculum-proposal.hwp: 전체 56쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 17쪽 100.00 / 100.00.
//!   전쪽 최저: Native 99.66(2쪽), fresh WASM 99.65(2쪽).
//! #723 dual-use-technology-proposal.hwp: 전체 56쪽(한글 2020 인쇄본과 같음).
//!   2027-01-01 보정 후 같은 인쇄본·96 DPI·2px raw로 56쪽 확인. Native / fresh WASM 각각 6쪽 99.81 / 99.81, 7쪽 99.41 / 99.41.
//!   전쪽 최저 Native 99.28(9쪽), fresh WASM 99.29(9쪽). 근거 mydocs/pr/assets/open_20261231/picture-spacing/.
//!   원 PR 대상 쪽 Native / fresh WASM: 6쪽 99.61 / 99.60, 7쪽 97.95 / 97.91, 19쪽 95.88 / 95.52, 28쪽 99.67 / 99.66.
//!   전쪽 최저: Native 95.88(19쪽), fresh WASM 95.52(19쪽).
//! #568 regional-employment-survey-report.hwp: 전체 69쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 1쪽 97.59 / 97.59, 24쪽 100.00 / 100.00, 26쪽 99.38 / 99.37.
//!   전쪽 최저: Native 97.59(1쪽), fresh WASM 97.59(1쪽).
//! #51 emergency-resource-survey-form.hwpx: 전체 26쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 6쪽 100.00 / 100.00.
//!   전쪽 최저: Native 99.17(3쪽), fresh WASM 99.17(3쪽).
//! #242 manufacturing-supply-trend.hwpx: 전체 36쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 13쪽 100.00 / 100.00, 14쪽 100.00 / 100.00.
//!   전쪽 최저: Native 99.80(10쪽), fresh WASM 99.82(10쪽).
//! 증거: mydocs/pr/assets/issue_767_saved_row_cut/{co2,heritage,curriculum,technology,employment,rescue,supply,livestock}/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, PageRenderTree, RenderNode, RenderNodeType};

const CO2: &str = "samples/docs767/co2-policy-research-report.hwp";
const HERITAGE: &str = "samples/docs767/heritage-science-summary.hwp";
const CURRICULUM: &str = "samples/docs767/vocational-curriculum-proposal.hwp";
const TECHNOLOGY: &str = "samples/docs767/dual-use-technology-proposal.hwp";
const EMPLOYMENT: &str = "samples/docs767/regional-employment-survey-report.hwp";
const RESCUE: &str = "samples/docs767/emergency-resource-survey-form.hwpx";
const LIVESTOCK: &str = "samples/docs767/livestock-heritage-survey-proposal.hwp";
const SUPPLY: &str = "samples/docs767/manufacturing-supply-trend.hwpx";

/// 96 DPI 에서 HWPUNIT 을 px 로 바꾼다.
fn px(hu: i32) -> f64 {
    f64::from(hu) / 75.0
}

fn open(sample: &str, pages: u32) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(sample);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    assert_eq!(core.page_count(), pages, "{sample}");
    core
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

fn shown(node: &RenderNode) -> String {
    pick(node, |child| match &child.node_type {
        RenderNodeType::TextRun(run) => {
            Some(run.display_text.as_deref().unwrap_or(run.text.as_str()))
        }
        _ => None,
    })
    .concat()
}

fn lines(root: &RenderNode) -> Vec<(BoundingBox, String)> {
    pick(root, |node| {
        matches!(node.node_type, RenderNodeType::TextLine(_)).then(|| (node.bbox, shown(node)))
    })
}

fn line_at(lines: &[(BoundingBox, String)], start: &str) -> BoundingBox {
    let found: Vec<_> = lines
        .iter()
        .filter(|(_, text)| text.trim_start().starts_with(start))
        .collect();
    assert_eq!(found.len(), 1, "{start}: {found:?}");
    found[0].0
}

/// `text` 를 담은 가장 안쪽 표.
fn table_with<'a>(root: &'a RenderNode, text: &str) -> &'a RenderNode {
    pick(root, |node| {
        (matches!(node.node_type, RenderNodeType::Table(_)) && shown(node).contains(text))
            .then_some(node)
    })
    .into_iter()
    .last()
    .unwrap_or_else(|| panic!("{text} 표"))
}

fn bottom(bbox: &BoundingBox) -> f64 {
    bbox.y + bbox.height
}

fn body(root: &RenderNode) -> BoundingBox {
    pick(root, |node| {
        matches!(node.node_type, RenderNodeType::Body { .. }).then_some(node.bbox)
    })[0]
}

/// `text` 를 담은 가장 안쪽 칸.
fn cell_with<'a>(root: &'a RenderNode, text: &str) -> &'a RenderNode {
    pick(root, |node| {
        (matches!(node.node_type, RenderNodeType::TableCell(_)) && shown(node).contains(text))
            .then_some(node)
    })
    .into_iter()
    .last()
    .unwrap_or_else(|| panic!("{text} 칸"))
}

fn images(root: &RenderNode) -> Vec<BoundingBox> {
    pick(root, |node| {
        matches!(node.node_type, RenderNodeType::Image(_)).then_some(node.bbox)
    })
}

/// 두 칸의 저장 줄이 함께 되감긴 자리에서 행이 나뉘고, 앞 조각은 본문 끝까지 이어진다.
/// 다음 쪽으로 간 문단의 각주 번호는 앞 조각에 남지 않는다.
#[test]
fn docs_767_row_splits_where_both_cells_rewind() {
    let core = open(CO2, 30);
    let (before, after) = (page(&core, 20), page(&core, 21));
    let first = table_with(&before.root, "화학합성");
    let cell = cell_with(first, "화학합성");
    let area = body(&before.root);
    assert!(!shown(&before.root).contains("탄화수소 제외"));
    assert!(shown(&after.root).contains("탄화수소 제외"));
    // 끝 조각 칸은 표 끝까지, 표는 본문 아래 바깥 여백 앞까지 이어진다.
    assert!((bottom(&cell.bbox) - bottom(&first.bbox)).abs() < 0.5);
    let gap = bottom(&area) - bottom(&first.bbox);
    assert!((0.0..px(282)).contains(&gap), "{gap}");
    let notes = |root: &RenderNode| -> Vec<u16> {
        pick(root, |node| match &node.node_type {
            RenderNodeType::FootnoteMarker(marker) => Some(marker.number),
            _ => None,
        })
    };
    let (head, tail) = (notes(&before.root), notes(&after.root));
    assert!(!head.is_empty() && !tail.is_empty(), "{head:?} {tail:?}");
    assert!(head.iter().all(|n| !tail.contains(n)), "{head:?} {tail:?}");
}

/// 대조군: 되감김과 겹쳐도 원본 물리 띠가 높이를 정한 컷은 그 높이로 닫혀, 다음 쪽의 행 소속이 그대로다.
#[test]
fn docs_767_measured_band_at_a_rewind_keeps_the_next_page_rows() {
    let core = open(
        "samples/issue6854/22037757-chuncheon-personnel-rule-annex13.hwpx",
        15,
    );
    // 한글 2020 인쇄본 4쪽은 "산림보호" 행에서 끝나고 "산림이용" 행은 5쪽에서 시작한다.
    let (fourth, fifth) = (page(&core, 4), page(&core, 5));
    assert!(shown(&fourth.root).contains("산림보호"));
    assert!(!shown(&fourth.root).contains("산림이용"));
    assert!(shown(&fifth.root).contains("산림이용"));
}

/// 글자처럼 취급하는 한 칸 표는 저장 높이를 지키고, 큰 글자 줄의 기준선 비율대로 놓인다.
#[test]
fn docs_629_single_cell_rule_keeps_its_stored_height_on_the_baseline() {
    let core = open(HERITAGE, 15);
    let tree = page(&core, 12);
    let next = line_at(&lines(&tree.root), "Ⅰ. 서 론");
    let rule = pick(&tree.root, |node| {
        (matches!(node.node_type, RenderNodeType::Table(_)) && node.bbox.y < next.y)
            .then_some(node.bbox)
    })[0];
    assert!((rule.height - px(382)).abs() < 0.5, "{rule:?}");
    // 줄 1200HU, 기준선 1020HU, 표 띠 382 + 바깥 여백 140×2.
    let line_top = next.y - px(1200);
    let lead = px(1200 - 662) * 1020.0 / 1200.0 + px(140);
    assert!((rule.y - line_top - lead).abs() < 0.5, "{rule:?} {next:?}");
}

/// 굵은 한양견명조 음절은 장평 95% 폭에 원본 글꼴의 굵기 전진 0.05em을 더한다.
#[test]
fn docs_629_bold_gyeonmyeong_syllables_keep_the_source_advance() {
    let core = open(HERITAGE, 15);
    let tree = page(&core, 3);
    let (size, width) = pick(&tree.root, |node| match &node.node_type {
        RenderNodeType::TextRun(run) if run.text.starts_with("다음의 연구진을") => {
            Some((run.style.font_size, node.bbox.width))
        }
        _ => None,
    })[0];
    // 음절 17자, 공백 3자(반각 × 95%), 남는 폭은 마침표다.
    let period = width - size * (17.0 * (0.95 + 0.05) + 3.0 * 0.5 * 0.95);
    assert!((0.0..size * 0.5).contains(&period), "{size} {width}");
}

/// 원본 HFT 명조의 굵은 음절은 글자 크기의 1.05배, 보통 음절은 1배씩 전진한다.
#[test]
fn docs_630_bold_myeongjo_syllables_advance_one_and_a_twentieth_em() {
    let core = open(LIVESTOCK, 34);
    let (cover, body_page) = (page(&core, 1), page(&core, 28));
    let run = |root: &RenderNode, start: &str| {
        pick(root, |node| match &node.node_type {
            RenderNodeType::TextRun(run) if run.text.starts_with(start) => {
                Some((run.style.font_size, node.bbox))
            }
            _ => None,
        })
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("{start}"))
    };
    // (제목, 음절 수, 반각 공백 수, 음절 전진 비율)
    for (root, start, syllables, spaces, advance) in [
        (&cover.root, "관리체계 개선방안 연구", 10.0, 2.0, 1.05),
        (&body_page.root, "산출물의 내용", 6.0, 1.0, 1.05),
        (&body_page.root, "비지정 천연기념물", 8.0, 1.0, 1.0),
    ] {
        let (size, bbox) = run(root, start);
        let expected = size * (syllables * advance + spaces * 0.5);
        assert!(
            (bbox.width - expected).abs() < 0.5,
            "{start} {expected} {bbox:?}"
        );
    }
}

/// 칸 안 글자처럼 취급 그림의 위 캡션은 그림 위에 놓이고 그림은 그만큼 내려간다.
#[test]
fn docs_617_top_captions_sit_above_the_inline_pictures() {
    let core = open(CURRICULUM, 56);
    let tree = page(&core, 17);
    let cell = cell_with(&tree.root, "일자리 대체율 상위 10대 직업(%)");
    let pictures = images(cell);
    assert_eq!(pictures.len(), 2, "{pictures:?}");
    let text = lines(cell);
    for (picture, title) in pictures.iter().zip([
        "일자리 대체율 상위 10대 직업(%)",
        "일자리 대체율 하위 10대 직업(%)",
    ]) {
        let caption = text
            .iter()
            .filter(|(_, line)| line.trim() == title)
            .map(|(line, _)| *line)
            .collect::<Vec<_>>();
        assert_eq!(caption.len(), 1, "{title}");
        assert!(
            (caption[0].x - picture.x).abs() < 0.5,
            "{caption:?} {picture:?}"
        );
        assert!(bottom(&caption[0]) <= picture.y, "{caption:?} {picture:?}");
        assert!(bottom(picture) <= bottom(&cell.bbox), "{picture:?}");
    }
}

/// 저장된 쪽 자리를 쓸 수 없는 문단이 쪽 첫머리로 오면 문단 앞 간격을 남긴다.
#[test]
fn docs_723_displaced_first_paragraph_keeps_its_spacing_before() {
    let core = open(TECHNOLOGY, 56);
    let tree = page(&core, 6);
    let sixth = lines(&tree.root);
    let title = line_at(&sixth, "<그림1-1>");
    assert!(
        (title.y - body(&tree.root).y - px(1500)).abs() < 0.5,
        "{title:?}"
    );

    // 앞쪽 그림의 저장 끝이 설명 줄과 이어져도 본문 자체의 위 간격은 남는다.
    let text = line_at(&sixth, "□ 국방연구개발 예산 편성");
    assert!(
        text.y - bottom(&title) >= px(1500) - 0.5,
        "{title:?} {text:?}"
    );
    // 한글 인쇄본에서 ‘분야에서는’은 두 쪽에 걸쳐 나뉜다.
    let seventh = lines(&page(&core, 7).root);
    let continuation = "야에서는 방산업체가";
    assert!(sixth
        .iter()
        .any(|(_, line)| line.trim_end().ends_with("체계개발 분")));
    assert!(!sixth.iter().any(|(_, line)| line.contains(continuation)));
    let resumed = line_at(&seventh, continuation);
    assert!(bottom(&resumed) <= line_at(&seventh, "수준임").y);
}

/// 한양신명조의 낫표 모서리 기호는 글자 크기만큼 전진한다.
#[test]
fn docs_723_corner_quotes_take_a_full_em() {
    let core = open(TECHNOLOGY, 56);
    let tree = page(&core, 28);
    let area = body(&tree.root);
    let quotes = pick(&tree.root, |node| match &node.node_type {
        RenderNodeType::TextRun(run)
            if node.bbox.y >= area.y && matches!(run.text.as_str(), "⌜" | "⌟") =>
        {
            Some(node.bbox)
        }
        _ => None,
    });
    assert!(quotes.len() >= 3, "{quotes:?}");
    for quote in quotes {
        assert!((quote.width - quote.height).abs() < 0.1, "{quote:?}");
    }
}

/// 나눔 정렬 문단에서 공백 뒤에 놓인 표는 줄 오른쪽 끝에 붙는다.
#[test]
fn docs_568_split_aligned_table_after_spaces_ends_the_line() {
    let core = open(EMPLOYMENT, 69);
    let tree = page(&core, 1);
    let area = body(&tree.root);
    let table = table_with(&tree.root, "이 과제는 2016년").bbox;
    let right = area.x + area.width - px(140);
    assert!(
        (table.x + table.width - right).abs() < 0.5,
        "{table:?} {area:?}"
    );
}

/// 번호 형식이 고정 문자열인 각주 문단은 그 문자를 첫 줄에 싣는다.
#[test]
fn docs_568_later_note_paragraphs_carry_their_literal_mark() {
    let core = open(EMPLOYMENT, 69);
    let tree = page(&core, 24);
    let text = lines(&tree.root);
    for start in ["신문, TV", "응모자 접수"] {
        let line = text
            .iter()
            .find(|(_, line)| line.contains(start))
            .unwrap_or_else(|| panic!("{start}"));
        assert!(line.1.trim_start().starts_with('․'), "{line:?}");
    }
}

/// 한 단짜리 단 정의가 든 칸도 저장 높이를 지켜 표 전체가 저장 줄 높이와 같다.
#[test]
fn docs_51_single_column_definition_keeps_the_stored_row_heights() {
    let core = open(RESCUE, 26);
    let tree = page(&core, 6);
    let table = pick(&tree.root, |node| {
        matches!(node.node_type, RenderNodeType::Table(_)).then_some(node.bbox)
    })[0];
    assert!((table.height - px(73_039)).abs() < 0.5, "{table:?}");
    assert!(shown(&tree.root).contains("백상지(80g/㎡)"));
}

/// 음수 오프셋 그림이 든 칸도 그림 전체를 담고, 세 도표가 한 쪽에 같은 높이로 놓인다.
#[test]
fn docs_242_picture_cells_hold_the_whole_picture() {
    let core = open(SUPPLY, 36);
    let tree = page(&core, 13);
    let table = table_with(&tree.root, "< 수입점유비 >");
    assert!(
        (table.bbox.height - px(72_915)).abs() < 0.5,
        "{:?}",
        table.bbox
    );
    let cells = pick(table, |node| {
        (matches!(node.node_type, RenderNodeType::TableCell(_)) && !images(node).is_empty())
            .then_some(node)
    });
    assert_eq!(cells.len(), 3);
    for cell in cells {
        let picture = images(cell)[0];
        assert!((picture.height - px(20_126)).abs() < 0.5, "{picture:?}");
        assert!(
            picture.y >= cell.bbox.y && bottom(&picture) <= bottom(&cell.bbox) + 0.5,
            "{picture:?} {:?}",
            cell.bbox
        );
    }
}

/// 뒤 표의 저장 줄이 앞 빈 문단의 줄 간격과 자기 문단 앞 간격을 함께 적었으면 그 자리에서 시작한다.
#[test]
fn docs_242_table_starts_at_its_stored_line_after_the_blank_paragraph() {
    let core = open(SUPPLY, 36);
    let tree = page(&core, 14);
    let table = table_with(&tree.root, "1. 재별 국내공급지수").bbox;
    assert!(
        (table.y - body(&tree.root).y - px(3400)).abs() < 0.5,
        "{table:?}"
    );
}
