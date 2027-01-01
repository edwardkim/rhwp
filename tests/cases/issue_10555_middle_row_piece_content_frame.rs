//! 관계형·고정형. 표 조각과 글줄의 소속, 칸 여백, 편집 전후 문서의 쪽수와 저장한 첫 조각의 선언 높이를 검사한다.
//! 주석 갱신 2027-01-01T07:38:15+09:00. 직전 파일 변경 2026-12-31T23:24:35+09:00 (6bae36083b8a6deb1f074b1ffc2c6e5d513a4a90).
//! 제목을 1회 늘린 뒤 두 칸의 끝줄 소속을 대조한다. 이전 저장본은 tests/fixtures/pr10958/121-title1.hwpx다.
//! 52,345 HU는 이전 저장본의 표 높이 입력값이다. 오른쪽 마지막 줄만 2쪽으로 넘어간다.
//! 아래 law는 글자 한 자를 넣은 편집본이다. 편집 전 원본 수치는 하단의 별도 기록을 따른다.
//! 2027-01-01 측정. 코드 b12004b3cbbeb83d65af6c0225e48e3c6b4c4131.
//! 보정 전 진단용. WASM에 구형 차트 라이브러리가 혼입됐다. 두 수식 회귀 파일의 일곱 대조 입력에는 해당 OOXML 차트가 없다. 실측을 갱신하기 전에는 최종 증거로 사용하지 않는다.
//! 한컴 Print, PDFium 96 dpi, 2px 이웃 raw 실루엣. Native / WASM 순이다.
//! title1 전 3쪽 최저 99.15%(1쪽) / 99.18%(1쪽). 1쪽 99.15% / 99.18%, 2쪽 99.61% / 99.61%, 3쪽 100.00% / 100.00%.
//! title1-edited 전 3쪽 최저 99.15%(1쪽) / 99.18%(1쪽). 1쪽 99.15% / 99.18%, 2쪽 99.61% / 99.61%, 3쪽 100.00% / 100.00%.
//! title3 전 3쪽 최저 99.17%(1쪽) / 99.19%(1쪽). 1쪽 99.17% / 99.19%, 2쪽 99.61% / 99.60%, 3쪽 99.40% / 99.40%.
//! law 전 30쪽 최저 99.89%(28쪽) / 99.90%(28쪽). 14쪽 100.00% / 100.00%, 15쪽 100.00% / 100.00%, 23쪽 100.00% / 100.00%, 27쪽 100.00% / 100.00%, 28쪽 99.89% / 99.90%.
//! 원본과 인쇄본, 측정 근거는 mydocs/pr/assets/open_20261231/measurements21.md에 기록했다.
//!
//! 이전 검사와 측정 기록
//! 관계형·고정형: 가운데 조각 상자는 그 조각 글줄 아래끝 + 칸 아래 안 여백에서 닫히고(14·15쪽), 나뉜 표 꼬리 뒤 선방출 앵커 아래로 넘어온 표는 세로 오프셋 없이 본문 위끝 + 바깥 위 여백에 놓이며(23쪽), 중첩 행 6 두 조각의 합은 선언 높이와 같고 28쪽 표 아래 선은 마지막 빈 줄 상자만큼 내려간다(관계형). 전체 쪽수 30쪽은 고정형이다.
//! 주석 갱신: 2026-12-21T00:50:00+09:00 (새 파일, 직전 파일 커밋 없음).
//! 측정: 2026-12-21, 96dpi, scripts/visual_sweep.py --silhouette-only 의 silhouette_raw_match_percent(2px 실루엣), 기준 PDF 는 한/글 2020 Print(pdf/issue10555/artist_rights_act_comparison-2020.pdf, 전 30쪽).
//! 대상 쪽 Native / fresh WASM: 14쪽 100.00 / 100.00, 15쪽 100.00 / 100.00, 23쪽 100.00 / 100.00, 27쪽 100.00 / 100.00, 28쪽 99.89 / 99.90.
//! 전 30쪽 최저: Native 99.89%, fresh WASM 99.89%(수정 전 devel a9d1557860 Native 최저 27.87%, 23쪽).
//! 측정 source: 66a34ffd00. 증거: mydocs/pr/assets/issue_10555/{native,wasm,base-native}/artist_rights_act_comparison_silhouette.tsv, png/review_*.png·overlay_*.png.
//! 편집 검사 추가 2026-12-22T04:53:38+09:00. 직전 파일 변경 a69ac5d2f1d7f831be3862c96e9f9add6efd7b0f 2026-12-21T07:06:02+09:00.
//! 위 인쇄 점수는 편집 전 원본에 해당한다. 추가 검사는 다른 문단 입력 전후의
//! 행 조각·저장 줄 전진·앵커·다음 문단과 셀 자체를 고친 결과를 대조한다.
//! 표를 아래로 민 편집 검사 추가 2026-12-23T01:40:00+09:00. 직전 파일 변경 9dd51f39243f268b0fbb5c02de7d3909963333aa 2026-12-23T00:35:43+09:00.
//! 편집본 한컴 인쇄 대조 갱신 2026-12-28T16:31:58+09:00. 직전 파일 변경 2026-12-28T16:14:47+09:00 21a0ecbcc65cd42cbaba3d63be707d050b0072bb.
//! 2026-12-28 KST에 a6ad593fa33의 Native Skia와 CI WASM Canvas2D로 HWPX를 다시 열었다.
//! 한컴 2020 Print, 전처리 없음, 96 DPI, 반경 2px, 보정 전 실루엣 전쪽 최저값이다.
//! 제목 1회 연장 3쪽은 Native 98.22046%, WASM 98.20670%이고, 3회 연장 3쪽은 Native 94.60473%, WASM 94.49409%이다.
//! 법안 편집본 30쪽은 Native 99.69055%, WASM 99.66261%이다. 편집 중의 모든 중간 상태를 인쇄한 것은 아니다.
//! [입력과 인쇄본 해시, 쪽별 TSV 및 12행의 글줄과 표 경계](https://github.com/seo-rii/rhwp/tree/4d902e17957aef4bc8ac64e6ed164eec5fad6d34/mydocs/pr/assets/issue_536/review-20261228-followup/title)
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue10555/artist_rights_act_comparison.hwp";
/// 독립 한컴 Print PDF 전체 쪽수.
const PDF_PAGES: u32 = 30;
/// 22행×3열 RowBreak 표를 가진 문단.
const TABLE_PARA: usize = 1;
/// 행 14 가운데 칸만 이어지는 가운데 조각들(0 기반 쪽 13·14 = 14·15쪽).
const MIDDLE_PAGES: [u32; 2] = [13, 14];
/// 나뉘는 행과 내용이 긴 가운데 칸 열.
const SPLIT_ROW: u16 = 14;
const TEXT_COL: u16 = 1;
/// 96dpi 에서 1HU 의 px.
const PX_PER_HU: f64 = 96.0 / 7200.0;

