//! 관계형·고정형 회귀. 자리차지 표의 앵커 줄, 첫 행 수용과 마지막 글줄 뒤 간격 (#10183).
//! 주석 갱신 일시 2026-12-12T23:24:25+09:00
//! 직전 파일 변경 커밋 2026-12-12T19:26:32+09:00 (bedce3c1591c6e2cef4115fcd0acc8f9ed8efda8)
//! 측정일: 2026-12-12 (KST, 쪽별 TSV 생성일). 측정 소스: `58bc193ce9d776950e8f5b64164ac78b3ea78b7a`.
//! 독립 한컴오피스 2020 Print PDF와 `scripts/visual_sweep.py --silhouette-only`로 비교했다.
//! 인쇄 프로필, `--compat 2022`, PDFium 96 DPI, 색상 경계 보정 전 2px 실루엣(`silhouette_raw_match_percent`).
//! 각 수치는 Native Skia / fresh WASM 순서이며 두 출력과 기준 PDF의 전체 쪽수가 일치한다.
//! 파생 HWPX는 split 원본의 아래 여백을 바꿨다. cell은 칸 간격, after는 문단 아래 간격이다.
//! - anchor_line_inline_float.hwpx `inline` 총 2쪽, 전쪽 최저 100.00%/100.00%.
//!   1쪽 100.00%/100.00%, 2쪽 100.00%/100.00%.
//! - anchor_line_split_host.hwpx `split` 총 1쪽, 전쪽 최저 100.00%/100.00%.
//!   1쪽 100.00%/100.00%.
//! - `split-bottom-40000` 총 3쪽, 전쪽 최저 100.00%/100.00%.
//!   1쪽 100.00%/100.00%, 2쪽 100.00%/100.00%, 3쪽 100.00%/100.00%.
//! - `split-bottom-48000` 총 2쪽, 전쪽 최저 100.00%/100.00%.
//!   1쪽 100.00%/100.00%, 2쪽 100.00%/100.00%.
//! - `split-bottom-52000` 총 2쪽, 전쪽 최저 100.00%/100.00%.
//!   1쪽 100.00%/100.00%, 2쪽 100.00%/100.00%.
//! - `compat29-38800-cell0` 총 3쪽, 전쪽 최저 100.00%/100.00%.
//!   1쪽 100.00%/100.00%, 2쪽 100.00%/100.00%, 3쪽 100.00%/100.00%.
//! - `compat29-39800-cell0` 총 3쪽, 전쪽 최저 100.00%/100.00%.
//!   1쪽 100.00%/100.00%, 2쪽 100.00%/100.00%, 3쪽 100.00%/100.00%.
//! - `compat29-40000-after500` 총 3쪽, 전쪽 최저 100.00%/100.00%.
//!   1쪽 100.00%/100.00%, 2쪽 100.00%/100.00%, 3쪽 100.00%/100.00%.
//! - `compat29-40000-cell40` 총 3쪽, 전쪽 최저 100.00%/100.00%.
//!   1쪽 100.00%/100.00%, 2쪽 100.00%/100.00%, 3쪽 100.00%/100.00%.
//! - `compat29-40000-cell80` 총 3쪽, 전쪽 최저 100.00%/100.00%.
//!   1쪽 100.00%/100.00%, 2쪽 100.00%/100.00%, 3쪽 100.00%/100.00%.
//! - `compat29-40000-cell140` 총 3쪽, 전쪽 최저 100.00%/100.00%.
//!   1쪽 100.00%/100.00%, 2쪽 100.00%/100.00%, 3쪽 100.00%/100.00%.
//! - `compat29-48000-cell80` 총 2쪽, 전쪽 최저 100.00%/100.00%.
//!   1쪽 100.00%/100.00%, 2쪽 100.00%/100.00%.
//! - `compat29-52000-cell80` 총 2쪽, 전쪽 최저 100.00%/100.00%.
//!   1쪽 100.00%/100.00%, 2쪽 100.00%/100.00%.
//! - `compat29-48000-after500` 총 2쪽, 전쪽 최저 100.00%/100.00%.
//!   1쪽 100.00%/100.00%, 2쪽 100.00%/100.00%.
//! - `compat29-52000-after500` 총 2쪽, 전쪽 최저 100.00%/100.00%.
//!   1쪽 100.00%/100.00%, 2쪽 100.00%/100.00%.
//! - `compat29-52000-cell80-vpos0` 총 2쪽, 전쪽 최저 100.00%/100.00%.
//!   1쪽 100.00%/100.00%, 2쪽 100.00%/100.00%.
//! - `compat29-52000-cell80-vpos50242` 총 2쪽, 전쪽 최저 100.00%/100.00%.
//!   1쪽 100.00%/100.00%, 2쪽 100.00%/100.00%.
//!
//! 마지막 행과 병합 칸 추가 대조. 2026-12-12 KST, 제품 소스 `05762c0e070734f4640d10342166d3786016dbca`.
//! 위와 같은 독립 한컴 2020 Print, 96 DPI 2px 실루엣으로 아래 여백만 바꾼 문서를 대조했다.
//! 모두 Native Skia와 fresh WASM 순서다. 각 파일의 모든 쪽과 전쪽 최저값을 기록한다.
//! - `compat29-45790-after500` 총 2쪽. 1쪽 100.00%/100.00%, 2쪽 100.00%/100.00%, 최저 100.00%/100.00%.
//! - `compat29-45800-after500` 총 2쪽. 1쪽 100.00%/100.00%, 2쪽 100.00%/100.00%, 최저 100.00%/100.00%.
//! - `compat29-45900-after500` 총 2쪽. 1쪽 100.00%/100.00%, 2쪽 100.00%/100.00%, 최저 100.00%/100.00%.
//! - `compat29-46000-after500` 총 2쪽. 1쪽 100.00%/100.00%, 2쪽 100.00%/100.00%, 최저 100.00%/100.00%.
//! - `compat29-46080-after500` 총 2쪽. 1쪽 100.00%/100.00%, 2쪽 100.00%/100.00%, 최저 100.00%/100.00%.
//! - `compat29-47000-after500` 총 2쪽. 1쪽 100.00%/100.00%, 2쪽 100.00%/100.00%, 최저 100.00%/100.00%.
//! - `compat29-47500-after500` 총 2쪽. 1쪽 100.00%/100.00%, 2쪽 100.00%/100.00%, 최저 100.00%/100.00%.
//!
//! [추가 대조의 쪽별 측정과 PNG 해시](../../mydocs/pr/assets/planet6897-20261212/maintainer/final/pages.tsv)
//! 근거: [쪽별 수치와 PNG 해시](../../mydocs/pr/assets/planet6897-20261212/maintainer/pages.tsv),
//! [입력·독립 인쇄와 비교 조건](../../mydocs/pr/assets/planet6897-20261212/maintainer/README.md).
//! 원본 PDF: `pdf/issue10183/anchor_line_inline_float-2020.pdf`,
//! `pdf/issue10183/anchor_line_split_host-2020.pdf`.
//!
//! 재현물은 비공개 결재문서 원본 두 건(10k 오라클 36383989·36414662, 한컴오피스 2020 저장,
//! `linesegarray` 없음)에서 본문 글자만 중립 문자(한글 `가`, 숫자 `0`, 라틴 `a`)로 바꾼
//! 파생본이다. 문단·표·글자모양 속성과 저장 줄 부재는 원본 그대로이고, 메타데이터 제목·날짜와
//! 미리보기 글은 지웠으며 로고 그림은 같은 크기의 흰 그림으로 바꿨다. 기준 PDF 는 이 파생본을
//! 한/글 2020(11.0.0.9172) Print(`hancom2020_pdf_driver_one_up`)한 것이다.
//!
//! `anchor_line_split_host.hwpx` 0구역 문단 2: 저장 줄 없는 8줄 문단의 다섯째 줄 머리에 문단 기준
//! 자리차지 표(세로 오프셋 1345HU, 바깥 여백 위 140·아래 852HU)가 있다. 한/글은 표 조판부호가
//! 든 줄 위에서 오프셋을 재고, 앞 다섯 줄은 제자리에 두며 여섯째 줄부터 표 바깥 아래끝에 잇는다.
//! 수정 전 rhwp 는 문단 위 + 오프셋에 표를 두고 뒤 줄을 밀지 않았다.
//!
//! `anchor_line_inline_float.hwpx` 0구역 문단 7: `[자리차지 표(오프셋 13666HU, 가로 1191HU)][공백]
//! [TAC 표][공백 4]가. …`. 한/글은 TAC 표 줄 위를 앵커 줄로 삼고, TAC 표 뒤 공백 2개를 첫 줄 끝에
//! 건다(다음 줄은 공백 2개로 시작). 첫 줄은 양쪽 정렬로 남는 폭을 앵커 뒤 공백에 주어 TAC 표
//! 바깥 오른끝이 단 오른끝(줄 폭 49608HU)에 닿는다. 자리차지 표를 뺀 대조 변형(한/글 Print
//! 표 머리글 x 118.2px, 원본 125.7px, 공백을 뺀 변형 111.5px)에서는 줄 머리 공백이 자연 폭에
//! 머문다 — 앵커 제어문자도 양쪽 정렬의 줄 요소다.
//! 기대 관계:
//! - 쪽수는 한/글 Print 와 같다(고정형: 1쪽, 2쪽).
//! - 표 위끝 = 앵커 줄 위끝 + 세로 오프셋 + 바깥 위 여백(원본 값에서 계산).
//! - 앵커 줄까지는 표 위에, 뒤 줄은 표 바깥 아래끝부터 순서대로 놓이고 줄이 빠지거나 겹치지 않는다.
//! - TAC 표 바깥 오른끝 = 단 왼끝 + 줄 폭, 둘째 줄은 공백 2개로 시작한다.
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const SPLIT_HOST: &str = "samples/issue10183/anchor_line_split_host.hwpx";
const INLINE_FLOAT: &str = "samples/issue10183/anchor_line_inline_float.hwpx";
const HU: f64 = 96.0 / 7200.0;
const TOL_PX: f64 = 1.0;

