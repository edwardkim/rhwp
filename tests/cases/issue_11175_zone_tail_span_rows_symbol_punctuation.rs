//! 관계형(줄의 쪽 소속, 칸 내용과 행 경계, 문장부호의 글꼴 슬롯, 한글 한 자에 대한 글자 폭의 비) — 주파수 분배표(#11175).
//! 주석 갱신: 2026-12-30 17:15 KST
//!
//! 측정일 2026-12-30, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`,
//! 판정값 `silhouette_raw_match_percent`. 기준은 MCP 한컴 2020 11.0.0.9172 Print 다.
//! 수정 전은 devel 4eecc36cee 의 Native 다. 쪽수는 한컴과 같은 290쪽이다.
//!
//! - `samples/issue11175/frequency_allocation_table.hwpx`(290쪽, 공개 문서)
//!   ↔ `pdf/issue11175/frequency_allocation_table-2020.pdf`:
//!   8, 158~163, 274, 276, 278쪽 수정 전 84.54 96.62 33.61 48.32 17.76 6.93 19.03 97.97 97.42 97.54,
//!   수정 후 Native 99.01 98.40 99.95 99.99 99.96 99.94 99.93 99.94 100.00 100.00,
//!   fresh WASM 99.00 98.49 100.00 100.00 99.99 100.00 99.99 100.00 100.00 100.00.
//!   전쪽 최저는 Native 98.10, fresh WASM 98.20
//! - `samples/issue11175/punctuation_after_symbol.hwpx`(1쪽, 언어 슬롯마다 다른 글꼴을 둔 합성 입력)
//!   ↔ `pdf/issue11175/punctuation_after_symbol-{2020,2024}.pdf`: 문장부호의 글꼴 이름만 대조한다.
//! - `samples/issue11175/hft-{sinmyeongjo,sinsinmyeongjo,semyeongjo,sinmyeongjo-bold,sinmyeongjo-font-space}-probe.hwpx`
//!   (4쪽, 글자마다 `가?가` 한 줄을 적은 합성 입력) ↔ `pdf/issue11175/hft-*-probe-2020.pdf`: Type3 `/Widths` 와
//!   글자 원점 간격만 대조한다.
//!
//! 증거: `mydocs/pr/assets/issue_11175/{devel,native,wasm}/*_silhouette.tsv`
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

fn open(name: &str) -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue11175")
        .join(name);
    DocumentCore::from_bytes(&std::fs::read(path).expect("원본 읽기")).expect("문서 열기")
}

fn text_of(node: &RenderNode, out: &mut String) {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        out.extend(run.text.chars().filter(|c| !c.is_whitespace()));
    }
    for child in &node.children {
        text_of(child, out);
    }
}

/// 본문 글줄 `(문단, 아래 끝, 글)`.
fn body_lines(node: &RenderNode, out: &mut Vec<(usize, f64, String)>) {
    if let RenderNodeType::TextLine(line) = &node.node_type {
        let mut text = String::new();
        text_of(node, &mut text);
        if let Some(para) = line.para_index {
            out.push((para, node.bbox.y + node.bbox.height, text));
        }
        return;
    }
    for child in &node.children {
        body_lines(child, out);
    }
}

/// 쪽 중간에서 시작한 단 구역의 줄도 남은 본문을 넘으면 다음 쪽 첫 줄이 된다.
#[test]
fn a_zone_tail_line_past_the_body_opens_the_next_page() {
    let core = open("frequency_allocation_table.hwpx");
    assert_eq!(core.page_count(), 290);
    let body_of = |page: u32| {
        let tree = core.build_page_render_tree(page - 1).expect("렌더 트리");
        let body = tree
            .root
            .children
            .iter()
            .find(|node| matches!(node.node_type, RenderNodeType::Body { .. }))
            .expect("본문");
        let mut lines = Vec::new();
        body_lines(body, &mut lines);
        lines.retain(|(_, _, text)| !text.is_empty());
        (body.bbox.y + body.bbox.height, lines)
    };
    let (bottom, lines) = body_of(158);
    for (para, end, text) in &lines {
        assert!(*end <= bottom + 0.5, "문단 {para}: {end} / {bottom} {text}");
    }
    let (split_para, _, last) = lines.last().expect("158쪽 끝 줄");
    assert!(last.starts_with("및이동업무무선국의"), "{last}");
    let (_, lines) = body_of(159);
    let (para, _, first) = &lines[0];
    assert_eq!(para, split_para);
    assert!(first.starts_with("제4.10호는적용하지않는다."), "{first}");
}

