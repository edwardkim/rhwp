//! 관계형 — 탭이 든 양쪽·나눔 정렬 줄은 남는 폭을 마지막 탭 뒤 구간에만 나눈다(#10926).
//! 주석 갱신: 2026-12-27 16:15 KST
//!
//! 측정일 2026-12-27, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`,
//! 판정값 `silhouette_raw_match_percent`. 기준은 모두 MCP 한컴 2020 11.0.0.9172 Print 다.
//!
//! - `samples/issue10926/recruitment_plan_review.hwpx`(서울시 정보소통광장 공개 결재문서
//!   36348919, 한컴 2020 저장, 9쪽) ↔ `pdf/issue10926/recruitment_plan_review-2020.pdf`(9쪽)
//!   - 수정 전 Native(devel 5b180ce8d7): 8쪽 96.52, 9쪽 59.96(전쪽 최저 59.96).
//!   - 수정 후 Native: 8쪽 100.00, 9쪽 100.00, 9/9쪽(전쪽 최저 99.43).
//!   - 수정 후 fresh WASM: 8쪽 99.93, 9쪽 100.00, 9/9쪽(전쪽 최저 99.43).
//! - `samples/issue10926/justified_tab_words.hwpx`, `justified_tab_edges.hwpx`(위 문서의 글자·
//!   문단 모양으로 만든 저장 줄 없는 변형 문단, 각 1쪽) ↔ 같은 이름의 `-2020.pdf`(각 1쪽)
//!   - 수정 후 Native 100.00·100.00, fresh WASM 100.00·100.00.
//! - 증거: `mydocs/pr/assets/issue_10926/` 의 Native·fresh WASM TSV 와 PNG.
//!
//! 한컴 Print 의 낱말 좌표에서 탭 앞 낱말 간격은 탭이 없는 줄의 자연 간격과 같고, 줄 끝을
//! 맞추는 폭은 마지막 탭 뒤 공백이 모두 받는다. 탭 뒤에 공백이 없으면 양쪽 정렬은 글자 사이를
//! 벌리고 나눔 정렬은 벌리지 않는다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;

/// 한 글자의 줄 안 시작·끝 위치.
struct Glyph {
    ch: char,
    left: f64,
    right: f64,
}

fn open(name: &str) -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue10926")
        .join(name);
    DocumentCore::from_bytes(&std::fs::read(&path).expect("원본 읽기")).expect("문서 열기")
}

/// 해당 쪽에서 문단의 첫 글줄을 문자 순서대로 읽고 글자 크기와 함께 돌려준다.
fn first_line(doc: &DocumentCore, page: u32, para: u64) -> (Vec<Glyph>, f64) {
    let layout: serde_json::Value =
        serde_json::from_str(&doc.get_page_text_layout_native(page).expect("글자 배치"))
            .expect("글자 배치 JSON");
    let runs: Vec<&serde_json::Value> = layout["runs"]
        .as_array()
        .expect("runs")
        .iter()
        .filter(|run| run["paraIdx"] == para && run["parentParaIdx"].is_null())
        .collect();
    let first = runs.first().expect("문단의 글줄");
    let (top, size) = (
        first["y"].as_f64().unwrap(),
        first["fontSize"].as_f64().unwrap(),
    );
    let mut glyphs = Vec::new();
    for run in runs
        .iter()
        .filter(|run| (run["y"].as_f64().unwrap() - top).abs() < size / 2.0)
    {
        let x = run["x"].as_f64().unwrap();
        let edges: Vec<f64> = run["charX"]
            .as_array()
            .unwrap()
            .iter()
            .map(|value| x + value.as_f64().unwrap())
            .collect();
        for (index, ch) in run["text"].as_str().unwrap().chars().enumerate() {
            glyphs.push(Glyph {
                ch,
                left: edges[index],
                right: edges[index + 1],
            });
        }
    }
    (glyphs, size)
}

/// 마지막 탭의 위치로 줄을 앞·뒤로 나눈다. 뒤 구간은 줄 끝 공백을 뺀다.
fn around_last_tab(line: &[Glyph]) -> (&[Glyph], &[Glyph]) {
    let tab = line
        .iter()
        .rposition(|glyph| glyph.ch == '\t')
        .expect("탭이 든 줄");
    let end = line
        .iter()
        .rposition(|glyph| !glyph.ch.is_whitespace())
        .expect("보이는 글자");
    (&line[..tab], &line[tab + 1..=end])
}