#[derive(Debug, Clone, Copy)]
struct Rect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

impl Rect {
    fn bottom(&self) -> f64 {
        self.y + self.h
    }
    fn right(&self) -> f64 {
        self.x + self.w
    }
}

#[derive(Debug)]
struct Line {
    para: Option<usize>,
    index: Option<u32>,
    text: String,
    rect: Rect,
}

#[derive(Debug, Default)]
struct Page {
    lines: Vec<Line>,
    /// (문단, 제어문, 상자)
    tables: Vec<(usize, usize, Rect)>,
}

fn rect(n: &RenderNode) -> Rect {
    Rect {
        x: n.bbox.x,
        y: n.bbox.y,
        w: n.bbox.width,
        h: n.bbox.height,
    }
}

fn text_of(n: &RenderNode, out: &mut String) {
    if let RenderNodeType::TextRun(run) = &n.node_type {
        out.push_str(&run.text);
    }
    for c in &n.children {
        text_of(c, out);
    }
}

fn collect(n: &RenderNode, page: &mut Page) {
    match &n.node_type {
        RenderNodeType::Table(table) => {
            if let (Some(para), Some(control)) = (table.para_index, table.control_index) {
                page.tables.push((para, control, rect(n)));
            }
            // 표 안 글줄은 본문 흐름이 아니다.
            return;
        }
        RenderNodeType::TextLine(line) => {
            let mut text = String::new();
            text_of(n, &mut text);
            page.lines.push(Line {
                para: line.para_index,
                index: line.line_index,
                text,
                rect: rect(n),
            });
        }
        _ => {}
    }
    for c in &n.children {
        collect(c, page);
    }
}

