//! 관계형: 저장 오프셋·바깥 여백에 대한 표 위치와 후속 문단의 옆 띠 소유를 검사한다.
//! 주석 갱신 2026-12-05T01:15:42+09:00, 직전 파일 커밋 2026-12-04T23:09:48+09:00 (584a5511d53362c5cfa5be545bd787a74a0b9213).
//! 2026-12-04~05 측정, 96 DPI 색상 경계 보정 전 2px 실루엣, compat 2022, 코드 bf6d89816e13.
//! 오프셋 0·1799·2174와 띠 1450 입력은 각각 1쪽이다. 모든 쪽 Native 99.99%, fresh WASM 100.00%다.
//! 데스크톱 한컴 2020 Print는 pdf/issue9763/, 전쪽 TSV와 직접 판독은 mydocs/pr/assets/issue_9763/integration/.

//!
//! # 무엇이 깨져 있었나
//!
//! 저장 LINE_SEG 가 없는 문서(기계 생성 서식)에서 구역 첫 문단이 글자 없이 구역·단 정의와
//! 단 폭에 가까운 어울림 표 하나만 가지면, 표가 문단 상단(본문 위끝)에 붙었다. 빈 host 표
//! 기하는 구역·단 정의 컨트롤을 "다른 개체"로 보고 포기했고, 오프셋이 host 줄 높이보다 깊으면
//! 다시 포기했다. 포기한 경로는 바깥 여백 위만 더하고 세로 오프셋을 버린다.
//!
//! # 재현물
//!
//! `samples/issue9763_square_offset/` (생성기 `gen_issue9763_fixtures.py`, 한컴 저장 공공 문서의
//! 섹터 배치를 그대로 두고 스트림만 같은 길이로 덮어씀, 실문서 내용 없음):
//!
//! ```text
//! 문단 0: 구역·단 정의 + 어울림 표(2행×2열, 행 3000HU, 문단 기준 위·왼쪽, 바깥 여백 141)
//!         host 글자 굴림 13pt, 비율 160% → host 줄 2080HU
//! 문단 1: "END"
//! square-offset-1799.hwp  세로 오프셋 1799HU(host 줄보다 얕다), 띠 600HU
//! square-offset-2174.hwp  세로 오프셋 2174HU(host 줄보다 깊다), 띠 600HU
//! square-offset-0.hwp     세로 오프셋 0, 띠 600HU
//! square-band-1450.hwp    세로 오프셋 0, 띠 1450HU(한/글 최소 줄 폭 1440HU 이상)
//! ```
//!
//! # 기대값의 출처
//!
//! 같은 형상의 실문서 8건(오프셋 1799HU·2174HU)을 웹한글기안기로 연 화면에서 표 윗변은
//! 본문 위끝 + 오프셋 + 바깥 여백 위에 있다(±1.3px). 띠 1450HU 의 표 옆 줄은 #8573 의
//! 웹한글기안기 인쇄본과 같은 규칙이다.
//!
//! # 검사하는 것
//!
//! 표 윗변, 표 아래 문단의 시작(표 아래 + 바깥 여백 아래, 빈 host 줄 없음), 띠 1450HU 에서
//! 뒤 문단이 표 옆 띠에 놓이는지.

#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const OFFSET_1799: &str = "samples/issue9763_square_offset/square-offset-1799.hwp";
const OFFSET_2174: &str = "samples/issue9763_square_offset/square-offset-2174.hwp";
const OFFSET_0: &str = "samples/issue9763_square_offset/square-offset-0.hwp";
const BAND_1450: &str = "samples/issue9763_square_offset/square-band-1450.hwp";
const TOL_PX: f64 = 0.5;
const OUTER_HU: i32 = 141;

#[derive(Debug, Clone, Copy)]
struct Rect {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
}

#[derive(Default, Debug)]
struct Page {
    body_top: Option<f64>,
    tables: Vec<(usize, Rect)>,
    lines: Vec<(usize, Rect)>,
}

fn px(hu: i32) -> f64 {
    hu as f64 * 96.0 / 7200.0
}

