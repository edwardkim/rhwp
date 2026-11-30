//! 관계형 — [#9628] 글 뒤로 장식 표가 있는 문단의 같은 줄 TAC 표는 한 줄에 나란히 놓이고,
//! [#9629] 회전 성분이 있는 중첩 묶음 자식은 최상위 묶음 상자 안에 그려진다. 쪽수 검사는 고정형이다.
//! 주석 갱신: 2026-11-30 KST (처음 작성)
//!
//! 입력: `samples/issue9628/decoration_table_tac_row.hwp` — 공개 서식(전라북도교육청 「재무감사
//! 수감자료 서식(공립학교용)」, 한컴 9.1.0.2170 저장 HWP)의 21쪽을 rhwp `extract-pages --from 21
//! --to 21`로 발췌한 3쪽 문서. 남은 앞 구역 제목 표의 「 ․ 」(U+2024, 이 수정과 무관한 글자 폭 차이)를
//! `edit replace-text`로 「, 」로 바꿨다. 구역 2 pi=4 는 글 뒤로 1×1 표 두 개(ci=0·1)와 같은 저장 줄의
//! TAC 2×3 표 두 개(ci=2·3)를 가진 문단, pi=15 는 TAC 그림(ci=0)과 TAC 묶음(ci=1, 중첩 묶음)을 가진
//! 문단이다.
//! 기준: `pdf/issue9628/decoration_table_tac_row-2020.pdf` — 위 발췌본의 한/글 2020(11.0.0.9172)
//! Hancom PDF Print, 3쪽.
//!
//! 측정: 2026-11-30 KST, `scripts/visual_sweep.py --silhouette-only`(색상 경계 보정 전 2px 내용 실루엣
//! `silhouette_raw_match_percent`, 96 DPI), 수정 261a38cda8·a46a041f2e / base 0a9750ae81, 글꼴 공급
//! `~/Library/Fonts`.
//! - Native 전 3쪽: 100.00 / 100.00 / 99.44 (최저 99.44)
//! - fresh WASM 전 3쪽: 100.00 / 100.00 / 99.44 (최저 99.44)
//! - 수정 전(base): Native·WASM 모두 4쪽, 3쪽 36.87 / 36.85 (감사반원 2·4 표가 1·3 표 아래로 쌓여
//!   마지막 문단이 4쪽으로 넘어가고, 마지막 문단의 묶음 자식 그림이 용지 원점 근처에 그려짐)
//! - 증거: `mydocs/pr/assets/issue_9628/{native,wasm,base-native,base-wasm}/decoration_table_tac_row_silhouette.tsv`
//!   와 같은 폴더의 3쪽 review·overlay PNG. 쪽수는 한/글 Print 3쪽과 일치.
//! - 3쪽 남은 차이는 마지막 문단 글자의 굵기(설치 글꼴의 합성 굵기)와 그림 획 모양이며 위치 차이는 없다.
//!
//! 좌표 검사는 표·묶음 사이의 관계만 본다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const FIXTURE: &str = "samples/issue9628/decoration_table_tac_row.hwp";
const HANCOM_PAGES: u32 = 3;
const SECTION: usize = 2;
const SEATING_PARA: usize = 4;
const CLOSING_PARA: usize = 15;
const CLOSING_GROUP: usize = 1;

fn open() -> DocumentCore {
    let bytes = std::fs::read(FIXTURE).expect("fixture");
    DocumentCore::from_bytes(&bytes).expect("문서 로드")
}

fn find<'a>(
    node: &'a RenderNode,
    pred: &dyn Fn(&RenderNode) -> bool,
    out: &mut Vec<&'a RenderNode>,
) {
    if pred(node) {
        out.push(node);
    }
    for child in &node.children {
        find(child, pred, out);
    }
}

fn table_box(root: &RenderNode, para: usize, control: usize) -> Option<BoundingBox> {
    let mut v = Vec::new();
    find(
        root,
        &|n| {
            matches!(&n.node_type, RenderNodeType::Table(t)
                if t.section_index == Some(SECTION)
                    && t.para_index == Some(para)
                    && t.control_index == Some(control)
                    && t.cell_context.is_none())
        },
        &mut v,
    );
    match v.as_slice() {
        [] => None,
        [one] => Some(one.bbox),
        many => panic!("표 ({para},{control}) 가 {}번 그려졌다", many.len()),
    }
}