fn fixture_core(fixture: &str) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(fixture);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    DocumentCore::from_bytes(&bytes).expect("문서 로드")
}

fn pages(fixture: &str) -> Vec<Page> {
    core_pages(&fixture_core(fixture))
}

fn core_pages(core: &DocumentCore) -> Vec<Page> {
    (0..core.page_count())
        .map(|page| {
            let tree = core.build_page_render_tree(page).expect("render tree");
            let mut out = Page::default();
            collect(&tree.root, &mut out);
            out
        })
        .collect()
}

fn table(page: &Page, para: usize, control: usize) -> Rect {
    page.tables
        .iter()
        .find(|(p, c, _)| *p == para && *c == control)
        .map(|(_, _, r)| *r)
        .unwrap_or_else(|| panic!("문단 {para} 표 {control}: {:?}", page.tables))
}

fn para_lines(page: &Page, para: usize) -> Vec<&Line> {
    page.lines.iter().filter(|l| l.para == Some(para)).collect()
}

#[test]
fn split_host_table_anchors_on_control_line_and_pushes_following_lines() {
    let pages = pages(SPLIT_HOST);
    assert_eq!(pages.len(), 1, "한/글 2020 Print 와 같은 1쪽");
    let page = &pages[0];
    let tbl = table(page, 2, 0);
    let lines = para_lines(page, 2);
    let indices: Vec<u32> = lines.iter().filter_map(|l| l.index).collect();
    assert_eq!(
        indices,
        (0..8).collect::<Vec<_>>(),
        "문단 2 의 8줄이 빠짐·중복 없이 순서대로: {lines:?}"
    );

    let anchor = lines[4];
    let expected_top = anchor.rect.y + (1345.0 + 140.0) * HU;
    assert!(
        (tbl.y - expected_top).abs() <= TOL_PX,
        "표 위끝은 조판부호 줄(다섯째 줄) 위 + 오프셋 1345HU + 바깥 위 여백: 기대 {expected_top:.2}, 실제 {:.2}",
        tbl.y
    );
    for line in &lines[..5] {
        assert!(
            line.rect.bottom() <= tbl.y + 0.01,
            "앵커 줄까지는 표 위에 남는다: {line:?}, 표 {tbl:?}"
        );
    }
    let band_end = tbl.bottom() + 852.0 * HU;
    assert!(
        (lines[5].rect.y - band_end).abs() <= TOL_PX,
        "여섯째 줄은 표 바깥 아래끝 {band_end:.2} 에서 시작한다: {:?}",
        lines[5]
    );
    for pair in lines[5..].windows(2) {
        assert!(
            pair[1].rect.y >= pair[0].rect.bottom() - 0.01,
            "뒤 줄은 겹치지 않고 순서대로: {pair:?}"
        );
    }
}