fn load() -> DocumentCore {
    let bytes = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE))
        .expect("#10555 정식 원본 읽기");
    DocumentCore::from_bytes(&bytes).expect("문서 로드")
}

fn find_table(node: &RenderNode) -> Option<&RenderNode> {
    if let RenderNodeType::Table(t) = &node.node_type {
        if t.cell_context.is_none() && t.para_index == Some(TABLE_PARA) {
            return Some(node);
        }
    }
    node.children.iter().find_map(find_table)
}

fn collect_lines(node: &RenderNode, out: &mut Vec<BoundingBox>) {
    if matches!(&node.node_type, RenderNodeType::TextLine(_)) {
        out.push(node.bbox);
        return;
    }
    for child in &node.children {
        collect_lines(child, out);
    }
}

/// 표 조각 상자, 나뉘는 행의 가운데 칸 글줄들, 쪽 본문.
fn fragment(core: &DocumentCore, page: u32) -> (BoundingBox, Vec<BoundingBox>, BoundingBox) {
    let tree = core.build_page_render_tree(page).expect("render tree");
    let table = find_table(&tree.root)
        .unwrap_or_else(|| panic!("{}쪽에 pi={TABLE_PARA} 표 조각이 있어야 한다", page + 1));
    let mut lines = Vec::new();
    for cell in &table.children {
        if let RenderNodeType::TableCell(tc) = &cell.node_type {
            if tc.row == SPLIT_ROW && tc.col == TEXT_COL {
                collect_lines(cell, &mut lines);
            }
        }
    }
    lines.sort_by(|a, b| a.y.total_cmp(&b.y));
    fn body(node: &RenderNode) -> Option<BoundingBox> {
        if matches!(node.node_type, RenderNodeType::Body { .. }) {
            return Some(node.bbox);
        }
        node.children.iter().find_map(body)
    }
    (table.bbox, lines, body(&tree.root).expect("Body 노드"))
}

