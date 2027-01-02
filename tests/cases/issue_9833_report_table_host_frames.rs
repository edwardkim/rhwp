//! 관계형 + 고정형(쪽수). [#9833] 공개문서 두 건의 표 host 줄·중첩 표·쪽 맨 위 TAC 표 저장 형상.
//! 주석 갱신: 2026-12-30T23:53:02+09:00 (KST)
//! 직전 파일 변경 2026-12-08T02:12:45+09:00 (9036ea81b5120f15c750412c7b8444766e2da74b).
//! A 245쪽 관계형 검사. 2026-12-30 한/글 2020 Print, raw 실루엣 2px, 96 DPI.
//! ad55562105 단일 쪽 Native 99.64216%, fresh WASM 100.00000%.
//! 근거 mydocs/tech/investigations/integration_11148_11193_20261230/agri-vertical.md
//! 이전 주석 갱신: 2026-12-06 17:30 KST (처음 작성 2026-12-04, #9900 이 #9922 로 병합된 devel ad9e2efa31 rebase 뒤 측정 갱신)
//!
//! 입력 A: `samples/issue9833/agri_vocational_education_report.hwp` — 공개 보고서
//! 「농업직업교육체계 개편방안 연구」(1543000-201500047, HWP5, 609쪽). 기준 PDF:
//! `pdf/issue9833/agri_vocational_education_report-2020.pdf`(한/글 2020 Print, 609쪽).
//! - 1쪽: 종이 기준 자리차지 표 띠 아래끝에 저장된 빈 host 줄(vpos 620)은 자기 줄을 점유한다.
//!   다음 문단 첫 줄 = 저장 vpos 4780 = 620 + 2600 + 1560. 띠 아래 저장 사다리가 이어져
//!   문단 5 의 TAC 표 윗변 = 문단 1 첫 줄 + (16000 − 4780) + 바깥 위 여백. 수정 전 rhwp 는
//!   host 줄 걸음을 흐름에 넣지 않아 표와 뒤 그림을 34.7px 위(문단 4 줄 위)에 그렸다.
//! - 486쪽: 칸 안 여러 줄 host(문단 26)의 중첩 표는 첫 줄 앞만 닫는다. host 첫 줄 윗변 =
//!   중첩 표 아래끝 + 바깥 아래 여백. 수정 전 rhwp 는 여러 줄 host 를 이 경로에서 뺐다.
//! - 590쪽: 그림과 밀린 줄 묶음이 칸을 정확히 채우는 칸은 가운데 정렬 여유가 없어 그림
//!   윗변이 칸 윗변이다. #9833 착수 때 devel 은 밀린 줄 높이의 절반만큼 내려 그렸고,
//!   그 뒤 병합된 #8688(#9910 통합)의 묶음 정렬이 같은 결과를 내 이 PR 의 base 에서도 통과한다.
//!   이 PR 의 07362 전쪽 흐름에서 그 결과가 유지되는지 보는 보존 검사다.
//! - 5쪽: 빈 host 저장 줄이 표 바깥 상자 아래로 밀린 표(문단 24)는 위 여백을 한 번만 연다. 표 윗변 =
//!   host 줄 − 아래 여백 − 표 높이. devel 14b9250ea9 rebase 직후 head 는 #8688 의 그리기 보정과
//!   겹쳐 283HU 아래에 그렸다(77.14%).
//! - 전체 쪽수: 한/글 609쪽. 수정 전 rhwp 610쪽.
//!
//! 입력 B: `samples/issue9833/employment_status_0254.hwp` — 공개 첨부
//! 「고용형태 현황 공시 결과」(156400357, HWP5, 32쪽). #9900 이 먼저 넣은 fixture 를 그대로 쓴다.
//! 기준 PDF: `pdf/issue9833/employment_status_0254-2020.pdf`(한/글 2020 Print, 32쪽).
//! - 5쪽: 쪽 맨 위 TAC 표 문단의 저장 위 간격(vpos 1500)을 쓴다. 수정 전 표 윗변 = 본문 윗변.
//! - 12쪽: 칸 안 쪽·종이 기준 그림은 칸이 소유하되 칸 상자 기준으로 자리 잡지 않는다 —
//!   수정 전 rhwp 는 그림을 중첩 표 밖(쪽 아래 밖)으로 보냈다.
//! - 32쪽: 음수 줄간격 TAC 표 줄 상자는 앞 간격 뒤에서 시작한다. 표 윗변 = 저장 vpos +
//!   바깥 위 여백.
//! - 5·12쪽은 #9900(#9922 통합)이, 32쪽은 #9818 이 먼저 고쳐 이 PR 의 base(devel)에서도 통과한다.
//!   이 PR 의 저장 조판 경로가 그 결과를 유지하는지 보는 보존 검사다.
//!
//! 측정: 2026-12-06 16:13~16:26 KST(devel ad9e2efa31 위 head fb5dd97c0d, Native·fresh WASM 전쪽),
//! `scripts/visual_sweep.py --silhouette-only` 의 `silhouette_raw_match_percent`(색상 경계 보정 전 2px 내용 실루엣), 96 DPI, 글꼴은 측정 기기의
//! 설치 글꼴. 두 경로 모두 한/글과 같은 쪽수(A 609쪽, B 32쪽).
//! - A 대상 쪽: 1쪽 Native 98.98 / fresh WASM 98.99, 5쪽 100.00 / 100.00, 486쪽 100.00 / 99.92,
//!   590쪽 99.98 / 99.97.
//! - A 전쪽 최저: Native 92.94 / fresh WASM 93.00(343쪽). 98 미만 7쪽(153·245·248·274·331·343·538)은
//!   배치가 한/글과 같고 측정 기기에 없는 한양신명조와 기호 글리프 차이만 남은 쪽이다.
//! - B 대상 쪽: 5쪽 Native 99.68 / fresh WASM 99.70, 12쪽 99.92 / 99.96, 32쪽 99.95 / 99.99.
//! - B 전쪽 최저: Native 98.91 / fresh WASM 99.18.
//! - 증거: `mydocs/pr/assets/issue_9833/{native,wasm}/` 의 TSV 와 대표 PNG.
//! - 255쪽 추가 대조(2026-12-07): 같은 한/글 2020 Print에서, 영문 슬롯에 실제 굴림을
//!   공급하고 원본 전진을 유지한 Native 비교는 raw 99.96%다. 회귀는 세 소제목의 첫 한글
//!   원점을 한컴의 인쇄 좌표와 비교한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::paint::{ClipKind, LayerNode, LayerNodeKind, PaintOp, RenderProfile};
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};
use std::path::Path;

const REPORT: &str = "samples/issue9833/agri_vocational_education_report.hwp";
const DISCLOSURE: &str = "samples/issue9833/employment_status_0254.hwp";
const PX_PER_HU: f64 = 96.0 / 7200.0;
const TOLERANCE_PX: f64 = 0.5;

