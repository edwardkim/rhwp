//! 관계형·고정형 회귀. 앞 줄 상자 안에서 시작한 저장 표 줄은 쪽 frame 증거가 아니다.
//! 주석 갱신: 2026-12-21 07:09 KST (새 파일)
//!
//! 입력: `samples/policy-research-review/differentiation-review.hwp` (SHA-256 `7cd2dee5f0d214d9dfff6a5c8d6d7201c9780a079399d9e4a62983fb09861a43`,
//! 10k 코퍼스 `prism_downloads/교육부/1341000-201000053_D0150010-2-000_과제 차별성 검토보고서.hwp`
//! 와 같은 바이트, 저장 제품 미기록).
//! 기준: 한컴 2024 Print `pdf/policy-research-review/differentiation-review.pdf` (`Hwp 2024 13.0.0.564`,
//! Hancom PDF 1.3.0.404, SHA-256 `cc76ea44fb6a2416f25d921b6bce14ee9d665a8775da813d51c2d0b035f9308f`, 2쪽).
//! 문단 0 은 제목 줄(vpos 1000, lh 1400, ls 840), 문단 1 은 글자처럼 취급한 6x7 표 한 줄
//! (vpos 1500, lh 64651)이다. 표 줄은 제목 줄 상자(1000..2400) 안에서 시작해 저장 사다리가
//! 자기모순이다. 한컴 2024 는 제목(쪽 위 43.2px) 뒤에 표(882px)가 들어가지 않아 표를 2쪽으로 넘긴다.
//! 수정 전(devel `25f767ea95`) rhwp 는 저장 표 줄의 바닥(66151HU = 882px ≤ 본문 895.7px)을 물리 frame
//! 으로 신뢰해 제목과 표를 1쪽에 두고 본문 아래로 넘쳐 그렸다(1쪽, 사용 높이 931.1px).
//! 표를 2쪽 첫머리로 옮기면 쪽 첫 항목인 host 문단 1 의 앞 간격(1500HU = 20px)이 확정 간격으로
//! 기록되는데, 칸 안 문단도 같은 `para_index` 자리에 칸 안 번호 1 을 넘겨 그 값을 소비했다
//! (「선행」 칸 둘째 문단이 저장 간격 20.8px 대신 40.8px 아래).
//! - 관계형: 1쪽은 제목만 담고 표가 없다. 2쪽은 표 하나를 통째로 담고(첫 행 「구 분」과 마지막 행
//!   「연구내용」) 제목은 없다. 표는 본문 영역 안에 놓인다. 「선행」 칸 둘째 문단은 첫 문단에서
//!   저장 줄 간격(vpos 1560HU = lh 1200 + ls 360)만큼 아래에 놓인다.
//! - 고정형: 전체 쪽수 2(독립 한컴 Print PDF).
//!
//! 측정: 2026-12-21, `scripts/visual_sweep.py --silhouette-only --compat 2024 --dpi 96 --font-path ttfs/opensource`
//! (`silhouette_raw_match_percent`, 색상 경계 보정 전 2px 내용 실루엣). 수정 source(`25f767ea95` + 이 변경).
//! - 1쪽: Native 97.58, fresh WASM 100.00. 2쪽: Native 99.98, fresh WASM 100.00.
//! - 전체 2쪽(한컴 Print 와 같음). 전쪽 최저 Native 97.58·WASM 100.00.
//! - Native 1쪽은 제목(한컴 내장 HFT `한양중고딕`)을 rhwp 가 Malgun Gothic 으로 대체해 생긴 글꼴 차이만
//!   남는다(글자 전진·위치 일치, 수정 전과 같음). 이 검사는 1쪽 좌표를 고정하지 않는다.
//! - 증거: `mydocs/pr/assets/policy-research-review/{native,wasm}.tsv`, 대표 review·overlay PNG.
use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

#[derive(Default)]
struct Page {
    body: Option<BoundingBox>,
    /// (문단 인덱스, 표 상자)
    tables: Vec<(Option<usize>, BoundingBox)>,
    /// 글줄마다 (공백을 뺀 이어 붙인 텍스트, 왼쪽, 위끝)
    lines: Vec<(String, f64, f64)>,
}

