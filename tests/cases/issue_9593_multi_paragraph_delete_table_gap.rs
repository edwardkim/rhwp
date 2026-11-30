//! 관계형 — 여러 문단 지우기 뒤 표 앞 간격과 저장 줄·표 조각의 소속을 검사한다 (#9593).
//! 갱신 2026-11-30 20:31 KST. 직전 파일 변경 `793cd683b6` (2026-11-30 20:22:45 KST, 작성 시각).
//! 2026-11-30, 한컴 2020 Print와 96 DPI 2px raw 실루엣을 `b17c5cbe02`에서 대조했다.
//! `mydocs/pr/assets/issue_9593/maintainer/`의 전쪽 TSV와 기준 PDF를 참조한다.
//! hwp-multi-001 9쪽, 1쪽 100.00%/100.00%, 전쪽 최저 99.91%/99.91%.
//! issue6101 11쪽, 5쪽 100.00%/100.00%, 전쪽 최저 98.52%/98.56%.
//! issue5701 2쪽, 1쪽 97.76%/97.80%, 2쪽 99.95%/99.95%, 전쪽 최저 97.76%/97.80%.
//! pic-in-head-02 6쪽, 4쪽 99.88%/99.97%, 전쪽 최저 98.01%/98.03%.
//! hwpx_sample2 #9620 — `3d2fab59eb`, 한컴 2024 Print, 96 DPI 2px raw.
//! 삽입·한 문단 지우기·여러 문단 지우기 각각 29쪽, Native/fresh WASM 전쪽 최저 98.89%/98.91%.
//! 여러 문단 지우기 9쪽 99.98%/99.98%, 10쪽 100.00%/100.00%.
//! kaf_table_section #9620 — 같은 코드와 측정법, 한컴 2020 Print.
//! 세 편집본 각각 44쪽, 19쪽 Native/fresh WASM 100.00%/100.00%.
//! 전쪽 최저 95.74%/95.82%는 신규 PDF의 31쪽 CID 오류를 포함한다.
//! 31쪽의 유효한 독립 Print 비교는 98.84%/98.79%.
//! 증거는 `mydocs/pr/assets/issue_9593/maintainer/issue9620/`에 있다.
//!
//! 여러 문단을 걸친 지우기(시작 문단 ≠ 끝 문단) 뒤, 바로 뒤 위아래 배치(글자처럼 취급 아님) 표 문단이
//! 지운 높이만큼 올라오지 않던 문제.
//!
//! `delete_range_internal` 의 여러 문단 분기는 끝 문단 앞부분을 지우고 끝 문단을 시작 문단에 합친 뒤
//! (`merge_from` — 끝 문단의 줄은 가져오지 않는다) "reflow 이전 저장 흐름 end" 를 **시작 문단**에서 쟀다.
//! 뒤 문단의 저장 첫 줄은 끝 문단 끝 기준이므로, `recalculate_section_vpos` 의 #8440 점유
//! (`current_start - start_stored_end - stored_gap`)에 시작 문단 끝과 끝 문단 끝 사이(지운 문단들의 높이)가
//! 더해져 표 위 간격으로 남았다. 저장하면 그 간격이 줄 정보(LINE_SEG)에 들어간다.
//!
//! 원본: samples/hwp-multi-001.hwp 구역 0
//!   pi=12 빈 문단 → pi=13 표 제목("< 업종별 동향(억 달러, %) >") → pi=14 위아래 배치 표 호스트.
//!   문단 12 첫머리부터 문단 13 의 두 글자까지 지운다.
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::paragraph::LineSeg;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::wasm_api::HwpDocument;

const SAMPLE: &str = "samples/hwp-multi-001.hwp";
const EMPTY: usize = 12;
const CAPTION: usize = 13;
const TABLE_HOST: usize = 14;

fn load() -> HwpDocument {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    HwpDocument::from_bytes(&std::fs::read(&path).expect("sample")).expect("load")
}