#[test]
fn inline_float_host_anchors_on_tac_row_and_justifies_after_anchor() {
    let pages = pages(INLINE_FLOAT);
    assert_eq!(pages.len(), 2, "한/글 2020 Print 와 같은 2쪽");
    let page = &pages[0];
    let float = table(page, 7, 0);
    let inline = table(page, 7, 1);

    // 두 표의 바깥 위 여백은 같은 140HU 다. 앵커 줄 위끝은 TAC 표 줄 위끝이다.
    let gap = float.y - inline.y;
    assert!(
        (gap - 13666.0 * HU).abs() <= TOL_PX,
        "자리차지 표는 TAC 표 줄 위 + 오프셋 13666HU: 실제 간격 {gap:.2}"
    );

    // 자리차지 표의 가로 오프셋(1191HU)과 바깥 왼 여백(140HU)으로 단 왼끝을 되돌린다.
    let column_left = float.x - (1191.0 + 140.0) * HU;
    let column_right = column_left + 49608.0 * HU;
    let inline_outer_right = inline.right() + 140.0 * HU;
    assert!(
        (inline_outer_right - column_right).abs() <= TOL_PX,
        "양쪽 정렬로 TAC 표 바깥 오른끝이 단 오른끝 {column_right:.2} 에 닿는다: 실제 {inline_outer_right:.2}"
    );

    let lines = para_lines(page, 7);
    let text_line = lines
        .iter()
        .find(|l| l.text.trim_start().starts_with("가."))
        .unwrap_or_else(|| panic!("문단 7 의 글 줄: {lines:?}"));
    let leading = text_line.text.chars().take_while(|c| *c == ' ').count();
    assert_eq!(
        leading, 2,
        "TAC 표 뒤 공백 2개는 첫 줄 끝에 걸리고 둘째 줄은 공백 2개로 시작: {text_line:?}"
    );
    assert!(
        text_line.rect.y >= inline.bottom() && text_line.rect.bottom() <= float.y,
        "글 줄은 TAC 표 아래, 자리차지 표 위: 줄 {text_line:?}, TAC {inline:?}, 자리차지 {float:?}"
    );

    let following = para_lines(page, 8);
    let first = following.first().expect("문단 8 의 줄");
    let band_end = float.bottom() + 140.0 * HU;
    assert!(
        (first.rect.y - band_end).abs() <= TOL_PX,
        "뒤 문단은 자리차지 표 바깥 아래끝 {band_end:.2} 에서 시작: {first:?}"
    );
}

