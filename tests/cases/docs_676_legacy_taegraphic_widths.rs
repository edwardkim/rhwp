//! 관계형·고정형. 문서 #676의 HFT 「신명 태그래픽」·「한양그래픽」 글자 전진폭이 한글 2020 인쇄본의 Type3 `/Widths` 비율인지 검사한다. 굵게는 글자마다 0.05em 더 전진한다.
//! 주석 갱신 2026-12-31T23:44:30+09:00. 직전 파일 커밋 2026-12-30T21:33:04+09:00 (cd72285f8393f0dcfb98b08e58f6258d8bda22b7).
//! 관계형은 글자 크기에 대한 전진 비율이고, 고정형은 전체 쪽수와 인쇄본에서 잰 표지 부제·날짜와 장 제목의 글자 간격(±2px)이다.
//! 탐침: 일곱 언어 슬롯을 모두 한 HFT 글꼴로 둔 합성 입력(`samples/docs676/README.md`). 저장 줄이 없고 시각 측정 대상이 아니다.
//! 독립 기대값: `pdf/docs676/hft-*-probe-2020.pdf`(한컴오피스 2020 11.0.0.9172 Print)의 Type3 `/Widths`·ToUnicode.
//! 측정 2026-12-30, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! #676 road-dust-feasibility-task-order.hwp: 전체 6쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 1쪽 99.67 / 99.68, 2쪽 99.90 / 99.90.
//!   전쪽 최저: Native 99.67(1쪽), fresh WASM 99.68(1쪽).
//! 증거: mydocs/pr/assets/issue_676_taegraphic/
#![cfg(not(target_arch = "wasm32"))]

use rhwp::paint::RenderProfile;
use rhwp::DocumentCore;

struct Glyph {
    x: f64,
    y: f64,
    size: f64,
    text: String,
}

fn attr<'a>(tag: &'a str, key: &str) -> Option<&'a str> {
    let at = tag.find(&format!(" {key}=\""))? + key.len() + 3;
    let rest = &tag[at..];
    Some(&rest[..rest.find('"')?])
}

/// `x`/`y` 속성 또는 `translate(x,y)` 로 놓인 한 글자 `<text>`.
fn glyphs(svg: &str) -> Vec<Glyph> {
    let mut out = Vec::new();
    let mut rest = svg;
    while let Some(at) = rest.find("<text") {
        rest = &rest[at..];
        let Some(gt) = rest.find('>') else { break };
        let tag = &rest[..=gt];
        let body = &rest[gt + 1..];
        let Some(close) = body.find("</text>") else {
            break;
        };
        let text = body[..close]
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&amp;", "&")
            .replace("&quot;", "\"")
            .replace("&apos;", "'")
            .replace("&#183;", "\u{00B7}");
        let position = match (attr(tag, "x"), attr(tag, "y")) {
            (Some(x), Some(y)) => x.parse().ok().zip(y.parse().ok()),
            _ => attr(tag, "transform").and_then(|t| {
                let inner = t.strip_prefix("translate(")?;
                let inner = &inner[..inner.find(')')?];
                let (x, y) = inner.split_once(',')?;
                x.trim().parse().ok().zip(y.trim().parse().ok())
            }),
        };
        if let (Some((x, y)), Some(size)) = (
            position,
            attr(tag, "font-size").and_then(|v| v.parse::<f64>().ok()),
        ) {
            if text.chars().count() == 1 {
                out.push(Glyph { x, y, size, text });
            }
        }
        rest = &body[close..];
    }
    out
}

/// 탐침 문단 `가<글자>가` 에서 시험 글자의 전진폭(px)과 글자 크기를 모은다.
fn advances(path: &str) -> Vec<(char, f64, f64)> {
    let full = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    let core =
        DocumentCore::from_bytes(&std::fs::read(&full).expect("탐침 입력")).expect("탐침 열기");
    let mut out = Vec::new();
    for page in 0..core.page_count() {
        let svg = core
            .render_page_svg_layer_with_profile_native(page, RenderProfile::Print)
            .expect("SVG");
        let mut lines: Vec<Vec<Glyph>> = Vec::new();
        for glyph in glyphs(&svg) {
            match lines
                .iter_mut()
                .find(|line| (line[0].y - glyph.y).abs() < 0.5)
            {
                Some(line) => line.push(glyph),
                None => lines.push(vec![glyph]),
            }
        }
        for mut line in lines {
            line.sort_by(|a, b| a.x.total_cmp(&b.x));
            let ga: Vec<usize> = (0..line.len()).filter(|&i| line[i].text == "가").collect();
            if let [first, last] = ga[..] {
                if last == first + 2 {
                    let target = &line[first + 1];
                    let ch = target.text.chars().next().unwrap();
                    out.push((ch, line[last].x - target.x, target.size));
                }
            }
        }
    }
    out
}

