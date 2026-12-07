//! 관계형 — 쪽을 넘긴 자리차지 RowBreak 표의 글자 없는 host 줄은 저장 줄이 꼬리 조각의 쪽으로 되감겨 있으면 꼬리 조각 뒤 흐름에 남는다. 쪽수 검사는 고정형이다.
//! 주석 갱신: 2026-12-02T07:40:00+09:00 (직전 변경 2b842312f6, 2026-12-02)
//!
//! 입력: `samples/issue7198/156403546_negative_spacing_host_after_table.hwp` (기존 fixture, 21쪽). 문단 5 는
//! 글자 없는 host 에 1×1 자리차지·RowBreak 표 하나를 매달고 표는 1~2쪽에 나뉜다. 저장 줄: 앞 문단
//! vpos 22923, host vpos 17787(lh 1900, ls 1236) — 앞 문단보다 위로 되감겨 2쪽 꼬리 조각 끝에 있다.
//! 다음 문단 6(1×3 글자처럼 표) vpos 20923 = 17787 + 1900 + 1236.
//! 기준: `samples/issue7198/156403546_negative_spacing_host_after_table-2020.pdf` — 한/글 2020 Print, 21쪽.
//! 2쪽 꼬리 조각 아래끝에서 41.8px(host 줄) 뒤에 다음 표가 시작한다.
//! 수정 전: 글자 없는 host 의 줄 전진은 머리 조각이 소비했다고 보아 꼬리 조각 뒤에서 빠졌고, 다음 문단이
//! 글자처럼 표뿐이면 저장 사다리 판별도 걸리지 않았다(2쪽 Native 50.74, 뒤 내용이 41.8px 위).
//!
//! 측정: 2026-12-02, `scripts/visual_sweep.py --silhouette-only` 의 silhouette_raw_match_percent, 96 DPI,
//! compat 2022. 측정 소스는 `2b842312f6` 위의 후속 변경(커밋 전 작업 트리). 기준 PDF 는 2026-12-02 에
//! 같은 한/글 2020 11.0.0.9172 로 다시 인쇄했다(앞선 인쇄본은 인쇄 기기에 휴먼명조·한컴바탕이 없어 굴림·
//! Arial 로 대체돼 있었다).
//! - Native: 2쪽 99.89 (전 21쪽 최저 99.37, 7쪽). 이 수정 전 2쪽은 앞선 인쇄본 기준 50.74.
//! - fresh WASM: 2쪽 100.00 (전 21쪽 최저 99.46, 7쪽).
//! - 2쪽의 표 괘선·문단 위치는 한/글 Print 와 겹친다(같은 배율로 확대 판독).
//! - 정식 증거: `mydocs/pr/assets/issue_9479/followup/split_host_tail/{native,wasm}/`.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::table::Table;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const FIXTURE: &str = "samples/issue7198/156403546_negative_spacing_host_after_table.hwp";
const HANCOM_PAGES: u32 = 21;
/// 1~2쪽에 나뉜 1×1 자리차지 표의 host(글자 없음).
const HOST_PARA: usize = 5;
/// 꼬리 조각 뒤의 1×3 글자처럼 표 문단.
const NEXT_PARA: usize = 6;
const TAIL_PAGE: u32 = 1;

fn px(hu: i64) -> f64 {
    hu as f64 * 96.0 / 7200.0
}

fn open() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(FIXTURE);
    let bytes = std::fs::read(&path).expect("fixture");
    DocumentCore::from_bytes(&bytes).expect("문서 로드")
}

fn sole_table(core: &DocumentCore, index: usize) -> &Table {
    match core.document().sections[0].paragraphs[index]
        .controls
        .as_slice()
    {
        [Control::Table(table)] => table,
        _ => panic!("문단 {index} 는 표 하나"),
    }
}

fn collect<'a>(node: &'a RenderNode, owner: usize, out: &mut Vec<&'a RenderNode>) {
    if matches!(&node.node_type, RenderNodeType::Table(t)
        if t.para_index == Some(owner) && t.cell_context.is_none())
    {
        out.push(node);
    }
    for child in &node.children {
        collect(child, owner, out);
    }
}