fn open(path: &str) -> DocumentCore {
    let full = Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    let bytes = std::fs::read(&full).unwrap_or_else(|e| panic!("fixture 누락 {path}: {e}"));
    DocumentCore::from_bytes(&bytes).expect("문서 열기")
}

fn supply_report_gulim_latin(core: &mut DocumentCore) {
    use rhwp::renderer::font_environment::FontEnvironment;

    let environment = serde_json::json!({
        "id": "agri-report-print-latin",
        "substitutions": {},
        "preserveSourceMetrics": true,
        "trueTypeFaces": ["Gulim"],
        "documentSubstitutions": [{
            "languageSlot": 1,
            "fontId": 13,
            "source": "한양신명조",
            "target": "Gulim",
            "query": "Gulim",
            "programId": "sweep-6ff0f49540efc2a6fd980d95e3d930635635b082dd1c10d31fe81b7971d7fdab"
        }]
    });
    core.set_font_environment(Some(
        FontEnvironment::from_json(&environment.to_string()).expect("영문 슬롯 출력 환경"),
    ))
    .expect("영문 슬롯 출력 환경 적용");
}

fn px(hu: i32) -> f64 {
    f64::from(hu) * PX_PER_HU
}

#[derive(Clone, Copy, Debug)]
struct Owner {
    section: Option<usize>,
    para: Option<usize>,
    control: Option<usize>,
}

#[derive(Default)]
struct PageBoxes {
    body: Option<BoundingBox>,
    /// (소유, 상자, 바깥 표 깊이)
    tables: Vec<(Owner, BoundingBox, usize)>,
    /// (그림, 가장 가까운 조상 표 상자)
    images: Vec<(BoundingBox, Option<BoundingBox>)>,
    /// (문단, 상자, 바깥 표 깊이)
    lines: Vec<(Option<usize>, BoundingBox, usize)>,
}

fn collect(node: &RenderNode, tables: &mut Vec<BoundingBox>, out: &mut PageBoxes) {
    let mut pushed = false;
    match &node.node_type {
        RenderNodeType::Body { .. } => out.body = Some(node.bbox),
        RenderNodeType::Table(table) => {
            out.tables.push((
                Owner {
                    section: table.section_index,
                    para: table.para_index,
                    control: table.control_index,
                },
                node.bbox,
                tables.len(),
            ));
            tables.push(node.bbox);
            pushed = true;
        }
        RenderNodeType::Image(_) => out.images.push((node.bbox, tables.last().copied())),
        RenderNodeType::TextLine(line) => {
            out.lines.push((line.para_index, node.bbox, tables.len()))
        }
        _ => {}
    }
    for child in &node.children {
        collect(child, tables, out);
    }
    if pushed {
        tables.pop();
    }
}

fn page_boxes(core: &DocumentCore, page: u32) -> PageBoxes {
    let tree = core.build_page_render_tree(page).expect("쪽 render tree");
    let mut out = PageBoxes::default();
    collect(&tree.root, &mut Vec::new(), &mut out);
    out
}

/// 쪽 번호 대신 표 소유(구역·문단)로 대상 쪽을 찾는다. 앞쪽의 쪽 수가 달라도 같은 내용을 검사한다.
fn page_with(
    core: &DocumentCore,
    pages: std::ops::Range<u32>,
    pred: impl Fn(&PageBoxes) -> bool,
) -> PageBoxes {
    pages
        .map(|page| page_boxes(core, page))
        .find(|boxes| pred(boxes))
        .expect("대상 쪽을 찾지 못했다")
}

fn has_table(boxes: &PageBoxes, section: usize, para: usize, depth: usize) -> bool {
    boxes.tables.iter().any(|(owner, _, d)| {
        owner.section == Some(section) && owner.para == Some(para) && *d == depth
    })
}

fn bottom(b: &BoundingBox) -> f64 {
    b.y + b.height
}

#[test]
fn formula_table_side_rules_cross_the_middle_of_the_stored_caption() {
    fn formula_table(node: &RenderNode, paragraph: usize) -> Option<&RenderNode> {
        if matches!(&node.node_type, RenderNodeType::Table(table)
            if table.para_index == Some(paragraph) && table.row_count == 3 && table.col_count == 3)
        {
            return Some(node);
        }
        node.children
            .iter()
            .find_map(|child| formula_table(child, paragraph))
    }

    let mut core = open(REPORT);
    core.set_hangul2024_compat(false);
    for (page, paragraph) in [(197, 50), (198, 59)] {
        let tree = core
            .build_page_render_tree(page)
            .expect("수식 표가 있는 쪽");
        let table = formula_table(&tree.root, paragraph).expect("수식 표의 렌더 상자");
        let cell = |row, col| {
            table
                .children
                .iter()
                .find(|node| {
                    matches!(&node.node_type, RenderNodeType::TableCell(cell)
                    if cell.row == row && cell.col == col)
                })
                .expect("수식 표의 칸")
                .bbox
        };
        let title = cell(0, 1);
        let body = cell(2, 0);
        let middle = title.y + title.height / 2.0;
        for col in [0, 2] {
            assert!((cell(1, col).y - middle).abs() < TOLERANCE_PX);
        }
        assert!((body.y - bottom(&title)).abs() < TOLERANCE_PX);
        assert!((bottom(&body) - bottom(&table.bbox)).abs() < TOLERANCE_PX);
    }
}

#[test]
fn standalone_enclosing_circles_keep_their_cell_center_without_advancing() {
    fn check_marks(node: &RenderNode, cell_center: Option<f64>) -> usize {
        let cell_center = match &node.node_type {
            RenderNodeType::TableCell(_) => Some(node.bbox.x + node.bbox.width / 2.0),
            _ => cell_center,
        };
        if let RenderNodeType::TextRun(run) = &node.node_type {
            if run.text == "\u{20DD}" {
                let center = cell_center.expect("표 표시의 소유 칸");
                assert!(node.bbox.width.abs() < f64::EPSILON);
                assert!((node.bbox.x - center).abs() < TOLERANCE_PX);
                return 1;
            }
        }
        node.children
            .iter()
            .map(|child| check_marks(child, cell_center))
            .sum()
    }

    let mut core = open(REPORT);
    core.set_hangul2024_compat(false);
    let page = core.build_page_render_tree(276).expect("개설 학과 표");
    assert_eq!(check_marks(&page.root, None), 124);
}

fn table_of(boxes: &PageBoxes, para: usize, depth: usize) -> (Owner, BoundingBox) {
    boxes
        .tables
        .iter()
        .find(|(owner, _, d)| owner.para == Some(para) && *d == depth)
        .map(|(owner, bbox, _)| (*owner, *bbox))
        .unwrap_or_else(|| panic!("문단 {para} 의 깊이 {depth} 표가 쪽에 없다"))
}