fn spaces(part: &[Glyph]) -> Vec<f64> {
    part.iter()
        .filter(|glyph| glyph.ch == ' ')
        .map(|glyph| glyph.right - glyph.left)
        .collect()
}

/// 탭 앞 공백은 모두 같은 자연 전진(반 글자 미만)이다.
fn assert_natural_prefix(prefix: &[Glyph], size: f64, label: &str) {
    let widths = spaces(prefix);
    assert!(!widths.is_empty(), "{label}: 탭 앞에 공백이 있어야 한다");
    for width in widths {
        assert!(
            width > 0.0 && width < size / 2.0,
            "{label}: 탭 앞 공백 {width:.1}px 은 자연 폭(글자 크기 {size:.1}px 의 절반 미만)이다"
        );
    }
}

#[test]
fn real_document_keeps_words_before_the_tabs_together() {
    let doc = open("recruitment_plan_review.hwpx");
    assert_eq!(doc.page_count(), 9, "한컴 2020 Print 는 9쪽이다");
    for (page, para, head) in [(7, 72, "검토결과"), (8, 73, "채용공고문")] {
        let (line, size) = first_line(&doc, page, para);
        let text: String = line.iter().map(|glyph| glyph.ch).collect();
        assert!(text.contains(head) && text.contains(':'), "{text}");
        let (prefix, body) = around_last_tab(&line);
        assert_natural_prefix(prefix, size, head);
        assert_eq!(
            body.iter().map(|glyph| glyph.ch).collect::<String>(),
            ":",
            "탭 뒤에는 쌍점만 남고 별표는 다음 줄로 간다"
        );
    }
}

#[test]
fn justified_slack_goes_only_after_the_last_tab() {
    let words = open("justified_tab_words.hwpx");
    let edges = open("justified_tab_edges.hwpx");
    // 탭 없이 공백으로 벌어지는 같은 모양의 줄 끝이 오른쪽 여백이다. 글자 사이를 벌리는 줄은
    // 마지막 글자의 전진에 벌어진 간격이 들어가므로 기준으로 쓰지 않는다.
    let (control, _) = first_line(&words, 0, 0);
    assert!(control.iter().all(|glyph| glyph.ch != '\t'));
    let margin = control
        .iter()
        .rfind(|glyph| !glyph.ch.is_whitespace())
        .unwrap()
        .right;

    // 탭 하나, 탭 둘(둘째 탭 앞까지 고정), 탭 뒤 한 공백, 나눔 정렬.
    for (doc, para, label) in [
        (&words, 1, "탭 하나"),
        (&words, 2, "탭 둘"),
        (&words, 5, "탭 뒤 두 낱말"),
        (&edges, 1, "탭 뒤 공백 하나"),
        (&edges, 5, "나눔 정렬"),
    ] {
        let (line, size) = first_line(doc, 0, para);
        let (prefix, body) = around_last_tab(&line);
        assert_natural_prefix(prefix, size, label);
        let natural = spaces(prefix)[0];
        for width in spaces(body) {
            assert!(
                width > natural + 0.5,
                "{label}: 탭 뒤 공백 {width:.1}px 이 남는 폭을 받는다(자연 {natural:.1}px)"
            );
        }
        let end = body.last().unwrap().right;
        assert!(
            (end - margin).abs() < size / 4.0,
            "{label}: 줄 끝 {end:.1}px 이 오른쪽 여백 {margin:.1}px 에 맞는다"
        );
    }
}

#[test]
fn text_without_spaces_after_the_tab_follows_the_alignment() {
    let doc = open("justified_tab_edges.hwpx");
    let pitch = |part: &[Glyph]| part[1].left - part[0].left;

    let (line, size) = first_line(&doc, 0, 0);
    let (prefix, body) = around_last_tab(&line);
    assert_natural_prefix(prefix, size, "양쪽 정렬");
    assert!(
        pitch(body) > size * 2.0,
        "양쪽 정렬은 탭 뒤 글자 사이를 벌린다: {:.1}px",
        pitch(body)
    );

    let (line, size) = first_line(&doc, 0, 6);
    let (prefix, body) = around_last_tab(&line);
    assert_natural_prefix(prefix, size, "나눔 정렬");
    assert!(
        pitch(body) < size * 1.2,
        "나눔 정렬은 공백 없는 탭 뒤 글자를 벌리지 않는다: {:.1}px",
        pitch(body)
    );
}