fn first_vpos(doc: &HwpDocument, pi: usize) -> i32 {
    doc.document().sections[0].paragraphs[pi].line_segs[0].vertical_pos
}

/// 로드 경로와 같은 줄 전진(TAC 호스트 줄은 th) 기준의 문단 end.
fn flow_end(doc: &HwpDocument, pi: usize) -> i32 {
    let ls: &LineSeg = doc.document().sections[0].paragraphs[pi]
        .line_segs
        .last()
        .expect("line segs");
    let h = if ls.line_height > ls.text_height && ls.text_height > 0 {
        ls.text_height
    } else {
        ls.line_height
    };
    ls.vertical_pos + h + ls.line_spacing
}

/// 표 문단 첫 줄과 바로 앞 문단 끝의 간격(HWPUNIT)
fn gap_before(doc: &HwpDocument, host: usize) -> i32 {
    first_vpos(doc, host) - flow_end(doc, host - 1)
}

fn host_has_non_tac_table(doc: &HwpDocument, pi: usize) -> bool {
    doc.document().sections[0].paragraphs[pi]
        .controls
        .iter()
        .any(|c| matches!(c, Control::Table(t) if !t.common.treat_as_char))
}

fn delete_across_caption(doc: &mut HwpDocument) {
    doc.delete_range_native(0, EMPTY, 0, CAPTION, 2, None)
        .expect("문단 12 첫머리 ~ 문단 13 의 두 글자 지우기");
}

#[test]
fn fixture_has_a_top_bottom_table_after_two_plain_paragraphs() {
    let doc = load();
    assert!(doc.document().sections[0].paragraphs[EMPTY].text.is_empty());
    assert!(!doc.document().sections[0].paragraphs[CAPTION]
        .text
        .is_empty());
    assert!(host_has_non_tac_table(&doc, TABLE_HOST));
    assert!(
        gap_before(&doc, TABLE_HOST) > 0,
        "표 문단 앞에 간격이 있어야 한다"
    );
}

#[test]
fn multi_paragraph_delete_keeps_the_gap_above_the_table() {
    let before = load();
    let gap = gap_before(&before, TABLE_HOST);
    let mut doc = load();
    delete_across_caption(&mut doc);
    let host = TABLE_HOST - 1;
    assert!(
        host_has_non_tac_table(&doc, host),
        "표 문단이 한 칸 당겨진다"
    );
    assert_eq!(
        gap_before(&doc, host),
        gap,
        "지운 뒤에도 표 위 간격은 지우기 전과 같아야 한다(지운 문단 높이가 점유로 더해지면 안 된다)"
    );
    // 표 문단은 지운 높이(남은 합친 문단 끝이 앞당겨진 만큼)만큼 올라온다
    let pulled = flow_end(&before, CAPTION) - flow_end(&doc, EMPTY);
    assert!(pulled > 0, "합친 문단 끝이 앞당겨진다: {pulled}");
    assert_eq!(
        first_vpos(&before, TABLE_HOST) - first_vpos(&doc, host),
        pulled,
        "표 문단은 지운 높이만큼 올라온다"
    );
}

#[test]
fn the_kept_gap_survives_save_and_reopen() {
    let before = load();
    let gap = gap_before(&before, TABLE_HOST);
    let mut doc = load();
    delete_across_caption(&mut doc);
    let saved = doc.export_hwp_native().expect("저장");
    let reopened = HwpDocument::from_bytes(&saved).expect("다시 열기");
    let host = TABLE_HOST - 1;
    assert!(host_has_non_tac_table(&reopened, host));
    assert_eq!(
        gap_before(&reopened, host),
        gap,
        "저장본의 줄 정보에도 같은 간격"
    );
    // 다시 저장하고 다시 열어도 같다
    let resaved = reopened.export_hwp_native().expect("다시 저장");
    let again = HwpDocument::from_bytes(&resaved).expect("두 번째 다시 열기");
    assert_eq!(gap_before(&again, host), gap);
    assert_eq!(first_vpos(&again, host), first_vpos(&doc, host));
}

