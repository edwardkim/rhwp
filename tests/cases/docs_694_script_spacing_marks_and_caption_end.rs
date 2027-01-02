//! 관계형·고정형. 문서 #694의 첨자 자간, 문서 #622의 도장·결합 기호 폭, 문서 #708의 나뉜 표 캡션과 그림 옆 문단을 검사한다.
//! 주석 갱신 2027-01-02T20:43:20+09:00
//! 관계형은 겹친 기호의 전진, 표의 행·캡션·뒤 문단의 쪽 소속, 그림 옆 줄의 소속이고, 고정형은 한글 2020 인쇄본의
//! 글자·괘선 자리(±2px)와 쪽수다.
//! 측정 2027-01-02, 96 DPI, 색상 경계 보정 전 2px 내용 실루엣 일치율(%), Native / fresh WASM:
//!   green-growth-cover-subscript 1쪽: 1쪽 100.00 / 100.00; 최저 100.00 / 100.00.
//!   energy-survey-combining-marks 3쪽: 1쪽 99.96 / 99.98, 2쪽 99.97 / 99.91, 3쪽 99.93 / 99.80; 최저 99.93 / 99.80.
//!   signboard-split-table-caption 3쪽: 1쪽 100.00 / 100.00, 2쪽 100.00 / 100.00, 3쪽 100.00 / 100.00; 최저 100.00 / 100.00.
//!   signboard-tables-caption-carry 5쪽: 1쪽 100.00 / 100.00, 2쪽 100.00 / 100.00, 3쪽 100.00 / 100.00, 4쪽 100.00 / 100.00, 5쪽 99.96 / 99.96; 최저 99.96 / 99.96.
//!   signboard-survey-picture-lane 1쪽: 1쪽 100.00 / 100.00; 최저 100.00 / 100.00.
//!   signboard-survey-title-spaces 1쪽: 1쪽 99.98 / 99.98; 최저 99.98 / 99.98.
//! 입력은 세 보고서에서 결함이 있던 쪽을 잘라 한글 2020으로 저장한 HWP다. 첫 견본은 제목 글꼴을
//! 한컴바탕으로 바꿨고 signboard-tables-caption-carry는 그림을 뺐다.
//! 증거: mydocs/pr/assets/issue_694_script_spacing_marks_and_caption_end/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

/// 글자 조각 하나. `cell`은 그 조각을 담은 가장 안쪽 칸이다.
struct Run {
    text: String,
    bbox: BoundingBox,
    baseline: f64,
    cell: Option<BoundingBox>,
}

fn collect(node: &RenderNode, cell: Option<BoundingBox>, out: &mut Vec<Run>) {
    let cell = match &node.node_type {
        RenderNodeType::TableCell(_) => Some(node.bbox),
        RenderNodeType::TextRun(run) => {
            out.push(Run {
                text: run.text.clone(),
                bbox: node.bbox,
                baseline: node.bbox.y + run.baseline,
                cell,
            });
            cell
        }
        _ => cell,
    };
    node.children
        .iter()
        .for_each(|child| collect(child, cell, out));
}

fn near(name: &str, actual: f64, print: f64) {
    assert!(
        (actual - print).abs() <= 2.0,
        "{name} {actual:.2}, 한글 {print:.2}"
    );
}

fn open(name: &str) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/docs694")
        .join(name);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).expect("open")
}

/// `page`쪽(1부터)의 글자 조각.
fn runs(core: &DocumentCore, page: u32) -> Vec<Run> {
    let tree = core.build_page_render_tree(page - 1).expect("render tree");
    let mut out = Vec::new();
    collect(&tree.root, None, &mut out);
    out
}

fn find<'a>(runs: &'a [Run], text: &str) -> &'a Run {
    runs.iter()
        .find(|run| run.text.contains(text))
        .unwrap_or_else(|| panic!("{text:?} 조각이 없다"))
}

/// 제목 끝의 아래첨자는 자간도 줄어든 글자 크기로 좁힌다. 가운데 정렬한 줄의 왼쪽 끝도 그만큼 움직인다.
#[test]
fn docs_694_script_letter_spacing_follows_the_script_size() {
    let core = open("green-growth-cover-subscript.hwp");
    assert_eq!(core.page_count(), 1, "한글 2020 인쇄본의 쪽수");
    let found = runs(&core, 1);
    near("제목 왼쪽", find(&found, "2012").bbox.x, 137.1);
    near("첨자 왼쪽", find(&found, "ECORICH").bbox.x, 534.05);
}

/// 도장 기호(U+F0099)는 글자 크기만큼 자리를 차지한다. 가운데 정렬한 줄의 왼쪽 끝으로 잰다.
#[test]
fn docs_622_the_seal_mark_advances_one_em() {
    let core = open("energy-survey-combining-marks.hwp");
    assert_eq!(core.page_count(), 3, "한글 2020 인쇄본의 쪽수");
    let found = runs(&core, 1);
    near("계약기관 줄 왼쪽", find(&found, "계약기관").bbox.x, 253.6);
}

