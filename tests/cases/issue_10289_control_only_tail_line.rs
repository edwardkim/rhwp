//! 관계형·고정형 — 글자처럼 취급 표 뒤의 제어만 담은 저장 줄이 줄 상자를 차지해 다음 문단을 그 아래에서 연다(관계형), 전체 쪽수 = 한컴 2쪽(고정형).
//! 주석 갱신: 2026-12-14 11:35 KST (신규 파일).
//! 측정: 2026-12-14 KST, 수정 소스(upstream/devel 4c254ee93f 위 typeset.rs·layout.rs 변경), scripts/visual_sweep.py --silhouette-only
//!   (색상 경계 보정 전 2px 내용 실루엣 raw, silhouette_raw_match_percent), 96 DPI, --compat 2024,
//!   기준 pdf/issue10289/animal_test_reannouncement_control_only_tail-2024.pdf (Hancom PDF 1.3.0.404,
//!   Hwp 2024 13.0.0.564, 전체 2쪽 = rhwp 2쪽).
//!   대상 1쪽(제목 표·꼬리 줄·「□ 추진 배경」): Native 98.85%, fresh WASM 98.78% (수정 전 devel 4c254ee93f Native 53.35%).
//!   전쪽 최저: Native 98.85%(1쪽), fresh WASM 98.78%(1쪽).
//!   증거: mydocs/pr/assets/issue_10289/native/animal_silhouette.tsv,
//!   mydocs/pr/assets/issue_10289/wasm/animal_silhouette.tsv, 대표 PNG 같은 폴더.
//! 주석 갱신: 2026-12-14 19:28 KST. 추가 공개 원본 `installment-provider-disclosure.hwp`.
//! 관계형 검사 — 3쪽 연속 표의 원점 간격을 원본 저장값과 대조한다.
//! 고정형 검사 — 전체 쪽수는 한컴 2020 Print와 같은 17쪽이다.
//! 측정 코드 `0919eea10a`, 96 DPI, compat 2022. 3쪽 Native 99.69% · fresh WASM 99.68%.
//! 전쪽 최저 점수는 Native 99.50% · fresh WASM 99.52%.
//! 기준 `pdf/issue10289/installment-provider-disclosure-2020.pdf`는 Hancom PDF 1.3.0.550 단면 인쇄.
//! 원본 출처: https://www.korea.kr/news/pressReleaseView.do?newsId=156488812
//! 주석 갱신 2026-12-31 01:54 KST. 직전 파일 변경은 2026-12-14T20:09:47+09:00의 d14330ae1a이다.
//! 2026-12-30~31 코드 792070911e, visual_sweep.py --silhouette-only --compat 2024, 96 DPI,
//! 보정 전 2px 실루엣(silhouette_raw_match_percent), Native / fresh WASM 순서다.
//! 기준 animal_test_reannouncement_control_only_tail-2024.pdf 를 한글 2024 13.0.0.4225 Print 로 바꾸고
//!  위의 13.0.0.564 본은 `-build564.pdf` 로 보관했다.
//! 1쪽 99.94% / 99.97%, 전체 2쪽 최저 99.91%(2쪽) / 99.97%(1쪽).
//! 증거 mydocs/pr/assets/docs1251/{native,wasm}/ 의 TSV 와 PNG.

#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue10289/animal_test_reannouncement_control_only_tail.hwp";

fn core() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).unwrap_or_else(|e| panic!("parse {SAMPLE}: {e:?}"))
}

fn walk<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
    out.push(node);
    for child in &node.children {
        walk(child, out);
    }
}

fn hu_to_px(hu: i32) -> f64 {
    f64::from(hu) * 96.0 / 7200.0
}