#[test]
fn single_paragraph_delete_is_unchanged() {
    // 한 문단 안 지우기(시작 문단 = 끝 문단)는 이 고침과 무관하다 — 줄 수가 그대로면 뒤 문단도 그대로
    let before = load();
    let mut doc = load();
    doc.delete_range_native(0, CAPTION, 0, CAPTION, 2, None)
        .expect("문단 13 의 두 글자 지우기");
    assert_eq!(
        doc.document().sections[0].paragraphs[CAPTION]
            .line_segs
            .len(),
        before.document().sections[0].paragraphs[CAPTION]
            .line_segs
            .len()
    );
    assert_eq!(
        first_vpos(&doc, TABLE_HOST),
        first_vpos(&before, TABLE_HOST)
    );
}

/// 끝 문단이 새 쪽 첫머리에 있으면(시작~끝 사이 쪽 리셋) 끝 문단 end 는 새 쪽 좌표다. 합친 문단은 앞 쪽에 남으므로
/// 뒤 표 문단의 쪽 리셋은 그대로 남아야 한다 — 끝 문단 end 로 재면 리셋을 놓쳐 표와 그 뒤가 앞 쪽에 이어 붙는다.
#[test]
fn delete_across_a_page_break_keeps_the_page_break_before_the_table() {
    const PAGED: &str = "samples/issue6101/36361137_firefighter_training_plan.hwpx";
    const SEC: usize = 2;
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(PAGED);
    let bytes = std::fs::read(&path).expect("sample");
    let before = HwpDocument::from_bytes(&bytes).expect("load");
    let paras = &before.document().sections[SEC].paragraphs;
    // 문단 40 은 앞 쪽 끝, 문단 41 은 새 쪽 첫머리(저장 첫 줄 0), 문단 42 가 위아래 배치 표 호스트
    assert_eq!(paras[41].line_segs[0].vertical_pos, 0);
    assert!(paras[42]
        .controls
        .iter()
        .any(|c| matches!(c, Control::Table(t) if !t.common.treat_as_char)));
    let pages = before.page_count();
    let mut doc = HwpDocument::from_bytes(&bytes).expect("load");
    let fragment = doc.capture_delete_range_native(SEC, 40, 41).unwrap();
    doc.delete_range_native(SEC, 40, 0, 41, 2, None)
        .expect("문단 40 첫머리 ~ 문단 41 의 두 글자 지우기");
    let after = &doc.document().sections[SEC].paragraphs;
    let merged_end = after[40]
        .line_segs
        .last()
        .map(|ls| ls.vertical_pos + ls.line_height + ls.line_spacing)
        .expect("line segs");
    assert!(
        after[41].line_segs[0].vertical_pos < merged_end,
        "표 문단은 새 쪽에 남는다(쪽 리셋 유지): {} vs {merged_end}",
        after[41].line_segs[0].vertical_pos
    );
    assert_eq!(doc.page_count(), pages, "쪽 수가 그대로");
    let deleted_line = &paras[41].line_segs[0];
    let removed_advance = deleted_line.line_height + deleted_line.line_spacing;
    let host_origin =
        |doc: &DocumentCore| doc.document().sections[SEC].paragraphs[41].line_segs[0].vertical_pos;
    for export in [
        DocumentCore::export_hwp_native,
        DocumentCore::export_hwpx_native,
    ] {
        let mut saved = export(&doc).unwrap();
        for _ in 0..2 {
            let reopened = DocumentCore::from_bytes(&saved).unwrap();
            assert_eq!(reopened.page_count(), pages);
            assert_eq!(
                host_origin(&reopened),
                paras[42].line_segs[0].vertical_pos - removed_advance,
                "삭제한 새 쪽 첫 줄만큼 표가 올라와 새 쪽 원점에서 시작한다"
            );
            saved = export(&reopened).unwrap();
        }
    }
    doc.restore_delete_fragment_native(fragment).unwrap();
    assert_eq!(
        doc.document().sections[SEC].paragraphs[42].source_line_seg_vertical_pos,
        paras[42].source_line_seg_vertical_pos
    );
    assert_eq!(
        doc.export_hwpx_native().unwrap(),
        before.export_hwpx_native().unwrap()
    );
}

