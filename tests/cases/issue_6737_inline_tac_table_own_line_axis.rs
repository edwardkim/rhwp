//! 관계형·고정형 회귀 검사. 156487948의 인라인 로고 소속 및 머리글 표의 용지 경계를 확인한다.
//! 2026-12-06 08:23 KST 갱신. 이 파일의 직전 변경은 2026-09-05 16:31:10 KST `8204bdb29999`.
//! 2026-12-06 `visual_sweep.py --silhouette-only` 측정. 한컴 2024 Print, 96 DPI, 보정 전 2px 실루엣.
//! 로고가 있는 1쪽은 Native 99.12% / fresh WASM 99.40%. 전체 2쪽 최저는 99.07% / 99.40%.
//! 대조 자료는 `output/issue6737-inline-logo-dedup/official-2024/`의 Native/WASM `marine/silhouette.tsv`.
//! 같은 원본의 한컴 2024 Print PDF와 인쇄 기록은 `output/issue6737-inline-logo-dedup/hancom-print/`에 있다.
//!
//! [Issue #6737] 선행 공백이 실린 인라인 TAC 표가 391px 오른쪽에서 시작해 셀 4개가
//! 용지 밖으로 사라졌다.
//!
//! `stored_ladder_gives_tac_table_its_own_line` 은 저장 사다리가 그 표에 **자기 줄**을
//! 줬는지 보고, 줬으면 앞 공백 폭(leading)을 표의 x 에 싣지 않는다(`#6167`).
//! 그런데 그 판정이 **축이 다른 두 값을 견주고 있었다.**
//!
//! ```text
//! 156487948 pi=0   표의 문자 축 위치      40
//!                  저장 `text_start`      72   ← HWP5 축(확장 컨트롤 1개당 8 유닛)
//! ```
//!
//! 앞에 확장 컨트롤(그림 2개)이 있어 두 축이 32 만큼 벌어지고, 판정이 영원히 거짓이
//! 된다. `#6167` 이 이 술어를 세울 때 쓴 문서(113424)는 선행 컨트롤이 없어 두 축이
//! **우연히 겹쳤을 뿐**이다.
//!
//! 축 환산 대신 **기하**로 막는다 — `leading + 표폭` 이 단폭을 **한 글자(16px) 이상**
//! 넘으면 그 leading 은 실제가 아니다. 한컴은 그런 표를 다음 줄 좌단에 둔다.
//!
//! ```text
//!            표 x 시작 .. 끝        1쪽 글자
//! 수정 전     467.6 .. 1103.1        748     ← 오른쪽 309.4px 이 용지(793.7) 밖
//! 수정 후      77.5 ..  713.0        818
//! 한/글 2024   76.8 ..  713.4        818
//! ```
//!
//! ⚠ 여유 한 글자(16px)는 필러 기반 leading 을 지키기 위한 것이다 — `복학원서.hwp`
//! (`#677` 골든)는 leading 5.13px + 표 642.5 로 단폭을 **5.1px 만** 넘는데, 그 축은
//! `#1195` 한컴 실측으로 보정된 별도 축이다. 여유 없이 자르면 그 골든이 깨진다.

#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{NodeId, RenderNode, RenderNodeType};

/// 원 이슈의 실물 문서를 저장소 샘플로 고정한다.
/// 출처와 원본 SHA-256은 `samples/issue6737/README.md`에 기록한다.
fn sample() -> Vec<u8> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue6737/156487948-marine-pollution-law.hwp");
    std::fs::read(&path)
        .unwrap_or_else(|error| panic!("필수 회귀 샘플 {} 읽기 실패: {error}", path.display()))
}

fn collect(node: &RenderNode, tables: &mut Vec<(f64, f64)>, runs: &mut Vec<(f64, f64, String)>) {
    match &node.node_type {
        RenderNodeType::Table(_) => tables.push((node.bbox.x, node.bbox.x + node.bbox.width)),
        RenderNodeType::TextRun(run) => {
            runs.push((node.bbox.x, node.bbox.x + node.bbox.width, run.text.clone()))
        }
        _ => {}
    }
    for child in &node.children {
        collect(child, tables, runs);
    }
}

