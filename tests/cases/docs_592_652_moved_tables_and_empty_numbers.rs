//! 관계형·고정형. 문서 #788에서 본문을 채운 표의 높이와 기호 폭, 문서 #652에서 번호를 그리지 않는 번호 문단의 줄 수와 그 뒤 쪽 경계, 다음 쪽에 겹쳐 쌓인 빈 앵커 표의 자리, 문서 #592에서 본문보다 큰 자리차지 표가 넘어갈 때 앞 쪽에 남는 글과 표의 자리, 문서 #731에서 기준 줄이 들어가지 않아 다음 쪽으로 함께 가는 표, 문서 #684에서 나란히 놓인 어울림 표와 병합 칸의 쪽 경계, 눕힌 그림 글자, 문서 #542에서 위 범례를 가진 옛 차트의 범례와 범주, 어울림 그림과 자리차지 표 아래 줄의 저장 자리를 검사한다. 전체 쪽수는 한글 인쇄본의 고정형이고, 나머지는 원본 저장 줄·개체 크기에서 계산한 관계다.
//! 주석 갱신 2027-01-01 22:31 KST (새 파일).
//! 측정 2027-01-01, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! 문서 #652 `cooperative-conversion-study.hwp` 113쪽: 전쪽 최저 Native 99.06%(24쪽)·fresh WASM 99.14%(5쪽); 21쪽 100.00·100.00, 22쪽 100.00·100.00, 24쪽 99.06·99.54, 30쪽 100.00·100.00, 31쪽 100.00·100.00, 32쪽 100.00·100.00, 40쪽 100.00·100.00, 44쪽 100.00·100.00, 54쪽 100.00·100.00, 59쪽 100.00·100.00, 76쪽 100.00·100.00.
//! 문서 #592 `creative-talent-strategy.hwp` 110쪽: 전쪽 최저 Native 98.00%(69쪽)·fresh WASM 97.83%(69쪽); 2쪽 99.98·99.98, 3쪽 99.99·99.99, 25쪽 99.94·99.94, 26쪽 99.97·99.97, 27쪽 99.97·99.97, 28쪽 99.96·99.96, 29쪽 99.97·99.97, 30쪽 99.96·99.96, 31쪽 99.93·99.93, 51쪽 99.97·99.97.
//! 문서 #788 `rescue-team-role-model.hwp` 137쪽: 전쪽 최저 Native 98.29%(107쪽)·fresh WASM 98.28%(107쪽); 2쪽 99.93·99.88, 4쪽 99.93·99.94, 40쪽 99.80·99.81, 41쪽 99.90·99.90.
//! 문서 #731 `treatment-custody-staffing-study.hwp` 126쪽: 전쪽 최저 Native 99.83%(79쪽)·fresh WASM 99.82%(79쪽); 44쪽 100.00·100.00, 45쪽 100.00·100.00.
//! 문서 #684 `arsenic-risk-assessment.hwp` 223쪽: 전쪽 최저 Native 98.03%(171쪽)·fresh WASM 97.21%(171쪽); 1쪽 100.00·100.00, 119쪽 100.00·99.97, 121쪽 100.00·99.99, 137쪽 99.81·99.32, 145쪽 99.91·99.90, 172쪽 98.20·98.75, 218쪽 99.80·99.80, 219쪽 99.23·99.28.
//! 문서 #542 `police-equipment-study.hwp` 151쪽: 전쪽 최저 Native 99.31%(87쪽)·fresh WASM 99.92%(46쪽); 61쪽 100.00·100.00, 68쪽 100.00·100.00, 74쪽 100.00·100.00, 87쪽 99.31·99.99, 90쪽 99.45·99.97, 92쪽 99.98·100.00, 97쪽 100.00·100.00, 108쪽 99.64·99.99, 111쪽 99.80·100.00, 139쪽 100.00·100.00.
//! 증거: mydocs/pr/assets/issue_652_empty_numbers/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::layout::{EmbeddedTextMeasurer, TextMeasurer};
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const COOPERATIVE: &str = "samples/docs652/cooperative-conversion-study.hwp";
const TALENT: &str = "samples/docs592/creative-talent-strategy.hwp";
const RESCUE: &str = "samples/docs788/rescue-team-role-model.hwp";
const CUSTODY: &str = "samples/docs731/treatment-custody-staffing-study.hwp";
const ARSENIC: &str = "samples/docs684/arsenic-risk-assessment.hwp";
const POLICE: &str = "samples/docs542/police-equipment-study.hwp";
/// 저장 단위 1HU 의 96 DPI 픽셀.
const HU: f64 = 1.0 / 75.0;

fn open(name: &str, pages: u32) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    assert_eq!(core.page_count(), pages);
    core
}

fn collect(node: &RenderNode, found: &mut Vec<(RenderNodeType, BoundingBox)>) {
    found.push((node.node_type.clone(), node.bbox));
    for child in &node.children {
        collect(child, found);
    }
}

