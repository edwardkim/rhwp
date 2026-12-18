//! 관계형. TAC 글상자 줄·그림 줄·뒤 문단의 위아래 순서, 글상자와 host 줄의 포함, 머리말 괘선 `═`·한컴 선문자 글 표의 전진을 원본 글자모양에서 계산한 값과 대조한다.
//! 주석 갱신: 2026-12-18 19:00 KST(Asia/Seoul). 측정: 2026-12-18, `scripts/visual_sweep.py --silhouette-only --dpi 96`
//! 의 `silhouette_raw_match_percent`, 기준은 한컴 2020 Print PDF(11.0.0.9172), 글꼴은 KoPub·한/글 글꼴 공급.
//! - `samples/issue10506/teacher-eval-survey-p12-13.hwp`(2009 교원능력평가 여론조사 12~13쪽 발췌, 4쪽,
//!   기준 `pdf/issue10506/teacher-eval-survey-p12-13-hancom2020.pdf`, 시험은 1·2쪽):
//!   Native 1쪽 98.23·2쪽 99.78, 전쪽 최저 Native 98.23·WASM 98.26. 수정 전 Native 1쪽 64.92·2쪽 72.91.
//! - `samples/issue10506/teacher-eval-survey-toc-p2.hwp`(같은 원본 2쪽 발췌, 3쪽, 기준
//!   `pdf/issue10506/teacher-eval-survey-toc-p2-hancom2020.pdf`, 시험은 2쪽 머리말 ═): Native 2쪽 99.23,
//!   전쪽 최저 Native 95.68(1쪽 목차 숫자의 한양신명조 TrueType 동반 글꼴 미공급)·WASM 95.71.
//!   수정 전 Native 2쪽 98.25.
//! - `samples/issue10506/teacher-eval-survey-table-p19.hwp`(같은 원본 19쪽 응답자 특성표 발췌, 3쪽, 기준
//!   `pdf/issue10506/teacher-eval-survey-table-p19-hancom2020.pdf`, 시험은 1쪽 선문자 글 표): Native 1쪽 99.95,
//!   전쪽 최저 Native 99.10·WASM 98.60. #10502 반영 devel(eb28dfb61f) Native 1쪽 87.99.
//! - 원본 40쪽: 전쪽 최저 Native 95.69·WASM 95.72, 수정 전 Native 최저 65.93. 98% 미만인 2쪽은 한양신명조
//!   TrueType 동반 글꼴(숫자·채움 점) 미공급, 38쪽은 별건 `/` 간격·원 99 기호(#10507, 수정 전 95.29),
//!   WASM 11·12쪽(97.74·97.73, Native 98.42·98.33)은 WMF 차트 글자 굵기·기울임과 화살표 머리(#10515,
//!   수정 전 WASM 97.02·65.29).
//!
//! 증거: `mydocs/pr/assets/issue_10506/`(native·wasm `*_silhouette.tsv`, 대표 PNG).

use std::path::Path;

use rhwp::{
    renderer::render_tree::{RenderNode, RenderNodeType},
    DocumentCore,
};

fn load(name: &str) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue10506")
        .join(name);
    DocumentCore::from_bytes(&std::fs::read(path).expect("#10506 재현물")).unwrap()
}

fn collect<'a>(
    node: &'a RenderNode,
    pred: &dyn Fn(&RenderNode) -> bool,
    out: &mut Vec<&'a RenderNode>,
) {
    if pred(node) {
        out.push(node);
    }
    for child in &node.children {
        collect(child, pred, out);
    }
}

fn run_text(node: &RenderNode) -> Option<&str> {
    match &node.node_type {
        RenderNodeType::TextRun(run) => Some(run.text.as_str()),
        _ => None,
    }
}