fn line_text(node: &RenderNode, text: &mut String) {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        text.push_str(&run.text);
    }
    for child in &node.children {
        line_text(child, text);
    }
}

fn collect(node: &RenderNode, page: &mut Page) {
    match &node.node_type {
        RenderNodeType::Body { .. } => page.body = Some(node.bbox),
        RenderNodeType::Table(table) => page.tables.push((table.para_index, node.bbox)),
        RenderNodeType::TextLine(_) => {
            let mut text = String::new();
            line_text(node, &mut text);
            let text: String = text.split_whitespace().collect();
            if !text.is_empty() {
                page.lines.push((text, node.bbox.x, node.bbox.y));
            }
        }
        _ => {}
    }
    for child in &node.children {
        collect(child, page);
    }
}

fn page(core: &DocumentCore, index: u32) -> Page {
    let tree = core.build_page_render_tree(index).unwrap();
    let mut page = Page::default();
    collect(&tree.root, &mut page);
    page
}

fn has(page: &Page, needle: &str) -> bool {
    page.lines.iter().any(|(text, _, _)| text.contains(needle))
}

#[test]
fn tac_table_starting_inside_title_line_moves_to_next_page() {
    let core = DocumentCore::from_bytes(include_bytes!(
        "../../samples/policy-research-review/differentiation-review.hwp"
    ))
    .unwrap();
    assert_eq!(core.page_count(), 2, "한컴 인쇄본과 같은 두 쪽");

    let first = page(&core, 0);
    assert!(
        has(&first, "정책연구과제차별성검토보고서"),
        "1쪽은 제목을 담는다"
    );
    assert!(first.tables.is_empty(), "표는 1쪽에 그리지 않는다");
    assert!(!has(&first, "구분"), "표 첫 행은 1쪽에 없다");

    let second = page(&core, 1);
    assert!(
        !has(&second, "정책연구과제차별성검토보고서"),
        "제목은 2쪽에 반복하지 않는다"
    );
    assert_eq!(second.tables.len(), 1, "2쪽은 표 하나를 담는다");
    let (para_index, table) = &second.tables[0];
    assert_eq!(*para_index, Some(1), "2쪽 표는 문단 1 의 표다");
    assert!(has(&second, "구분"), "표 첫 행은 2쪽에 있다");
    assert!(has(&second, "연구내용"), "표 마지막 행도 2쪽에 있다");
    let body = second.body.as_ref().expect("2쪽 본문 영역");
    assert!(
        table.y + 0.5 >= body.y,
        "표는 본문 위끝 아래에서 시작한다: 표 {} 본문 {}",
        table.y,
        body.y
    );
    assert!(
        table.y + table.height <= body.y + body.height + 0.5,
        "표는 본문 영역 안에서 끝난다: 표 끝 {} 본문 끝 {}",
        table.y + table.height,
        body.y + body.height
    );

    // 칸 안 문단은 저장 줄 사다리대로 전진한다: 「선행」 칸의 둘째 문단 저장 vpos 1560HU
    // (= 첫 줄 lh 1200 + ls 360). 쪽 첫 표 host 문단의 앞 간격(1500HU)은 칸 안에 더하지 않는다.
    let (_, first_x, first_top) = second
        .lines
        .iter()
        .find(|(text, _, _)| text == "선행")
        .expect("「선행」 칸 첫 문단");
    let (_, _, next_top) = second
        .lines
        .iter()
        .find(|(text, x, top)| text == "연구" && (x - first_x).abs() < 1.0 && top > first_top)
        .expect("「선행」 칸 둘째 문단 「연구」");
    let stored_step = 1560.0 * 96.0 / 7200.0;
    assert!(
        (next_top - first_top - stored_step).abs() <= 0.5,
        "칸 둘째 문단은 저장 줄 간격만큼 아래: 실제 {} 저장 {stored_step}",
        next_top - first_top
    );
}