fn nodes(core: &DocumentCore, number: u32) -> Vec<(RenderNodeType, BoundingBox)> {
    let tree = core.build_page_render_tree(number - 1).expect("tree");
    let mut found = Vec::new();
    collect(&tree.root, &mut found);
    found
}

fn body(found: &[(RenderNodeType, BoundingBox)]) -> BoundingBox {
    found
        .iter()
        .find(|(kind, _)| matches!(kind, RenderNodeType::Body { .. }))
        .expect("본문")
        .1
}

/// 쪽에 그린 최상위 문단 `para` 의 표 상자.
fn table_of(found: &[(RenderNodeType, BoundingBox)], para: usize) -> Option<BoundingBox> {
    found.iter().find_map(|(kind, bbox)| match kind {
        RenderNodeType::Table(table) if table.para_index == Some(para) => Some(*bbox),
        _ => None,
    })
}

/// 문단 `para` 의 줄을 위에서부터 (글, 위끝)으로 모은다. 표 안의 글은 넣지 않는다.
fn lines_of(found: &[(RenderNodeType, BoundingBox)], para: usize) -> Vec<(String, f64)> {
    let mut lines: Vec<(String, f64)> = Vec::new();
    for (kind, bbox) in found {
        let RenderNodeType::TextRun(run) = kind else {
            continue;
        };
        if run.para_index != Some(para) || run.cell_context.is_some() {
            continue;
        }
        match lines.last_mut() {
            Some((text, top)) if (*top - bbox.y).abs() < 4.0 => text.push_str(&run.text),
            _ => lines.push((run.text.clone(), bbox.y)),
        }
    }
    lines
}

/// 번호 서식이 빈 문단은 그리지 않는 번호의 거리를 비우지 않아 저장된 다섯 줄이 네 줄이 된다.
/// 그래서 저장 때 새 쪽을 열던 다음 문단의 첫 줄이 같은 쪽에 들어간다.
#[test]
fn docs_652_empty_number_line_refill_pulls_the_next_paragraph_line_back() {
    let core = open(COOPERATIVE, 113);
    let found = nodes(&core, 21);
    assert_eq!(lines_of(&found, 301).len(), 4);
    let pulled = lines_of(&found, 302);
    assert_eq!(pulled.len(), 1, "{pulled:?}");
    assert!(pulled[0].0.trim_end().ends_with("협동조합으"), "{pulled:?}");
    let next = nodes(&core, 22);
    let rest = lines_of(&next, 302);
    assert!(rest[0].0.starts_with("로 조직변경을"), "{:?}", rest[0]);
    assert!((rest[0].1 - body(&next).y).abs() < 1.0);
}

/// 앞 표가 기준 줄을 앞 쪽에 두고 새 쪽을 열면, 뒤 빈 앵커의 표는 앞 표의 바깥 상자 아래에서
/// 시작하고 다음 문단의 저장 줄은 두 상자의 끝에 있다.
#[test]
fn docs_652_second_table_starts_below_the_outer_box_of_the_moved_table() {
    let core = open(COOPERATIVE, 113);
    let found = nodes(&core, 76);
    let top = body(&found).y;
    let first = table_of(&found, 850).expect("문단 850 표");
    let second = table_of(&found, 851).expect("문단 851 표");
    assert!((first.y - (top + 141.0 * HU)).abs() < 1.0);
    let expected = top + f64::from(141 + 51880 + 141 + 283) * HU;
    assert!(
        (second.y - expected).abs() < 1.0,
        "{} ≠ {expected}",
        second.y
    );
}

/// 나누지 않는 표가 본문보다 크면 표만 다음 쪽에 놓이고, 뒤 글은 기준 문단의 쪽을 채운다.
#[test]
fn docs_592_body_overflowing_table_leaves_the_following_text_on_its_anchor_page() {
    let core = open(TALENT, 110);
    let anchor = nodes(&core, 2);
    assert!(table_of(&anchor, 20).is_none());
    assert!((21..=39).any(|para| !lines_of(&anchor, para).is_empty()));
    let moved = nodes(&core, 3);
    assert!(table_of(&moved, 20).is_some());
    assert!((21..=40).all(|para| lines_of(&moved, para).is_empty()));
    assert!(!lines_of(&nodes(&core, 4), 40).is_empty());
}

/// 한 쪽보다 큰 쪽 경계 나눔 표는 다음 쪽 본문 위 + 바깥 위 여백에서 시작한다. 기준 쪽에는 본문에
/// 들어가는 줄까지만 남고, 그 문단의 나머지 줄은 표가 끝난 쪽에서 이어진다.
#[test]
fn docs_592_oversized_table_opens_the_next_page_and_text_resumes_after_it() {
    let core = open(TALENT, 110);
    let anchor = nodes(&core, 25);
    assert!(table_of(&anchor, 330).is_none());
    assert_eq!(lines_of(&anchor, 330).len(), 2);
    let kept = lines_of(&anchor, 332);
    assert_eq!(kept.len(), 1, "{kept:?}");
    let opened = nodes(&core, 26);
    let table = table_of(&opened, 330).expect("표 첫 조각");
    let expected = body(&opened).y + 283.0 * HU;
    assert!((table.y - expected).abs() < 1.0, "{} ≠ {expected}", table.y);
    // 첫 조각은 바깥 아래 여백과 아래 캡션 자리를 비우고 닫힌다. 그래서 여덟째 행은 첫 줄만 남는다.
    let page = body(&opened);
    let left = page.y + page.height - (table.y + table.height);
    assert!(left > f64::from(1134 + 1760) * HU, "{left}");
    let closed = nodes(&core, 27);
    let table = table_of(&closed, 330).expect("표 끝 조각");
    let rest = lines_of(&closed, 332);
    assert_eq!(rest.len(), 3, "{rest:?}");
    assert!(rest[0].1 >= table.y + table.height);
}

