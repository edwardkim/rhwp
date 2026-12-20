//! 관계형: 쪽 높이에 가까운 개체 줄 뒤에서 저장 줄이 그 줄의 점유 하단보다 위로 되감긴 TAC 장 제목 표는 앞 쪽 바닥이 아니라 다음 쪽 맨 위에 놓이고, 뒤 문단과 같은 쪽에 머문다. 줄 안 글머리 도형 제목(❑) 뒤 글 문단들은 저장 줄 간격보다 좁게 붙지 않는다.
//! 주석 갱신: 2026-12-20 06:01 KST. 새 파일이며 직전 파일 커밋은 없다.
//! 실제 측정: 2026-12-20, `scripts/visual_sweep.py --silhouette-only --dpi 96` silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣), Native(release-test, native-skia)·fresh WASM 각 전쪽. 수정 전 = devel `25f767ea95`, 수정 후 = `a7d21e1857`. 글꼴: KoPub·사용자 글꼴 폴더 공급.
//! 원본 `samples/issue10537/food_drug_crisis_training_rfp.hwp`, 전체 12쪽 = 한/글 2020 Print 12쪽(수정 전도 12쪽이나 내용이 밀림). Native / fresh WASM(수정 전 Native): 2쪽 98.16 / 98.36(57.98), 3쪽 100.00 / 99.75(5.72), 4쪽 99.83 / 99.87(27.72), 5쪽 99.81 / 99.80(21.67), 6쪽 99.74 / 99.51(24.40), 9쪽 99.97 / 99.63(26.23). 전쪽 최저: Native 98.16 / fresh WASM 98.36 — 둘 다 2쪽(목차 점선·쪽 번호 글리프 차이). 그 밖의 쪽 점수 변화 없음.
//! 정식 TSV·review·overlay: `mydocs/pr/assets/issue_10537/{native,wasm,base-native}/*_silhouette.tsv`, `*_p002_*.png`·`*_p003_*.png`·`*_p009_*.png`.
//! 확대 판독: 2쪽이 목차 상자 아래 테두리로 끝나고, 3쪽 맨 위 「Ⅰ 사업 개요」 제목 표 아래 「❑ 사업명」 이후 본문이 PDF 와 겹친다. 9쪽 「❑ 작성 시 유의사항」 아래 ○ 문단 사이 간격이 PDF 와 같다.
//! 검사 셋 모두 수정 전 FAIL(pi=21 제목 표가 3쪽이 아니라 2쪽(0 기반 [1]) / 2쪽에 pi=21 제목 표 잔류 / 9쪽 pi=114 끝 줄 → pi=115 첫 줄 25.3px < 줄 피치 36.0px) / 수정 후 PASS.
//! 독립 기대값: 한/글 2020(11.0.0.9172) Print `pdf/issue10537/food_drug_crisis_training_rfp-2020.pdf` 12쪽 — 3·4·5쪽 첫 줄이 각각 장 제목 「Ⅰ 사업 개요」·「Ⅱ 사업 내용」·「Ⅲ 사업 절차」이고, 2쪽은 목차 상자로 끝난다.
//! 저장 근거: 구역 0 pi=20 목차 TAC 도형 줄 vpos 0·lh 65341(본문 70014HU 의 93%) 뒤 pi=21 제목 표 줄 vpos 500(= 문단 앞 간격) — 앞 줄 하단보다 위에서 시작하는 되감김. 3·4쪽 끝 제목 표(pi=37 vpos 0, pi=56 vpos 500)는 2쪽 표가 밀린 연쇄 증상이다.
//! 저장 근거(9쪽): pi=113 「❑ 작성 시 유의사항」은 묶음 도형 1708×1575HU 하나(TAC, 줄 높이 1575 안에 듦)로 시작하는 쪽 첫 문단이며 줄 vpos 2000 = 문단 앞 간격, 다음 pi=114 는 개체 없는 글 문단으로 vpos 5975 = 2000 + 1575 + 뒤 간격 1200 + 앞 간격 1200. 한/글 2020 Print 의 제목 글자 위끝 91.41pt = 본문 위끝 70.87pt + 앞 간격 20pt 로, 쪽 첫 앞 간격을 쪽 원점부터 잰다.
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue10537/food_drug_crisis_training_rfp.hwp";
/// 독립 한컴 Print PDF 전체 쪽수.
const PDF_PAGES: u32 = 12;
/// (제목 표 문단, 한컴 Print 에서 그 표가 맨 위에 놓이는 0 기반 쪽).
const TITLE_TABLES: [(usize, u32); 3] = [(21, 2), (37, 3), (56, 4)];

fn load() -> DocumentCore {
    let bytes = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE))
        .expect("#10537 정식 원본 읽기");
    DocumentCore::from_bytes(&bytes).expect("문서 로드")
}

fn find_body(node: &RenderNode) -> Option<&RenderNode> {
    if matches!(node.node_type, RenderNodeType::Body { .. }) {
        return Some(node);
    }
    node.children.iter().find_map(find_body)
}

/// 본문 영역과 그 단의 최상위 자식들.
fn page_body(core: &DocumentCore, page: u32) -> (BoundingBox, Vec<RenderNode>) {
    let tree = core.build_page_render_tree(page).expect("render tree");
    let body = find_body(&tree.root).expect("Body 노드");
    let column = body
        .children
        .iter()
        .find(|c| matches!(c.node_type, RenderNodeType::Column(_)))
        .expect("Column 노드");
    (body.bbox, column.children.clone())
}

