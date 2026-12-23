//! 관계형 + 고정형(전체 쪽수). #10663: 표 안 표의 칸에서 저장 줄이 되감기면 그 줄부터 다음 쪽이다.
//! 주석 갱신: 2026-12-23T11:16:42+09:00 (새 파일).
//! 원본: samples/issue10663/fire-safety-rule-ria-79566.hwp (소방청 공개 규제영향분석서).
//! 독립 기준: pdf/issue10663/fire-safety-rule-ria-79566-hwp-2020.pdf (한컴 2020 Print, 17쪽).
//! 측정: 2026-12-23, 96 DPI, 색상 경계 보정 전 2px 실루엣 raw, Native / fresh WASM 순.
//! 4쪽 100.00% / 100.00%, 5쪽 100.00% / 100.00%. 양쪽 모두 전체 17쪽, 전쪽 최저 99.05% / 99.10%(7쪽).
//! 증거: mydocs/pr/assets/issue_10663/{native,wasm}/fire-safety-rule-ria-79566_silhouette.tsv.
//! 화면 절대 좌표는 고정하지 않고 쪽 소속·순서·저장 간격만 검사한다.
//! 독립 근거: 표 바로 뒤 문단의 저장 원점 4360 HU는 되감긴 줄부터 남은 표 조각의
//! 글줄 700 + 칸 여백 282 + 남은 두 행 3096 + 표 바깥여백 282와 같다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::model::control::Control;
use rhwp::model::table::Cell;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::DocumentCore;

/// 신구조문 대비표가 있는 문단과 그 표의 «개정안» 본문 칸.
const TABLE_PARAGRAPH: usize = 15;
const REVISED_CELL: usize = 3;
/// 칸 안에서 쪽을 넘는 표의 호스트 문단. 바로 다음 문단이 새 쪽 좌표를 갖는다.
const NESTED_HOST: usize = 2;
const LAST_ON_PAGE_4: &str = "1. 소방안전관리자 자격증을 발급받은 사람";
const FIRST_ON_PAGE_5: &str = "2. 법 제34조제1항제1호 나목의 강습교육을 수료";
const NEXT_ON_PAGE_5: &str = "3. 현행 제2호와 같음";

fn load() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue10663/fire-safety-rule-ria-79566.hwp");
    DocumentCore::from_bytes(&std::fs::read(path).expect("원본")).expect("열기")
}

fn revised_cell(core: &mut DocumentCore) -> &mut Cell {
    core.document_mut().sections[0].paragraphs[TABLE_PARAGRAPH]
        .controls
        .iter_mut()
        .find_map(|control| match control {
            Control::Table(table) => Some(&mut table.cells[REVISED_CELL]),
            _ => None,
        })
        .expect("대비표")
}

fn text(node: &RenderNode, out: &mut String) {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        out.push_str(&run.text);
    }
    for child in &node.children {
        text(child, out);
    }
}

/// 쪽에 그린 글줄을 `(문자열, 위끝, 아래끝)`으로 모은다.
fn lines(core: &DocumentCore, page: u32) -> Vec<(String, f64, f64)> {
    fn walk(node: &RenderNode, out: &mut Vec<(String, f64, f64)>) {
        if matches!(node.node_type, RenderNodeType::TextLine(_)) {
            let mut value = String::new();
            text(node, &mut value);
            out.push((
                value.trim().to_string(),
                node.bbox.y,
                node.bbox.y + node.bbox.height,
            ));
            return;
        }
        for child in &node.children {
            walk(child, out);
        }
    }
    let tree = core.build_page_render_tree(page).expect("쪽 렌더 트리");
    let mut out = Vec::new();
    walk(&tree.root, &mut out);
    out
}

fn find<'a>(lines: &'a [(String, f64, f64)], prefix: &str) -> Vec<&'a (String, f64, f64)> {
    lines
        .iter()
        .filter(|(value, _, _)| value.starts_with(prefix))
        .collect()
}