/// 쪽 경계 나눔 표의 첫 조각과 이어받은 조각은 같은 선에서 닫힌다. 둘 다 아래 캡션 자리를 비운다.
#[test]
fn docs_592_first_and_continued_fragments_close_on_the_same_line() {
    let core = open(TALENT, 110);
    let bottom = |number| {
        let table = table_of(&nodes(&core, number), 338).expect("문단 338 표");
        table.y + table.height
    };
    assert!((bottom(28) - bottom(29)).abs() < 1.0);
}

/// 저장 때와 다른 쪽에서 끝난 표 뒤에서는 저장 쪽 끝이 아니라 남은 높이로 줄을 가른다. 저장 줄은
/// 문단 334 의 셋째 줄에서 되감기지만 인쇄는 그 줄까지 이 쪽에 둔다. 기준 글줄의 줄 간격도 표 끝과
/// 다음 줄 사이에 다시 들어가지 않는다.
#[test]
fn docs_592_text_after_the_moved_table_fills_the_remaining_page() {
    let core = open(TALENT, 110);
    let found = nodes(&core, 27);
    let kept = lines_of(&found, 334);
    assert_eq!(kept.len(), 3, "{kept:?}");
    assert!(kept[2].0.starts_with("바와 같이"), "{kept:?}");
    let next = lines_of(&nodes(&core, 28), 334);
    assert_eq!(next.len(), 2, "{next:?}");
}

/// 앞 조각이 저장 쪽 경계를 지나 한 줄을 더 담으면, 끝 조각 뒤 문단은 저장 자리(37262HU)에서 그
/// 한 줄(2160HU)만큼 올라온다. 그래서 문단 332 의 둘째 줄도 이 쪽에 들어간다.
#[test]
fn docs_652_text_after_a_shortened_last_fragment_moves_up_with_it() {
    let core = open(COOPERATIVE, 113);
    let found = nodes(&core, 24);
    let lines = lines_of(&found, 324);
    let expected = body(&found).y + f64::from(37262 - 2160) * HU;
    assert!(
        (lines[0].1 - expected).abs() < 1.0,
        "{lines:?} ≠ {expected}"
    );
    assert_eq!(lines_of(&found, 332).len(), 2);
}

/// 각주가 든 빈 번호 문단도 저장 줄 경계(40자·80자)를 지키지 않고 끝까지 다시 채운다.
#[test]
fn docs_652_empty_number_paragraph_with_a_footnote_is_refilled() {
    let core = open(COOPERATIVE, 113);
    let lines: Vec<_> = (40..=46)
        .flat_map(|page| lines_of(&nodes(&core, page), 509))
        .collect();
    assert!(lines[0].0.trim_end().ends_with("어느 목"), "{:?}", lines[0]);
    assert!(lines[1].0.starts_with("에 해당하는지는"), "{:?}", lines[1]);
    assert!(lines[2].0.starts_with("질 내용에"), "{:?}", lines[2]);
}

/// 칸 선언이 본문을 넘어도 글이 모두 들어가면 표는 저장된 개체 높이에서 닫힌다.
#[test]
fn docs_788_table_filling_the_page_closes_at_its_object_height() {
    let core = open(RESCUE, 137);
    let table = table_of(&nodes(&core, 2), 21).expect("차례 표");
    assert!(
        (table.height - 45541.0 * HU).abs() < 0.1,
        "{}",
        table.height
    );
}

/// 그림자 붙은 네모(U+F072)는 Wingdings 의 1825/2048em 만 전진하고 그림자를 위쪽에 둔다.
#[test]
fn docs_788_shadowed_square_keeps_its_own_advance() {
    let core = open(RESCUE, 137);
    let svg = core.render_page_svg_native(3).expect("svg");
    assert!(!svg.contains('\u{f072}'));
    let tree = core.build_page_render_tree(3).expect("tree");
    let mut found = Vec::new();
    collect(&tree.root, &mut found);
    let (run, bbox) = found
        .iter()
        .find_map(|(kind, bbox)| match kind {
            RenderNodeType::TextRun(run) if run.text.starts_with('\u{f072}') => Some((run, *bbox)),
            _ => None,
        })
        .expect("네모 기호 글줄");
    let positions = EmbeddedTextMeasurer.compute_char_positions(&run.text, &run.style);
    let advance = run.style.font_size * 1825.0 / 2048.0;
    assert!(
        (positions[1] - positions[0] - advance).abs() < 0.3,
        "{positions:?} {advance} {bbox:?}"
    );
}

