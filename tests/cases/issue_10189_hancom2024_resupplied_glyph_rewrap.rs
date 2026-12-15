//! [#10189] 관계형 회귀 — 한/글 2024 조판은 한컴바탕 선언의 낫표 「」·한점 리더 ․ 를
//! 함초롬바탕 전진으로 재고, 저장 당시와 전진이 달라진 문단(그 글리프 또는 HFT 선언 굵은
//! 휴먼명조 한글을 가진 여러 줄 문단)을 저장 줄 대신 다시 나눈다. 다시 나누는 줄은 글자
//! 겹침 컨트롤 한 칸의 전진도 계상한다.
//!
//! 주석 갱신: 2026-12-15 09:23 KST. 직전 변경 2026-12-15 08:19:13 KST,
//! baacd7e6656282ac71ead7ddf8cdb20440ac28fd.
//! 한/글 2024 저장본은 해당 전진을 이미 반영하므로 저장 줄의 공백 배치를 보존한다.
//! 저장 버전 판정 추가 전(2026-12-15, 96 DPI, 2px raw 실루엣, 각 64쪽)의 8쪽/전쪽 최저
//! sample16-hwpx Native 99.68%/99.68%, WASM 99.68%/99.68%.
//! sample16-hwp2024 Native 99.68%/99.68%, WASM 99.68%/99.68%.
//! 독립 기준은 각각 `pdf/hwp3-sample16-hwp5-hwpx-2024.pdf`,
//! `pdf/hwp3-sample16-hwp5-2024-hwp-2024.pdf`. 보완 전후의 쪽별 수치는
//! `mydocs/pr/assets/pr10197-recheck/maintainer/`에 기록한다.
//! TrueType 명시 조건의 보완 전 측정(2026-12-15, 아래와 같은 96 DPI 전쪽 검사)은
//! 5쪽 Native 95.73%, WASM 95.71%, 14쪽과 전쪽 최저는 각각 91.90%, 92.03%.
//! 근거: `mydocs/pr/pr_10197_review.md` 및 `mydocs/pr/assets/pr10197-recheck/`.
//!
//! 입력: `samples/issue10187/pps_design_eval_guideline_comparison.hwp` — 공개 문서 「조달청
//! 건축설계용역 평가지침」 개정 신·구조문 대비표(HWP 5.0.2.5, 한/글 7.5 저장, 원본 그대로).
//! 본문 글자모양은 한글=휴먼명조(HFT 선언), 영어=HCI Poppy, 그 밖=한컴바탕이다.
//!
//! 독립 기준: `pdf/issue10187/pps_design_eval_guideline_comparison-2024.pdf` — 한/글 2024
//! 13.0.0.564 Print → Hancom PDF 1.3.0.404, 39쪽.
//! - 1쪽 `제1조(목적) 이 지침은 「조달사업에…`: `「` 는 `HCRBatang` 이고 13pt 에서 원점
//!   286.2px → 다음 한글 294.9px(8.7px, 0.5em). 저장 당시(1em, 17.33px)의 절반이다.
//! - 6쪽 `관련된 자문․연구․용역(…`: `․`(U+2024)는 `HCRBatang` 이고 13pt·자간 -5% 에서
//!   233.0px → 237.8px(4.8px). 한컴바탕(Haansoft Batang) 전진 2.8px 보다 넓다.
//! - 14쪽 `제17조(사전고지의 의무) ① 주관부서의 장은 본 / 지침의 적용 대상이…`: 굵은 13pt
//!   제목은 TrueType `휴먼명조` 1.00em(원점 간격 17.2~17.3px)이다. 저장 줄은
//!   `…주관부서의 장은 / 본 지침의…` 이다.
//! - 4쪽 `제6조(평가위원회의 구성 등) ① 주관부서의 장은 / 건축설계 용역의…`: 첫 줄 끝은
//!   473.9px 로 칸 안쪽 끝 475.3px 에 닿아 있어 `건` 이 들어가지 않는다(① 은 글자 겹침 컨트롤).
//!
//! 측정: 2026-12-12, `scripts/visual_sweep.py --silhouette-only --compat 2024 --dpi 96`
//! (`silhouette_raw_match_percent`, 색상 경계 보정 전 2px 실루엣), 전체 39쪽 = PDF 39쪽.
//! - Native: 1쪽 99.50, 4쪽 99.67, 6쪽 99.64, 14쪽 99.64. 전쪽 최저 98.23(39쪽).
//! - fresh WASM: 1쪽 99.45, 4쪽 99.99, 6쪽 99.99, 14쪽 99.87. 전쪽 최저 98.27(39쪽).
//! - 수정 전(c50831cb3a) Native: 1쪽 89.67, 4쪽 98.57, 6쪽 97.77, 14쪽 91.82.
//! - 증거: `mydocs/pr/assets/issue_10187/` (Native·fresh WASM TSV, 대표 review·overlay).
//!
//! 이 파일은 줄 구성과 전진의 관계만 검사한다. 절대 좌표는 고정하지 않는다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::layout::{EmbeddedTextMeasurer, TextMeasurer};
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue10187/pps_design_eval_guideline_comparison.hwp";

