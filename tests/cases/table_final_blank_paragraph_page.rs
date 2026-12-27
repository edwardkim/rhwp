//! 관계형·고정형 회귀. 표의 마지막 조각이 쪽 하단에 닿은 뒤, 구역 마지막 빈 문단이 저장 쪽 맨 위에서 시작하면 그 문단의 쪽을 버리지 않는다.
//! 주석 갱신: 2026-12-27 09:34 KST (새 파일)
//!
//! 입력: `samples/table-final-blank-page/final-blank-after-table.hwpx` (SHA-256
//! `dd781859df682c5706383b02261ec6ccdce3d6ee7a183c02ccec9b189ee9496a`, 10k 코퍼스 `86360_(법령안) 산업재해보상보험법 시행령 일부개정령(안).hwpx` 와 같은 바이트).
//! 기준: 한컴 2024 Print `pdf/table-final-blank-page/final-blank-after-table.pdf` (`Hwp 2024 13.0.0.564`,
//! Hancom PDF 1.3.0.404, SHA-256 `eb4989392603061458cae922c7e8f2773ce62b3b2a3c4ad27686801dea3642f9`, 9쪽).
//! 문단 51 은 16×2 신·구조문대비표(쪽 6~8 에 걸침)를 단 호스트이고, 구역 마지막 문단 52 는 공백 하나만 가진다.
//! 문단 52 의 저장 줄은 vpos 500(줄 높이 1500 안쪽)으로 앞 문단 51 의 vpos 3680 보다 위에서 시작한다.
//! 표 끝 조각이 8쪽 본문을 거의 채워(887.1/905.6px) 문단 52 는 새 쪽으로 넘어가는데, 수정 전(devel `15a3eb77d2`)
//! rhwp 는 마지막 쪽에 빈 문단만 있다는 이유로 그 쪽을 버려 8쪽이 됐다. 한컴 2024 는 9쪽에 그 문단을 두고 쪽 번호만 인쇄한다.
//! - 관계형: 8쪽에는 표가 있고 9쪽에는 표가 없다. 9쪽 본문 글줄은 문단 52 하나뿐이다.
//! - 고정형: 전체 쪽수 9(독립 한컴 Print PDF).
//!
//! 측정: 2026-12-27, `scripts/visual_sweep.py --silhouette-only --compat 2024 --dpi 96`
//! (`silhouette_raw_match_percent`, 색상 경계 보정 전 2px 내용 실루엣). 수정 source(`15a3eb77d2` + 이 변경).
//! 글꼴: `ttfs/opensource` 와 같은 폴더에 한컴 설치 `HBATANG.TTF`·`HANBatang.ttf`·`HANBatangB.ttf`·`HANDotum.ttf`·`HANDotumB.ttf` 를 복사해
//! Native·fresh WASM 에 같은 `--font-path` 로 공급했다(재배포하지 않음, 증거 폴더에도 넣지 않음).
//! - Native: 1~9쪽 100.00 / 99.93 / 100.00 / 100.00 / 100.00 / 99.99 / 99.94 / 99.87 / 100.00.
//! - fresh WASM: 1~9쪽 100.00 / 99.95 / 99.98 / 100.00 / 100.00 / 99.99 / 99.94 / 99.87 / 100.00.
//! - 전체 9쪽(한컴 Print 와 같음). 전쪽 최저 Native 99.87·WASM 99.87.
//! - 수정 전(devel `15a3eb77d2` 빌드)은 8쪽으로 쪽수가 달라 `re_review_required`.
//! - 증거: `mydocs/pr/assets/table-final-blank-page/{native,wasm}.tsv`, 8·9쪽 review·overlay PNG.
//! - 이 검사는 쪽 소속과 쪽수만 고정하고 px 좌표는 고정하지 않는다.
use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

fn scan(node: &RenderNode, tables: &mut usize, body_paras: &mut Vec<usize>) {
    match &node.node_type {
        RenderNodeType::Footer | RenderNodeType::Header => return,
        RenderNodeType::Table(_) => *tables += 1,
        RenderNodeType::TextRun(run) => {
            if let Some(para) = run.para_index {
                body_paras.push(para);
            }
        }
        _ => {}
    }
    for child in &node.children {
        scan(child, tables, body_paras);
    }
}

fn page_parts(core: &DocumentCore, index: u32) -> (usize, Vec<usize>) {
    let tree = core.build_page_render_tree(index).unwrap();
    let mut tables = 0;
    let mut paras = Vec::new();
    scan(&tree.root, &mut tables, &mut paras);
    paras.dedup();
    (tables, paras)
}

#[test]
fn final_blank_paragraph_after_table_keeps_its_page() {
    let core = DocumentCore::from_bytes(include_bytes!(
        "../../samples/table-final-blank-page/final-blank-after-table.hwpx"
    ))
    .unwrap();
    assert_eq!(core.page_count(), 9, "한컴 인쇄본과 같은 아홉 쪽");

    let (tables, _) = page_parts(&core, 7);
    assert_eq!(tables, 1, "8쪽은 표의 마지막 조각을 담는다");

    let (tables, paras) = page_parts(&core, 8);
    assert_eq!(tables, 0, "9쪽에는 표가 없다");
    assert_eq!(
        paras,
        vec![52],
        "9쪽 본문 글줄은 구역 마지막 문단 52 하나뿐이다: {paras:?}"
    );
}