/// 쪽의 모든 글을 그린 순서로 잇는다.
fn text_of(found: &[(RenderNodeType, BoundingBox)]) -> String {
    found
        .iter()
        .filter_map(|(kind, _)| match kind {
            RenderNodeType::TextRun(run) => Some(run.text.as_str()),
            _ => None,
        })
        .collect()
}

/// 앞 조각이 저장된 되감김을 지나쳐 나뉘었으면 뒤 행의 되감김도 옛 기록이다. 행 10 의 세 줄은
/// 29쪽에 모두 들어가고 30쪽은 행 11 부터 시작한다.
#[test]
fn docs_592_later_row_is_not_cut_at_a_page_reset_the_table_already_left() {
    let core = open(TALENT, 110);
    let found = text_of(&nodes(&core, 29));
    assert!(
        found.contains("개방성") && found.contains("탐색하는"),
        "{found}"
    );
    let next = text_of(&nodes(&core, 30));
    assert!(!next.contains("탐색하는"), "{next}");
    assert!(next.contains("특정 주제나 상황에"), "{next}");
}

/// 앞 제목이 앞쪽으로 당겨져 표가 통째로 들어가도, 표에 밀린 기준 줄이 본문을 넘으면 문단과 표가
/// 함께 다음 쪽을 연다.
#[test]
fn docs_652_table_follows_its_host_line_pushed_off_the_page() {
    let core = open(COOPERATIVE, 113);
    let found = nodes(&core, 30);
    assert_eq!(lines_of(&found, 384).len(), 1, "제목은 30쪽 끝");
    let found = nodes(&core, 31);
    let above = table_of(&found, 389).expect("문단 389 표");
    assert!(table_of(&found, 390).is_none());
    let next = nodes(&core, 32);
    let table = table_of(&next, 390).expect("문단 390 표");
    let page = body(&next);
    assert!((table.y - (page.y + f64::from(398 + 141) * HU)).abs() < 1.0);
    // 31쪽에 남은 자리는 표보다 크지만 기준 줄까지는 담지 못한다.
    let rest = page.y + page.height - (above.y + above.height);
    assert!(rest > table.height && lines_of(&next, 391)[0].1 > table.y + table.height);
}

/// 줄 높이가 그림 상자와 같은 글자 취급 그림은 그 줄이 그림을 닫는다. 가운데 정렬한 칸에서 앞뒤 글과
/// 그림을 합친 내용의 위아래 빈 자리가 같다.
#[test]
fn docs_592_centered_cell_counts_the_inline_picture_line_once() {
    let core = open(TALENT, 110);
    let found = nodes(&core, 51);
    let image = found
        .iter()
        .find_map(|(kind, bbox)| matches!(kind, RenderNodeType::Image(_)).then_some(*bbox))
        .expect("칸 안 그림");
    let cell = found
        .iter()
        .filter(|(kind, _)| matches!(kind, RenderNodeType::TableCell(_)))
        .map(|(_, bbox)| *bbox)
        .find(|cell| {
            cell.x <= image.x
                && cell.x + cell.width >= image.x + image.width
                && cell.y <= image.y
                && cell.y + cell.height >= image.y + image.height
        })
        .expect("그림을 담은 칸");
    let lines: Vec<_> = found
        .iter()
        .filter(|(kind, bbox)| {
            matches!(kind, RenderNodeType::TextLine(_))
                && bbox.x >= cell.x
                && bbox.y >= cell.y
                && bbox.y + bbox.height <= cell.y + cell.height
        })
        .map(|(_, bbox)| (bbox.y, bbox.y + bbox.height))
        .collect();
    let above = lines[0].0 - cell.y;
    let below = cell.y + cell.height - lines[lines.len() - 1].1;
    assert!((above - below).abs() < 2.0, "{above} {below}");
    assert!(lines[lines.len() - 1].0 >= image.y + image.height);
}

/// 휴먼명조의 붙임표 자리(U+00AD)는 대신 그리는 글꼴의 387/1024em 만 전진한다.
#[test]
fn docs_788_soft_hyphen_uses_the_printed_glyph_advance() {
    let core = open(RESCUE, 137);
    let tree = core.build_page_render_tree(3).expect("tree");
    let mut found = Vec::new();
    collect(&tree.root, &mut found);
    let run = found
        .iter()
        .find_map(|(kind, _)| match kind {
            RenderNodeType::TextRun(run)
                if run.text.contains('\u{ad}') && run.style.font_family.contains("휴먼명조") =>
            {
                Some(run)
            }
            _ => None,
        })
        .expect("휴먼명조 붙임표 글줄");
    let at = run.text.chars().position(|ch| ch == '\u{ad}').unwrap();
    let positions = EmbeddedTextMeasurer.compute_char_positions(&run.text, &run.style);
    let advance = positions[at + 1] - positions[at];
    let expected =
        (run.style.font_size * 387.0 / 1024.0) * run.style.ratio + run.style.letter_spacing;
    assert!((advance - expected).abs() < 0.3, "{advance} {expected}");
}