fn core(hangul2024: bool) -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    let mut core =
        DocumentCore::from_bytes(&bytes).unwrap_or_else(|e| panic!("parse {SAMPLE}: {e:?}"));
    core.set_hangul2024_compat(hangul2024);
    core
}

/// 글줄 하나의 글자와 원점 x(px, 쪽 좌표).
struct Line {
    glyphs: Vec<(char, f64)>,
}

impl Line {
    fn text(&self) -> String {
        self.glyphs
            .iter()
            .map(|glyph| glyph.0)
            .filter(|ch| !ch.is_whitespace())
            .collect()
    }

    /// `ch` 가 처음 나오는 자리에서 다음 글자 원점까지의 전진.
    fn advance_after(&self, ch: char) -> f64 {
        let index = self
            .glyphs
            .iter()
            .position(|glyph| glyph.0 == ch)
            .unwrap_or_else(|| panic!("{ch:?} 가 줄 {:?} 에 있어야 한다", self.text()));
        let next = self
            .glyphs
            .get(index + 1)
            .unwrap_or_else(|| panic!("{ch:?} 뒤 글자가 줄 {:?} 에 있어야 한다", self.text()));
        next.1 - self.glyphs[index].1
    }
}

fn collect_runs<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
    if matches!(node.node_type, RenderNodeType::TextRun(_)) {
        out.push(node);
    }
    for child in &node.children {
        collect_runs(child, out);
    }
}

fn collect_lines(node: &RenderNode, out: &mut Vec<Line>) {
    if matches!(node.node_type, RenderNodeType::TextLine(_)) {
        let mut runs = Vec::new();
        collect_runs(node, &mut runs);
        let mut glyphs = Vec::new();
        for node in runs {
            let RenderNodeType::TextRun(run) = &node.node_type else {
                unreachable!()
            };
            let text = run.display_or_text();
            let positions = run
                .layout_positions
                .clone()
                .unwrap_or_else(|| EmbeddedTextMeasurer.compute_char_positions(text, &run.style));
            for (index, ch) in text.chars().enumerate() {
                glyphs.push((
                    ch,
                    node.bbox.x + positions.get(index).copied().unwrap_or(0.0),
                ));
            }
        }
        glyphs.sort_by(|a, b| a.1.total_cmp(&b.1));
        out.push(Line { glyphs });
        return;
    }
    for child in &node.children {
        collect_lines(child, out);
    }
}

/// `page`(0 기준)에서 `needle` 을 가진 첫 글줄(현행 열)과 그 다음 글줄.
fn line_and_next(core: &DocumentCore, page: u32, needle: &str) -> (Line, Line) {
    let tree = core.build_page_render_tree(page).expect("렌더 트리");
    let mut lines = Vec::new();
    collect_lines(&tree.root, &mut lines);
    let index = lines
        .iter()
        .position(|line| line.text().contains(needle))
        .unwrap_or_else(|| panic!("{}쪽에 {needle:?} 글줄이 있어야 한다", page + 1));
    let mut rest = lines.into_iter().skip(index);
    let line = rest.next().expect("대상 글줄");
    let next = rest.next().expect("다음 글줄");
    (line, next)
}

/// 1쪽: 한/글 2024 는 한컴바탕 선언의 `「` 를 함초롬바탕 반각으로 전진시킨다(PDF 8.7px).
/// 한/글 2020 계열 조판은 저장 당시와 같은 전각이다.
#[test]
fn hancom2024_advances_corner_bracket_at_half_of_the_stored_advance() {
    let needle = "「조달사업에";
    let modern = line_and_next(&core(true), 0, needle).0.advance_after('「');
    let legacy = line_and_next(&core(false), 0, needle).0.advance_after('「');
    let ratio = modern / legacy;
    assert!(
        (0.45..=0.55).contains(&ratio),
        "한/글 2024 의 `「` 전진 {modern:.2}px 는 저장 당시 전진 {legacy:.2}px 의 절반이어야 한다"
    );
}

/// 6쪽: 한/글 2024 는 한컴바탕 선언의 한점 리더 `․` 도 함초롬바탕 전진으로 잰다
/// (PDF 4.8px, 한컴바탕 2.8px).
#[test]
fn hancom2024_advances_one_dot_leader_with_the_resupplied_program() {
    let needle = "자문․연구";
    let modern = line_and_next(&core(true), 5, needle).0.advance_after('․');
    let legacy = line_and_next(&core(false), 5, needle).0.advance_after('․');
    assert!(
        modern >= legacy * 1.5 && modern <= legacy * 1.9,
        "한/글 2024 의 `․` 전진 {modern:.2}px 는 한컴바탕 전진 {legacy:.2}px 의 약 1.7배여야 한다"
    );
}

