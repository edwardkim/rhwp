//! 고정형. 가운뎃점의 전진폭과 주보의 반복 가운뎃점 사이 간격을 em 단위로 검사한다.
//! 주석 갱신 2027-01-01T07:38:15+09:00. 직전 파일 변경 2026-09-14T16:19:07+09:00 (332562eef70ccac6e135b0f65c6252508ccfaef3).
//! 주보 2쪽을 고정 기준 0.384em과 비교한다. 절대 화면 좌표를 기대값으로 쓰지 않는다.
//! 별표 표준 문서의 HY신명조 전각 대조와 주보 2~4쪽의 신명 신신명조 반복점 대조는 각각 다른 검사다.
//! 2027-01-01 측정. 코드 b12004b3cbbeb83d65af6c0225e48e3c6b4c4131.
//! 보정 전 진단용. WASM에 구형 차트 라이브러리가 혼입됐다. 두 수식 회귀 파일의 일곱 대조 입력에는 해당 OOXML 차트가 없다. 실측을 갱신하기 전에는 최종 증거로 사용하지 않는다.
//! 한컴 Print, PDFium 96 dpi, 2px 이웃 raw 실루엣. Native / WASM 순이다.
//! 2809 전 6쪽 최저 98.53%(2쪽) / 98.31%(2쪽). 1쪽 100.00% / 100.00%, 2쪽 98.53% / 98.31%, 3쪽 99.99% / 99.99%, 4쪽 100.00% / 100.00%.
//! 원본과 인쇄본, 측정 근거는 mydocs/pr/assets/open_20261231/measurements21.md에 기록했다.
//!
//! 이전 검사와 측정 기록
//! [#7092] 가운뎃점 `·`(U+00B7)의 전진폭을 글꼴 실제값 대신 0.3em 으로 덮어쓴다.
//!
//! ## 증상
//!
//! 한/글은 글꼴이 지닌 전진폭을 그대로 쓴다. HY신명조처럼 이 글자를 전각으로 지닌
//! 글꼴에서는 점 하나마다 뒤 글자가 0.70em 씩 왼쪽으로 밀리고 줄 끝이 그만큼 짧아진다.
//!
//! ## 근인
//!
//! `text_measurement.rs` 의 `is_b7_notdef_artifact` 가 "메트릭이 전각이면 `.notdef`
//! 상자" 로 보고 0.3em 을 씌웠다. 메트릭 DB 는 **결측 글리프를 0 으로** 적으므로 전각으로
//! 적힌 값은 대개 실제 전진폭이다 — `H2MJSM.TTF`(HY신명조)의 `·` 는 `.notdef`(gid 0)가
//! 아니라 `periodcentered`(gid 20313)이고 advance 가 `1024/1024` 다.
//!
//! ## 푸는 범위 — 정본이 입증한 곳만
//!
//! 표를 믿는 경우는 **TTF 로 선언되고 대체 규칙이 이름을 바꾸지 않은 글꼴**뿐이다.
//!
//! - 재현체(`hwp2024Convert` engine 2020): `·` 31회가 전부 `HY신명조`(TTF)이고 정본
//!   전진폭 **0.999em**. 종전 rhwp 0.299em.
//! - `samples/issues/2809/jubo_20260104.hwp`의 반복 가운뎃점은 글자 모양 5의
//!   한글·영문 슬롯이 신명 신신명조(유형 2)다. `pdf/issue-2809-jubo_20260104-2020.pdf`
//!   2~4쪽의 T8은 한 글자당 0.384em이다. 2쪽의 첫 26점은 150.6px 칸 안에 들어간다.
//!   `pdf/issue11175/hft-sinsinmyeongjo-probe-2020.pdf`의 독립 탐침도 동일하다.
//!
//! 대체 안 된 HFT 가 전각이라는 정본은 아직 없어 그 경우는 종전대로 좁힌다.
//! mydocs/pr/archives/pr_7111_review.md의 기존 pixel_match와 이번 주보의 raw 실루엣을 구분한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::paint::RenderProfile;
use rhwp::DocumentCore;

const FIXTURE: &[u8] = include_bytes!("../fixtures/issue_7092/soil-quarry-permit-standard.hwp");
const JUBO: &str = "samples/issues/2809/jubo_20260104.hwp";

/// layer SVG 는 글자마다 `<text>` 하나를 낸다. `·` 는 합성 `<circle>` 로 그려지고
/// 위치용 `<text fill-opacity="0">` 이 따라오므로, 그 `x`/`y`/`font-size` 를 읽는다.
#[derive(Debug, Clone)]
struct Glyph {
    x: f64,
    y: f64,
    size: f64,
    text: String,
}