/// 저장된 쪽 배치를 떠난 쪽에서는 문단 안의 저장 쪽 끝이 아니라 남은 높이로 줄을 가른다. 문단 341 은
/// 저장 줄이 둘째 줄 뒤에서 되감기지만 셋째 줄 상자까지 이 쪽에 들어간다.
#[test]
fn docs_592_page_tail_keeps_the_line_that_fits_past_the_stored_page_end() {
    let core = open(TALENT, 110);
    let kept = lines_of(&nodes(&core, 30), 341);
    assert_eq!(kept.len(), 3, "{kept:?}");
    let next = lines_of(&nodes(&core, 31), 341);
    assert_eq!(next.len(), 6, "{next:?}");
}

/// 저장할 때 한 쪽에 놓였던 표가 나뉘면, 끝 조각 뒤 글은 저장된 쪽 위치가 아니라 조각 아래에서 이어진다.
/// 그 쪽의 다음 표도 앞 글의 끝에서 시작해 글을 덮지 않는다.
#[test]
fn docs_652_text_and_table_follow_the_newly_split_table() {
    let core = open(COOPERATIVE, 113);
    let found = nodes(&core, 54);
    let rest = table_of(&found, 625).expect("표 끝 조각");
    let bottom = rest.y + rest.height;
    let after = lines_of(&found, 626)[0].1;
    // 표 아래에는 바깥 여백과 기준 줄 한 줄(2160HU)만 있다.
    let gap = after - bottom;
    assert!((gap - f64::from(141 + 2160) * HU).abs() < 1.0, "{gap}");
    let last = lines_of(&found, 628).pop().expect("문단 628 끝 줄").1;
    let table = table_of(&found, 630).expect("문단 630 표");
    let expected = last + f64::from(2 * 2160 + 141) * HU;
    assert!((table.y - expected).abs() < 1.0, "{} ≠ {expected}", table.y);
    assert!(lines_of(&found, 631)[0].1 > table.y + table.height);
}

/// 앞 흐름의 줄 수가 바뀌어도 앞 문단 끝에 붙어 저장된 표는 지금 흐름의 앞 문단 끝에서 시작한다.
#[test]
fn docs_652_table_follows_text_whose_lines_left_the_stored_position() {
    let core = open(COOPERATIVE, 113);
    let found = nodes(&core, 44);
    let last = lines_of(&found, 519).pop().expect("문단 519 끝 줄").1;
    let table = table_of(&found, 521).expect("문단 521 표");
    // 519 끝 줄과 빈 문단 520 이 각각 2160HU 를 차지하고, 표는 그 아래 위 여백 뒤에 선다.
    let expected = last + f64::from(2 * 2160 + 283) * HU;
    assert!((table.y - expected).abs() < 1.0, "{} ≠ {expected}", table.y);
}

/// 저장할 때 행 사이에서 나뉘었던 표가 한 쪽에 모두 들어가도 바깥 위 여백은 남는다.
#[test]
fn docs_652_table_that_fits_whole_again_keeps_its_top_margin() {
    let core = open(COOPERATIVE, 113);
    let found = nodes(&core, 40);
    let above = lines_of(&found, 472).pop().expect("문단 472").1;
    let table = table_of(&found, 473).expect("문단 473 표");
    let expected = above + f64::from(2160 + 141) * HU;
    assert!((table.y - expected).abs() < 1.0, "{} ≠ {expected}", table.y);
    let after = lines_of(&found, 475)[0].1;
    // 표 아래 여백과 빈 문단 474 의 한 줄이 다음 번호 제목과의 간격이다.
    let gap = after - (table.y + table.height);
    assert!((gap - f64::from(141 + 2160) * HU).abs() < 1.0, "{gap}");
}

/// 다시 채운 글자 단위 문단에서 한글 글자 뒤의 곧은 큰따옴표는 다음 줄 머리에 올 수 있다.
#[test]
fn docs_652_straight_quote_may_open_a_refilled_line() {
    let core = open(COOPERATIVE, 113);
    let lines = lines_of(&nodes(&core, 59), 696);
    let split = lines
        .iter()
        .position(|(text, _)| text.starts_with("\"이라 한다)"))
        .unwrap_or_else(|| panic!("{lines:?}"));
    assert!(lines[split - 1].0.ends_with("\"업력"), "{lines:?}");
}

