//! 관계형·고정형 회귀. 거의 찬 쪽 뒤 저장 사다리가 쪽 위에서 다시 시작하는 글 뒤로 표 문단은 새 쪽에서 시작한다.
//! 주석 갱신: 2026-12-21 12:37 KST (새 파일)
//!
//! 입력: `samples/flag-act-decree/flag-installation.hwp` (SHA-256 `bfb01958e941734f6aeccab565d52423c11d3f87649d38f068542c22ab2a151d`,
//! 10k 코퍼스 `39549_달라지는 대한민국국기법 시행령.hwp` 와 같은 바이트, HWP 5.0.0.6).
//! 기준: 한컴 2024 Print `pdf/flag-act-decree/flag-installation.pdf` (`Hwp 2024 13.0.0.564`,
//! Hancom PDF 1.3.0.404, SHA-256 `c46beb548e6d65fbbde2eaa21b1c5ccfcc7828f169db2796eb10d7a52e331160`, 3쪽).
//! 2쪽은 「새로운 국기게양대의 설치」(문단 18)·「〈예시〉」·예시 표(문단 21)와 빈 문단 22~24 로
//! 891.4/895.7px 를 채운다. 문단 24 의 저장 줄은 vpos 66852 이고, 글 뒤로 놓인 2×1 쪽 크기 표
//! (「〈 국기게양방법 〉」)를 단 문단 25 는 vpos 500 으로 쪽 위쪽 띠에서 다시 시작한다.
//! 한컴 2024 는 문단 25 부터 3쪽에 둔다. 수정 전(devel `69604b1408`) rhwp 는 표 문단이 글 문단의
//! 저장 되감김 규칙을 지나지 않아 문단 25·26 을 2쪽 끝에 넘쳐 담았다(2쪽, 사용 높이 937.2px).
//! - 관계형: 2쪽은 「새로운 국기게양대의 설치」와 예시 표(문단 21)를 담고 「국기게양방법」은 없다.
//!   3쪽은 문단 25 의 표 하나를 담고 「〈국기게양방법〉」과 「새로운국기게양대의설치방법」이 그 표 안에
//!   있다. 3쪽 표는 본문 위끝에서 시작한다.
//! - 고정형: 전체 쪽수 3(독립 한컴 Print PDF).
//!
//! 측정: 2026-12-21, `scripts/visual_sweep.py --silhouette-only --print-bmp-full-color --compat 2024 --dpi 96
//! --font-path ttfs/opensource` (`silhouette_raw_match_percent`, 색상 경계 보정 전 2px 내용 실루엣).
//! 수정 source(`69604b1408` + 이 변경). 한컴 2024 Print 는 24비트 BMP 그림(BIN0003)을 원본 색 그대로
//! JPEG 로 담았으므로(평균 밝기 235.8 = 원본) `--print-bmp-full-color` 로 같은 인쇄 조건을 쓴다.
//! - 1쪽: Native 100.00, fresh WASM 100.00. 2쪽: Native 99.67, fresh WASM 99.67.
//!   3쪽: Native 98.08, fresh WASM 98.09.
//! - 전체 3쪽(한컴 Print 와 같음). 전쪽 최저 Native 98.08·WASM 98.09.
//! - 이 검사는 쪽 소속·표 소속·내용 존재와 쪽수만 고정하고 px 좌표는 고정하지 않는다.
//! - 증거: `mydocs/pr/assets/flag-act-decree/{native,wasm}.tsv`, 대표 review·overlay PNG.
use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

#[derive(Default)]
struct Page {
    body: Option<BoundingBox>,
    /// (문단 인덱스, 표 상자)
    tables: Vec<(Option<usize>, BoundingBox)>,
    /// 글줄마다 공백을 뺀 이어 붙인 텍스트
    lines: Vec<String>,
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
                page.lines.push(text);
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
    page.lines.iter().any(|text| text.contains(needle))
}

#[test]
fn behind_text_table_restarting_stored_ladder_starts_next_page() {
    let core = DocumentCore::from_bytes(include_bytes!(
        "../../samples/flag-act-decree/flag-installation.hwp"
    ))
    .unwrap();
    assert_eq!(core.page_count(), 3, "한컴 인쇄본과 같은 세 쪽");

    let second = page(&core, 1);
    assert!(
        has(&second, "새로운국기게양대의설치"),
        "2쪽은 예시 제목을 담는다"
    );
    assert!(
        second.tables.iter().any(|(para, _)| *para == Some(21)),
        "2쪽은 예시 표(문단 21)를 담는다"
    );
    assert!(
        !second.tables.iter().any(|(para, _)| *para == Some(25)),
        "글 뒤로 표(문단 25)는 2쪽에 없다"
    );
    assert!(
        !has(&second, "국기게양방법"),
        "국기게양방법 표 글은 2쪽에 없다"
    );

    let third = page(&core, 2);
    let (_, table) = third
        .tables
        .iter()
        .find(|(para, _)| *para == Some(25))
        .expect("3쪽은 문단 25 의 표를 담는다");
    assert!(has(&third, "〈국기게양방법〉"), "표 첫 문단은 3쪽에 있다");
    assert!(
        has(&third, "새로운국기게양대의설치방법"),
        "표 둘째 제목도 3쪽에 있다"
    );
    assert!(
        !has(&third, "〈예시〉"),
        "2쪽의 예시 머리글은 3쪽에 반복하지 않는다"
    );
    let body = third.body.as_ref().expect("3쪽 본문 영역");
    assert!(
        table.y + 0.5 >= body.y && table.y < body.y + body.height / 4.0,
        "표는 3쪽 본문 위쪽에서 시작한다: 표 {} 본문 {}",
        table.y,
        body.y
    );
}