/// (꼬리 조각 아래끝, 다음 문단 표 위끝)
fn tail_and_next(core: &DocumentCore) -> (f64, f64) {
    let tree = core
        .build_page_render_tree(TAIL_PAGE)
        .expect("2쪽 render tree");
    let mut tail = Vec::new();
    collect(&tree.root, HOST_PARA, &mut tail);
    let mut next = Vec::new();
    collect(&tree.root, NEXT_PARA, &mut next);
    let tail_bottom = tail
        .iter()
        .map(|node| node.bbox.y + node.bbox.height)
        .reduce(f64::max)
        .expect("2쪽의 꼬리 조각");
    (tail_bottom, next.first().expect("다음 문단의 표").bbox.y)
}

#[test]
fn rewound_empty_host_line_stays_after_the_tail_fragment() {
    let core = open();
    assert_eq!(core.page_count(), HANCOM_PAGES, "한/글 Print 의 전체 쪽수");
    let paragraphs = &core.document().sections[0].paragraphs;
    let host = &paragraphs[HOST_PARA];
    assert!(host.text.is_empty(), "host 에는 글자가 없다");
    let table = sole_table(&core, HOST_PARA);
    assert!(!table.common.treat_as_char, "자리차지 표");
    let host_seg = &host.line_segs[0];
    let previous = paragraphs[HOST_PARA - 1].line_segs.last().unwrap();
    // 저장 host 줄은 앞 문단 줄보다 위로 되감겨 있다 — 꼬리 조각이 끝나는 쪽에 저장된 줄이다.
    assert!(host_seg.vertical_pos > 0 && host_seg.vertical_pos < previous.vertical_pos);
    let next = sole_table(&core, NEXT_PARA);
    assert!(next.common.treat_as_char, "다음 문단은 글자처럼 표");
    let advance = i64::from(host_seg.line_height) + i64::from(host_seg.line_spacing);
    assert_eq!(
        i64::from(paragraphs[NEXT_PARA].line_segs[0].vertical_pos),
        i64::from(host_seg.vertical_pos) + advance,
        "접힌 사다리: 다음 vpos = host vpos + lh + ls"
    );
    let expected = px(advance + i64::from(next.outer_margin_top));

    let (tail_bottom, next_top) = tail_and_next(&core);
    let gap = next_top - tail_bottom;
    assert!(
        (gap - expected).abs() <= 1.0,
        "꼬리 조각 아래끝 → 다음 표 위끝 {gap:.2}px 는 host 줄 + 바깥 위 여백 {expected:.2}px (±1)"
    );
}

/// 반례: host 줄이 앞 문단 뒤에 이어 저장돼 있으면(되감김 없음) 머리 조각의 쪽에 속한 줄이므로
/// 꼬리 조각 뒤에 더하지 않는다. 합성 변형이며 한/글 출력 일치 증거가 아니다.
#[test]
fn empty_host_line_stored_after_the_previous_paragraph_is_not_added_after_the_tail() {
    let mut core = open();
    let mut doc = core.document().clone();
    let host_vpos = doc.sections[0].paragraphs[HOST_PARA].line_segs[0].vertical_pos;
    let previous = &mut doc.sections[0].paragraphs[HOST_PARA - 1];
    for seg in &mut previous.line_segs {
        seg.vertical_pos = host_vpos - seg.line_height - seg.line_spacing;
    }
    if let Some(source) = previous.source_line_seg_vertical_pos.as_mut() {
        for vpos in source.iter_mut() {
            *vpos = previous.line_segs[0].vertical_pos;
        }
    }
    core.set_document(doc);

    let host_seg = &core.document().sections[0].paragraphs[HOST_PARA].line_segs[0];
    let advance = px(i64::from(host_seg.line_height) + i64::from(host_seg.line_spacing));
    let (tail_bottom, next_top) = tail_and_next(&core);
    assert!(
        next_top - tail_bottom < advance - 0.5,
        "되감기지 않은 host 줄({advance:.2}px)은 꼬리 조각 뒤에 더하지 않는다: 간격 {:.2}",
        next_top - tail_bottom
    );
}