/// 14쪽: 굵은 휴먼명조(HFT 선언) 제목이 든 문단은 저장 줄 대신 다시 나뉘어 `본` 이 첫 줄에
/// 든다. 한/글 2020 계열 조판은 저장 줄(`…장은 / 본 지침의…`)을 그대로 쓴다.
#[test]
fn hancom2024_rewraps_the_bold_heading_paragraph_stored_with_wider_advances() {
    let needle = "제17조(사전고지의";
    let (line, next) = line_and_next(&core(true), 13, needle);
    assert!(
        line.text().ends_with("주관부서의장은본") && next.text().starts_with("지침의적용"),
        "한/글 2024 Print 는 `…장은 본 / 지침의…` 로 나눈다: {:?} / {:?}",
        line.text(),
        next.text()
    );
    let (line, next) = line_and_next(&core(false), 13, needle);
    assert!(
        line.text().ends_with("주관부서의장은") && next.text().starts_with("본지침의"),
        "저장 줄은 `…장은 / 본 지침의…` 이다: {:?} / {:?}",
        line.text(),
        next.text()
    );
}

/// 글꼴 프로그램을 설치하지 않아도 TrueType을 명시하는 공급 경로를 재현한다.
/// 독립 Print에서 제7조는 ‘다음 각 / 호의’, 제17조는 ‘장은 본 / 지침의’로 나뉜다.
#[test]
fn explicit_truetype_keeps_the_human_myeongjo_heading_breaks() {
    for modern in [true, false] {
        let mut doc = core(modern);
        let environment = rhwp::renderer::font_environment::FontEnvironment::from_json(
            r#"{"id":"human-ttf","trueTypeFaces":["휴먼명조"],"substitutions":{},"preserveSourceMetrics":true}"#,
        )
        .unwrap();
        doc.set_font_environment(Some(environment)).unwrap();
        let (article7, next7) = line_and_next(&doc, 4, "제7조(평가위원");
        let (article17, next17) = line_and_next(&doc, 13, "제17조(사전고지의");
        if modern {
            assert!(article7.text().ends_with("평가위원이다음각"));
            assert!(next7.text().starts_with("호의어느하나"));
            assert!(article17.text().ends_with("주관부서의장은본"));
            assert!(next17.text().starts_with("지침의적용"));
        } else {
            assert!(article7.text().ends_with("평가위원이다음"));
            assert!(next7.text().starts_with("각호의어느하나"));
            assert!(article17.text().ends_with("주관부서의장은"));
            assert!(next17.text().starts_with("본지침의적용"));
        }
    }
}

/// 4쪽 반례: 다시 나누는 문단의 글자 겹침 ① 한 칸도 줄 폭에 든다. 그 칸을 빼고 재면
/// `건` 이 첫 줄에 더 담긴다(한/글 2024 Print 는 `…장은 / 건축설계…`).
#[test]
fn rewrapped_line_counts_the_char_overlap_cell() {
    let (line, next) = line_and_next(&core(true), 3, "제6조(평가위원회의");
    assert!(
        line.text().ends_with("주관부서의장은") && next.text().starts_with("건축설계"),
        "한/글 2024 Print 는 `…장은 / 건축설계…` 로 나눈다: {:?} / {:?}",
        line.text(),
        next.text()
    );
}

/// 2024에서 저장한 줄은 이미 현재 프로그램의 전진을 반영했다.
/// 두 형식 모두 다섯 공백 중 두 개가 앞줄, 세 개가 ‘포함’ 앞에 남는다.
#[test]
fn hancom2024_keeps_its_own_bold_human_myeongjo_line_break() {
    for name in ["hwp3-sample16-hwp5.hwpx", "hwp3-sample16-hwp5-2024.hwp"] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("samples")
            .join(name);
        let mut doc = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
        doc.set_hangul2024_compat(true);
        let environment = rhwp::renderer::font_environment::FontEnvironment::from_json(
            r#"{"id":"human-ttf","trueTypeFaces":["휴먼명조"],"substitutions":{},"preserveSourceMetrics":true}"#,
        )
        .unwrap();
        doc.set_font_environment(Some(environment)).unwrap();
        let (line, next) = line_and_next(&doc, 7, "제안서는아래의목차에따라");
        let text = |line: &Line| line.glyphs.iter().map(|(ch, _)| *ch).collect::<String>();
        assert_eq!(doc.document().provenance.hancom_save_major, Some(13));
        assert!(text(&line).ends_with("을  "), "{name}");
        assert!(text(&next).starts_with("   포함"), "{name}");
    }
}