fn first_line_vpos(core: &DocumentCore, section: usize, para: usize) -> i32 {
    core.document().sections[section].paragraphs[para].line_segs[0].vertical_pos
}

fn outer_table<'a>(core: &'a DocumentCore, owner: Owner) -> &'a rhwp::model::table::Table {
    let para = &core.document().sections[owner.section.expect("구역")].paragraphs
        [owner.para.expect("문단")];
    match &para.controls[owner.control.expect("컨트롤")] {
        Control::Table(table) => table,
        _ => panic!("표 컨트롤이 아니다"),
    }
}

#[test]
fn report_page_count_matches_hancom_print() {
    assert_eq!(open(REPORT).page_count(), 609, "한/글 2020 Print 609쪽");
}

#[test]
fn report_header_table_uses_the_saved_line_baseline() {
    let core = open(REPORT);
    let tree = core.build_page_render_tree(254).expect("255쪽");
    let header = tree
        .root
        .children
        .iter()
        .find(|node| matches!(node.node_type, RenderNodeType::Header))
        .expect("머리말");
    let table = header
        .children
        .iter()
        .find(|node| matches!(node.node_type, RenderNodeType::Table(_)))
        .expect("머리말의 한 줄 표");

    // 한/글 2020 Print에서는 표와 셀 글자가 함께 내려간다. 호스트 935 HU와
    // 표 850 HU의 기준선 차이를 머리말 원점에서 한 번 반영한다.
    let offset = table.bbox.y - header.bbox.y;
    assert!((offset - px(935 - 850)).abs() < 0.16, "표 원점 {offset}px");
}

#[test]
fn report_latin_print_fallback_keeps_the_heading_origins() {
    fn heading_origins(node: &RenderNode, origins: &mut Vec<f64>) {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            if matches!(run.para_index, Some(1943 | 1951 | 1958))
                && (run.text.starts_with("실습교육장")
                    || run.text.starts_with("지역사회 자원 활용 계획"))
            {
                origins.push(node.bbox.x);
            }
        }
        for child in &node.children {
            heading_origins(child, origins);
        }
    }

    let mut core = open(REPORT);
    supply_report_gulim_latin(&mut core);

    let tree = core.build_page_render_tree(254).expect("255쪽");
    let mut origins = Vec::new();
    heading_origins(&tree.root, &mut origins);
    assert_eq!(origins.len(), 3, "소제목의 개수와 순서");
    // 한컴 2020 Print의 세 소제목에서 첫 한글의 Tm 원점을 96 DPI로 환산했다.
    for (actual, expected) in origins.into_iter().zip([184.80, 177.28, 184.80]) {
        assert!(
            (actual - expected).abs() <= 0.32,
            "한글 원점 {actual}px, 한컴 {expected}px"
        );
    }
}

/// 관계형: 독립 한컴 2020 Print에서 확인한 기호는 같은 굴림 영문 슬롯을 쓴다.
#[test]
fn report_print_punctuation_uses_its_declared_gulim_latin_slot() {
    fn collect_families<'a>(node: &'a RenderNode, ch: char, families: &mut Vec<&'a str>) {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            families.extend(run.text.matches(ch).map(|_| run.style.font_family.as_str()));
        }
        for child in &node.children {
            collect_families(child, ch, families);
        }
    }

    let mut core = open(REPORT);
    core.set_hangul2024_compat(false);
    supply_report_gulim_latin(&mut core);

    for (page, ch, count) in [(81, '～', 2), (234, '◦', 3), (607, '–', 1)] {
        let tree = core.build_page_render_tree(page - 1).unwrap();
        let mut families = Vec::new();
        collect_families(&tree.root, ch, &mut families);
        assert_eq!(families.len(), count, "{page}쪽 {ch} 개수");
        assert!(
            families
                .iter()
                .all(|family| family.split(',').next() == Some("Gulim")),
            "{page}쪽 {ch}는 굴림 영문 프로그램을 사용해야 함 {families:?}"
        );
    }

    // 71쪽 독립 Print에서는 작은따옴표 다음 한글이 원본 230/1000em
    // 폭으로 전진한다. 굴림 윤곽으로 그려도 굴림의 더 넓은 폭을 쓰지 않는다.
    fn first_quote(node: &RenderNode) -> Option<(f64, f64)> {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            if run.para_index == Some(262) && run.text == "‘" {
                return Some((node.bbox.width, run.style.font_size));
            }
        }
        node.children.iter().find_map(first_quote)
    }

    let tree = core.build_page_render_tree(70).unwrap();
    let (advance, em) = first_quote(&tree.root).expect("71쪽 본문의 여는 작은따옴표");
    assert!(
        (0.20..0.25).contains(&(advance / em)),
        "원본 작은따옴표의 전진 {advance}px, 글꼴 크기 {em}px"
    );

    // 영문 슬롯이 Times New Roman인 대조에서 한양신명조 기호 슬롯은 유지한다.
    let tree = core.build_page_render_tree(423).unwrap();
    let mut families = Vec::new();
    collect_families(&tree.root, '～', &mut families);
    assert!(!families.is_empty());
    assert!(families.iter().all(|family| !family.starts_with("Gulim")));
}

#[test]
fn report_browser_cff_does_not_add_print_tracking_to_its_ascii_glyphs() {
    use rhwp::renderer::{
        font_environment::FontEnvironment,
        layout::{EmbeddedTextMeasurer, TextMeasurer},
        render_tree::TextRunNode,
    };
    use sha2::{Digest, Sha256};

    fn heading_digit(node: &RenderNode) -> Option<&TextRunNode> {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            if run.para_index == Some(1943) && run.text.contains('4') {
                return Some(run);
            }
        }
        node.children.iter().find_map(heading_digit)
    }

    // 공개 CFF로 Chrome이 공급하는 글꼴과 선언한 프로그램의 해시를 흉내 낸다.
    // 255쪽 원본의 실제 서체나 화면 좌표에 의존하지 않는다.
    const FONT: &[u8] =
        include_bytes!("../fixtures/fonts/source-sans-3/SourceSans3-3.028-Regular.otf");
    let digest: String = Sha256::digest(FONT)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let mismatched_digest = "00".repeat(32);
    let mut core = open(REPORT);
    for program_hash in [&digest, &mismatched_digest] {
        let environment = serde_json::json!({
            "id": "browser-cff-heading",
            "substitutions": {"한양신명조": "한양신명조"},
            "preserveSourceMetrics": true,
            "selectedPrograms": {"한양신명조": {
                "family": "한양신명조",
                "query": "한양신명조",
                "programId": format!("browser-local-{program_hash}"),
                "trueType": false,
                "openTypeCff": true
            }}
        });
        core.set_font_environment(Some(
            FontEnvironment::from_json(&environment.to_string()).unwrap(),
        ))
        .unwrap();
        core.prepare_native_otf_fonts_with(|request| {
            (request.family == "한양신명조").then(|| (FONT.to_vec(), 0))
        })
        .unwrap();
        let tree = core.build_page_render_tree(254).unwrap();
        let run = heading_digit(&tree.root).expect("255쪽 소제목 숫자");
        assert!(run.style.bold);
        assert!(run.style.selected_primary_font_program.is_some());
        assert!(run
            .style
            .native_otf_metrics
            .as_ref()
            .is_some_and(|font| font.advance_em('4').is_some()));
        let measure = |style| EmbeddedTextMeasurer.compute_char_positions("4", style)[1];
        let mut regular = run.style.clone();
        regular.bold = false;
        let difference = measure(&run.style) - measure(&regular);
        if program_hash == &digest {
            assert!(
                difference.abs() < 1e-7,
                "실제 브라우저 공급의 굵기 전진 {difference}"
            );
        } else {
            assert!(difference > 0.0, "다른 프로그램은 인쇄 전진을 유지한다");
        }
    }
}