fn attr(tag: &str, key: &str) -> Option<f64> {
    let at = tag.find(&format!(" {key}=\""))? + key.len() + 3;
    let rest = &tag[at..];
    let end = rest.find('"')?;
    rest[..end].parse().ok()
}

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
        let text = &body[..close];
        if let (Some(x), Some(y), Some(size)) =
            (attr(tag, "x"), attr(tag, "y"), attr(tag, "font-size"))
        {
            if text.chars().count() == 1 && !text.trim().is_empty() {
                out.push(Glyph {
                    x,
                    y,
                    size,
                    text: text.to_string(),
                });
            }
        }
        rest = &body[close..];
    }
    out
}

/// 같은 줄에서 `·` 다음 글자까지의 전진폭을 em 단위로 모은다.
fn dot_advances_em(svg: &str) -> Vec<f64> {
    let mut g = glyphs(svg);
    g.sort_by(|a, b| {
        (a.y * 10.0)
            .round()
            .total_cmp(&(b.y * 10.0).round())
            .then(a.x.total_cmp(&b.x))
    });
    g.windows(2)
        .filter(|w| w[0].text == "\u{00B7}" && (w[0].y - w[1].y).abs() < 0.5 && w[0].size > 0.0)
        .map(|w| (w[1].x - w[0].x) / w[0].size)
        .filter(|adv| *adv > 0.0)
        .collect()
}

/// 같은 줄에서 `·` → `·` 간격(점선 리더의 피치)만 em 단위로 모은다.
///
/// 리더의 마지막 점 다음 글자는 배분 정렬로 옆 칸까지 떨어져 있어 전진폭이 아니다.
fn dot_pitches_em(svg: &str) -> Vec<f64> {
    let mut g = glyphs(svg);
    g.sort_by(|a, b| {
        (a.y * 10.0)
            .round()
            .total_cmp(&(b.y * 10.0).round())
            .then(a.x.total_cmp(&b.x))
    });
    g.windows(2)
        .filter(|w| {
            w[0].text == "\u{00B7}"
                && w[1].text == "\u{00B7}"
                && (w[0].y - w[1].y).abs() < 0.5
                && w[0].size > 0.0
        })
        .map(|w| (w[1].x - w[0].x) / w[0].size)
        .filter(|adv| *adv > 0.0)
        .collect()
}

fn page_svg(core: &DocumentCore, page: u32) -> String {
    core.render_page_svg_layer_with_profile_native(page, RenderProfile::Print)
        .expect("SVG")
}

fn open_sample(path: &str) -> DocumentCore {
    let full = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path);
    DocumentCore::from_bytes(&std::fs::read(full).expect("read sample")).expect("open sample")
}

#[test]
fn middle_dot_keeps_the_font_declared_full_width_advance() {
    let core = DocumentCore::from_bytes(FIXTURE).expect("별표 문서를 열지 못했다");
    let advances = dot_advances_em(&page_svg(&core, 0));
    assert!(
        advances.len() >= 10,
        "1쪽에서 `·` 가 10회 이상 나와야 한다 — 재현체가 바뀌었다 ({}회)",
        advances.len()
    );
    for adv in &advances {
        assert!(
            (adv - 1.0).abs() < 0.05,
            "HY신명조의 `·` 전진폭은 글꼴 선언값 1.000em 이어야 한다 (정본 0.999em) — \
             {adv:.3}em. 0.3em 이면 `.notdef` 덮어쓰기가 되살아난 것이다. 전체: {advances:?}"
        );
    }
}

#[test]
fn substituted_font_middle_dot_keeps_the_narrow_advance() {
    // 표시 글꼴이 달라져도 원 프로그램에서 확인한 26점의 폭을 유지한다.
    let core = open_sample(JUBO);
    let advances = dot_pitches_em(&page_svg(&core, 1));
    assert!(
        advances.len() >= 20,
        "2쪽 점선 리더의 `·`→`·` 간격이 20회 이상 나와야 한다 ({}회)",
        advances.len()
    );
    let wide = advances.iter().filter(|adv| **adv > 0.6).count();
    assert_eq!(
        wide, 0,
        "대체된 글꼴의 `·` 는 빌려 온 표의 전각을 쓰면 안 된다 — 0.6em 초과 {wide}회: {advances:?}"
    );
    // 첫 칸에서 원점 간격은 5.65px, 11pt 기준 약 0.384em이다.
    // 반복점 중앙값으로 글자당 반올림과 칸 사이의 간격을 분리한다.
    let mut measured = advances;
    measured.sort_by(f64::total_cmp);
    let pitch = measured[measured.len() / 2];
    assert!(
        (pitch - 0.384).abs() < 0.02,
        "주보 2쪽 가운뎃점 {pitch:.4}em"
    );
}