fn text_of(node: &RenderNode, out: &mut String) {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        out.push_str(run.display_text.as_deref().unwrap_or(&run.text));
    }
    for child in &node.children {
        text_of(child, out);
    }
}

fn text_top(root: &RenderNode, needle: &str) -> Option<f64> {
    let mut runs = Vec::new();
    find(
        root,
        &|n| matches!(&n.node_type, RenderNodeType::TextRun(run) if run.text.contains(needle)),
        &mut runs,
    );
    runs.iter().map(|n| n.bbox.y).reduce(f64::min)
}

#[test]
fn tac_tables_beside_behind_text_tables_share_one_row() {
    let mut core = open();
    assert_eq!(core.page_count(), HANCOM_PAGES, "한/글 Print 의 전체 쪽수");
    let tree = core.build_page_render_tree(2).unwrap();
    let root = &tree.root;

    let first = table_box(root, SEATING_PARA, 2).expect("감사반원 1·3 표(ci=2)");
    let second = table_box(root, SEATING_PARA, 3).expect("감사반원 2·4 표(ci=3)");
    assert!(
        (first.y - second.y).abs() < 0.5,
        "같은 저장 줄의 TAC 표는 같은 높이에서 시작한다: {:.2} / {:.2}",
        first.y,
        second.y
    );
    assert!(
        second.x >= first.x + first.width - 0.5,
        "둘째 TAC 표는 첫 표 오른쪽에 나란히 놓인다: {:.2} < {:.2}",
        second.x,
        first.x + first.width
    );

    let row_top = first.y;
    let row_bottom = first.y + first.height.max(second.height);
    for control in [0, 1] {
        let deco = table_box(root, SEATING_PARA, control)
            .unwrap_or_else(|| panic!("글 뒤로 장식 표 ci={control} 는 같은 쪽에 그려진다"));
        assert!(
            deco.y < row_bottom && deco.y + deco.height > row_top,
            "장식 표 ci={control} 는 TAC 표 줄과 세로로 겹친다(문단 기준 원점): {:.2}..{:.2} / {:.2}..{:.2}",
            deco.y,
            deco.y + deco.height,
            row_top,
            row_bottom
        );
    }

    let mut page_text = String::new();
    text_of(root, &mut page_text);
    assert!(
        page_text.contains("자료 준비하시느라"),
        "마지막 문단은 같은 쪽에 남는다"
    );
    let closing = text_top(root, "준비하시느라").expect("마지막 문단 글줄");
    assert!(
        closing > row_bottom,
        "마지막 문단은 TAC 표 줄 아래에 있다: {closing:.2} <= {row_bottom:.2}"
    );
}

#[test]
fn rotated_nested_group_children_stay_inside_their_group() {
    let mut core = open();
    let page = core.page_count() - 1;
    let tree = core.build_page_render_tree(page).unwrap();
    let mut groups = Vec::new();
    find(
        &tree.root,
        &|n| {
            matches!(&n.node_type, RenderNodeType::Group(g)
                if g.section_index == Some(SECTION)
                    && g.para_index == Some(CLOSING_PARA)
                    && g.control_index == Some(CLOSING_GROUP))
        },
        &mut groups,
    );
    let group = groups.first().expect("마지막 문단의 TAC 묶음");
    let frame = &group.bbox;
    let mut drawn = Vec::new();
    for child in &group.children {
        find(
            child,
            &|n| matches!(n.node_type, RenderNodeType::Path(_)),
            &mut drawn,
        );
    }
    assert!(!drawn.is_empty(), "묶음 자식 도형이 그려진다");
    for path in drawn {
        let b = &path.bbox;
        assert!(
            b.x >= frame.x - 1.0
                && b.y >= frame.y - 1.0
                && b.x + b.width <= frame.x + frame.width + 1.0
                && b.y + b.height <= frame.y + frame.height + 1.0,
            "묶음 자식 ({:.1},{:.1} {:.1}×{:.1}) 은 묶음 상자 ({:.1},{:.1} {:.1}×{:.1}) 안",
            b.x,
            b.y,
            b.width,
            b.height,
            frame.x,
            frame.y,
            frame.width,
            frame.height
        );
    }
}