type CellBox = (u16, u16, u16, f64, f64, f64);

/// 칸 `(행, 열, 걸침, 위, 아래, 마지막 글줄 아래 끝)`.
fn cells(node: &RenderNode, out: &mut Vec<CellBox>) {
    if let RenderNodeType::TableCell(cell) = &node.node_type {
        let mut lines = Vec::new();
        body_lines(node, &mut lines);
        let end = lines.iter().map(|line| line.1).fold(node.bbox.y, f64::max);
        out.push((
            cell.row,
            cell.col,
            cell.row_span,
            node.bbox.y,
            node.bbox.y + node.bbox.height,
            end,
        ));
        return;
    }
    for child in &node.children {
        cells(child, out);
    }
}

/// 겹친 병합 칸의 내용은 행 높이에 한 번만 든다. 선언보다 긴 칸들이 함께 끝나는 14행의 경계는
/// 가장 긴 칸의 내용 바로 아래다.
#[test]
fn overlapping_spans_close_at_the_longest_content() {
    const PADDING: f64 = 141.0 / 75.0;
    let core = open("frequency_allocation_table.hwpx");
    let tree = core.build_page_render_tree(7).expect("8쪽");
    let mut boxes = Vec::new();
    cells(&tree.root, &mut boxes);
    let slack = boxes
        .iter()
        .filter(|cell| cell.0 >= 3 && cell.0 + cell.2 == 15)
        .map(|cell| cell.4 - cell.5 - PADDING)
        .fold(f64::MAX, f64::min);
    assert!(slack.abs() < 0.5, "14행 아래에 남은 빈 높이 {slack}");
}

fn runs<'a>(node: &'a RenderNode, out: &mut Vec<(&'a str, &'a str)>) {
    if let RenderNodeType::TextRun(run) = &node.node_type {
        out.push((run.text.as_str(), run.style.font_family.as_str()));
    }
    for child in &node.children {
        runs(child, out);
    }
}

/// 기호·한자·일본어 뒤 ASCII 문장부호는 영문 슬롯으로, 기호와 뒤 한글은 제 슬롯으로 그린다.
#[test]
fn punctuation_after_a_symbol_uses_the_latin_slot() {
    let core = open("punctuation_after_symbol.hwpx");
    let tree = core.build_page_render_tree(0).expect("1쪽");
    let mut found = Vec::new();
    runs(&tree.root, &mut found);
    let mut checked = 0;
    for (text, family) in found {
        for ch in text.chars().filter(|ch| !ch.is_whitespace()) {
            let expected = match ch {
                ',' | ')' | '(' | '.' | '/' | ':' | '~' | '+' => {
                    checked += 1;
                    "Arial"
                }
                '㎒' | '□' | '→' | '①' | '※' => "궁서",
                '가' => "맑은 고딕",
                _ => continue,
            };
            assert!(family.starts_with(expected), "{ch}: {family}");
        }
    }
    assert_eq!(checked, 8 * 12, "문단마다 문맥 12개");
}

/// 한글과 영문에 같은 글꼴(바탕체)을, 기호에 다른 글꼴(바탕)을 둔 원본 276쪽에서 `㎒` 뒤
/// 문장부호는 영문 슬롯의 바탕체로 그린다. 한컴 인쇄본도 `㎒` 만 바탕이다.
#[test]
fn punctuation_after_a_unit_symbol_keeps_the_latin_face() {
    fn chars(node: &RenderNode, out: &mut Vec<(char, String)>) {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            let face = run.style.font_family.split(',').next().unwrap_or("");
            out.extend(run.text.chars().map(|ch| (ch, face.to_string())));
        }
        for child in &node.children {
            chars(child, out);
        }
    }
    let core = open("frequency_allocation_table.hwpx");
    let tree = core.build_page_render_tree(275).expect("276쪽");
    let mut found = Vec::new();
    chars(&tree.root, &mut found);
    let mut checked = 0;
    for pair in found.windows(2) {
        if pair[0].0 == '㎒' && matches!(pair[1].0, ',' | ')') {
            assert_eq!(pair[0].1, "바탕");
            assert_eq!(pair[1].1, "바탕체", "㎒{}", pair[1].0);
            checked += 1;
        }
    }
    assert_eq!(checked, 36, "276쪽의 `㎒,` 33개와 `㎒)` 3개");
}