/// 가운데 조각은 그 조각 내용에서 닫힌다. 수정 전에는 14쪽 조각이 본문 끝까지 늘어나
/// 가운데 정렬 칸의 첫 글줄이 표 위 선 + 안 여백보다 10.7px 아래에 놓인다.
#[test]
fn middle_piece_of_content_tall_row_closes_at_its_own_lines() {
    let core = load();
    assert_eq!(
        core.page_count(),
        PDF_PAGES,
        "독립 한컴 Print PDF 는 전 30쪽"
    );
    let Some(Control::Table(table)) = core.document().sections[0].paragraphs[TABLE_PARA]
        .controls
        .first()
    else {
        panic!("pi=1 첫 컨트롤은 표");
    };
    let cell = table
        .cells
        .iter()
        .find(|c| c.row == SPLIT_ROW && c.col == TEXT_COL)
        .expect("행 14 가운데 칸");
    let padding = cell.effective_padding(&table.padding);
    let pad_top = f64::from(padding.top) * PX_PER_HU;
    let pad_bottom = f64::from(padding.bottom) * PX_PER_HU;
    let mut previous_last: Option<f64> = None;
    for page in MIDDLE_PAGES {
        let (frame, lines, body) = fragment(&core, page);
        let (Some(first), Some(last)) = (lines.first(), lines.last()) else {
            panic!("{}쪽 조각에 행 14 가운데 칸 글줄이 있어야 한다", page + 1);
        };
        assert!(
            lines.len() >= 20,
            "{}쪽 가운데 조각은 칸 글줄 여러 줄을 잇는다({}줄)",
            page + 1,
            lines.len()
        );
        assert!(
            (first.y - (frame.y + pad_top)).abs() <= 1.0,
            "{}쪽 첫 글줄 위끝 {:.1} = 표 위 선 {:.1} + 안 여백 {pad_top:.1}",
            page + 1,
            first.y,
            frame.y
        );
        let bottom = last.y + last.height + pad_bottom;
        assert!(
            (frame.y + frame.height - bottom).abs() <= 1.5,
            "{}쪽 표 아래 선 {:.1} = 끝 글줄 아래끝 {:.1} + 안 여백 {pad_bottom:.1}",
            page + 1,
            frame.y + frame.height,
            last.y + last.height
        );
        // 상자는 본문 안에서 닫히고, 그 아래 남는 띠는 다음 글줄이 못 들어간 몫이다.
        assert!(frame.y + frame.height <= body.y + body.height + 0.5);
        assert!(
            frame.y + frame.height + 5.0 < body.y + body.height,
            "{}쪽 조각은 본문 끝까지 늘지 않는다",
            page + 1
        );
        // 쪽마다 위 선 바로 아래에서 다시 시작한다(앞 쪽 끝 글줄과 같은 쪽 상대 위치가 아님).
        if let Some(prev) = previous_last {
            assert!(first.y < prev, "다음 쪽 조각은 쪽 위에서 다시 시작한다");
        }
        previous_last = Some(last.y);
    }
}