/// 저장할 때 표와 기준 줄이 함께 새 쪽을 연 표는, 표 상자만 들어가고 그 아래 기준 줄이 안 들어가는
/// 자리에서 둘 다 다음 쪽으로 간다. 표 캡션도 따라가 다음 쪽 맨 위에 온다.
#[test]
fn docs_731_table_and_its_host_line_open_the_next_page_together() {
    let core = open(CUSTODY, 126);
    let found = nodes(&core, 44);
    assert!(table_of(&found, 281).is_none());
    let last = lines_of(&found, 279).pop().expect("문단 279 끝 줄").1;
    let next = nodes(&core, 45);
    let table = table_of(&next, 281).expect("문단 281 표");
    let (page, tail) = (body(&next), body(&found));
    // 앞 쪽에 남은 자리는 표보다 크다. 넘어간 까닭은 표가 아니라 그 아래 기준 줄이다.
    assert!(tail.y + tail.height - last > table.height);
    let caption = next
        .iter()
        .find_map(|(kind, bbox)| match kind {
            RenderNodeType::TextRun(run) if run.text.contains("만족 - 의사") => Some(*bbox),
            _ => None,
        })
        .expect("표 4-17 캡션");
    assert!(caption.y >= page.y && caption.y + caption.height <= table.y);
    assert!(!text_of(&found).contains("만족 - 의사"));
}

/// 다음 쪽으로 함께 간 표와 기준 줄 아래 글은 저장된 줄 자리에서 이어진다. 표 바깥 상자의 위아래
/// 여백과 기준 줄 한 줄이 모두 흐름에 남는다.
#[test]
fn docs_731_text_after_the_moved_table_keeps_both_outer_margins() {
    let core = open(CUSTODY, 126);
    let found = nodes(&core, 45);
    let table = table_of(&found, 281).expect("문단 281 표");
    let first = lines_of(&found, 283)[0].1;
    // 아래 여백 283, 기준 줄 1940, 빈 문단 282 의 한 줄 1940.
    let gap = first - (table.y + table.height);
    assert!((gap - f64::from(283 + 2 * 1940) * HU).abs() < 1.0, "{gap}");
    let expected = body(&found).y + 17912.0 * HU;
    assert!((first - expected).abs() < 1.0, "{first} ≠ {expected}");
}

/// 쪽 맨 위에 선 표는 세로 오프셋과 바깥 위 여백만큼 내려온다.
#[test]
fn docs_652_table_opening_the_page_keeps_its_offset_and_top_margin() {
    let core = open(COOPERATIVE, 113);
    let found = nodes(&core, 32);
    let table = table_of(&found, 390).expect("문단 390 표");
    let expected = body(&found).y + f64::from(398 + 141) * HU;
    assert!((table.y - expected).abs() < 1.0, "{} ≠ {expected}", table.y);
}

/// 저장할 때 나뉘었던 표가 통째로 들어가면 뒤 문단은 표 상자와 바깥 아래 여백(141HU) 아래에서
/// 이어진다. 표의 세로 오프셋만큼 되올라가 표를 덮지 않는다. 32쪽은 그 사이에 기준 줄이 하나 있다.
#[test]
fn docs_652_text_stays_below_the_table_that_fits_whole_again() {
    let core = open(COOPERATIVE, 113);
    for (page, para, host_line) in [(36, 421, 0), (32, 390, 1200 + 960)] {
        let found = nodes(&core, page);
        let table = table_of(&found, para).expect("통째로 들어간 표");
        let successor = lines_of(&found, para + 1)[0].1;
        let gap = successor - (table.y + table.height);
        let expected = f64::from(141 + host_line) * HU;
        assert!((gap - expected).abs() < 1.0, "{page}쪽: {gap} ≠ {expected}");
    }
}

/// 굵은 한양견명조의 숫자는 가는 글자보다 1/20em 넓게 나아간다.
#[test]
fn docs_788_bold_gyeonmyeong_digits_are_wider() {
    let core = open(RESCUE, 137);
    let checked = [40, 41]
        .into_iter()
        .flat_map(|page| nodes(&core, page))
        .filter_map(|(kind, _)| match kind {
            RenderNodeType::TextRun(run) => Some(run),
            _ => None,
        })
        .filter(|run| run.style.bold && run.style.font_family.starts_with("한양견명조"))
        .filter_map(|run| {
            let at = run.text.chars().position(|ch| ch.is_ascii_digit())?;
            let mut plain = run.style.clone();
            plain.bold = false;
            let width = |style| {
                let x = EmbeddedTextMeasurer.compute_char_positions(&run.text, style);
                x[at + 1] - x[at]
            };
            let added = width(&run.style) - width(&plain);
            let expected = run.style.font_size * run.style.ratio / 20.0;
            assert!((added - expected).abs() < 0.3, "{added} {expected}");
            Some(())
        })
        .count();
    assert!(checked > 0);
}