#[derive(Debug, PartialEq)]
struct HostCell {
    row: u16,
    col: u16,
    text: String,
}

fn host_table_fragments(core: &DocumentCore) -> Vec<(u32, Vec<HostCell>)> {
    fn visit(node: &RenderNode, page: u32, fragments: &mut Vec<(u32, Vec<HostCell>)>) {
        if let RenderNodeType::Table(table) = &node.node_type {
            if (table.para_index, table.control_index) == (Some(2), Some(0)) {
                let mut cells = Vec::new();
                for child in &node.children {
                    if let RenderNodeType::TableCell(cell) = &child.node_type {
                        let mut text = String::new();
                        text_of(child, &mut text);
                        cells.push(HostCell {
                            row: cell.row,
                            col: cell.col,
                            text,
                        });
                    }
                }
                fragments.push((page, cells));
            }
            // 다른 표의 셀 안에서 같은 문단·제어 번호를 가진 중첩 표는 제외한다.
            return;
        }
        for child in &node.children {
            visit(child, page, fragments);
        }
    }

    let mut fragments = Vec::new();
    for page in 0..core.page_count() {
        let tree = core.build_page_render_tree(page).expect("표 행 소속");
        visit(&tree.root, page, &mut fragments);
    }
    fragments
}

#[test]
fn split_host_spacing_only_follows_the_final_text_line() {
    let mut core = fixture_core(SPLIT_HOST);
    let mut doc = core.document().clone();
    let page = &mut doc.sections[0].section_def.page_def;
    page.margin_bottom += page.height - 40_000;
    core.set_document(doc.clone());
    let baseline = core_pages(&core);
    let paragraph = &doc.sections[0].paragraphs[2];
    // 문단 아래 500 HWPUNIT를 주어 한컴 2020으로 인쇄한 대조본이다.
    // 이어받은 표 아래 같은 문단 세 줄은 그대로이고 다음 문단부터 간격이 붙는다.
    let style = &mut doc.doc_info.para_shapes[paragraph.para_shape_id as usize];
    assert_eq!(style.spacing_after, 0);
    style.spacing_after = 2 * 500;
    core.set_document(doc);
    let after = core_pages(&core);
    let before_tail = para_lines(&baseline[1], 2);
    let after_tail = para_lines(&after[1], 2);
    assert_eq!(before_tail.len(), 3);
    assert_eq!(before_tail.len(), after_tail.len());
    for (a, b) in before_tail.iter().zip(&after_tail) {
        assert_eq!(a.text, b.text);
        assert!(
            (b.rect.y - a.rect.y).abs() < TOL_PX,
            "뒤 줄에 문단 아래 간격이 들어갔다"
        );
    }
    let delta = para_lines(&after[1], 3)[0].rect.y - para_lines(&baseline[1], 3)[0].rect.y;
    assert!(
        (delta - 500.0 * HU).abs() < TOL_PX,
        "문단 아래 간격의 중복 또는 누락 {delta}"
    );
}

