//! 관계형·고정형 회귀 — 분할 표의 제목과 중첩 표의 소속, 가운데 맞춤, 전체 쪽수.
//! 주석 갱신 2026-12-22T10:29:21+09:00. 직전 파일 커밋 2026-12-22T10:20:55+09:00 cfd3ace9a369af03f94a7dbc497f974ff0548222.
//! 이전 측정은 96dpi PDFium, 2px 보정 전 실루엣 raw이며 수치 순서는 Native/fresh WASM이다.
//! 파일 이름이 -2020.pdf로 끝나는 아래 자료의 실제 Creator는 Hwp 2022 0.0.0.0이다.
//! 2022 호환 모드의 참고 측정으로만 구분한다. 2024 호환 모드의 자료는 Hwp 2024 13.0.0.3622다.
//! hwpx_sample2.hwpx · hwpx_sample2-hwpx-2020.pdf (2026-12-21 KST).
//! 전 29쪽 최저 98.61541/98.76050%.
//! 8쪽 99.97672/99.97771%, 9쪽 99.96695/99.97143%, 19쪽 99.92321/99.93092%.
//! hwpx_sample2.hwpx · hwpx_sample2-2024.pdf (2026-12-21 KST).
//! 전 29쪽 최저 99.09719/98.91195%.
//! 8쪽 99.97749/99.99152%, 9쪽 99.98710/99.96457%, 19쪽 99.92317/99.93620%.
//! 원본 및 실행 파일 해시와 쪽별 수치는 `mydocs/pr/assets/issue_7063_nested_title/`의 inputs.tsv와 silhouette.tsv에 있다.
//!
//! [Issue #7063 레인②] 쪽 중간에서 시작하는 조각의 상자·clip·정렬을 가른다.
//!
//! # 무엇이 깨져 있었나
//!
//! `#7095` 는 «마지막이 아닌 조각의 상자는 내용이 아니라 쪽이 정한다» 를 세우면서
//! `row_heights[0] = pinned_height` **한 줄**로 세 가지를 동시에 정했다.
//!
//! ```text
//!   ① 테두리 상자 높이     ← 쪽이 정해야 한다
//!   ② clip(보이는 줄)·칸 안 중첩 표가 쓰는 높이  ← 예산이 자른 그대로여야 한다
//!   ③ 세로 정렬의 기준 높이 ← ① 안에서 ②를 정렬해야 한다
//! ```
//!
//! 그 주석의 전제(*"예산이 같은 상자로 잘랐으므로 보이는 줄은 상자 안에 있다"*)는 **쪽 상단**
//! 조각에서만 성립한다. 쪽 **중간** 조각은 예산이 그 상자를 모르므로 ①을 늘리면 ②가 따라
//! 늘어나, 칸 안 중첩 표가 더 큰 높이를 보고 다시 쪼개진다 — 이미 **다음 쪽에 배치된 행**이
//! 이 쪽에도 그려졌다(`hwpx_sample2.hwp` 8쪽: 9쪽 첫 행 `구  분`·`조회방법` 이 8쪽
//! 1086~1124px 에도 나온다).
//!
//! 그래서 `#6923` 은 쪽 중간 조각을 통째로 제외했고, 그 결과 조각 상자가 내용 끝에서 끊겨
//! 이슈 본문의 레인 ②(쪼개진 `Center` 칸이 `Top` 으로 강제됨, 3.33px)가 남아 있었다.
//!
//! # 독립 기대값 — 한/글 정본
//!
//! `pdf/hwpx_sample2-hwpx-2020.pdf` (Hancom PDF 1.3.0.550 · Hwp 2022 · 29쪽 = rhwp 29쪽).
//! 쪽 척도(1122.5/1121.33)를 걷은 값이다.
//!
//! ```text
//!   19쪽 pi=182 첫 조각        정본 상자 89.91 .. 1081.39 · 칸 내용 상단 95.06
//!     수정 전                       90.00 ..  1075.40 ·            91.90   ← 레인 ② 잔여
//!     수정 후                       90.00 ..  1081.80 ·            95.10   ← 잔차 0.04
//!
//!   HWP 쌍둥이 8쪽 pi=74       정본 상자 226.55 .. 1083.31
//!     수정 전                       226.60 .. 1018.20   (65px 짧다)
//!     수정 후                       226.60 .. 1083.70   (잔차 0.4)
//! ```
//!
//! # 잠그는 것
//!
//! ①(상자가 쪽까지) · ②(줄이 늘지 않는다 = 다음 쪽 내용 중복 없음) · ③(정렬이 상자 기준)
//! 셋을 같이 잠근다. 셋 중 하나만 되돌려도 깨진다.

#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

fn page_root(sample: &str, page_index: u32) -> RenderNode {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(sample);
    let bytes = std::fs::read(&path).expect("재현물 읽기");
    let core = DocumentCore::from_bytes(&bytes).expect("문서 로드");
    core.build_page_render_tree(page_index)
        .expect("render tree")
        .root
}

