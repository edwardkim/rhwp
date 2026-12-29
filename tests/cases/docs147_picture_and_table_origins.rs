//! 관계형·고정형 렌더링 회귀. 그림의 이월·캡션과 표 앞뒤 글줄이 인쇄본과 같은 쪽·같은 자리에 놓이는지 검사한다.
//! 주석 갱신 2026-12-30 00:47 KST. 글줄 기준선과 그림 상자는 한글 2020 인쇄본에서 읽었고, 순서·포함·개수는 관계 검사다.
//! 측정 2026-12-29, 96 DPI, 색상 경계 보정 전 2px 실루엣(`silhouette_raw_match_percent`), 한글 2020 Print PDF와
//! 전쪽 대조(Native / fresh WASM):
//! - `pdf/docs147/seedling_training_notice-2020.pdf`: 4쪽 100.00% / 100.00%, 전체 4쪽(PDF 4쪽), 전쪽 최저 99.97% / 99.84%
//! - `pdf/docs147/drug_reevaluation-2020.pdf`: 1쪽 99.96% / 99.97%, 전체 7쪽(PDF 7쪽), 전쪽 최저 99.85% / 99.91%
//! - `pdf/docs147/volunteer_launch-2020.pdf`: 7쪽 100.00% / 100.00%, 전체 7쪽(PDF 7쪽), 전쪽 최저 99.28% / 99.25%
//! - `pdf/docs147/semiconductor_report-2020.pdf`: 2쪽 99.84% / 99.84%, 전체 2쪽(PDF 2쪽), 전쪽 최저 99.84% / 99.84%
//!
//! 증거는 `mydocs/pr/assets/docs147/`에 있다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};
use rhwp::DocumentCore;

const SEEDLING: &str = "samples/docs147/seedling_training_notice.hwp";
const DRUG: &str = "samples/docs147/drug_reevaluation.hwp";
const VOLUNTEER: &str = "samples/docs147/volunteer_launch.hwp";
const STUDY: &str = "samples/issue8891/1480000-201900510_facility_pollution_study.hwp";
const SEMICONDUCTOR: &str = "samples/docs147/semiconductor_report.hwp";

fn open(path: &str, pages: u32) -> DocumentCore {
    let core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    assert_eq!(core.page_count(), pages, "{path}");
    core
}

struct Line {
    text: String,
    /// 첫 글자의 왼쪽.
    x: f64,
    baseline: f64,
    /// 이 줄을 품은 가장 안쪽 칸.
    cell: Option<BoundingBox>,
}

struct Page {
    lines: Vec<Line>,
    images: Vec<BoundingBox>,
}

fn page(core: &DocumentCore, index: u32) -> Page {
    fn walk(node: &RenderNode, cell: Option<&BoundingBox>, out: &mut Page) {
        let mut cell = cell;
        match &node.node_type {
            RenderNodeType::TableCell(_) => cell = Some(&node.bbox),
            RenderNodeType::Image(_) => out.images.push(node.bbox),
            RenderNodeType::TextLine(line) => {
                let runs: Vec<_> = node
                    .children
                    .iter()
                    .filter_map(|child| match &child.node_type {
                        RenderNodeType::TextRun(run) if !run.text.trim().is_empty() => {
                            Some((child.bbox.x, run.text.as_str()))
                        }
                        _ => None,
                    })
                    .collect();
                if let Some((x, _)) = runs.first() {
                    out.lines.push(Line {
                        text: runs.iter().map(|(_, text)| *text).collect(),
                        x: *x,
                        baseline: node.bbox.y + line.baseline,
                        cell: cell.copied(),
                    });
                }
            }
            _ => {}
        }
        for child in &node.children {
            walk(child, cell, out);
        }
    }
    let mut out = Page {
        lines: Vec::new(),
        images: Vec::new(),
    };
    walk(
        &core.build_page_render_tree(index).unwrap().root,
        None,
        &mut out,
    );
    out
}

impl Page {
    /// 이 말이 든 줄은 쪽에 하나뿐이다.
    fn line(&self, text: &str) -> &Line {
        let found: Vec<_> = self
            .lines
            .iter()
            .filter(|line| line.text.contains(text))
            .collect();
        assert_eq!(found.len(), 1, "{text}");
        found[0]
    }

    fn assert_baselines(&self, expected: &[(&str, f64)]) {
        for (text, baseline) in expected {
            let actual = self.line(text).baseline;
            assert!(
                (actual - baseline).abs() <= 2.0,
                "{text}: {actual} {baseline}"
            );
        }
    }

    /// 왼쪽 위 모서리가 이 자리인 그림은 하나뿐이다.
    fn image_at(&self, x: f64, y: f64) -> &BoundingBox {
        let found: Vec<_> = self
            .images
            .iter()
            .filter(|at| (at.x - x).abs() <= 2.0 && (at.y - y).abs() <= 2.0)
            .collect();
        let all: Vec<_> = self.images.iter().map(|at| (at.x, at.y)).collect();
        assert_eq!(found.len(), 1, "{x} {y}: {all:?}");
        found[0]
    }
}

/// #147: 글자처럼 취급한 그림으로 끝난 구간도 후행 줄간격을 다음 구간에 겹쳐 더하지 않는다.
#[test]
fn docs147_zone_after_an_inline_picture_line_starts_at_its_stored_line() {
    let page = page(&open(SEEDLING, 4), 3);
    page.assert_baselines(&[
        ("1. 교육목적", 232.5),
        ("4. 교재 및 수료증 교부", 922.7),
        ("5. 유의사항", 236.5),
    ]);
}