#[test]
fn report_group_textbox_footnote_stays_on_the_title_page() {
    fn collect_text(node: &RenderNode, text: &mut String) {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            text.push_str(&run.text);
        }
        for child in &node.children {
            collect_text(child, text);
        }
    }

    // 한컴 2020 Print 343쪽에서 묶음 글상자의 제목과 각주가 같은 쪽에 있다.
    let core = open(REPORT);
    let page = 342;
    let tree = core.build_page_render_tree(page).unwrap();
    let mut footnotes = String::new();
    for area in &tree.root.children {
        if matches!(area.node_type, RenderNodeType::FootnoteArea) {
            collect_text(area, &mut footnotes);
        }
    }
    let reference = "대학특성화사업총괄협의회";
    assert_eq!(footnotes.matches(reference).count(), 1, "{footnotes:?}");

    let source: serde_json::Value =
        serde_json::from_str(&core.get_page_footnote_info_native(page, 0).unwrap()).unwrap();
    assert_eq!(source["sourceType"], "shape");
    let index = |value: &serde_json::Value| value.as_u64().unwrap() as usize;
    let section = index(&source["sectionIdx"]);
    let anchor = index(&source["paraIdx"]);
    let control = index(&source["controlIdx"]);
    assert!(matches!(
        &core.document().sections[section].paragraphs[anchor].controls[control],
        Control::Shape(shape) if matches!(shape.as_ref(), rhwp::model::shape::ShapeObject::Group(_))
    ));
    let step = &source["notePath"][0];
    assert_eq!(index(&step["controlIndex"]), control);
    let path = [(
        control,
        index(&step["cellIndex"]),
        index(&step["cellParaIndex"]),
    )];
    let source_note = core
        .get_footnote_info_by_path_native(section, anchor, &path, index(&source["noteControlIdx"]))
        .unwrap();
    assert!(source_note.contains(reference), "{source_note}");
}

#[test]
fn disclosure_page_count_matches_hancom_print() {
    assert_eq!(open(DISCLOSURE).page_count(), 32, "한/글 2020 Print 32쪽");
}

/// 관계형: 248쪽 인쇄에서 타원 속 쪽번호의 줄과 글상자 클립이 함께 이동한다.
#[test]
fn report_footer_page_number_stays_inside_shifted_print_clip() {
    fn number_and_clip(
        node: &LayerNode,
        textbox_clip: Option<BoundingBox>,
    ) -> Option<(BoundingBox, BoundingBox)> {
        match &node.kind {
            LayerNodeKind::Group { children, .. } => children
                .iter()
                .find_map(|child| number_and_clip(child, textbox_clip)),
            LayerNodeKind::ClipRect {
                clip,
                child,
                clip_kind,
            } => {
                let clip = match clip_kind {
                    ClipKind::TextBox => Some(*clip),
                    _ => textbox_clip,
                };
                number_and_clip(child, clip)
            }
            LayerNodeKind::ClipPath { child, .. } => number_and_clip(child, textbox_clip),
            LayerNodeKind::Leaf { ops } => {
                let clip = textbox_clip?;
                ops.iter().find_map(|op| match op {
                    PaintOp::TextRun { bbox, run, .. }
                        if run.display_text.as_deref() == Some("232") =>
                    {
                        Some((*bbox, clip))
                    }
                    _ => None,
                })
            }
        }
    }

    let core = open(REPORT);
    let print = core
        .build_page_layer_tree_with_profile(247, RenderProfile::Print)
        .expect("248쪽 인쇄 레이어");
    let (number, clip) = number_and_clip(&print.root, None).expect("타원 안에 인쇄할 쪽번호 232");
    assert!(
        number.y >= clip.y && bottom(&number) <= bottom(&clip),
        "쪽번호 줄 {number:?}이 자기 글상자 클립 {clip:?}에 포함되어야 한다"
    );
}

/// 관계형: Print의 글꼴 공급을 바꾸어도 저장 전각 폭과 뒤 글자 위치는 유지한다.
#[test]
fn report_print_one_dot_uses_batang_ink_with_source_advance() {
    use rhwp::renderer::render_tree::TextRunNode;

    fn find_run<'a>(
        node: &'a LayerNode,
        paragraph: usize,
        text: &str,
    ) -> Option<(&'a TextRunNode, BoundingBox)> {
        match &node.kind {
            LayerNodeKind::Group { children, .. } => children
                .iter()
                .find_map(|child| find_run(child, paragraph, text)),
            LayerNodeKind::ClipRect { child, .. } | LayerNodeKind::ClipPath { child, .. } => {
                find_run(child, paragraph, text)
            }
            LayerNodeKind::Leaf { ops } => ops.iter().find_map(|op| match op {
                PaintOp::TextRun { run, bbox, .. }
                    if run.para_index == Some(paragraph) && run.text == text =>
                {
                    Some((run.as_ref(), *bbox))
                }
                _ => None,
            }),
        }
    }

    let mut core = open(REPORT);
    core.set_hangul2024_compat(false);
    supply_report_gulim_latin(&mut core);
    let screen = core
        .build_page_layer_tree_with_profile(236, RenderProfile::Screen)
        .unwrap();
    let print = core
        .build_page_layer_tree_with_profile(236, RenderProfile::Print)
        .unwrap();
    let (screen_dot, screen_box) = find_run(&screen.root, 1639, "․").expect("237쪽 화면 한점 리더");
    let (print_dot, print_box) = find_run(&print.root, 1639, "․").expect("237쪽 인쇄 한점 리더");
    assert!(!screen_dot.style.font_family.starts_with("Haansoft Batang,"));
    assert!(print_dot.style.font_family.starts_with("Haansoft Batang,"));
    assert_eq!(print_box.width, screen_box.width);
    assert!(print_box.width > print_dot.style.font_size * 0.8);
    assert_eq!(
        print_dot.layout_positions.as_deref().map(<[_]>::len),
        Some(2)
    );
    let (_, screen_next) = find_run(&screen.root, 1639, "지원").expect("화면에서 이어지는 글자");
    let (_, print_next) = find_run(&print.root, 1639, "지원").expect("인쇄에서 이어지는 글자");
    assert_eq!(print_next.x - print_box.x, screen_next.x - screen_box.x);

    // 78쪽은 별도 영문 슬롯이 Times New Roman인 한컴바탕 윤곽 대조군이다.
    let print = core
        .build_page_layer_tree_with_profile(77, RenderProfile::Print)
        .unwrap();
    let (dot, _) = find_run(&print.root, 0, "․").expect("78쪽 인쇄 한점 리더");
    assert!(dot.style.font_family.starts_with("Haansoft Batang,"));

    // 개요 번호 1쪽 한컴 2020 Print는 같은 기호에 원문의 Type3 글꼴을 쓴다.
    let mut outline = open("samples/task3307/issue3307_outline_number.hwpx");
    outline.set_hangul2024_compat(false);
    let screen = outline
        .build_page_layer_tree_with_profile(0, RenderProfile::Screen)
        .unwrap();
    let print = outline
        .build_page_layer_tree_with_profile(0, RenderProfile::Print)
        .unwrap();
    let (screen_dot, _) = find_run(&screen.root, 1, "․").expect("개요 번호 화면 한점 리더");
    let (print_dot, _) = find_run(&print.root, 1, "․").expect("개요 번호 인쇄 한점 리더");
    assert_eq!(print_dot.style.font_family, screen_dot.style.font_family);
    assert!(print_dot.style.source_font_is_hft);
}