#[test]
fn control_only_tail_line_occupies_its_box_before_the_next_paragraph() {
    let core = core();
    assert_eq!(core.page_count(), 2, "한컴 2024 Print 와 같은 2쪽");

    // 문단 0: 줄 0 = 구역·단 정의, 줄 1 = 1×1 제목 표(글자처럼, 줄간격 900),
    // 줄 2 = 새 번호·머리말 제어만(줄 높이 1900, 줄간격 1140). 문단 1 의 저장 vpos
    // 8050 = 5010 + 1900 + 1140 — 제어만 담은 줄도 줄 상자를 차지한다.
    let para = &core.document().sections[0].paragraphs[0];
    assert!(para.text.is_empty(), "문단 0 은 글자가 없다");
    let table_line = &para.line_segs[1];
    let tail_line = &para.line_segs[2];
    assert_eq!(
        tail_line.vertical_pos,
        table_line.vertical_pos + table_line.line_height + table_line.line_spacing,
        "꼬리 줄은 표 줄 바로 다음 저장 줄"
    );
    let next_vpos = core.document().sections[0].paragraphs[1].line_segs[0].vertical_pos;
    assert_eq!(
        next_vpos,
        tail_line.vertical_pos + tail_line.line_height + tail_line.line_spacing,
        "다음 문단은 꼬리 줄 상자 뒤에서 시작한다"
    );

    let tree = core.build_page_render_tree(0).expect("1쪽 렌더 트리");
    let mut nodes = Vec::new();
    walk(&tree.root, &mut nodes);
    let title: BoundingBox = nodes
        .iter()
        .find_map(|node| match &node.node_type {
            RenderNodeType::Table(table) if table.para_index == Some(0) => Some(node.bbox),
            _ => None,
        })
        .expect("1쪽에 제목 표가 있다");
    let first_top = |needle: &str| {
        nodes
            .iter()
            .find(|node| matches!(&node.node_type, RenderNodeType::TextRun(run) if run.text.contains(needle)))
            .map(|node| node.bbox.y)
            .unwrap_or_else(|| panic!("1쪽에 \"{needle}\" 글줄이 없다"))
    };
    let heading = first_top("추진");
    let body = first_top("일몰");
    let content = first_top("주요");

    // 표 아래 여백 = 표 줄의 줄간격 + 꼬리 줄 높이 + 꼬리 줄 간격(저장값).
    let tail_box =
        hu_to_px(table_line.line_spacing + tail_line.line_height + tail_line.line_spacing);
    let gap = heading - (title.y + title.height);
    assert!(
        gap >= tail_box - 2.0,
        "제목 표 아래({:.1})와 「□ 추진 배경」({heading:.1}) 사이 {gap:.1}px 는 표 줄간격과 꼬리 줄 상자 {tail_box:.1}px 를 담는다",
        title.y + title.height
    );
    assert!(
        heading < body && body < content,
        "제목 → 추진 배경 → 본문 → 주요 내용 순서"
    );
}

/// 관계형. 한컴 2020 Print에 보인 제목 표 두 개의 저장 원점 차이를 보존한다.
#[test]
fn control_anchor_and_tail_keep_the_next_table_at_the_stored_origin() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue10289/installment-provider-disclosure.hwp");
    let bytes = std::fs::read(path).expect("공정거래위원회 공개 원본");
    let mut core = DocumentCore::from_bytes(&bytes).expect("공개 원본 열기");
    core.set_hangul2024_compat(false);
    assert_eq!(core.page_count(), 17, "한컴 2020 Print의 전체 쪽수");

    let section = &core.document().sections[1];
    let para = &section.paragraphs[0];
    let [anchor, title, tail] = para.line_segs.as_slice() else {
        panic!("구역 첫 문단에는 앵커·표·제어 줄이 각각 하나 있다");
    };
    let next = &section.paragraphs[1].line_segs[0];
    assert_eq!(title.vertical_pos, anchor.text_height + anchor.line_spacing);
    assert_eq!(
        next.vertical_pos,
        tail.vertical_pos + tail.line_height + tail.line_spacing
    );

    let tree = core.build_page_render_tree(2).expect("3쪽 렌더 트리");
    let mut nodes = Vec::new();
    walk(&tree.root, &mut nodes);
    let table_top = |paragraph| {
        nodes
            .iter()
            .find_map(|node| match &node.node_type {
                RenderNodeType::Table(table) if table.para_index == Some(paragraph) => {
                    Some(node.bbox.y)
                }
                _ => None,
            })
            .expect("3쪽의 연속 제목 표")
    };
    let observed = table_top(1) - table_top(0);
    let expected = hu_to_px(next.vertical_pos - title.vertical_pos);
    assert!(
        (observed - expected).abs() <= 1.0,
        "연속 표의 원점 간격 {observed:.2}px, 저장 원점 차이 {expected:.2}px"
    );
}