fn matching_nodes<'a>(
    root: &'a RenderNode,
    predicate: &impl Fn(&RenderNodeType) -> bool,
    output: &mut Vec<&'a RenderNode>,
) {
    if predicate(&root.node_type) {
        output.push(root);
    }
    for node in &root.children {
        matching_nodes(node, predicate, output);
    }
}

#[test]
fn edited_rewound_float_keeps_its_prefix_and_tail_on_their_printed_pages() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue5701/1270000-202200012_slice_p76_rewound_host.hwp");
    let mut doc = DocumentCore::from_bytes(&std::fs::read(source).unwrap()).unwrap();
    doc.delete_range_native(0, 5, 0, 6, 2, None).unwrap();
    let doc = DocumentCore::from_bytes(&doc.export_hwp_native().unwrap()).unwrap();
    assert_eq!(
        doc.page_count(),
        2,
        "한컴 인쇄본의 마지막 본문 줄은 둘째 쪽에 있다"
    );
    let first = doc.build_page_render_tree(0).unwrap();
    let second = doc.build_page_render_tree(1).unwrap();
    let mut table = Vec::new();
    matching_nodes(
        &first.root,
        &|node| matches!(node, RenderNodeType::Table(table) if table.para_index == Some(6) && table.cell_context.is_none()),
        &mut table,
    );
    let [table] = table.as_slice() else {
        panic!("첫 쪽 본문 표 하나")
    };
    let mut first_lines = Vec::new();
    let mut last_lines = Vec::new();
    let follower = |node: &RenderNodeType| matches!(node, RenderNodeType::TextLine(line) if line.para_index == Some(7) && line.section_index == Some(0));
    matching_nodes(&first.root, &follower, &mut first_lines);
    matching_nodes(&second.root, &follower, &mut last_lines);
    let [prefix, after_table, _, _] = first_lines.as_slice() else {
        panic!("첫 쪽에 후속 문단 네 줄")
    };
    assert_eq!(
        last_lines.len(),
        1,
        "둘째 쪽은 후속 문단의 마지막 줄부터 시작한다"
    );
    assert!(prefix.bbox.y + prefix.bbox.height <= table.bbox.y);
    assert!(table.bbox.y + table.bbox.height <= after_table.bbox.y);
    let mut closing_text = Vec::new();
    matching_nodes(
        &second.root,
        &|node| matches!(node, RenderNodeType::TextRun(run) if run.para_index == Some(17) && run.cell_context.is_none() && run.text.trim() == "하였음"),
        &mut closing_text,
    );
    assert_eq!(
        closing_text.len(),
        1,
        "둘째 쪽의 마지막 문단까지 중복 없이 배치한다"
    );
}