/// 관계형: 한컴 2020 Print 270쪽은 말미 전각 공백을 뺀 셀 텍스트를 가운데 놓는다.
#[test]
fn report_centered_cell_excludes_the_trailing_ideographic_space() {
    fn matching_line(node: &RenderNode) -> Option<(&RenderNode, BoundingBox, BoundingBox)> {
        if matches!(node.node_type, RenderNodeType::TextLine(_)) {
            for runs in node.children.windows(4) {
                let target = ["의류", "ㆍ", "의상", "\u{3000}"];
                if runs.iter().zip(target).all(|(child, text)| {
                    matches!(&child.node_type, RenderNodeType::TextRun(run) if run.text == text)
                }) {
                    return Some((node, runs[0].bbox, runs[2].bbox));
                }
            }
        }
        node.children.iter().find_map(matching_line)
    }

    let mut core = open(REPORT);
    core.set_hangul2024_compat(false);
    supply_report_gulim_latin(&mut core);
    let tree = core
        .build_page_render_tree(269)
        .expect("농업직업교육 보고서 270쪽");
    let (line, first, last) = matching_line(&tree.root).expect("오른쪽 칸의 의류ㆍ의상");
    let visible_center = (first.x + last.x + last.width) * 0.5;
    let line_center = line.bbox.x + line.bbox.width * 0.5;
    assert!(
        (visible_center - line_center).abs() < TOLERANCE_PX,
        "가시 글자 중심 {visible_center}px, 칸 가운데 {line_center}px"
    );
}

/// 관계형: 한컴 2020 Print 321쪽의 괄호는 바로 앞 한글과 다른 영문 한컴바탕을 쓴다.
#[test]
fn report_mdotum_heading_uses_the_declared_latin_parentheses() {
    use rhwp::renderer::{font_environment::FontEnvironment, render_tree::TextRunNode};

    fn heading(node: &RenderNode) -> Option<Vec<&TextRunNode>> {
        if matches!(node.node_type, RenderNodeType::TextLine(_)) {
            let runs: Vec<_> = node
                .children
                .iter()
                .filter_map(|child| match &child.node_type {
                    RenderNodeType::TextRun(run) => Some(run),
                    _ => None,
                })
                .collect();
            if runs.iter().any(|run| {
                run.text
                    .contains("농업경영체와 협력 활동 추진 실적 및 계획")
            }) {
                return Some(runs);
            }
        }
        node.children.iter().find_map(heading)
    }

    let mut env = serde_json::json!({
        "id": "report-mdotum-batang-latin",
        "substitutions": {},
        "documentSubstitutions": [
            {"languageSlot": 0, "fontId": 24, "source": "문체부 돋음체", "target": "MDotum",
             "query": "MDotum", "programId": "a1".repeat(32)},
            {"languageSlot": 1, "fontId": 28, "source": "문체부 돋음체", "target": "Haansoft Batang",
             "query": "한컴바탕", "programId": "b2".repeat(32)}
        ],
        "trueTypeFaces": ["MDotum", "Haansoft Batang"],
        "preserveSourceMetrics": true
    });
    let mut core = open(REPORT);
    core.set_hangul2024_compat(false);
    core.set_font_environment(Some(FontEnvironment::from_json(&env.to_string()).unwrap()))
        .unwrap();
    let tree = core.build_page_render_tree(320).unwrap();
    let runs = heading(&tree.root).expect("321쪽 농업경영체 평가 제목");
    let source = |ch| {
        runs.iter()
            .find(|run| run.text.contains(ch))
            .unwrap()
            .style
            .font_family
            .split(',')
            .next()
            .unwrap()
    };
    assert_eq!(source('농'), "MDotum");
    assert_eq!(source('('), source('5'));
    assert_eq!(source(')'), source('5'));
    assert_ne!(source('농'), source('5'));

    env["replaceSourceMetricsFor"] = serde_json::json!(["문체부 돋음체"]);
    core.set_font_environment(Some(FontEnvironment::from_json(&env.to_string()).unwrap()))
        .unwrap();
    assert!(core.native_otf_font_requests().iter().any(|request| {
        request.source_ttf && request.family.split(',').next() == Some("MDotum")
    }));
}

/// 고정형: 한컴 2020 Print 438쪽에서 돋움 아래 따옴표와 다음 공백 뒤의 첫 음절 원점.
#[test]
fn report_dotum_low_quote_preserves_the_following_text_origin() {
    use rhwp::renderer::font_environment::FontEnvironment;

    fn following_text(node: &RenderNode) -> Option<f64> {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            if run.para_index == Some(3496) && run.text.starts_with("수업료") {
                return Some(node.bbox.x);
            }
        }
        node.children.iter().find_map(following_text)
    }

    let env = serde_json::json!({
        "id": "report-dotum-low-quote",
        "substitutions": {"돋움": "Dotum", "한양중고딕": "HY Junggothic"},
        "selectedPrograms": {"돋움": {
            "family": "Dotum", "query": "돋움", "programId": "c3".repeat(32),
            "collectionFace": true, "trueType": true, "openTypeCff": false
        }},
        "documentGlyphFallbacks": [
            {"languageSlot": 1, "fontId": 14, "source": "한양중고딕", "faces": ["Dotum"]}
        ],
        "trueTypeFaces": ["Dotum"],
        "preserveSourceMetrics": true
    });
    let mut core = open(REPORT);
    core.set_hangul2024_compat(false);
    core.set_font_environment(Some(FontEnvironment::from_json(&env.to_string()).unwrap()))
        .unwrap();
    let tree = core.build_page_render_tree(437).unwrap();
    let origin = following_text(&tree.root).expect("438쪽 등록금 범위의 수업료");
    assert!(
        (origin - 279.36).abs() < TOLERANCE_PX,
        "수업료 x={origin}px"
    );
}