/// EMF 부채꼴은 두 방사선 사이를 화면의 반시계 방향으로 채운다.
#[test]
fn docs_592_emf_pie_follows_the_counterclockwise_arc() {
    fn record(out: &mut Vec<u8>, kind: u32, values: &[u32]) {
        out.extend(kind.to_le_bytes());
        out.extend((8 + 4 * values.len() as u32).to_le_bytes());
        out.extend(values.iter().flat_map(|value| value.to_le_bytes()));
    }
    let pie = |from: [u32; 2], to: [u32; 2]| {
        let mut emf = Vec::new();
        record(
            &mut emf,
            1,
            &[
                0,
                0,
                100,
                50,
                0,
                0,
                2646,
                1323,
                0x464D_4520,
                0x10000,
                0,
                3,
                1,
                0,
                0,
                0,
                1920,
                1080,
                508,
                286,
            ],
        );
        record(
            &mut emf,
            47,
            &[0, 0, 100, 50, from[0], from[1], to[0], to[1]],
        );
        record(&mut emf, 14, &[0, 16, 20]);
        let total = emf.len() as u32;
        emf[48..52].copy_from_slice(&total.to_le_bytes());
        let svg = rhwp::emf::convert_to_svg(&emf, (0.0, 0.0, 100.0, 50.0)).expect("EMF");
        let path = svg.split(" d=\"").nth(1).expect("path");
        let path = &path[..path.find('"').expect("path 끝")];
        let numbers: Vec<f64> = path
            .split(|ch: char| ch.is_ascii_alphabetic() || ch.is_whitespace() || ch == ',')
            .filter_map(|part| part.parse().ok())
            .collect();
        numbers
            .chunks_exact(2)
            .map(|point| (point[0].round() as i32, point[1].round() as i32))
            .collect::<Vec<_>>()
    };
    // 오른쪽에서 위쪽까지는 사분의 일, 위쪽에서 오른쪽까지는 나머지 사분의 삼이다. 방사점은 타원
    // 밖에 있어도 방향만 쓴다.
    let quarter = pie([200, 25], [50, 0]);
    assert_eq!(quarter[..2], [(50, 25), (100, 25)], "{quarter:?}");
    assert_eq!(quarter.last(), Some(&(50, 0)), "{quarter:?}");
    assert!(
        quarter.iter().all(|(x, y)| *x >= 50 && *y <= 25),
        "{quarter:?}"
    );
    let rest = pie([50, 0], [200, 25]);
    assert_eq!(rest[..2], [(50, 25), (50, 0)], "{rest:?}");
    assert_eq!(rest.last(), Some(&(100, 25)), "{rest:?}");
    assert!(
        rest.contains(&(0, 25)) && rest.contains(&(50, 50)),
        "{rest:?}"
    );
}

/// 한 문단에 놓인 어울림 표들은 가로로 겹쳐도 저마다 제 세로 오프셋과 바깥 위 여백에서 시작한다.
#[test]
fn docs_684_square_tables_of_one_paragraph_keep_their_own_offsets() {
    let core = open(ARSENIC, 223);
    let found = nodes(&core, 1);
    let top = body(&found).y;
    let tables: Vec<BoundingBox> = found
        .iter()
        .filter_map(|(kind, bbox)| match kind {
            RenderNodeType::Table(table) if table.para_index == Some(0) => Some(*bbox),
            _ => None,
        })
        .collect();
    assert_eq!(tables.len(), 3);
    // 위 캡션이 있는 큰 표는 세로 오프셋만큼 내려간 바깥 상자에서 캡션 높이를 더 내려가 시작한다.
    let caption = found
        .iter()
        .find_map(|(kind, bbox)| match kind {
            RenderNodeType::TextRun(run) if run.text.contains("최종보고서") => Some(*bbox),
            _ => None,
        })
        .expect("위 캡션");
    for table in &tables {
        if table.height > 500.0 {
            let outer = top + f64::from(9926 + 283) * HU;
            assert!(caption.y >= outer - 1.0, "{} < {outer}", caption.y);
            assert!(table.y >= caption.y + caption.height - 1.0);
        } else {
            let expected = top + 283.0 * HU;
            assert!((table.y - expected).abs() < 1.0, "{} ≠ {expected}", table.y);
        }
    }
}

/// 앞 행에서 걸친 칸의 줄만 저장 쪽 경계에서 되감기면, 새 행은 나누지 않고 다음 쪽에서 시작한다.
#[test]
fn docs_684_row_starting_at_the_stored_page_edge_is_not_split() {
    let core = open(ARSENIC, 223);
    let rows = |page: u32| -> Vec<u16> {
        nodes(&core, page)
            .iter()
            .filter_map(|(kind, _)| match kind {
                RenderNodeType::TableCell(cell) if cell.col > 0 => Some(cell.row),
                _ => None,
            })
            .collect()
    };
    let (before, after) = (rows(218), rows(219));
    assert!(before.iter().all(|row| *row < 8), "{before:?}");
    assert!(after.contains(&8), "{after:?}");
}