fn first_page(sample: &str) -> Page {
    fn rect(n: &RenderNode) -> Rect {
        Rect {
            left: n.bbox.x,
            top: n.bbox.y,
            right: n.bbox.x + n.bbox.width,
            bottom: n.bbox.y + n.bbox.height,
        }
    }
    fn walk(n: &RenderNode, page: &mut Page) {
        match &n.node_type {
            RenderNodeType::Body { .. } => {
                page.body_top.get_or_insert(n.bbox.y);
            }
            RenderNodeType::Table(table) => {
                if let Some(pi) = table.para_index {
                    page.tables.push((pi, rect(n)));
                }
                return;
            }
            RenderNodeType::TextLine(line) => {
                if let Some(pi) = line.para_index {
                    page.lines.push((pi, rect(n)));
                }
            }
            _ => {}
        }
        for c in &n.children {
            walk(c, page);
        }
    }
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(sample);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("문서 로드");
    let tree = core.build_page_render_tree(0).expect("1쪽 render tree");
    let mut page = Page::default();
    walk(&tree.root, &mut page);
    page
}

fn table(page: &Page) -> Rect {
    page.tables
        .iter()
        .find(|(p, _)| *p == 0)
        .map(|(_, r)| *r)
        .unwrap_or_else(|| panic!("1쪽에 문단 0 표: {:?}", page.tables))
}

fn line(page: &Page, pi: usize) -> Rect {
    page.lines
        .iter()
        .find(|(p, _)| *p == pi)
        .map(|(_, r)| *r)
        .unwrap_or_else(|| panic!("1쪽에 문단 {pi} 글줄: {:?}", page.lines))
}

fn body_top(page: &Page) -> f64 {
    page.body_top.expect("1쪽 본문 영역")
}

fn assert_offset_table(sample: &str, offset_hu: i32) {
    let page = first_page(sample);
    let t = table(&page);
    let expected = body_top(&page) + px(offset_hu + OUTER_HU);
    assert!(
        (t.top - expected).abs() <= TOL_PX,
        "{sample}: 표 윗변({:.2})은 본문 위끝 + 오프셋 {offset_hu}HU + 바깥 여백 위({expected:.2})다",
        t.top
    );
    let end = line(&page, 1);
    let below = t.bottom + px(OUTER_HU);
    assert!(
        (end.top - below).abs() <= TOL_PX,
        "{sample}: END 글줄 위({:.2})는 표 아래 + 바깥 여백 아래({below:.2})다 — 빈 host 줄을 더하지 않는다",
        end.top
    );
}

#[test]
fn offset_shallower_than_host_line_moves_table_down() {
    assert_offset_table(OFFSET_1799, 1799);
}

#[test]
fn offset_deeper_than_host_line_moves_table_down() {
    assert_offset_table(OFFSET_2174, 2174);
}

#[test]
fn zero_offset_table_starts_below_outer_top_margin() {
    let page = first_page(OFFSET_0);
    let t = table(&page);
    let expected = body_top(&page) + px(OUTER_HU);
    assert!(
        (t.top - expected).abs() <= TOL_PX,
        "오프셋 0: 표 윗변({:.2})은 본문 위끝 + 바깥 여백 위({expected:.2})다",
        t.top
    );
    let end = line(&page, 1);
    assert!(
        end.top + TOL_PX >= t.bottom,
        "오프셋 0: END 글줄 위({:.2})는 표 아래({:.2}) 뒤다",
        end.top,
        t.bottom
    );
}

#[test]
fn band_at_least_min_line_width_keeps_following_line_beside_table() {
    let page = first_page(BAND_1450);
    let t = table(&page);
    let end = line(&page, 1);
    assert!(
        end.top < t.bottom - TOL_PX && end.left + TOL_PX >= t.right,
        "띠 1450HU: END 글줄({:.2},{:.2})은 표(오른쪽 {:.2}, 아래 {:.2}) 옆 띠에 놓인다",
        end.left,
        end.top,
        t.right,
        t.bottom
    );
}