/// 본문 TAC 글상자 → 그림 → `▣ 응답자 특성` 순서와 글상자를 담는 host 줄 높이.
fn assert_textbox_picture_order(core: &DocumentCore, page: u32) {
    let tree = core.build_page_render_tree(page).unwrap();
    let mut boxes = Vec::new();
    collect(
        &tree.root,
        &|n| matches!(n.node_type, RenderNodeType::TextBox),
        &mut boxes,
    );
    let mut images = Vec::new();
    collect(
        &tree.root,
        &|n| matches!(n.node_type, RenderNodeType::Image(_)),
        &mut images,
    );
    let mut marks = Vec::new();
    collect(&tree.root, &|n| run_text(n) == Some("▣"), &mut marks);
    assert_eq!(boxes.len(), 1, "{}쪽 본문 TAC 글상자 하나", page + 1);
    assert_eq!(images.len(), 1, "{}쪽 그림 하나", page + 1);
    let (textbox, image) = (boxes[0], images[0]);
    let mark = marks
        .iter()
        .find(|m| m.bbox.y > textbox.bbox.y)
        .expect("그림 뒤 ▣ 응답자 특성");

    // 글상자는 그릴 때 내용 높이로 커진다. 다음 줄 그림은 그 아래에서 시작한다(수정 전에는
    // 도형 전용 줄이 높이 0으로 접히거나 확장 전 높이로 줄을 잡아 그림이 글상자와 겹쳤다).
    let textbox_bottom = textbox.bbox.y + textbox.bbox.height;
    assert!(
        image.bbox.y >= textbox_bottom,
        "{}쪽 그림 위끝 {:.2} 는 글상자 아래끝 {:.2} 아래다",
        page + 1,
        image.bbox.y,
        textbox_bottom
    );
    let image_bottom = image.bbox.y + image.bbox.height;
    assert!(
        mark.bbox.y >= image_bottom,
        "{}쪽 ▣ 위끝 {:.2} 는 그림 아래끝 {:.2} 아래다",
        page + 1,
        mark.bbox.y,
        image_bottom
    );

    // 글상자를 담는 본문 줄(글상자 위끝을 포함하는 첫 TextLine)의 높이는 글상자 높이 이상이다.
    let mut lines = Vec::new();
    collect(
        &tree.root,
        &|n| matches!(n.node_type, RenderNodeType::TextLine(_)),
        &mut lines,
    );
    let host = lines
        .iter()
        .filter(|l| l.bbox.x <= textbox.bbox.x && l.bbox.width > textbox.bbox.width)
        .find(|l| l.bbox.y <= textbox.bbox.y && textbox.bbox.y < l.bbox.y + l.bbox.height)
        .expect("글상자 host 줄");
    assert!(
        host.bbox.y + host.bbox.height >= textbox_bottom - 0.5,
        "{}쪽 host 줄 아래끝 {:.2} 는 글상자 아래끝 {:.2} 를 담는다",
        page + 1,
        host.bbox.y + host.bbox.height,
        textbox_bottom
    );
}

#[test]
fn tac_textbox_line_keeps_following_picture_below() {
    let core = load("teacher-eval-survey-p12-13.hwp");
    // 한컴 2020 Print 와 같은 4쪽.
    assert_eq!(core.page_count(), 4);
    assert_textbox_picture_order(&core, 0);
    assert_textbox_picture_order(&core, 1);
}