/// #147: 둘째 단의 표는 제목 줄 아래, 저장된 자리에 놓인다.
#[test]
fn docs147_second_column_table_stays_below_its_title() {
    let page = page(&open(SEEDLING, 4), 3);
    page.assert_baselines(&[
        ("[육묘업 신규 등록자 교육 일정표]", 508.7),
        ("육묘업 등록 교육 과정(16시간)", 538.9),
    ]);
    let title = page.line("[육묘업 신규 등록자 교육 일정표]");
    let head = page.line("육묘업 등록 교육 과정(16시간)");
    let cell = head.cell.expect("표 첫 칸");
    assert!(cell.y >= title.baseline, "{cell:?} {}", title.baseline);
}

/// #207: 글앞 그림 뒤 글자처럼 취급한 표의 음수 줄간격도 뒤 본문의 시작에 든다.
#[test]
fn docs147_body_after_a_table_line_with_negative_spacing() {
    page(&open(DRUG, 7), 0).assert_baselines(&[
        ("식약처, 콜린알포세레이트", 308.9),
        ("식품의약품안전처(처장", 395.4),
        ("이번 임상 재평가 대상이", 572.7),
    ]);
}

/// #314: 쪽을 넘친 왼쪽 그림은 다음 쪽 맨 위로 가고, 그 쪽 문단의 자기 그림은 그 아래로 밀린다.
#[test]
fn docs147_left_picture_moves_to_the_next_page_top() {
    let core = open(VOLUNTEER, 7);
    assert_eq!(
        page(&core, 5).images.len(),
        1,
        "6쪽에는 앞 문단의 그림만 남는다"
    );
    let page = page(&core, 6);
    assert_eq!(page.images.len(), 2);
    let carried = page.image_at(83.0, 102.0);
    let own = page.image_at(83.0, 262.6);
    assert!(carried.y + carried.height <= own.y);
    page.assert_baselines(&[
        ("[주민과 함께하는", 110.4),
        ("가질 수 있도록", 278.4),
        ("서초전문자원봉사단은 2008년", 446.4),
        ("지난 2007년 3월에", 681.6),
    ]);
    for text in ["[주민과 함께하는", "가질 수 있도록"] {
        let line = page.line(text);
        assert!((line.x - 309.0).abs() <= 2.0, "{text}: {}", line.x);
        assert!(line.x >= carried.x + carried.width);
    }
    let full = page.line("서초전문자원봉사단은 2008년");
    assert!((full.x - 84.6).abs() <= 2.0, "{}", full.x);
}

/// 반례: 다음 쪽 첫 줄이 그 그림의 폭만큼 들어가 있지 않으면 그림은 자기 문단의 쪽에 남는다.
#[test]
fn docs147_left_picture_without_its_lane_stays_with_the_host() {
    let mut core = open(VOLUNTEER, 7);
    let mut document = core.document().clone();
    let opening = &mut document.sections[0].paragraphs[81];
    assert_eq!(opening.line_segs[0].column_start, 16380 + 2 * 567);
    opening.line_segs[0].column_start -= 1000;
    core.set_document(document);
    assert_eq!(page(&core, 5).images.len(), 2);
    assert_eq!(page(&core, 6).images.len(), 1);
}

/// 반례: 캡션 문단에 든 그림의 아래 캡션도 글줄이 한 번만 그린다.
#[test]
fn docs147_caption_of_a_picture_inside_a_caption_is_drawn_once() {
    let core = open(STUDY, 241);
    page(&core, 22).line("투입물질에 대한 국내 법규 적용 파악");
}

/// #320: 표 칸의 글줄이 그린 그림도 위 캡션을 한 번 그리고 그만큼 내려간다.
#[test]
fn docs147_inline_picture_in_a_cell_draws_its_top_caption() {
    let mut core = open(SEMICONDUCTOR, 2);
    let caption = "GVC에서 반도체 기업의 비즈니스 모델";
    let before = page(&core, 1);
    let picture = before
        .images
        .iter()
        .find(|at| at.width > 500.0)
        .expect("칸 안의 그림");
    assert!((picture.y - 235.3).abs() <= 2.0, "{picture:?}");
    before.assert_baselines(&[(caption, 225.5)]);
    let line = before.line(caption);
    let cell = line.cell.expect("그림이 든 칸");
    assert!(line.baseline <= picture.y && line.baseline >= cell.y);
    assert!(picture.y + picture.height <= cell.y + cell.height + 0.5);

    // 반례: 캡션이 없으면 제목 줄도 이동량도 없다.
    let mut document = core.document().clone();
    let mut removed = 0;
    for paragraph in &mut document.sections[0].paragraphs {
        for control in &mut paragraph.controls {
            let Control::Table(table) = control else {
                continue;
            };
            for control in table
                .cells
                .iter_mut()
                .flat_map(|cell| &mut cell.paragraphs)
                .flat_map(|paragraph| &mut paragraph.controls)
            {
                if let Control::Picture(picture) = control {
                    removed += usize::from(picture.caption.take().is_some());
                }
            }
        }
    }
    assert_eq!(removed, 2);
    core.set_document(document);
    let after = page(&core, 1);
    assert!(after.lines.iter().all(|line| !line.text.contains(caption)));
}