/// 탐침의 시험 글자 전진이 글자 크기 × (폭/1000 + 굵기 전진 em) 인지 검사한다.
fn check(path: &str, bold_em: f64, expected: &[(char, u16)]) {
    let measured = advances(path);
    for &(ch, width) in expected {
        let hits: Vec<_> = measured.iter().filter(|(c, _, _)| *c == ch).collect();
        assert!(!hits.is_empty(), "{path}: {ch:?} 탐침 줄이 없다");
        for (_, advance, size) in hits {
            let want = size * (f64::from(width) / 1000.0 + bold_em);
            assert!(
                (advance - want).abs() <= 0.05,
                "{path}: {ch:?} 전진 {advance:.3}px, 기대 {want:.3}px(Type3 {width}/1000 + {bold_em}em)"
            );
        }
    }
}

const TAEGRAPHIC: &[(char, u16)] = &[
    ('0', 650),
    ('2', 676),
    ('.', 400),
    ('(', 500),
    ('%', 1000),
    ('A', 809),
    ('W', 1020),
    ('i', 274),
    ('m', 890),
    ('~', 1000),
    ('‘', 185),
    ('“', 400),
];

const HANYANG_GRAPHIC: &[(char, u16)] = &[
    ('0', 500),
    ('.', 236),
    ('(', 375),
    ('-', 562),
    ('%', 867),
    ('A', 633),
    ('W', 891),
    ('i', 265),
    ('m', 811),
    ('~', 500),
    ('‘', 250),
    ('“', 447),
];

#[test]
fn docs_676_hanyang_graphic_uses_its_own_latin_widths() {
    let name = "samples/docs676/hft-hanyang-graphic-probe.hwpx";
    check(name, 0.0, HANYANG_GRAPHIC);
}

#[test]
fn docs_676_bold_hanyang_graphic_adds_bold_tracking() {
    let name = "samples/docs676/hft-hanyang-graphic-bold-probe.hwpx";
    check(name, 0.05, HANYANG_GRAPHIC);
}

#[test]
fn docs_676_taegraphic_uses_its_own_latin_widths() {
    let name = "samples/docs676/hft-sinmyeong-taegraphic-probe.hwpx";
    check(name, 0.0, TAEGRAPHIC);
}

#[test]
fn docs_676_bold_taegraphic_adds_bold_tracking() {
    let name = "samples/docs676/hft-sinmyeong-taegraphic-bold-probe.hwpx";
    check(name, 0.05, TAEGRAPHIC);
}

/// `text` 의 글자가 빈칸을 빼고 한 줄에 이어지는 첫 자리의 글자 원점 x.
fn at(core: &DocumentCore, page: u32, text: &str) -> Vec<f64> {
    let svg = core
        .render_page_svg_layer_with_profile_native(page, RenderProfile::Print)
        .expect("SVG");
    let all: Vec<Glyph> = glyphs(&svg)
        .into_iter()
        .filter(|glyph| !glyph.text.trim().is_empty())
        .collect();
    let want: Vec<String> = text.chars().map(String::from).collect();
    for seed in &all {
        let mut row: Vec<&Glyph> = all.iter().filter(|g| (g.y - seed.y).abs() < 0.5).collect();
        row.sort_by(|a, b| a.x.total_cmp(&b.x));
        if let Some(found) = row
            .windows(want.len())
            .find(|window| window.iter().zip(&want).all(|(g, t)| g.text == *t))
        {
            return found.iter().map(|glyph| glyph.x).collect();
        }
    }
    panic!("{}쪽 {text} 없음", page + 1)
}

/// 굵은 한양그래픽 부제, 표지 날짜와 굵은 장 제목. 기대 간격은 인쇄본 글자 원점의 차이다.
#[test]
fn docs_676_cover_date_and_bold_headings_follow_the_print() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/docs676/road-dust-feasibility-task-order.hwp");
    let core = DocumentCore::from_bytes(&std::fs::read(path).expect("입력")).expect("열기");
    assert_eq!(core.page_count(), 6);
    for (page, text, print) in [
        (0, "도로재비산먼지저감시범사업타당성조사연구", 594.9 - 177.8),
        (0, "2008.5", 435.4 - 323.2),
        (1, "1.사업개요", 179.7 - 75.5),
        (1, "2.연구목적및과업범위", 316.1 - 75.5),
    ] {
        let x = at(&core, page, text);
        let width = x[x.len() - 1] - x[0];
        assert!(
            (width - print).abs() <= 2.0,
            "{text}: {width:.1}px, 인쇄본 {print:.1}px"
        );
    }
}