#[test]
fn hanyang_header_box_drawing_advances_one_em() {
    let core = load("teacher-eval-survey-toc-p2.hwp");
    // 한컴 2020 Print 와 같은 3쪽. 머리말은 2·3쪽에 있고 2쪽에서 잰다.
    assert_eq!(core.page_count(), 3);
    let tree = core.build_page_render_tree(1).unwrap();
    let mut header = Vec::new();
    collect(
        &tree.root,
        &|n| matches!(n.node_type, RenderNodeType::Header),
        &mut header,
    );
    let mut glyphs = Vec::new();
    collect(
        header[0],
        &|n| run_text(n).is_some_and(|t| t.contains('═')),
        &mut glyphs,
    );
    let count: usize = glyphs
        .iter()
        .map(|g| run_text(g).unwrap().chars().count())
        .sum();
    assert_eq!(count, 44, "머리말 둘째 문단의 ═ 44자");
    let start = glyphs
        .iter()
        .map(|g| g.bbox.x)
        .fold(f64::INFINITY, f64::min);
    let end = glyphs
        .iter()
        .map(|g| g.bbox.x + g.bbox.width)
        .fold(f64::NEG_INFINITY, f64::max);
    // 원본 글자모양: 한양신명조 10pt(1000HU), 장평 101%, 자간 −3%, 굵게.
    // 한컴 2020 Print 는 같은 이름의 TrueType 동반 글꼴 /W 1000 으로 찍고 HFT 굵기 전진을 더하지 않는다.
    let em = 1000.0 * 96.0 / 7200.0;
    let expected = em * (1.01 - 0.03);
    let advance = (end - start) / 44.0;
    assert!(
        (advance - expected).abs() <= 0.2,
        "═ 평균 전진 {advance:.3}px 는 1em × 장평 + 자간 = {expected:.3}px 이다(수정 전 반각·굵기 전진)"
    );
}

#[test]
fn hancom_pua_line_characters_keep_half_em_advance() {
    // 응답자 특성표는 굴림체 7.2pt(720HU)·장평 100% 의 한컴 선문자(U+A811~A81B)로 그린 글 표다.
    // 그릴 때만 box drawing 으로 바꾸며, 원본 선 glyph의 전진은 0.5em 이다. 한컴 2020·2024
    // Print 모두 61자 윗줄이 x 255–547px(4.8px)다. 표시용 GulimChe ─ 전각(1em)으로 재면 표가 두 배로 넓어진다.
    let core = load("teacher-eval-survey-table-p19.hwp");
    // 한컴 2020 Print 와 같은 3쪽.
    assert_eq!(core.page_count(), 3);
    let svg = core.render_page_svg_native(0).expect("1쪽 SVG");

    // 그린 글리프의 (y, x, 선 글리프 여부)를 모은다. 선 글리프 사이에 다른 글리프가 있으면 이웃이 아니다.
    let mut glyphs: Vec<(f64, f64, bool)> = Vec::new();
    for chunk in svg.split("<text ").skip(1) {
        let Some(close) = chunk.find('>') else {
            continue;
        };
        let head = &chunk[..close];
        let body = &chunk[close + 1..chunk.find("</text").unwrap_or(chunk.len())];
        let mut chars = body.chars();
        let (Some(ch), None) = (chars.next(), chars.next()) else {
            continue;
        };
        let is_line = ('\u{2500}'..='\u{257F}').contains(&ch);
        let origin = if let Some(at) = head.find("translate(") {
            let rest = &head[at + "translate(".len()..];
            let end = rest.find(')').unwrap_or(rest.len());
            let mut parts = rest[..end].split(',').map(|v| v.trim().parse::<f64>().ok());
            parts.next().flatten().zip(parts.next().flatten())
        } else {
            let value = |key: &str| {
                let at = head.find(key)? + key.len();
                head[at..].split('"').next()?.parse::<f64>().ok()
            };
            value(" x=\"").or_else(|| value("x=\"")).zip(value(" y=\""))
        };
        if let Some((x, y)) = origin {
            glyphs.push((y, x, is_line));
        }
    }
    glyphs.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let half_em = 720.0 * 96.0 / 7200.0 / 2.0;
    let mut checked = 0;
    for pair in glyphs.windows(2) {
        let ((y0, x0, line0), (y1, x1, line1)) = (pair[0], pair[1]);
        // 같은 줄에서 바로 이웃한 두 선 글리프의 원점 간격.
        if line0 && line1 && (y0 - y1).abs() < 0.01 && x1 - x0 < half_em * 2.5 {
            assert!(
                (x1 - x0 - half_em).abs() <= 0.05,
                "y {y0:.2} 의 선 글리프 간격 {:.3}px 는 굴림체 7.2pt 의 0.5em {half_em:.3}px 다",
                x1 - x0
            );
            checked += 1;
        }
    }
    assert!(checked >= 100, "이웃한 선 글리프 간격 {checked}개");
}