/// 관계형: 248쪽 제목의 바탕체 결측 기호는 한컴바탕의 좁은 전진을 사용한다.
#[test]
fn report_title_one_dot_leader_uses_supplier_advance() {
    fn title_leader(node: &RenderNode) -> Option<&RenderNode> {
        if let RenderNodeType::TextLine(_) = &node.node_type {
            if node.children.iter().any(|child| {
                matches!(&child.node_type, RenderNodeType::TextRun(run) if run.text == "예산편성")
            }) {
                return node.children.iter().find(|child| {
                    matches!(&child.node_type, RenderNodeType::TextRun(run) if run.text == "․")
                });
            }
        }
        node.children.iter().find_map(title_leader)
    }

    let tree = open(REPORT).build_page_render_tree(247).unwrap();
    let leader = title_leader(&tree.root).expect("6. 예산편성․운영 제목의 한점 리더");
    assert!(
        leader.bbox.width > 0.0 && leader.bbox.width < leader.bbox.height / 4.0,
        "한점 리더가 한 글자 폭을 점유하면 안 된다: {:?}",
        leader.bbox
    );
}

/// 관계형: 원본 크기 좌표를 가진 BMP 창만 인쇄 재표본화를 선언한다.
#[test]
fn report_bitmap_key_separates_explicit_crop_coordinates() {
    use rhwp::paint::{parse_source_image_key, SourceImageVariant};

    let core = open(REPORT);
    let variants = |page| {
        let keys = core.get_page_source_image_keys_native(page).unwrap();
        let value: serde_json::Value = serde_json::from_str(&keys).unwrap();
        value["keys"]
            .as_array()
            .unwrap()
            .iter()
            .map(|field| parse_source_image_key(field.as_str().unwrap()).unwrap().2)
            .collect::<Vec<_>>()
    };

    // 독립 Print 357쪽은 원본 비트맵 크기를 보존하고 576쪽은 원본 크기
    // 좌표가 명시된 두 자르기 창을 재표본화한다.
    assert_eq!(variants(356), vec![SourceImageVariant::Source]);
    assert_eq!(variants(575), vec![SourceImageVariant::CroppedRgbBitmap; 2]);
}

#[test]
fn report_flowchart_keeps_its_wide_left_arrows() {
    fn collect_arrows(node: &RenderNode, left: &mut Vec<f64>, down: &mut Vec<f64>) {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            match run.text.as_str() {
                "\u{F0E7}" => {
                    assert_eq!(run.display_text.as_deref(), Some("\u{1F878}"));
                    assert!(run.style.font_family.starts_with("Noto Sans Symbols2,"));
                    assert!(node.bbox.width > 0.85 * run.style.font_size);
                    left.push(node.bbox.width);
                }
                "\u{F0EA}" => {
                    assert_eq!(run.display_text.as_deref(), Some("\u{1F87B}"));
                    assert!(run.style.font_family.starts_with("Noto Sans Symbols2,"));
                    down.push(node.bbox.width);
                }
                _ => {}
            }
        }
        for child in &node.children {
            collect_arrows(child, left, down);
        }
    }

    let bytes = std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/fonts/NotoSansSymbols2-Regular.ttf"),
    )
    .unwrap();
    let font = ttf_parser::Face::parse(&bytes, 0).unwrap();
    for glyph in ['\u{1F878}', '\u{1F87B}'] {
        assert!(
            font.glyph_index(glyph).is_some(),
            "공개 기호 글꼴이 {glyph}를 제공해야 한다"
        );
    }

    let core = open(REPORT);
    for page in [77, 211] {
        let tree = core.build_page_render_tree(page - 1).unwrap();
        let (mut left, mut down) = (Vec::new(), Vec::new());
        collect_arrows(&tree.root, &mut left, &mut down);
        assert_eq!(left.len(), 3, "{page}쪽 왼쪽 화살표");
        assert_eq!(down.len(), 1, "{page}쪽 아래쪽 화살표");
        // 같은 서식에서 한컴 Print의 Wingdings CID 8·9 전진폭 비율을 유지한다.
        for width in left {
            assert!((down[0] / width - 891.0 / 1067.0).abs() < 0.02);
        }
    }
}

/// 1쪽: 종이 기준 표 띠 아래끝의 빈 host 줄은 자기 줄을 점유하고, 다음 문단은 저장 vpos 에 놓인다.
#[test]
fn report_page_band_host_line_occupies_its_own_line() {
    let core = open(REPORT);
    let boxes = page_boxes(&core, 0);
    let body = boxes.body.expect("본문");
    let (band_owner, band) = table_of(&boxes, 0, 0);
    let band_source = outer_table(&core, band_owner);
    let band_left =
        band_source.common.horizontal_offset as i32 + i32::from(band_source.outer_margin_left);
    assert!(
        (band.x - px(band_left)).abs() <= TOLERANCE_PX,
        "용지 왼쪽 오프셋에서 표의 바깥여백을 한 번 소비한다"
    );
    let next = boxes
        .lines
        .iter()
        .find(|(para, _, depth)| *para == Some(1) && *depth == 0)
        .map(|(_, bbox, _)| *bbox)
        .expect("문단 1 첫 줄");
    let host = &core.document().sections[0].paragraphs[0].line_segs[0];
    let expected = px(host.vertical_pos + host.line_height + host.line_spacing);
    assert_eq!(
        first_line_vpos(&core, 0, 1),
        host.vertical_pos + host.line_height + host.line_spacing,
        "저장 사다리: 다음 문단 = host 줄 + 줄 높이 + 줄간격"
    );
    assert!(
        next.y >= bottom(&band),
        "다음 문단은 표 띠 아래: {next:?} / {band:?}"
    );
    assert!(
        (next.y - body.y - expected).abs() <= TOLERANCE_PX,
        "다음 문단 윗변 {} ≠ 본문 + host 줄 끝 {}",
        next.y - body.y,
        expected
    );
    // 띠 아래 사다리는 문단 5 의 TAC 표까지 이어진다: 표는 문단 4 줄 아래에서 시작하고
    // 문단 1 첫 줄과의 거리는 저장 vpos 차 + 바깥 위 여백이다.
    let (owner, table) = table_of(&boxes, 5, 0);
    let para4_bottom = boxes
        .lines
        .iter()
        .filter(|(para, _, depth)| *para == Some(4) && *depth == 0)
        .map(|(_, bbox, _)| bottom(bbox))
        .fold(f64::NEG_INFINITY, f64::max);
    assert!(
        table.y >= para4_bottom - TOLERANCE_PX,
        "문단 5 TAC 표 {table:?} 는 문단 4 줄 아래끝 {para4_bottom} 아래에서 시작"
    );
    let om_top = i32::from(outer_table(&core, owner).outer_margin_top);
    let ladder = first_line_vpos(&core, 0, 5) - first_line_vpos(&core, 0, 1) + om_top;
    assert!(
        (table.y - next.y - px(ladder)).abs() <= TOLERANCE_PX,
        "문단 5 TAC 표 윗변 − 문단 1 윗변 {} ≠ 저장 사다리 {}",
        table.y - next.y,
        px(ladder)
    );
}