/// 표는 본문 왼쪽에서 시작하고 용지 안에 들어와야 한다.
#[test]
fn inline_tac_table_with_leading_spaces_starts_at_the_body_left() {
    let bytes = sample();
    let core = DocumentCore::from_bytes(&bytes).expect("문서 로드");
    assert_eq!(core.page_count(), 2, "한/글 2024 와 같은 2쪽이어야 한다");

    let tree = core.build_page_render_tree(0).expect("1쪽 render tree");
    let paper_right = tree.root.bbox.x + tree.root.bbox.width;
    let mut tables = Vec::new();
    let mut runs = Vec::new();
    collect(&tree.root, &mut tables, &mut runs);

    let header = tables
        .iter()
        .copied()
        .max_by(|a, b| (a.1 - a.0).partial_cmp(&(b.1 - b.0)).unwrap())
        .expect("1쪽에 표가 있어야 한다");

    assert!(
        header.1 <= paper_right + 0.5,
        "머리글 표가 용지 밖으로 나가면 안 된다 — #6737 회귀 \
         (표 오른쪽 {:.1} > 용지 {paper_right:.1}; 수정 전 1103.1 vs 793.7)",
        header.1
    );
    assert!(
        header.0 < 120.0,
        "머리글 표는 본문 왼쪽에서 시작해야 한다 — #6737 회귀 \
         (표 왼쪽 {:.1}; 수정 전 467.6, 한/글 76.8)",
        header.0
    );
}

/// 용지 밖으로 나가 인쇄에서 사라지던 셀 글자가 **용지 안**에 있어야 한다.
///
/// ⚠ 렌더 트리에는 결함이 있어도 노드가 남는다(용지 밖 좌표). 존재만 보면 음성
/// 대조를 통과하므로 **x 가 용지 안인지**를 봐야 한다.
#[test]
fn cells_pushed_off_the_paper_are_back_inside_the_paper() {
    let bytes = sample();
    let core = DocumentCore::from_bytes(&bytes).expect("문서 로드");
    let tree = core.build_page_render_tree(0).expect("1쪽 render tree");
    let paper_right = tree.root.bbox.x + tree.root.bbox.width;
    let mut tables = Vec::new();
    let mut runs = Vec::new();
    collect(&tree.root, &mut tables, &mut runs);

    for needle in ["총", "담당부서", "담당계장", "이종남"] {
        let hit = runs
            .iter()
            .find(|(_, _, t)| t.replace(' ', "").contains(needle));
        let (x0, x1, text) =
            hit.unwrap_or_else(|| panic!("셀 {needle:?} 글자가 1쪽에 있어야 한다 — #6737 회귀"));
        assert!(
            *x1 <= paper_right + 0.5,
            "셀 {text:?} 이 용지 안에 있어야 한다 — #6737 회귀              (x {x0:.1}..{x1:.1} > 용지 {paper_right:.1})"
        );
    }
}

fn collect_logos<'a>(
    node: &'a RenderNode,
    parent_line: Option<NodeId>,
    logos: &mut Vec<(usize, Option<NodeId>, &'a RenderNode)>,
) {
    if let RenderNodeType::Image(image) = &node.node_type {
        let control = image.control_index.filter(|control| {
            matches!(control, 2 | 3)
                && image.section_index == Some(0)
                && image.para_index == Some(0)
                && image.cell_context.is_none()
        });
        if let Some(control) = control {
            logos.push((control, parent_line, node));
        }
    }
    let line = matches!(&node.node_type, RenderNodeType::TextLine(_)).then_some(node.id);
    for child in &node.children {
        collect_logos(child, line, logos);
    }
}

#[test]
fn partial_paragraph_draws_each_inline_logo_once() {
    let core = DocumentCore::from_bytes(&sample()).expect("문서 로드");
    let first_page = core.build_page_render_tree(0).expect("1쪽 render tree");
    let mut logos = Vec::new();
    collect_logos(&first_page.root, None, &mut logos);
    logos.sort_by_key(|&(control, _, _)| control);
    let [(2, Some(left_line), left), (3, Some(right_line), right)] = logos.as_slice() else {
        let locations: Vec<_> = logos
            .iter()
            .map(|(control, line, _)| (control, line))
            .collect();
        panic!("두 로고가 1쪽 글줄에 각각 한 번 있어야 한다: {locations:?}");
    };
    assert_eq!(left_line, right_line, "두 로고의 저장 줄이 같다");
    assert!(
        left.bbox.x + left.bbox.width < right.bbox.x,
        "두 로고의 순서와 간격"
    );

    for page in 1..core.page_count() {
        let later_page = core
            .build_page_render_tree(page)
            .expect("후속 쪽 render tree");
        let mut later_logos = Vec::new();
        collect_logos(&later_page.root, None, &mut later_logos);
        assert!(later_logos.is_empty(), "로고가 후속 쪽에 중복됐다");
    }
}