/// 문서에서 `가?가` 줄의 두 「가」 사이에 든 글자 전진(em). 줄 머리 `0021 ` 의 전진은 `\0` 에 담는다.
fn advances(core: &DocumentCore) -> std::collections::BTreeMap<char, f64> {
    const EM: f64 = 1000.0 / 75.0;
    let mut found = std::collections::BTreeMap::new();
    for page in 0..core.page_count() {
        let raw = core.get_page_text_layout_native(page).expect("글자 배치");
        let layout: serde_json::Value = serde_json::from_str(&raw).expect("글자 배치 JSON");
        let mut rows = std::collections::BTreeMap::<i64, Vec<(char, f64)>>::new();
        for run in layout["runs"].as_array().into_iter().flatten() {
            let (x, y) = (run["x"].as_f64().unwrap(), run["y"].as_f64().unwrap());
            let offsets = run["charX"].as_array().cloned().unwrap_or_default();
            for (ch, dx) in run["text"].as_str().unwrap().chars().zip(offsets) {
                rows.entry(y.round() as i64)
                    .or_default()
                    .push((ch, x + dx.as_f64().unwrap()));
            }
        }
        for mut row in rows.into_values() {
            row.sort_by(|a, b| a.1.total_cmp(&b.1));
            for window in row.windows(3) {
                if window[0].0 == '가' && window[2].0 == '가' {
                    found.insert(window[1].0, (window[2].1 - window[0].1) / EM - 1.0);
                    if window[1].0 == '!' {
                        found.insert('\0', (window[0].1 - row[0].1) / EM);
                    }
                }
            }
        }
    }
    found
}

/// HFT 신명 명조 계열의 영문·숫자·문장부호는 표시 대체 글꼴이 아니라 원 프로그램의 폭으로 전진한다.
#[test]
fn sinmyeong_hft_faces_advance_by_their_own_widths() {
    // 인쇄본 Type3 /Widths(em): 붙임표, 숫자, A, m, 가운뎃점, 여는 큰따옴표.
    for (name, widths) in [
        ("sinmyeongjo", [0.5, 0.64, 0.778, 0.947, 0.384, 0.3]),
        ("sinsinmyeongjo", [0.5, 0.6, 0.803, 0.933, 0.384, 0.3]),
        ("semyeongjo", [0.5, 0.62, 0.787, 0.845, 0.384, 0.3]),
    ] {
        let found = advances(&open(&format!("hft-{name}-probe.hwpx")));
        for (ch, want) in "-0Am·“".chars().zip(widths) {
            let got = found[&ch];
            assert!((got - want).abs() < 0.02, "{name} {ch}: {got} / {want}");
        }
    }
    // 굵게는 `/Widths` 가 같고, 인쇄본의 글자 원점만 글자마다 0.05em 더 전진한다.
    let bold = advances(&open("hft-sinmyeongjo-bold-probe.hwpx"));
    for (ch, want) in [('-', 0.5), ('0', 0.64)] {
        let got = bold[&ch];
        assert!((got - want - 0.1).abs() < 0.03, "굵게 {ch}: {got} / {want}");
    }
    // 줄 머리의 숫자 넷과 빈칸. 「글꼴에 어울리는 빈칸」을 켜면 빈칸만 0.5em 에서 0.4em 이 된다.
    for (name, space) in [("probe", 0.5), ("font-space-probe", 0.4)] {
        let got = advances(&open(&format!("hft-sinmyeongjo-{name}.hwpx")))[&'\0'];
        assert!((got - 0.64 * 4.0 - space).abs() < 0.02, "{name}: {got}");
    }
}