#[test]
fn continued_cell_keeps_the_short_stored_blank_line_between_notes() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/pic-in-head-02.hwp");
    let mut doc = DocumentCore::from_bytes(&std::fs::read(source).unwrap()).unwrap();
    doc.delete_range_native(0, 11, 0, 12, 2, None).unwrap();
    let doc = DocumentCore::from_bytes(&doc.export_hwp_native().unwrap()).unwrap();
    assert_eq!(doc.page_count(), 6);
    let Control::Table(model) = &doc.document().sections[0].paragraphs[32].controls[0] else {
        panic!("이어받는 표")
    };
    let cell = &model.cells[0].paragraphs;
    let source_delta =
        cell[10].line_segs[0].vertical_pos - cell[8].line_segs.last().unwrap().vertical_pos;
    let blank = &cell[9].line_segs[0];
    assert!(cell[9].text.is_empty() && blank.line_spacing < 0);
    assert!(source_delta > cell[8].line_segs.last().unwrap().line_height);
    let page = doc.build_page_render_tree(3).unwrap();
    let run_in_page = |needle: &str| {
        let mut runs = Vec::new();
        matching_nodes(
            &page.root,
            &|node| matches!(node, RenderNodeType::TextRun(run) if run.text.contains(needle)),
            &mut runs,
        );
        let [run] = runs.as_slice() else {
            panic!("넷째 쪽에 {needle:?}가 한 번 배치된다")
        };
        run.bbox
    };
    let preceding = run_in_page("모니터링을 실시할 수 있음");
    let note = run_in_page("IHC 28-8 pharmDx");
    let after = run_in_page("상기 급여기준은");
    let advance = rhwp::renderer::hwpunit_to_px(source_delta, 96.0);
    assert!(
        (note.y - preceding.y - advance).abs() < 1.0,
        "저장 빈 줄의 전진을 보존한다"
    );
    let mut table = Vec::new();
    matching_nodes(
        &page.root,
        &|node| matches!(node, RenderNodeType::Table(table) if table.para_index == Some(32) && table.cell_context.is_none()),
        &mut table,
    );
    let [table] = table.as_slice() else {
        panic!("넷째 쪽에 이어받은 표 하나")
    };
    assert!(table.bbox.contains(&note));
    assert!(table.bbox.y + table.bbox.height <= after.y);
}

#[test]
fn editing_after_a_split_float_keeps_its_origin_and_reflows_the_next_table() {
    enum Edit {
        Insert,
        WithinParagraph,
        AcrossParagraphs,
    }
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/hwpx_sample2.hwp");
    let bytes = std::fs::read(source).unwrap();
    let original = DocumentCore::from_bytes(&bytes).unwrap();
    let stored_origin = original.document().sections[0].paragraphs[75].line_segs[0].vertical_pos;
    let later_table_gap = |root: &RenderNode, paragraph: usize| {
        let mut titles = Vec::new();
        matching_nodes(
            root,
            &|node| {
                matches!(node, RenderNodeType::TextRun(run)
                if run.cell_context.is_none() && run.text == "현장방문 신청방법")
            },
            &mut titles,
        );
        let mut tables = Vec::new();
        matching_nodes(
            root,
            &|node| {
                matches!(node, RenderNodeType::Table(table)
                if table.para_index == Some(paragraph) && table.cell_context.is_none())
            },
            &mut tables,
        );
        let ([title], [table]) = (titles.as_slice(), tables.as_slice()) else {
            panic!("제목과 다음 표가 각각 하나씩 배치된다")
        };
        assert!(title.bbox.y + title.bbox.height <= table.bbox.y);
        table.bbox.y - title.bbox.y
    };
    let before = original.build_page_render_tree(9).unwrap();
    let original_gap = later_table_gap(&before.root, 81);
    let following_table_heading = |root: &RenderNode| {
        let mut headings = Vec::new();
        matching_nodes(
            root,
            &|node| {
                matches!(node, RenderNodeType::TextRun(run)
                if run.para_index == Some(16) && run.cell_context.is_some()
                    && run.text.trim() == "유의사항")
            },
            &mut headings,
        );
        headings.len()
    };
    assert_eq!(following_table_heading(&before.root), 1);
    for (edit, expected) in [
        (Edit::Insert, "가"),
        (Edit::WithinParagraph, "다"),
        (Edit::AcrossParagraphs, "모바일 신청방법"),
    ] {
        let mut doc = DocumentCore::from_bytes(&bytes).unwrap();
        match edit {
            Edit::Insert => {
                doc.insert_text_native(0, 75, 0, "가").unwrap();
            }
            Edit::WithinParagraph => {
                doc.insert_text_native(0, 75, 0, "가나다").unwrap();
                doc.delete_range_native(0, 75, 0, 75, 2, None).unwrap();
            }
            Edit::AcrossParagraphs => {
                doc.delete_range_native(0, 75, 0, 76, 2, None).unwrap();
            }
        }
        let check = |doc: &DocumentCore| {
            assert_eq!(doc.page_count(), original.page_count());
            let edited = &doc.document().sections[0].paragraphs[75];
            assert_eq!(edited.line_segs[0].vertical_pos, stored_origin);
            assert_eq!(edited.text, expected);
            let ninth = doc.build_page_render_tree(8).unwrap();
            let tenth = doc.build_page_render_tree(9).unwrap();
            if matches!(edit, Edit::AcrossParagraphs) {
                assert_eq!(following_table_heading(&ninth.root), 1);
                assert_eq!(following_table_heading(&tenth.root), 0);
                let gap = later_table_gap(&tenth.root, 80);
                assert!(
                    (gap - original_gap).abs() < 1.0,
                    "이월 뒤 본문과 표의 상대 간격 유지"
                );
            } else {
                assert_eq!(following_table_heading(&ninth.root), 0);
                assert_eq!(following_table_heading(&tenth.root), 1);
            }
        };
        check(&doc);
        for export in [
            DocumentCore::export_hwp_native,
            DocumentCore::export_hwpx_native,
        ] {
            let reopened = DocumentCore::from_bytes(&export(&doc).unwrap()).unwrap();
            check(&reopened);
            let reopened_twice = DocumentCore::from_bytes(&export(&reopened).unwrap()).unwrap();
            check(&reopened_twice);
        }
    }
}