/// 한글 2020 인쇄 3·4쪽에서 시험 기호와 그 뒤 '가'의 원점 차이를 비교한다.
/// U+302A..302F는 같은 위치, U+303F·U+2015는 전각이다.
#[test]
fn docs_676_graphic_symbol_positions() {
    for family in ["hanyang-graphic", "sinmyeong-taegraphic"] {
        let path = format!("samples/docs676/hft-{family}-probe.hwpx");
        let measured = advances(&path);
        for (symbol, em) in [('\u{302a}', 0.0), ('\u{303f}', 1.0), ('―', 1.0)] {
            let &(_, advance, size) = measured
                .iter()
                .find(|(c, _, _)| *c == symbol)
                .unwrap_or_else(|| panic!("{family} {symbol:?} 누락"));
            assert!(
                (advance - em * size).abs() <= 0.5,
                "{family} {symbol:?} {advance}"
            );
        }
    }
}

/// 한컴 2020 인쇄본에서 한컴바탕으로 보완한 6개 결합 기호는 뒤 음절과 원점이 같다.
#[test]
fn declared_graphic_fallback_keeps_tone_marks_on_base() {
    use rhwp::renderer::font_environment::FontEnvironment;
    use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

    fn collect(node: &RenderNode, runs: &mut Vec<(String, f64)>) {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            runs.push((run.text.to_string(), node.bbox.x));
        }
        for child in &node.children {
            collect(child, runs);
        }
    }

    let bytes = include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/samples/docs676/hft-hanyang-graphic-probe.hwpx"
    ));
    let mut core = DocumentCore::from_bytes(bytes).unwrap();
    let env = FontEnvironment::from_json(
        r#"{
            "id": "graphic-marks",
            "preserveSourceMetrics": true,
            "substitutions": {"굴림": "Gulim"},
            "trueTypeFaces": ["Gulim", "Haansoft Batang"],
            "glyphFallbacks": {
                "한양그래픽": ["Haansoft Batang"],
                "HY Graphic": ["Haansoft Batang"],
                "굴림": ["Haansoft Batang"],
                "Gulim": ["Haansoft Batang"]
            }
        }"#,
    )
    .unwrap();
    core.set_font_environment(Some(env)).unwrap();
    let mut runs = Vec::new();
    for page in 0..core.page_count() {
        collect(&core.build_page_render_tree(page).unwrap().root, &mut runs);
    }
    for mark in '\u{302a}'..='\u{302f}' {
        let symbol = mark.to_string();
        let pair = runs
            .windows(2)
            .find(|pair| pair[0].0 == symbol && pair[1].0 == "가")
            .unwrap_or_else(|| panic!("{mark:?} 다음 음절 누락"));
        let delta = pair[1].1 - pair[0].1;
        assert!(delta.abs() < 0.5, "{mark:?} 뒤 음절이 {delta}px 밀림");
    }
}

/// 문서 #557 한컴 2020 인쇄본의 3·4쪽에서 기호와 뒤 음절의 가로 원점을 비교한다.
/// SVG에서 방점이 표시용 글자로 치환되기 전의 원문자와 배치 좌표를 확인한다.
#[test]
fn docs_557_taegothic_symbol_positions() {
    use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

    fn collect(node: &RenderNode, runs: &mut Vec<(String, f64, f64)>) {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            runs.push((run.text.to_string(), node.bbox.x, node.bbox.width));
        }
        for child in &node.children {
            collect(child, runs);
        }
    }

    for (family, space) in [("sinmyeong_taegothic", 0.5), ("sharp_taegothic", 1.0)] {
        let path = format!("samples/docs557/hft-{family}-probe.hwpx");
        let core = DocumentCore::from_bytes(&std::fs::read(path).unwrap()).unwrap();
        assert_eq!(core.page_count(), 4);
        let mut runs = Vec::new();
        for page in [2, 3] {
            collect(&core.build_page_render_tree(page).unwrap().root, &mut runs);
        }
        for (symbol, em) in ('\u{302a}'..='\u{302f}').map(|ch| (ch, 0.0)).chain([
            ('\u{3000}', space),
            ('\u{303f}', 1.0),
            ('―', 1.0),
        ]) {
            let target = symbol.to_string();
            let pair = runs
                .windows(2)
                .find(|pair| pair[0].0 == target && pair[1].0 == "가")
                .unwrap_or_else(|| panic!("{family} {symbol:?} 뒤 음절 누락"));
            let advance = pair[1].1 - pair[0].1;
            let em_width = pair[1].2;
            assert!(em_width > 0.0);
            assert!(
                (advance - em * em_width).abs() <= 0.5,
                "{family} {symbol:?} {advance}"
            );
        }
    }
}