fn is_title_table(node: &RenderNode, para_index: usize) -> bool {
    matches!(&node.node_type, RenderNodeType::Table(t)
        if t.cell_context.is_none() && t.section_index == Some(0) && t.para_index == Some(para_index))
}

fn node_para(node: &RenderNode) -> Option<usize> {
    match &node.node_type {
        RenderNodeType::Table(t) if t.cell_context.is_none() => t.para_index,
        RenderNodeType::TextLine(line) => line.para_index,
        _ => None,
    }
}

/// 장 제목 표는 한컴 Print 와 같은 쪽의 맨 위에 있고, 그 쪽의 어떤 내용보다 위에 놓인다.
#[test]
fn title_tables_open_the_page_after_a_rewound_stored_line() {
    let core = load();
    assert_eq!(
        core.page_count(),
        PDF_PAGES,
        "독립 한컴 Print PDF 는 전 12쪽"
    );
    for (para_index, expected_page) in TITLE_TABLES {
        let found: Vec<u32> = (0..core.page_count())
            .filter(|page| {
                page_body(&core, *page)
                    .1
                    .iter()
                    .any(|node| is_title_table(node, para_index))
            })
            .collect();
        assert_eq!(
            found,
            vec![expected_page],
            "pi={para_index} 제목 표는 {}쪽 한 곳에만 있어야 한다",
            expected_page + 1
        );
        let (_, nodes) = page_body(&core, expected_page);
        let table = nodes
            .iter()
            .find(|node| is_title_table(node, para_index))
            .expect("제목 표");
        for other in nodes
            .iter()
            .filter(|node| !is_title_table(node, para_index))
        {
            assert!(
                other.bbox.y + 0.5 >= table.bbox.y + table.bbox.height,
                "{}쪽: pi={para_index} 제목 표 아래끝 {:.1} 위에 다른 내용(pi={:?}, y={:.1})이 있다",
                expected_page + 1,
                table.bbox.y + table.bbox.height,
                node_para(other),
                other.bbox.y
            );
        }
        // 제목 표 뒤 문단은 제목과 같은 쪽에서 이어진다.
        assert!(
            nodes
                .iter()
                .any(|node| node_para(node) == Some(para_index + 1)),
            "{}쪽: pi={} 가 제목 표 pi={para_index} 와 같은 쪽에 없다",
            expected_page + 1,
            para_index + 1
        );
    }
}

/// 제목 표가 떠난 앞 쪽은 본문 아래끝을 넘지 않고, 앞 쪽 끝 문단이 그대로 남는다.
#[test]
fn page_before_each_title_table_keeps_its_content_inside_the_body() {
    let core = load();
    for (para_index, page) in TITLE_TABLES {
        let (body, nodes) = page_body(&core, page - 1);
        assert!(
            !nodes.iter().any(|node| is_title_table(node, para_index)),
            "{}쪽에 pi={para_index} 제목 표가 남았다",
            page
        );
        assert!(
            nodes
                .iter()
                .any(|node| node_para(node) == Some(para_index - 1)),
            "{}쪽: 제목 표 앞 문단 pi={} 가 사라졌다",
            page,
            para_index - 1
        );
        let bottom = nodes
            .iter()
            .map(|node| node.bbox.y + node.bbox.height)
            .fold(f64::MIN, f64::max);
        assert!(
            bottom <= body.y + body.height + 0.5,
            "{}쪽 내용 아래끝 {bottom:.1} 이 본문 아래끝 {:.1} 을 넘는다",
            page,
            body.y + body.height
        );
    }
}

/// 9쪽 첫 제목 「❑ 작성 시 유의사항」(pi=113, 줄 안 글머리 도형)은 쪽 맨 위에서도 자기 앞 간격을
/// 저장 좌표에 담는다. 그 뒤 글 문단 사이의 세로 간격은 문단 안 줄 간격보다 작아질 수 없다
/// (문단 앞 간격 16px 가 더해진다). 수정 전에는 쪽 원점을 앞 간격만큼 잘못 잡아 pi=115 첫 줄이
/// pi=114 끝 줄 바로 아래(줄 간격보다 10px 가까이)로 당겨졌다.
#[test]
fn paragraphs_after_an_inline_mark_title_keep_their_stored_gap() {
    const PAGE_9: u32 = 8;
    let core = load();
    let (_, nodes) = page_body(&core, PAGE_9);
    let tops = |para: usize| -> Vec<f64> {
        let mut tops: Vec<f64> = nodes
            .iter()
            .filter(|node| matches!(node.node_type, RenderNodeType::TextLine(_)))
            .filter(|node| node_para(node) == Some(para))
            .map(|node| node.bbox.y)
            .collect();
        tops.sort_by(|a, b| a.total_cmp(b));
        tops
    };
    assert!(!tops(113).is_empty(), "9쪽에 제목 pi=113 이 없다");
    let first = tops(114);
    assert_eq!(first.len(), 3, "pi=114 는 저장 줄 3개");
    let pitch = first[1] - first[0];
    for (para, next) in [(114, 115), (115, 116)] {
        let last = *tops(para).last().expect("앞 문단 줄");
        let next_top = *tops(next).first().expect("뒤 문단 줄");
        assert!(
            next_top - last >= pitch + 1.0,
            "9쪽 pi={para} 끝 줄 {last:.1} → pi={next} 첫 줄 {next_top:.1}: 문단 사이 {:.1}px 가 문단 안 줄 간격 {pitch:.1}px 보다 커야 한다",
            next_top - last
        );
    }
}