/// 같은 쪽의 대비표 가운데 가장 큰 바깥 상자.
fn outer_table(core: &DocumentCore, page: u32) -> (f64, f64) {
    fn walk(node: &RenderNode, found: &mut Option<(f64, f64)>) {
        if matches!(&node.node_type, RenderNodeType::Table(table)
            if table.para_index == Some(TABLE_PARAGRAPH))
            && found.is_none()
        {
            *found = Some((node.bbox.y, node.bbox.y + node.bbox.height));
        }
        for child in &node.children {
            walk(child, found);
        }
    }
    let tree = core.build_page_render_tree(page).expect("쪽 렌더 트리");
    let mut found = None;
    walk(&tree.root, &mut found);
    found.expect("대비표 조각")
}

#[test]
fn issue10663_nested_restart_opens_the_next_page() {
    let mut core = load();
    assert_eq!(core.page_count(), 17, "한컴 2020 Print 전체 쪽수");
    let (page4, page5) = (lines(&core, 3), lines(&core, 4));

    assert_eq!(find(&page4, LAST_ON_PAGE_4).len(), 1, "앞 쪽의 마지막 줄");
    assert!(
        find(&page4, FIRST_ON_PAGE_5).is_empty(),
        "되감긴 줄이 앞 쪽에 남음"
    );
    let first = find(&page5, FIRST_ON_PAGE_5);
    assert_eq!(first.len(), 1, "되감긴 줄은 다음 쪽에 한 번만 나온다");
    let next = find(&page5, NEXT_ON_PAGE_5);
    assert_eq!(next.len(), 1, "이어지는 행");
    assert!(first[0].2 <= next[0].1, "이어받은 줄 뒤에 다음 행이 온다");

    // 뒤 문단은 이어받은 표 조각 바로 아래, 저장 원점만큼 떨어진 곳에서 시작한다.
    // 두 표의 첫 줄 간격은 저장 좌표 차이와 칸 안 위치로 정해져 화면 좌표에 의존하지 않는다.
    let cell = revised_cell(&mut core);
    let successor = cell.paragraphs[NESTED_HOST + 1].line_segs[0].vertical_pos;
    let following = cell.paragraphs[NESTED_HOST + 2].line_segs[0].vertical_pos;
    assert_eq!((successor, following), (4360, 6880), "원본의 새 쪽 좌표");
    let heading: Vec<_> = find(&page5, "■ 화재의 예방");
    let heading = heading
        .iter()
        .map(|line| line.1)
        .fold(f64::NEG_INFINITY, f64::max);
    // 이어받은 줄은 표 안 여백 141 HU, 뒤 표 제목은 행 높이 1482 안에서 가운데(391 HU)에 있다.
    let expected = f64::from(following + (1482 - 700) / 2 - 141) * 96.0 / 7200.0;
    assert!(
        (heading - first[0].1 - expected).abs() <= 0.5,
        "뒤 표까지의 저장 간격 {expected}, 실제 {}",
        heading - first[0].1
    );

    let (top, bottom) = outer_table(&core, 4);
    for (value, y, end) in page5.iter().filter(|(value, _, _)| value.contains("현행")) {
        assert!(*y >= top && *end <= bottom, "{value}: 표 밖으로 나감");
    }
}

/// 뒤 문단 좌표가 남은 조각의 높이를 입증하지 않으면 되감김만으로 쪽을 넘기지 않는다.
#[test]
fn issue10663_unproven_restart_does_not_force_a_page_cut() {
    let mut core = load();
    revised_cell(&mut core).paragraphs[NESTED_HOST + 1].line_segs[0].vertical_pos += 75;
    let document = core.document().clone();
    core.set_document(document);
    let page4 = lines(&core, 3);
    assert_eq!(
        find(&page4, FIRST_ON_PAGE_5).len(),
        1,
        "입증되지 않은 되감김은 남은 공간에 그대로 둔다"
    );
}