/// 5쪽: 빈 host 의 저장 줄이 표 바깥 상자 아래로 밀린 표(문단 24)는 위 여백을 한 번만 연다.
/// 표 윗변 = host 저장 줄 − 아래 여백 − 표 높이. 이 PR 의 저장 원점과 devel #8688 의
/// 바깥 위 여백 그리기 보정이 함께 위 여백을 더하면 표가 283HU 아래로 내려간다.
#[test]
fn report_pushed_host_table_opens_outer_top_once() {
    let core = open(REPORT);
    let boxes = page_with(&core, 2..8, |boxes| has_table(boxes, 0, 24, 0));
    let body = boxes.body.expect("본문");
    let (owner, table) = table_of(&boxes, 24, 0);
    let model = outer_table(&core, owner);
    let host = first_line_vpos(&core, 0, 24);
    let top = host - i32::from(model.outer_margin_bottom) - model.common.height as i32;
    assert!(
        (table.y - body.y - px(top)).abs() <= TOLERANCE_PX,
        "문단 24 표 윗변 {} ≠ host 줄 − 아래 여백 − 표 높이 {}",
        table.y - body.y,
        px(top)
    );
}

/// 486쪽: 칸 안 여러 줄 host 의 글줄은 모두 중첩 표 아래에 있고 첫 줄은 바깥 아래 여백 바로 뒤다.
#[test]
fn report_multiline_cell_host_lines_follow_nested_table() {
    let core = open(REPORT);
    // 구역 7 문단 3774 표의 칸 문단 26 이 중첩 표를 가진 쪽(한/글 486쪽).
    let boxes = page_with(&core, 475..500, |boxes| {
        has_table(boxes, 7, 3774, 0)
            && boxes
                .tables
                .iter()
                .any(|(owner, _, depth)| owner.para == Some(26) && *depth == 1)
            && boxes
                .lines
                .iter()
                .any(|(para, _, depth)| *para == Some(26) && *depth == 1)
    });
    let (_, nested) = table_of(&boxes, 26, 1);
    let mut host_lines: Vec<BoundingBox> = boxes
        .lines
        .iter()
        .filter(|(para, _, depth)| *para == Some(26) && *depth == 1)
        .map(|(_, bbox, _)| *bbox)
        .collect();
    host_lines.sort_by(|a, b| a.y.total_cmp(&b.y));
    assert!(
        host_lines.len() >= 2,
        "host 문단 26 은 여러 줄이다: {host_lines:?}"
    );
    let (outer_owner, _) = table_of(&boxes, 3774, 0);
    let outer = outer_table(&core, outer_owner);
    let nested_table = outer
        .cells
        .iter()
        .flat_map(|cell| cell.paragraphs.get(26))
        .flat_map(|para| &para.controls)
        .find_map(|control| match control {
            Control::Table(table) => Some(table),
            _ => None,
        })
        .expect("칸 문단 26 의 중첩 표");
    let expected_top = bottom(&nested) + px(i32::from(nested_table.outer_margin_bottom));
    assert!(
        (host_lines[0].y - expected_top).abs() <= TOLERANCE_PX,
        "host 첫 줄 {} ≠ 중첩 표 아래끝 + 바깥 아래 여백 {}",
        host_lines[0].y,
        expected_top
    );
    assert!(host_lines.iter().all(|line| line.y >= bottom(&nested)));
}

/// 590쪽: 칸을 정확히 채우는 그림 묶음은 가운데 정렬로 내려가지 않는다.
#[test]
fn report_filled_cell_picture_starts_at_cell_top() {
    let core = open(REPORT);
    // 구역 10 문단 2 의 4×3 표와 칸 안 그림이 있는 쪽(한/글 590쪽).
    let boxes = page_with(&core, 580..600, |boxes| {
        has_table(boxes, 10, 2, 0) && boxes.images.iter().any(|(_, table)| table.is_some())
    });
    let pictures: Vec<_> = boxes
        .images
        .iter()
        .filter_map(|(image, table)| table.map(|table| (*image, table)))
        .collect();
    assert!(!pictures.is_empty(), "590쪽 칸 안 그림");
    for (image, table) in pictures {
        assert!(
            image.y >= table.y - TOLERANCE_PX && image.y - table.y <= 1.0,
            "그림 윗변 {} 은 칸 윗변 {} 에서 시작한다",
            image.y,
            table.y
        );
    }
}

/// 5쪽: 쪽 맨 위 TAC 표 문단은 저장 위 간격 아래에 표를 둔다.
#[test]
fn disclosure_page_top_tac_table_keeps_stored_spacing() {
    let core = open(DISCLOSURE);
    let boxes = page_boxes(&core, 4);
    let body = boxes.body.expect("본문");
    let (owner, table) = table_of(&boxes, 46, 0);
    let section = owner.section.expect("구역");
    let vpos = first_line_vpos(&core, section, 46);
    let om_top = outer_table(&core, owner).outer_margin_top;
    assert!(vpos > 0, "저장 위 간격이 있는 쪽 맨 위 줄");
    let expected = px(vpos + i32::from(om_top));
    assert!(
        (table.y - body.y - expected).abs() <= TOLERANCE_PX,
        "표 윗변 {} ≠ 본문 + 저장 vpos + 바깥 위 여백 {}",
        table.y - body.y,
        expected
    );
    assert!(
        bottom(&table) <= bottom(&body) + TOLERANCE_PX,
        "표가 쪽 본문 안에 든다"
    );
}