// 단에 실제로 방출한 표만 그 단의 문단 점유 끝을 소유한다. 표가 다음 쪽으로
// 통째로 넘어가면 앞 단의 글줄만으로는 렌더 트리에 남지 않는 배치 정보도 확인한다.
fn assert_split_host_column_ownership(
    core: &DocumentCore,
    fragments: &[(u32, Vec<HostCell>)],
    case: &str,
) {
    use rhwp::renderer::{
        composer::compose_section,
        height_measurer::HeightMeasurer,
        pagination::{EndnoteDeferral, PageItem},
        style_resolver::resolve_styles,
        typeset::TypesetEngine,
    };
    let doc = core.document();
    let section = &doc.sections[0];
    let def = &section.section_def;
    let page = &def.page_def;
    // 이 원본의 모든 단 정의는 한 단이다.
    let width = f64::from(page.width - page.margin_left - page.margin_right) * HU;
    let styles = resolve_styles(&doc.doc_info, 96.0);
    let composed = compose_section(section);
    let measured = HeightMeasurer::new(96.0).measure_section(
        &section.paragraphs,
        &composed,
        &styles,
        Some(width),
    );
    let result = TypesetEngine::new(96.0).typeset_section_with_variant(
        &section.paragraphs,
        &composed,
        &styles,
        page,
        &Default::default(),
        0,
        &measured.tables,
        def.hide_empty_line,
        doc.layout_profile(),
        false,
        false,
        Some(&def.footnote_shape),
        Some(&def.endnote_shape),
        &Default::default(),
        EndnoteDeferral::None,
    );
    let mut owners = Vec::new();
    for (index, page) in result.pages.iter().enumerate() {
        for column in &page.column_contents {
            let items = column
                .items
                .iter()
                .filter(|item| {
                    matches!(
                        item,
                        PageItem::Table {
                            para_index: 2,
                            control_index: 0,
                        } | PageItem::PartialTable {
                            para_index: 2,
                            control_index: 0,
                            ..
                        }
                    )
                })
                .count();
            let placement = column.paragraph_float_placements.get(&(2, 0));
            assert_eq!(
                items,
                usize::from(placement.is_some()),
                "{case} {}쪽 {}단 표 항목과 확정 배치가 다름 {placement:?}",
                index + 1,
                column.column_index + 1,
            );
            if items != 0 {
                owners.push(index as u32);
            }
        }
    }
    let painted: Vec<_> = fragments.iter().map(|(owner, _)| *owner).collect();
    assert_eq!(owners, painted, "{case} 조판한 표와 그린 표의 쪽 소속");
}