/// 본문 최상위 표(칸 안 중첩 표 제외)를 `para_index` 로 찾는다.
fn top_level_table<'a>(
    node: &'a RenderNode,
    para_index: usize,
    inside: bool,
) -> Option<&'a RenderNode> {
    let mut inside = inside;
    if let RenderNodeType::Table(t) = &node.node_type {
        if !inside && t.para_index == Some(para_index) {
            return Some(node);
        }
        inside = true;
    }
    node.children
        .iter()
        .find_map(|child| top_level_table(child, para_index, inside))
}

fn text_lines(node: &RenderNode, out: &mut Vec<f64>) {
    if matches!(node.node_type, RenderNodeType::TextLine(_)) {
        out.push(node.bbox.y);
    }
    for child in &node.children {
        text_lines(child, out);
    }
}

/// ①·③ — 19쪽 첫 조각의 상자는 쪽이 정하고, `Center` 칸 내용은 그 상자 안에서 정렬된다.
#[test]
fn issue_7063_midpage_fragment_box_reaches_the_page_and_centers_its_slice() {
    let root = page_root("samples/hwpx_sample2.hwpx", 18);
    let table = top_level_table(&root, 182, false).expect("19쪽 표 pi=182 — 시험 설정");
    let bottom = table.bbox.y + table.bbox.height;
    assert!(
        (bottom - 1081.39).abs() <= 1.0,
        "① 조각 상자 아래는 한/글 정본(1081.39px) 1px 안이어야 한다 (수정 전 1075.40): {bottom:.2}"
    );

    let mut lines = Vec::new();
    text_lines(table, &mut lines);
    lines.sort_by(f64::total_cmp);
    let first = *lines.first().expect("칸 첫 줄");
    assert!(
        (first - 95.06).abs() <= 0.5,
        "③ Center 칸 내용은 늘어난 상자 안에서 정렬돼 정본(95.06px) 0.5px 안이어야 한다 \
         (수정 전 91.90 — Top 강제): {first:.2}"
    );
}

// HWP 8쪽 검사 원본은 #7830 자산으로 이관했다. HWPX 19쪽 정상 검사는 유지한다.

// 2022·2024 호환 모드 모두 8쪽에 제목을 두고 같은 문단의 중첩 표만 9쪽으로 보낸다.
// 위아래 여백이 같은 칸이므로 첫 저장 원점 위와 제목 아래의 여유가 같아야 한다.
#[test]
fn centered_first_fragment_ends_at_the_title_before_a_nested_table_restart() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/hwpx_sample2.hwpx");
    let mut core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
    for compat in [false, true] {
        core.set_hangul2024_compat(compat);
        assert_eq!(core.page_count(), 29);
        let page8 = core.build_page_render_tree(7).unwrap();
        let page9 = core.build_page_render_tree(8).unwrap();
        let cell8 = single_body_cell(&page8.root, 74);
        let cell9 = single_body_cell(&page9.root, 74);
        let rhwp::model::control::Control::Table(source) =
            &core.document().sections[0].paragraphs[74].controls[0]
        else {
            panic!("바깥 표")
        };
        let paragraphs = &source.cells[0].paragraphs;
        let mut lines = cell8
            .children
            .iter()
            .filter_map(|item| match &item.node_type {
                RenderNodeType::TextLine(line) => Some((line.para_index.unwrap(), item.bbox.y)),
                _ => None,
            })
            .peekable();
        let origin =
            lines.peek().unwrap().1 - f64::from(paragraphs[1].line_segs[0].vertical_pos) / 75.0;
        let mut count = 0;
        let mut last_bottom = origin;
        for pi in [1, 4, 5, 6, 8, 11, 14, 15, 16, 17, 18, 19, 21] {
            for seg in paragraphs[pi]
                .line_segs
                .iter()
                .take_while(|line| line.vertical_pos > 0)
            {
                let (owner, y) = lines.next().expect("원본 제목까지의 글줄");
                assert_eq!(owner, pi);
                let expected = origin + f64::from(seg.vertical_pos) / 75.0;
                assert!(
                    (y - expected).abs() < 0.2,
                    "문단 {pi}의 저장 원점과 글줄 차이 {}",
                    y - expected
                );
                last_bottom = y + f64::from(seg.line_height) / 75.0;
                count += 1;
            }
        }
        assert_eq!(count, 24);
        assert!(lines.next().is_none());
        let above = origin - cell8.bbox.y;
        let below = cell8.bbox.y + cell8.bbox.height - last_bottom;
        assert!(
            above >= 0.0 && below >= 0.0 && (above - below).abs() < 0.2,
            "위 {above}, 아래 {below}"
        );
        let nested = |cell: &RenderNode| {
            cell.children
                .iter()
                .filter_map(|node| match &node.node_type {
                    RenderNodeType::Table(table) => table.para_index,
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(nested(cell8), [2, 9, 12]);
        assert_eq!(nested(cell9), [21]);
    }
}

fn single_body_cell(root: &RenderNode, pi: usize) -> &RenderNode {
    let table = top_level_table(root, pi, false).expect("문단의 바깥 표");
    let mut cells = table
        .children
        .iter()
        .filter(|node| matches!(node.node_type, RenderNodeType::TableCell(_)));
    let cell = cells.next().expect("중첩 표를 담은 칸");
    assert!(cells.next().is_none());
    cell
}