fn body_of(node: &RenderNode) -> Option<BoundingBox> {
    if matches!(node.node_type, RenderNodeType::Body { .. }) {
        return Some(node.bbox);
    }
    node.children.iter().find_map(body_of)
}

fn top_table(node: &RenderNode, para: usize) -> Option<&RenderNode> {
    if let RenderNodeType::Table(t) = &node.node_type {
        if t.cell_context.is_none() && t.para_index == Some(para) {
            return Some(node);
        }
    }
    node.children
        .iter()
        .find_map(|child| top_table(child, para))
}

fn nested_tables<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
    for child in &node.children {
        if let RenderNodeType::Table(t) = &child.node_type {
            if t.cell_context.is_some() {
                out.push(child);
            }
        }
        nested_tables(child, out);
    }
}

fn model_table(core: &DocumentCore, para: usize) -> &rhwp::model::table::Table {
    match core.document().sections[0].paragraphs[para]
        .controls
        .first()
    {
        Some(Control::Table(table)) => table,
        _ => panic!("pi={para} 첫 컨트롤은 표"),
    }
}

/// 앵커 글줄이 앞 쪽(22쪽) 끝에 남고 표만 23쪽 맨 위로 넘어가면 문단 기준 세로 오프셋은
/// 앞 쪽에서 쓰였다(#9060 과 같은 한/글 규칙). 표는 본문 위끝 + 바깥 위 여백에서 시작한다.
/// 수정 전에는 오프셋을 다시 더해 표 위 선이 146.0px(한컴 135~136px)에 놓였다.
#[test]
fn table_moved_below_pre_emitted_anchor_drops_paragraph_offset() {
    const PARA: usize = 2;
    const PAGE: u32 = 22;
    let core = load();
    let table = model_table(&core, PARA);
    assert!(
        table.common.vertical_offset > 0,
        "pi=2 표는 양수 세로 오프셋을 저장한다"
    );
    let tree = core.build_page_render_tree(PAGE).expect("render tree");
    let body = body_of(&tree.root).expect("Body 노드");
    let frame = top_table(&tree.root, PARA)
        .expect("23쪽에 pi=2 표 첫 조각")
        .bbox;
    let expected = body.y + f64::from(table.outer_margin_top) * PX_PER_HU;
    assert!(
        (frame.y - expected).abs() <= 1.0,
        "23쪽 표 위 선 {:.1} = 본문 위끝 {:.1} + 바깥 위 여백",
        frame.y,
        body.y
    );
}

/// 27·28쪽의 1×1 RowBreak 표(pi=7): 칸 안 9×5 중첩 표의 행 6 이 쪽을 넘는다. 부모 칸
/// 원장이 선언 높이로 나눈 두 조각의 합은 행 선언 높이와 같아야 한다(수정 전 47.0 + 39.0).
/// 또 칸의 마지막 빈 문단은 앞 문단의 자리차지 표 바깥 상자가 그 저장 vpos 에서 닫혀
/// 줄 상자를 가지므로, 28쪽 표 아래 선은 마지막 중첩 표(5×2) 아래에서 그 줄 높이만큼 더 내려간다.
#[test]
fn nested_row_pieces_and_closing_empty_line_keep_stored_boxes() {
    const PARA: usize = 7;
    let core = load();
    let outer = model_table(&core, PARA);
    let cell = &outer.cells[0];
    let child = match cell.paragraphs[8].controls.first() {
        Some(Control::Table(table)) => table,
        _ => panic!("칸 문단 8 은 9×5 중첩 표"),
    };
    let declared = child
        .cells
        .iter()
        .filter(|c| c.row == 6)
        .map(|c| f64::from(c.height) * PX_PER_HU)
        .fold(0.0, f64::max);
    let mut pieces = Vec::new();
    for page in [26u32, 27] {
        let tree = core.build_page_render_tree(page).expect("render tree");
        let table = top_table(&tree.root, PARA).expect("pi=7 표 조각");
        let mut nested = Vec::new();
        nested_tables(table, &mut nested);
        let grid = nested
            .iter()
            .find(|n| matches!(&n.node_type, RenderNodeType::Table(t) if t.row_count == 9 && t.col_count == 5))
            .unwrap_or_else(|| panic!("{}쪽에 9×5 중첩 표 조각", page + 1));
        let row6 = grid
            .children
            .iter()
            .find(|c| matches!(&c.node_type, RenderNodeType::TableCell(tc) if tc.row == 6 && tc.col == 0))
            .unwrap_or_else(|| panic!("{}쪽에 행 6 조각", page + 1));
        pieces.push(row6.bbox.height);
        if page == 27 {
            let last = nested
                .iter()
                .find(|n| matches!(&n.node_type, RenderNodeType::Table(t) if t.row_count == 5 && t.col_count == 2))
                .expect("28쪽에 5×2 중첩 표");
            let closing = cell.paragraphs[11]
                .line_segs
                .first()
                .expect("빈 문단 저장 줄");
            let line = f64::from(closing.line_height) * PX_PER_HU;
            let gap = table.bbox.y + table.bbox.height - (last.bbox.y + last.bbox.height);
            assert!(
                gap + 0.5 >= line,
                "28쪽 표 아래 선은 5×2 표 아래 {gap:.1}px — 빈 줄 상자 {line:.1}px 이상"
            );
        }
    }
    let total: f64 = pieces.iter().sum();
    assert!(
        (total - declared).abs() <= 1.5,
        "행 6 조각 {pieces:?} 합 {total:.1} = 선언 {declared:.1}"
    );
}