#[test]
fn first_row_reserves_the_table_cell_spacing_at_both_edges() {
    use rhwp::model::control::Control;
    let mut core = fixture_core(SPLIT_HOST);
    let original = core.document().clone();
    let reference = core_pages(&core);
    let source = para_lines(&reference[0], 2);
    let source_next = para_lines(&reference[0], 3);
    let reference_cells = host_table_fragments(&core);
    assert_eq!(source.len(), 8);
    assert_eq!(source_next.len(), 1);
    assert_eq!(reference_cells.len(), 1);
    let original_cells = &reference_cells[0].1;
    let advance = source[7].rect.y - source[6].rect.y;
    let next_gap = source_next[0].rect.y - source[7].rect.y - advance;
    assert!(next_gap > 0.0);

    // 한컴 2020 인쇄 대조. 첫 행이 들어가면 같은 쪽에는 앵커까지만,
    // 표가 통째로 이월되면 그 앞에 들어가는 뒤 글줄까지 먼저 놓는다.
    // 38800은 뒤 글줄도 들어가지 않는다. 표와 뒤 글줄의 경계는 서로 다르다.
    // 표 전체와 뒤 세 줄을 전부 담은 경우에도 다음 문단의 앞 간격을 보존한다.
    for (target, spacing, first_rows, first_lines) in [
        (40_000, 0u16, 1u16, 5usize),
        (40_000, 40, 0, 6),
        (40_000, 80, 0, 6),
        (40_000, 140, 0, 6),
        (39_800, 0, 0, 6),
        (38_800, 0, 0, 5),
        (48_000, 0, 4, 6),
        (52_000, 0, 4, 8),
        (48_000, 80, 4, 6),
        (52_000, 80, 4, 8),
    ] {
        let mut document = original.clone();
        let section = &mut document.sections[0];
        let page = &mut section.section_def.page_def;
        page.margin_bottom += page.height - target;
        let body_top = f64::from(page.margin_top + page.margin_header) * HU;
        let Control::Table(host) = &mut section.paragraphs[2].controls[0] else {
            panic!("표가 없다")
        };
        // 원래 칸 내용과 크기를 유지하고 병합 칸 안쪽의 간격을 포함한다.
        assert_eq!(host.cell_spacing, 0);
        host.cell_spacing = i16::try_from(spacing).unwrap();
        let gap = u32::from(spacing);
        host.common.width += gap * (u32::from(host.col_count) + 1);
        let outer_and_inner = gap * (u32::from(host.row_count) + 1);
        host.common.height += outer_and_inner;
        for cell in &mut host.cells {
            cell.width += gap * u32::from(cell.col_span - 1);
            cell.height += gap * u32::from(cell.row_span - 1);
        }
        core.set_document(document);
        let case = format!("높이 {target}, 칸 간격 {spacing}");
        let actual = core_pages(&core);
        let lines: Vec<_> = actual.iter().flat_map(|page| para_lines(page, 2)).collect();
        assert_eq!(lines.len(), source.len(), "{case} 본문 줄 수");
        for (line, original_line) in lines.iter().zip(&source) {
            assert_eq!(line.index, original_line.index, "{case} 글줄 순서");
            assert_eq!(line.text, original_line.text, "{case} 본문 누락·중복");
        }
        assert_eq!(
            para_lines(&actual[0], 2).len(),
            first_lines,
            "{case} 첫 쪽 본문"
        );
        let tail = para_lines(&actual[1], 2);
        assert_eq!(
            tail.len(),
            source.len() - first_lines,
            "{case} 이어받은 본문"
        );
        let fragments = host_table_fragments(&core);
        let cut = original_cells.partition_point(|cell| cell.row < first_rows);
        let mut expected = Vec::new();
        if cut > 0 {
            expected.push((0, &original_cells[..cut]));
        }
        if cut < original_cells.len() {
            expected.push((1, &original_cells[cut..]));
        }
        let emitted: Vec<_> = fragments
            .iter()
            .map(|(owner, cells)| (*owner, cells.as_slice()))
            .collect();
        assert_eq!(emitted, expected, "{case} 행·열·칸 내용과 쪽 소속");
        assert_split_host_column_ownership(&core, &fragments, &case);
        if spacing > 0 && fragments.len() == 1 {
            // 칸 높이는 그대로이며 통째 배치된 표의 증분은 안팎 간격의 합이다.
            let whole = table(&actual[fragments[0].0 as usize], 2, 0);
            let growth = whole.h - table(&reference[0], 2, 0).h;
            assert!(
                (growth - f64::from(outer_and_inner) * HU).abs() < TOL_PX,
                "{case} 통째 표의 양끝 간격이 행 높이에 다시 들어갔다"
            );
        }
        if first_rows > 0 {
            let first = table(&actual[0], 2, 0);
            assert!(
                lines[4].rect.bottom() <= first.y,
                "{case} 앵커와 첫 행 겹침"
            );
            if first_lines > 5 {
                assert!(
                    first.bottom() <= lines[5].rect.y,
                    "{case} 끝 행과 뒤 글줄 겹침"
                );
            }
        } else if first_lines > 5 {
            assert!(
                (lines[5].rect.y - lines[4].rect.y - advance).abs() < TOL_PX,
                "{case} 표가 옮겨 간 자리에 남은 글줄"
            );
        }
        if cut < original_cells.len() {
            let last = table(&actual[1], 2, 0);
            assert!(
                last.bottom() <= tail[0].rect.y,
                "{case} 이월한 표와 뒤 글줄 겹침"
            );
        }
        let next: Vec<_> = actual.iter().flat_map(|page| para_lines(page, 3)).collect();
        assert_eq!(next.len(), 1, "{case} 다음 문단 누락·중복");
        assert_eq!(next[0].text, source_next[0].text, "{case} 다음 문단 내용");
        assert_eq!(
            para_lines(&actual[1], 3).len(),
            1,
            "{case} 다음 문단의 쪽 소속"
        );
        let origin = tail.last().map_or(body_top, |last| last.rect.y + advance);
        assert!(
            (next[0].rect.y - origin - next_gap).abs() <= TOL_PX,
            "{case} 다음 문단 앞 간격"
        );
    }
}

