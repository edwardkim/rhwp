//! 관계형·고정형(전체 쪽수, 98% 이상 쪽의 ±2px 좌표). 문단 앞 간격, 줄에 닿은 도형, 자리가 남은 글상자 줄, 자동 하이픈, 빈 글머리표를 검사한다
//! (#11226).
//! 주석 갱신: 2026-12-31 14:43 KST (새 파일)
//! 측정: 2026-12-31, 한/글 2020 Print PDF와 96 DPI `silhouette_raw_match_percent`(색상 경계
//! 보정 전 2px 실루엣)로 비교했다. `Native / fresh WASM` 순서다.
//! - `spacing-above-float-band.hwpx`(문서 #210, 전체 3쪽) 전쪽 최저 99.12 / 99.00,
//!   대표 3쪽 99.12 / 99.00 (수정 전 Native 19.84)
//! - `line-shape-on-stored-line.hwp`(문서 #739, 전체 1쪽) 전쪽 최저 100.00 / 99.72,
//!   대표 1쪽 100.00 / 99.72 (수정 전 Native 89.25)
//! - `grouped-textbox-stored-lines.hwp`(문서 #851, 전체 1쪽) 전쪽 최저 98.80 / 100.00,
//!   대표 1쪽 98.80 / 100.00 (수정 전 Native 92.73)
//! - `auto-hyphen-line-end.hwp`(문서 #816, 전체 2쪽) 전쪽 최저 100.00 / 99.36,
//!   대표 2쪽 100.00 / 99.36 (수정 전 Native 96.33)
//! - `empty-bullet-at-page-end.hwp`(문서 #726, 전체 3쪽) 전쪽 최저 99.72 / 99.71,
//!   대표 2쪽 99.91 / 99.84 (수정 전 Native 99.88)
//!
//! 증거: `mydocs/pr/assets/issue_11225/`
//!
//! 견본은 공공 문서에서 문제가 난 문단만 남기고 글을 중립 문자로, 그림을 단색으로 바꾼 것이다.
//! 저장 줄과 개체 속성은 그대로다. 기준 PDF는 한/글 2020(11.0.0.9172)으로 Print했다.
//! 고정 좌표는 그 PDF의 괘선과 글자 원점에서 읽었다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::DocumentCore;

const DIR: &str = "samples/issue11226";

fn open(name: &str, pages: u32) -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(DIR)
        .join(name);
    let core = DocumentCore::from_bytes(&std::fs::read(path).expect("견본 읽기")).expect("파싱");
    assert_eq!(
        core.page_count(),
        pages,
        "{name}: 한/글 2020 Print 전체 쪽수"
    );
    core
}

fn near(actual: f64, printed: f64, what: &str) {
    assert!(
        (actual - printed).abs() <= 2.0,
        "{what}: {actual} (인쇄본 {printed})"
    );
}

/// 쪽의 글자를 (기준선, 왼쪽, 글자)로 읽어 위에서 아래, 왼쪽에서 오른쪽으로 늘어놓는다.
fn glyphs(core: &DocumentCore, page: u32) -> Vec<(f64, f64, String)> {
    let svg = core.render_page_svg_native(page - 1).expect("SVG");
    let doc = roxmltree::Document::parse(&svg).expect("XML");
    let number = |text: &str| text.parse::<f64>().expect("좌표");
    let mut out: Vec<_> = doc
        .descendants()
        .filter(|node| node.has_tag_name("text"))
        .filter_map(|node| {
            let text = node.text()?.trim();
            let (x, y) = match (node.attribute("x"), node.attribute("y")) {
                (Some(x), Some(y)) => (number(x), number(y)),
                _ => {
                    let moved = node.attribute("transform")?.strip_prefix("translate(")?;
                    let (x, y) = moved.split_once(')')?.0.split_once(',')?;
                    (number(x), number(y))
                }
            };
            (!text.is_empty()).then(|| (y, x, text.to_owned()))
        })
        .collect();
    out.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    out
}