/// pi=5는 아래 세 표와 다른 본문 문단이다. 빈 일괄 편집이 쪽을 다시 조판해도
/// 이미 확정한 표 조각 및 그 다음 글줄의 위치가 달라지면 안 된다.
fn compare_after_unrelated_edit(measure: impl Fn(&DocumentCore) -> Vec<f64>) {
    let mut core = load();
    let original = measure(&core);
    core.insert_text_native(0, 5, 1, "가").expect("본문 삽입");
    let before = measure(&core);
    assert_eq!(original.len(), before.len());
    assert!(
        original
            .iter()
            .zip(&before)
            .all(|(a, b)| (a - b).abs() < PX_PER_HU),
        "원본 {original:?}, 다른 본문에 삽입한 직후 {before:?}"
    );
    core.begin_batch_native().unwrap();
    core.end_batch_native().unwrap();
    assert_eq!(core.page_count(), PDF_PAGES);
    let after = measure(&core);
    assert_eq!(before.len(), after.len());
    assert!(
        before
            .iter()
            .zip(&after)
            .all(|(a, b)| (a - b).abs() < PX_PER_HU),
        "본문 삽입 직후 {before:?}, 빈 일괄 편집 뒤 {after:?}"
    );
}

#[test]
fn unrelated_edit_keeps_split_row_frames_and_lines() {
    compare_after_unrelated_edit(|core| {
        let mut bounds = Vec::new();
        for page in [9, 12] {
            let tree = core.build_page_render_tree(page).unwrap();
            let table = top_table(&tree.root, TABLE_PARA).unwrap();
            bounds.push(table.bbox.height);
            let mut lines = Vec::new();
            collect_lines(table, &mut lines);
            bounds.push(lines.first().expect("첫 글줄").y);
            bounds.push(lines.last().expect("마지막 글줄").y);
        }
        bounds
    });
}

#[test]
fn unrelated_edit_keeps_pre_emitted_anchor_spent() {
    compare_after_unrelated_edit(|core| {
        let tree = core.build_page_render_tree(22).unwrap();
        let table = top_table(&tree.root, 2).unwrap();
        vec![table.bbox.y, table.bbox.height]
    });
}