/// 내장 EMF가 좌표 변환으로 눕힌 글자는 바깥 WMF의 글꼴 각도가 0이어도 누워서 나온다.
#[test]
fn docs_684_chart_axis_title_keeps_the_embedded_rotation() {
    use base64::Engine;
    let core = open(ARSENIC, 223);
    let svg = core.render_page_svg_native(118).expect("svg");
    let titles: Vec<String> = svg
        .split("data:image/svg+xml;base64,")
        .skip(1)
        .map(|rest| {
            let end = rest.find('"').expect("그림 끝");
            let bytes = base64::engine::general_purpose::STANDARD
                .decode(&rest[..end])
                .expect("base64");
            let chart = String::from_utf8(bytes).expect("utf8");
            chart
                .split("<text")
                .skip(1)
                .filter(|text| text.contains("rotate(-90,"))
                .filter_map(|text| text.split('>').nth(1)?.chars().next())
                .collect()
        })
        .collect();
    assert_eq!(titles.len(), 2);
    for title in titles {
        assert!(title.starts_with("Inorganic"), "{title}");
    }
}

/// 위 범례 차트 조각의 (글, x, y)를 그린 차례로 모은다.
fn chart_texts(svg: &str) -> Vec<(String, f64, f64)> {
    let chart = svg
        .split("data-ole-chart-presentation=\"legacy-top-legend\"")
        .nth(1)
        .expect("위 범례 차트");
    let chart = &chart[..chart.find("</g>").expect("차트 끝")];
    let number = |tag: &str, name: &str| -> f64 {
        let rest = tag.split(&format!(" {name}=\"")).nth(1).expect(name);
        rest[..rest.find('"').unwrap()].parse().expect(name)
    };
    chart
        .split("<text")
        .skip(1)
        .map(|rest| {
            let (tag, value) = rest.split_once('>').expect("글자");
            let value = value[..value.find('<').unwrap()].to_string();
            (value, number(tag, "x"), number(tag, "y"))
        })
        .collect()
}

/// 값 레이블이 하나도 없는 막대 차트도 저장한 축 이름으로 계열과 범주를 가린다. 한 계열의 이름이
/// 범례에, 두 휴대 조건이 범주 축에 놓인다.
#[test]
fn docs_542_bar_chart_without_value_labels_keeps_its_series_direction() {
    let core = open(POLICE, 151);
    let svg = core.render_page_svg_native(107).expect("svg");
    let texts = chart_texts(&svg);
    let of = |name: &str| {
        let found: Vec<_> = texts.iter().filter(|(text, ..)| text == name).collect();
        assert_eq!(found.len(), 1, "{name}: {texts:?}");
        found[0].clone()
    };
    let legend = of("권총 사용");
    let alone = of("권총만 휴대하는 경우");
    let both = of("권총과 삼단봉을 동시에 휴대하는 경우");
    let zero = of("0");
    assert!(legend.2 < of("18").2);
    assert!(alone.2 > zero.2 && (alone.2 - both.2).abs() < 0.01);
    assert!(alone.1 < both.1);
}

/// 범례 이름의 간격은 저장한 글 상자 폭이라, 긴 이름도 다음 표식을 밀지 않고 한 줄에 늘어선다.
#[test]
fn docs_542_line_chart_legend_keeps_the_stored_name_pitch() {
    let core = open(POLICE, 151);
    let svg = core.render_page_svg_native(89).expect("svg");
    let texts = chart_texts(&svg);
    let top = texts.iter().find(|(text, ..)| text == "100").expect("100");
    let names: Vec<_> = texts.iter().filter(|(.., y)| *y < top.2 - 5.0).collect();
    assert_eq!(names.len(), 6, "{names:?}");
    let pitch = names[1].1 - names[0].1;
    for pair in names.windows(2) {
        assert!((pair[1].1 - pair[0].1 - pitch).abs() < 0.01, "{names:?}");
        assert!((pair[1].2 - pair[0].2).abs() < 0.01, "{names:?}");
    }
}

/// 용지·쪽 기준 어울림 그림의 바깥 아래끝에서 시작하는 문단은 앞 문단이 쪽을 이어 열었어도 저장된
/// 쪽 원점에서 잰 자리에 놓인다.
#[test]
fn docs_542_text_below_a_page_square_picture_keeps_the_stored_origin() {
    let core = open(POLICE, 151);
    for (page, para, vpos) in [(61, 210, 41507.0), (68, 241, 36349.0)] {
        let found = nodes(&core, page);
        let first = lines_of(&found, para)[0].1;
        let expected = body(&found).y + vpos * HU;
        assert!(
            (first - expected).abs() < 1.0,
            "{page}쪽 {first} ≠ {expected}"
        );
    }
}

/// 자리차지 표 띠가 밀어낸 줄이 저장 좌표에 놓이면 그 아래 문단과 표도 같은 쪽 원점을 쓴다.
#[test]
fn docs_542_blocks_below_a_table_band_keep_the_stored_origin() {
    let core = open(POLICE, 151);
    let found = nodes(&core, 139);
    let top = body(&found).y;
    let table = table_of(&found, 610).expect("문단 610 표");
    let expected = top + f64::from(16605 + 60) * HU;
    assert!((table.y - expected).abs() < 1.0, "{} ≠ {expected}", table.y);
    let first = lines_of(&found, 613)[0].1;
    let expected = top + 32711.0 * HU;
    assert!((first - expected).abs() < 1.0, "{first} ≠ {expected}");
}