/// 12쪽: 칸 안 쪽·종이 기준 그림은 자기 중첩 표 상자 안에 그린다.
#[test]
fn disclosure_cell_pictures_stay_inside_their_tables() {
    let core = open(DISCLOSURE);
    let boxes = page_boxes(&core, 11);
    let pictures: Vec<_> = boxes
        .images
        .iter()
        .filter_map(|(image, table)| table.map(|table| (*image, table)))
        .collect();
    assert_eq!(pictures.len(), 2, "12쪽 칸 안 그림 2개");
    for (image, table) in pictures {
        assert!(
            image.x >= table.x - TOLERANCE_PX
                && image.y >= table.y - TOLERANCE_PX
                && image.x + image.width <= table.x + table.width + TOLERANCE_PX
                && bottom(&image) <= bottom(&table) + TOLERANCE_PX,
            "그림 {image:?} 은 표 {table:?} 안에 있다"
        );
    }
}

/// 32쪽: 음수 줄간격 TAC 표 줄 상자는 앞 간격 뒤의 저장 위치에서 시작한다.
#[test]
fn disclosure_negative_spacing_tac_table_follows_stored_line() {
    let core = open(DISCLOSURE);
    let boxes = page_boxes(&core, 31);
    let body = boxes.body.expect("본문");
    let (owner, table) = table_of(&boxes, 53, 0);
    let section = owner.section.expect("구역");
    let line = &core.document().sections[section].paragraphs[53].line_segs[0];
    assert!(line.line_spacing < 0, "음수 줄간격 TAC 표 줄");
    let om_top = outer_table(&core, owner).outer_margin_top;
    let expected = px(line.vertical_pos + i32::from(om_top));
    assert!(
        (table.y - body.y - expected).abs() <= TOLERANCE_PX,
        "표 윗변 {} ≠ 본문 + 저장 vpos + 바깥 위 여백 {}",
        table.y - body.y,
        expected
    );
}

/// 관계형: 셀 단위로 나뉜 표의 마지막 조각 뒤에는 출처 줄과 본문이 원래 쪽 원점을 쓴다.
#[test]
fn report_terminal_cell_break_keeps_successor_rows_on_saved_origins() {
    let core = open(REPORT);
    let boxes = page_boxes(&core, 152);
    let body = boxes.body.expect("153쪽 본문");
    let source = &core.document().sections[7].paragraphs;
    for index in [844, 846, 847] {
        let line = boxes
            .lines
            .iter()
            .find(|(owner, _, depth)| *owner == Some(index) && *depth == 0)
            .expect("표 끝 뒤 원본 문단의 첫 글줄");
        let stored_y = body.y + px(source[index].line_segs[0].vertical_pos);
        assert!(
            (line.1.y - stored_y).abs() <= TOLERANCE_PX,
            "문단 {index}의 글줄 윗변 {} ≠ 저장 위치 {stored_y}",
            line.1.y
        );
    }
}

/// 관계형: 구형 글상자의 가운데 정렬 제목은 공백 압축으로 수용되는 낱말을 앞줄에 남긴다.
#[test]
fn report_centered_legacy_heading_uses_condensed_word_break() {
    fn collect_textbox_lines(node: &RenderNode, in_box: bool, lines: &mut Vec<String>) {
        let in_box = in_box || matches!(node.node_type, RenderNodeType::TextBox);
        if in_box && matches!(node.node_type, RenderNodeType::TextLine(_)) {
            let text: String = node
                .children
                .iter()
                .filter_map(|child| match &child.node_type {
                    RenderNodeType::TextRun(run) => Some(run.display_or_text()),
                    _ => None,
                })
                .collect();
            lines.push(text);
        }
        for child in &node.children {
            collect_textbox_lines(child, in_box, lines);
        }
    }

    let core = open(REPORT);
    let tree = core.build_page_render_tree(537).expect("538쪽 render tree");
    let mut lines = Vec::new();
    collect_textbox_lines(&tree.root, false, &mut lines);
    let title = lines
        .windows(2)
        .find(|rows| rows[0].contains("장학사업 운영기관의 개인정보"))
        .expect("개인정보 수집 제목과 후속 줄");
    assert!(title[0].trim_end().ends_with("수집 및 활용에"), "{title:?}");
    assert!(title[1].starts_with("대한 권한"), "{title:?}");
}

/// 관계형: 자동 내어쓰기 글머리표는 두 쪽에서 첫 줄 본문의 단 원점을 보존한다.
#[test]
fn report_auto_hanging_bullets_keep_the_source_column() {
    fn collect_markers(node: &RenderNode, column: f64, markers: &mut Vec<(f64, f64)>) {
        let column = if matches!(node.node_type, RenderNodeType::Body { .. }) {
            node.bbox.x
        } else {
            column
        };
        if let RenderNodeType::TextRun(run) = &node.node_type {
            if run.text == "❍" && run.char_start.is_none() {
                markers.push((node.bbox.x, column));
            }
        }
        for child in &node.children {
            collect_markers(child, column, markers);
        }
    }

    let core = open(REPORT);
    for (page, count) in [(569, 3), (574, 2)] {
        let tree = core.build_page_render_tree(page).expect("목록 원본 쪽");
        let mut markers = Vec::new();
        collect_markers(&tree.root, f64::NAN, &mut markers);
        assert_eq!(markers.len(), count, "{}쪽 원본 글머리표 수", page + 1);
        for (marker, column) in markers {
            assert!(
                (marker - column).abs() <= TOLERANCE_PX,
                "{}쪽 글머리표 원점 {marker}와 단 원점 {column}",
                page + 1
            );
        }
    }
}

#[test]
fn report_vertical_spine_keeps_fixed_space_and_rotated_bracket_advances() {
    fn visit(node: &RenderNode, runs: &mut Vec<(String, f64)>) {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            if run.is_vertical {
                runs.push((run.text.clone(), node.bbox.y + run.baseline));
            }
        }
        for child in &node.children {
            visit(child, runs);
        }
    }
    let core = open(REPORT);
    let tree = core.build_page_render_tree(244).expect("책등 인쇄 쪽");
    let mut runs = Vec::new();
    visit(&tree.root, &mut runs);
    let first = runs
        .iter()
        .position(|(s, _)| s == "창")
        .expect("옆 열의 첫 글자");
    let start = runs.iter().position(|(s, _)| s == "[").expect("책등 괄호");
    let spine = &runs[start..=start + 9];
    assert_eq!(
        spine.iter().map(|r| r.0.as_str()).collect::<String>(),
        "[\u{2007}○○고등학교\u{2007}]"
    );
    // 한컴 2020 Print 96 DPI에서 옆 열 첫 글자와 첫 원의 기준선, 두 원과 한글의 피치.
    let delta = spine[2].1 - runs[first].1;
    assert!(
        (delta - (365.28 - 349.12)).abs() < 1.0,
        "첫 원까지 {delta}px, {runs:?}"
    );
    for pair in spine[2..8].windows(2) {
        assert!(
            (pair[1].1 - pair[0].1 - 15.2).abs() < TOLERANCE_PX,
            "{pair:?}"
        );
    }
}