#[test]
fn unrelated_edit_keeps_closing_row_and_following_body() {
    fn body_line(node: &RenderNode) -> Option<f64> {
        match &node.node_type {
            RenderNodeType::Table(_) => None,
            RenderNodeType::TextLine(t) if t.para_index == Some(10) => Some(node.bbox.y),
            _ => node.children.iter().find_map(body_line),
        }
    }
    compare_after_unrelated_edit(|core| {
        let tree = core.build_page_render_tree(27).unwrap();
        let table = top_table(&tree.root, 7).unwrap();
        vec![
            table.bbox.height,
            body_line(&tree.root).expect("뒤따르는 본문"),
        ]
    });
}

/// 표 자체의 줄을 다시 나눴을 때는 원본과 같은 빈 호스트로 간주하지 않는다.
/// 표의 첫 조각과 다음 쪽으로 넘어가는 줄도 새 내용으로 다시 결정해야 한다.
#[test]
fn editing_the_deferred_table_keeps_its_paragraph_offset() {
    let mut core = load();
    let original_lines = model_table(&core, 2).cells[0].paragraphs[0].line_segs.len();
    let text = "추가 문장을 넣어 줄을 늘리는 시험입니다. ".repeat(8);
    core.insert_text_in_cell_by_path(0, 2, &[(0, 0, 0)], 0, &text)
        .expect("23쪽 표의 첫 셀에 삽입");
    for batch in [false, true] {
        if batch {
            core.begin_batch_native().unwrap();
            core.end_batch_native().unwrap();
        }
        let table = model_table(&core, 2);
        assert!(table.cells[0].paragraphs[0].line_segs.len() > original_lines);
        let tree = core.build_page_render_tree(22).unwrap();
        let body = body_of(&tree.root).unwrap();
        let frame = top_table(&tree.root, 2).expect("편집한 표 첫 조각").bbox;
        let y = body.y
            + (f64::from(table.outer_margin_top) + f64::from(table.common.vertical_offset))
                * PX_PER_HU;
        assert!(
            (frame.y - y).abs() < 1.0,
            "표 안을 고쳐 새로 배치하면 오프셋을 사용한다. 실제 {}, 기대 {y}",
            frame.y
        );
        assert!(frame.y + frame.height <= body.y + body.height + 0.5);
    }
}

/// 행 19의 가운데 칸 첫 줄은 10pt 상자에 11pt 문자가 있고,
/// 다음 저장 줄이 1,600HU 전진을 입증한다. 글꼴에 맞춰 다시 키우면
/// 뒤 두 줄이 160HU씩 밀린다. 한/글 2020 Print 22쪽의 둘째 줄 기준선은
/// 96dpi에서 417.69px로, 원본 배치의 417.79px에 가깝다.
#[test]
fn unrelated_edit_keeps_attested_cell_line_advance() {
    compare_after_unrelated_edit(|core| {
        let tree = core.build_page_render_tree(21).unwrap();
        let table = top_table(&tree.root, TABLE_PARA).unwrap();
        let cell = table.children.iter().find(|n|
            matches!(&n.node_type,RenderNodeType::TableCell(c) if c.row == 19 && c.col == TEXT_COL)
        ).expect("22쪽 가운데 칸");
        let mut lines = Vec::new();
        collect_lines(cell, &mut lines);
        lines.sort_by(|a, b| a.y.total_cmp(&b.y));
        assert_eq!(lines.len(), 3);
        let pitch = vec![
            lines[0].height,
            lines[1].y - lines[0].y,
            lines[2].y - lines[1].y,
        ];
        for (observed, units) in pitch.iter().zip([1000.0, 1600.0, 1760.0]) {
            assert!(
                (observed - units * PX_PER_HU).abs() < PX_PER_HU,
                "첫 줄 높이와 두 전진 {pitch:?}, 저장값 {units}HU"
            );
        }
        pitch
    });
}