/// 인쇄본의 기준선에 놓인 글줄.
fn line(glyphs: &[(f64, f64, String)], baseline: f64) -> Vec<(f64, &str)> {
    glyphs
        .iter()
        .filter(|glyph| (glyph.0 - baseline).abs() <= 2.0)
        .map(|glyph| (glyph.1, glyph.2.as_str()))
        .collect()
}

#[test]
fn issue_11226_spacing_above_counts_against_the_float_band() {
    let core = open("spacing-above-float-band.hwpx", 3);
    let heading = "<가가가가>";
    let read = |glyphs: Vec<(f64, &str)>| glyphs.into_iter().map(|g| g.1).collect::<String>();
    let (front, back) = (glyphs(&core, 2), glyphs(&core, 3));
    assert_eq!(read(line(&back, 125.8)), heading, "3쪽 첫 글줄");
    assert_eq!(line(&back, 168.8).len(), 21, "3쪽 둘째 글줄");
    assert!(
        front.iter().all(|glyph| glyph.2 != "<"),
        "제목이 2쪽 개체 위에 끼지 않는다"
    );
}

#[test]
fn issue_11226_line_shape_sits_on_its_stored_line() {
    let core = open("line-shape-on-stored-line.hwp", 1);
    let svg = core.render_page_svg_native(0).expect("SVG");
    let doc = roxmltree::Document::parse(&svg).expect("XML");
    let bar = doc
        .descendants()
        .find(|node| {
            node.has_tag_name("rect")
                && node
                    .attribute("fill")
                    .is_some_and(|fill| fill.starts_with("url(#grad"))
        })
        .expect("그러데이션 막대");
    let value = |name: &str| bar.attribute(name).unwrap().parse::<f64>().unwrap();
    near(value("y"), 270.0, "막대 위끝");
    near(value("x"), 97.2, "막대 왼쪽");
}

#[test]
fn issue_11226_grouped_textbox_refolds_lines_that_leave_room() {
    let core = open("grouped-textbox-stored-lines.hwp", 1);
    let text = glyphs(&core, 1);
    // 저장 줄은 첫 줄에 한 어절이 더 들어갈 자리를 남긴다. 한/글은 다시 나누어 그 어절을 올린다.
    assert_eq!(line(&text, 192.0).len(), 16, "첫 글줄");
    assert_eq!(line(&text, 235.3).len(), 8, "둘째 글줄");
}

#[test]
fn issue_11226_auto_hyphen_is_drawn_at_the_line_end() {
    let core = open("auto-hyphen-line-end.hwp", 2);
    let text = glyphs(&core, 2);
    for (baseline, x) in [(523.3, 671.5), (640.7, 671.6)] {
        let row = line(&text, baseline);
        let last = row.last().expect("글줄");
        assert_eq!(last.1, "-", "줄 끝 하이픈");
        near(last.0, x, "하이픈 왼쪽");
        near(row[0].0, 148.1, "글머리표 왼쪽");
    }
    // 하이픈 표시가 없는 줄에는 더하지 않는다. 본문 글에도 남지 않는다.
    let ends = text.iter().filter(|g| g.2 == "-" && g.1 > 600.0).count();
    assert_eq!(ends, 2);
    assert!(core.document().sections[0]
        .paragraphs
        .iter()
        .all(|para| !para.text.contains('-')));
}

#[test]
fn issue_11226_empty_bullet_paragraph_draws_its_bullet() {
    let core = open("empty-bullet-at-page-end.hwp", 3);
    let row_of = |page| glyphs(&core, page);
    let last = row_of(2);
    let row = line(&last, 1018.1);
    assert_eq!(row.len(), 1, "2쪽 끝 빈 글머리표 문단");
    assert_eq!(row[0].1, "-");
    near(row[0].0, 110.7, "글머리표 왼쪽");
    // 흡수한 문단은 다음 쪽을 밀지 않는다.
    assert!(row_of(3)
        .iter()
        .all(|glyph| glyph.2 != "-" || glyph.0 > 1000.0));
}