#[test]
fn editing_after_a_multi_page_table_keeps_the_saved_body_line_below_its_last_fragment() {
    let source =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("samples/issue9000/kaf_table_section.hwp");
    let bytes = std::fs::read(source).unwrap();
    let original = DocumentCore::from_bytes(&bytes).unwrap();
    let origin = original.document().sections[1].paragraphs[9].line_segs[0].vertical_pos;
    let check = |doc: &DocumentCore, text: &str| {
        assert_eq!(doc.page_count(), original.page_count());
        let paragraph = &doc.document().sections[1].paragraphs[9];
        assert_eq!(paragraph.line_segs[0].vertical_pos, origin);
        assert_eq!(paragraph.text, text);
        let page = doc.build_page_render_tree(18).unwrap();
        let mut tables = Vec::new();
        matching_nodes(
            &page.root,
            &|node| {
                matches!(node, RenderNodeType::Table(table)
                if table.section_index == Some(1) && table.para_index == Some(8)
                    && table.cell_context.is_none())
            },
            &mut tables,
        );
        let mut lines = Vec::new();
        matching_nodes(
            &page.root,
            &|node| {
                matches!(node, RenderNodeType::TextRun(run)
                if run.section_index == Some(1) && run.para_index == Some(9)
                    && run.cell_context.is_none() && run.text == text)
            },
            &mut lines,
        );
        let ([table], [line]) = (tables.as_slice(), lines.as_slice()) else {
            panic!("표의 끝 조각과 뒤 본문 줄이 같은 쪽에 한 번씩 배치된다")
        };
        assert!(table.bbox.y + table.bbox.height <= line.bbox.y);
    };
    let mut doc = DocumentCore::from_bytes(&bytes).unwrap();
    doc.insert_text_native(1, 9, 0, "가나다").unwrap();
    check(&doc, "가나다");
    doc.delete_range_native(1, 9, 0, 9, 2, None).unwrap();
    check(&doc, "다");

    let mut doc = DocumentCore::from_bytes(&bytes).unwrap();
    doc.delete_range_native(1, 9, 0, 10, 2, None).unwrap();
    let remaining = " 첨부문서 수정 요구사항";
    check(&doc, remaining);
    for export in [
        DocumentCore::export_hwp_native,
        DocumentCore::export_hwpx_native,
    ] {
        let first = DocumentCore::from_bytes(&export(&doc).unwrap()).unwrap();
        check(&first, remaining);
        let second = DocumentCore::from_bytes(&export(&first).unwrap()).unwrap();
        check(&second, remaining);
    }
}