#[test]
fn closing_row_and_following_lines_fit_independently() {
    // 한컴 2020 Print에서 아래 여백만 바꾼 대조군. 마지막 행 평칸의
    // 저장 글줄 시작 300 + 높이 1000 + 안 여백 284 = 1584 HWPUNIT.
    // 1578이 남으면 마지막 행은 넘어가고, 1588이면 앞쪽에서 닫힌다.
    let mut core = fixture_core(SPLIT_HOST);
    let mut original = core.document().clone();
    let owner = original.sections[0].paragraphs[2].para_shape_id as usize;
    original.doc_info.para_shapes[owner].spacing_after = 2 * 500;
    let cell_content = |parts: &[(u32, Vec<HostCell>)]| {
        let mut result = std::collections::BTreeMap::new();
        for (_, cells) in parts {
            for cell in cells {
                result
                    .entry((cell.row, cell.col))
                    .or_insert_with(String::new)
                    .push_str(&cell.text);
            }
        }
        result
    };
    let expected_cells = cell_content(&host_table_fragments(&core));
    let reference = core_pages(&core);
    let expected_lines = para_lines(&reference[0], 2);
    let advance = expected_lines[7].rect.y - expected_lines[6].rect.y;
    let next_gap = para_lines(&reference[0], 3)[0].rect.y - expected_lines[7].rect.y - advance;
    for (height, last_page, first_lines) in [
        (45_790, 1, 5),
        (45_800, 0, 5),
        (45_900, 0, 5),
        (46_000, 0, 5),
        (46_080, 0, 5),
        (47_000, 0, 5),
        (47_500, 0, 6),
    ] {
        let mut doc = original.clone();
        let page = &mut doc.sections[0].section_def.page_def;
        page.margin_bottom += page.height - height;
        core.set_document(doc);
        let actual = core_pages(&core);
        assert_eq!(actual.len(), 2, "높이 {height}");
        let fragments = host_table_fragments(&core);
        let owners: Vec<_> = fragments
            .iter()
            .flat_map(|(p, cells)| {
                cells
                    .iter()
                    .filter(|cell| cell.row == 3)
                    .map(|cell| (*p, cell.col))
            })
            .collect();
        assert_eq!(
            owners,
            (0..4).map(|col| (last_page, col)).collect::<Vec<_>>(),
            "높이 {height} 마지막 행"
        );
        assert_eq!(
            cell_content(&fragments),
            expected_cells,
            "높이 {height} 병합 칸과 평칸"
        );
        assert_split_host_column_ownership(&core, &fragments, &format!("높이 {height}"));
        let head = para_lines(&actual[0], 2);
        let tail = para_lines(&actual[1], 2);
        assert_eq!(head.len(), first_lines, "높이 {height} 뒤 글줄의 소속");
        assert!(
            head.iter()
                .chain(&tail)
                .map(|line| &line.text)
                .eq(expected_lines.iter().map(|line| &line.text)),
            "높이 {height} 글줄 순서와 내용"
        );
        let last = table(&actual[last_page as usize], 2, 0);
        if last_page == 1 {
            assert!(last.bottom() <= tail[0].rect.y);
        } else if first_lines > 5 {
            assert!(last.bottom() <= head[5].rect.y);
        }
        let next = para_lines(&actual[1], 3);
        assert_eq!(next.len(), 1);
        let gap = next[0].rect.y - tail.last().unwrap().rect.y - advance;
        assert!(
            (gap - next_gap - 500.0 * HU).abs() < TOL_PX,
            "높이 {height} 문단 뒤 간격 {gap}"
        );
    }
}