/// 수정을 시작한 뒤 앞선 조각을 그렸는지와 관계없이 중첩 셀의
/// 새 줄들이 같은 쪽에 같은 순서로 나타나야 한다.
#[test]
fn drawing_untouched_pieces_does_not_freeze_later_nested_edits() {
    let render = |warm: bool| {
        let mut core = load();
        core.insert_text_native(0, 5, 1, "가").unwrap();
        core.begin_batch_native().unwrap();
        core.end_batch_native().unwrap();
        if warm {
            for page in 25..=27 {
                core.build_page_render_tree(page).unwrap();
            }
        }
        let Control::Table(child) = &model_table(&core, 7).cells[0].paragraphs[8].controls[0]
        else {
            panic!("중첩 표")
        };
        let ci = child
            .cells
            .iter()
            .position(|c| c.row == 6 && c.col == 1)
            .unwrap();
        let before = child.cells[ci].paragraphs[0].line_segs.len();
        let more = "추가 문장을 넣어 줄을 늘리는 시험입니다. ".repeat(4);
        core.insert_text_in_cell_by_path(0, 7, &[(0, 0, 8), (0, ci, 0)], 0, &more)
            .unwrap();
        let Control::Table(child) = &model_table(&core, 7).cells[0].paragraphs[8].controls[0]
        else {
            panic!("중첩 표")
        };
        assert!(child.cells[ci].paragraphs[0].line_segs.len() > before);
        assert!(core.page_count() > PDF_PAGES);
        (25..core.page_count())
            .map(|page| {
                core.render_page_svg_layer_with_profile_native(
                    page,
                    rhwp::paint::RenderProfile::Print,
                )
                .unwrap()
            })
            .collect::<Vec<_>>()
    };
    let cold = render(false);
    let warm = render(true);
    assert_eq!(cold.len(), warm.len());
    for (idx, (a, b)) in cold.iter().zip(&warm).enumerate() {
        assert!(a == b, "{}쪽의 중첩 셀 편집 결과가 다름", idx + 26);
    }
}

/// 본문 문단 `para` 의 표에서 병합하지 않은 `row` 행이 그려지는 쪽들.
fn row_pages(core: &DocumentCore, para: usize, row: u16) -> Vec<u32> {
    (0..core.page_count())
        .filter(|&page| {
            let tree = core.build_page_render_tree(page).expect("render tree");
            top_table(&tree.root, para).is_some_and(|table| {
                table.children.iter().any(|node| {
                    matches!(&node.node_type, RenderNodeType::TableCell(cell)
                        if cell.row == row && cell.row_span == 1)
                })
            })
        })
        .collect()
}