/// 연속한 결합 화살표(U+20D7)는 한 자리에 겹치고 전진하지 않는다.
#[test]
fn docs_622_combining_arrows_overlap_without_advancing() {
    let found = runs(&open("energy-survey-combining-marks.hwp"), 2);
    let arrows = found
        .iter()
        .enumerate()
        .filter(|(_, run)| run.text.contains('\u{20D7}'))
        .map(|(index, _)| index)
        .collect::<Vec<_>>();
    assert_eq!(arrows.len(), 2, "화살표가 든 두 줄");
    for (index, next) in arrows.into_iter().zip(["지식경제부", "에너지경제연구원"]) {
        assert_eq!(found[index].text.matches('\u{20D7}').count(), 4);
        near("화살표 왼쪽", found[index].bbox.x, 443.6);
        let after = &found[index + 1];
        assert!(after.text.starts_with(next), "{:?}", after.text);
        near(&format!("{next:?}의 왼쪽"), after.bbox.x, 467.6);
    }
}

/// 나뉜 표의 마지막 행과 아래 캡션은 본문 안에 들면 같은 쪽에 남는다. 캡션 아래 줄간격은 다음 쪽을
/// 만들지 않는다.
#[test]
fn docs_708_the_last_row_and_caption_stay_on_the_page_they_fit() {
    let core = open("signboard-split-table-caption.hwp");
    assert_eq!(core.page_count(), 3, "한글 2020 인쇄본의 쪽수");
    let second = runs(&core, 2);
    let row = find(&second, "103").cell.expect("표 안의 글자");
    near("2쪽 마지막 행 아래끝", row.y + row.height, 942.3);
    let caption = find(&second, "지방자치단체 간판정비사업");
    assert!(caption.baseline > row.y + row.height);
    near("2쪽 캡션 기준선", caption.baseline, 965.0);

    let third = runs(&core, 3);
    assert!(!third.iter().any(|run| run.text.contains("103")));
    let first = find(&third, "1) ");
    assert!(first.cell.is_none());
    near("3쪽 첫 본문 기준선", first.baseline, 165.7);
}

/// 나뉘는 표의 머리행은 아래 캡션 자리까지 남을 때만 앞 쪽에 둔다. 모자라면 표 전체가 다음 쪽에서
/// 시작한다.
#[test]
fn docs_708_a_split_table_keeps_room_for_its_caption_from_the_first_page() {
    let core = open("signboard-tables-caption-carry.hwp");
    assert_eq!(core.page_count(), 5, "한글 2020 인쇄본의 쪽수");
    for (before, baseline) in [(1, 173.9), (3, 175.3)] {
        assert!(
            !runs(&core, before).iter().any(|run| run.text == "사례"),
            "{before}쪽에는 머리행이 없다"
        );
        let next = runs(&core, before + 1);
        near("머리행 기준선", find(&next, "사례").baseline, baseline);
    }
}

/// 쪽을 연 빈 문단의 그림 옆 문단들은 저장된 줄 수대로 그림 오른쪽 안에 놓인다.
#[test]
fn docs_708_lines_beside_the_page_opening_picture_keep_their_lane() {
    let core = open("signboard-survey-picture-lane.hwp");
    assert_eq!(core.page_count(), 1, "한글 2020 인쇄본의 쪽수");
    let found = runs(&core, 1);
    for (text, baseline) in [
        ("불만족이라면", 189.9),
        ("간판디자인이", 216.2),
        ("내 간판이라는", 242.6),
        ("교체전과", 295.4),
        ("사업)", 374.5),
        ("찬성할 의사는", 511.1),
    ] {
        let run = find(&found, text);
        near(text, run.baseline, baseline);
        assert!(run.bbox.x > 400.0, "{text:?}는 그림 오른쪽에서 시작한다");
        assert!(
            run.bbox.x + run.bbox.width <= 682.3,
            "{text:?} 줄은 본문 오른쪽 끝을 넘지 않는다"
        );
    }
}

/// 굵은 한양신명조의 글꼴 빈칸은 반각보다 좁다. 넘치는 제목은 빈칸만 줄고 글자는 제 폭을 지킨다.
#[test]
fn docs_708_bold_font_spaces_absorb_the_overfull_title() {
    let svg = open("signboard-survey-title-spaces.hwp")
        .render_page_svg_native(0)
        .expect("svg");
    let attr = |tag: &str, key: &str| -> Option<f64> {
        let rest = tag.split_once(&format!(" {key}=\""))?.1;
        rest.split_once('"')?.0.parse().ok()
    };
    let title = svg
        .split("<text")
        .skip(1)
        .filter_map(|tag| {
            let (head, body) = tag.split_once('>')?;
            let y = attr(head, "y")?;
            ((y - 164.6).abs() <= 2.0).then_some((
                body.split_once("</text>")?.0.chars().next()?,
                attr(head, "x")?,
            ))
        })
        .filter(|(ch, _)| !ch.is_whitespace())
        .collect::<Vec<_>>();
    let text = title.iter().map(|(ch, _)| *ch).collect::<String>();
    assert_eq!(text, "설문1_청계천간판정비사업에대한동의여부및이해정도");
    let x = |ch| title.iter().find(|(c, _)| *c == ch).expect("제목 글자").1;
    near("첫 글자", x('설'), 113.4);
    assert!(x('문') - x('설') > 14.4, "글자는 줄이지 않는다");
    for (ch, print) in [('간', 234.9), ('대', 399.5), ('동', 470.3), ('이', 618.2)] {
        near(&format!("{ch:?}의 왼쪽"), x(ch), print);
    }
}