/// 표의 선언 높이는 저장 당시 첫 쪽에 놓인 조각의 끝이다. 앞 글이 늘어 표가 내려가면 그
/// 끝을 가로지르던 행도 다음 쪽에 통째로 들어간다. 옛 끝에서 다시 자르면 첫 줄만 남긴
/// 쪽이 비고 나머지 행이 모두 한 쪽 뒤로 밀린다.
#[test]
fn row_across_the_opening_frame_stays_whole_after_the_table_moves_down() {
    const MOVED_SAMPLE: &str = "samples/task2097/21298295_byeolpyo5_disaster.hwp";
    const TITLE_PARA: usize = 2;
    const PARA: usize = 4;
    let bytes = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(MOVED_SAMPLE)).unwrap();
    let edited = |text: &str| {
        let mut core = DocumentCore::from_bytes(&bytes).unwrap();
        core.insert_text_native(0, TITLE_PARA, 0, text)
            .expect("표 앞 제목에 삽입");
        core.begin_batch_native().unwrap();
        core.end_batch_native().unwrap();
        core
    };

    let core = DocumentCore::from_bytes(&bytes).unwrap();
    let table = model_table(&core, PARA);
    let mut end = 0;
    let row = table
        .get_raw_row_heights()
        .iter()
        .position(|height| {
            end += *height;
            end > table.common.height
        })
        .expect("첫 조각의 끝을 가로지르는 행") as u16;
    assert!(
        table
            .cells
            .iter()
            .filter(|cell| cell.row == row && cell.row_span == 1)
            .any(|cell| matches!(cell.paragraphs[0].line_segs.as_slice(),
                [first, second, ..] if first.vertical_pos == 0 && second.vertical_pos == 0)),
        "그 행의 둘째 저장 줄은 다음 쪽 원점에서 다시 시작한다"
    );
    let original = row_pages(&core, PARA, row);
    assert_eq!(original, [0, 1], "원본은 그 행을 두 쪽에 나눈다");

    // 제목이 한 줄에 머물면 표는 제자리이고 그 행은 여전히 쪽 끝에 걸린다.
    assert_eq!(row_pages(&edited("가"), PARA, row), original);

    // 제목을 한 번 늘리면 앞 행의 오른쪽 칸 마지막 줄만 이월된다.
    // 세 번 늘리면 그 앞 행이 다음 쪽의 첫 온전한 행이다.
    let title = format!(
        "{} ",
        core.document().sections[0].paragraphs[TITLE_PARA].text
    );
    for (repeat, first_row) in [(1, row), (3, row - 1)] {
        let core = edited(&title.repeat(repeat));
        assert_eq!(
            row_pages(&core, PARA, first_row),
            [1],
            "제목 {repeat}번 추가: 다음 쪽의 첫 온전한 행"
        );
        if repeat == 1 {
            let split = first_row - 1;
            let lines = |core: &DocumentCore, page, col| {
                let tree = core.build_page_render_tree(page).unwrap();
                let table = top_table(&tree.root, PARA).unwrap();
                let cell = table
                    .children
                    .iter()
                    .find(|cell| {
                        matches!(
                            &cell.node_type,
                            RenderNodeType::TableCell(tc) if tc.row == split && tc.col == col
                        )
                    })
                    .expect("나뉜 행의 칸");
                cell.children
                    .iter()
                    .filter(|line| matches!(line.node_type, RenderNodeType::TextLine(_)))
                    .map(|line| {
                        line.children
                            .iter()
                            .filter_map(|run| match &run.node_type {
                                RenderNodeType::TextRun(t) => Some(t.text.as_str()),
                                _ => None,
                            })
                            .flat_map(str::chars)
                            .filter(|c| !c.is_whitespace())
                            .collect::<String>()
                    })
                    .collect::<Vec<_>>()
            };
            let saved = core
                .export_hwpx_native()
                .expect("제목 1회 연장본 HWPX 저장");
            let reopened = DocumentCore::from_bytes(&saved).expect("제목 1회 연장본 재열기");
            // 이전 기준판으로 같은 편집을 한 뒤 저장한 HWPX. 인쇄본은 같은 글줄을 이월한다.
            let previous =
                DocumentCore::from_bytes(include_bytes!("../fixtures/pr10958/121-title1.hwpx"))
                    .unwrap();
            assert_eq!(
                model_table(&previous, PARA).common.height,
                52345,
                "이전 첫 조각 높이"
            );
            for core in [&core, &reopened, &previous] {
                assert_eq!(
                    row_pages(core, PARA, split),
                    [0, 1],
                    "앞 행은 두 쪽에 걸친다"
                );
                assert_eq!(lines(core, 0, 2), ["라)시설피해", "응급복구반"]);
                assert!(
                    lines(core, 1, 2).is_empty(),
                    "왼쪽 칸 글줄은 첫 쪽에서 끝난다"
                );
                assert_eq!(
                    lines(core, 0, 3),
                    [
                        "·건설과,도로과,해양수산과,",
                        "산림경영과,축산정책과,농업정책과,"
                    ]
                );
                assert_eq!(lines(core, 1, 3), ["주택과,상수도과,생활하수과"]);
            }
        } else {
            assert_eq!(
                row_pages(&core, PARA, first_row - 1),
                [0],
                "제목 {repeat}번 추가: 앞 쪽의 마지막 행"
            );
        }
        assert_eq!(
            row_pages(&core, PARA, row),
            [1],
            "제목 {repeat}번 추가: 통째로 들어가는 행은 나누지 않는다"
        );
        assert_eq!(
            row_pages(&core, PARA, row + 1),
            [1],
            "제목 {repeat}번 추가: 뒤 행이 같은 쪽의 남은 자리를 채운다"
        );
    }
}
