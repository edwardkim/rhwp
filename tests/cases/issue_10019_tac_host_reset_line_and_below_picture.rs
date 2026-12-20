//! 관계형·고정형: 저장 되감김 줄 개체·표 줄 아래 그림·저장 줄 전진의 쪽 소속과 순서(관계형), 전체 쪽수가 독립 Print와 같다(고정형).
//! 주석 갱신: 2026-12-07 23:49 +0900 (신규 파일).
//! 측정: 2026-12-07, `scripts/visual_sweep.py --silhouette-only`, PDFium 96 DPI, 색상 경계 보정 전 2px raw 실루엣,
//! compat 2024, `RHWP_FONT_PATH=C:\Windows\Fonts`(Native·fresh WASM 동일 공급), source eada9623a7 + 이 파일을 추가한 커밋의 변경.
//! - issue-docs #243 `samples/issue10019_franchise_survey.hwp` ↔ `pdf/issue10019/franchise_survey-2024.pdf`
//!   (한컴 2024 Print), 20쪽 = 20쪽. 대상 3쪽 Native 99.93 / WASM 99.93, 4쪽 97.93 / 97.93,
//!   6쪽 99.93 / 99.97, 19쪽 99.99 / 100.00.
//!   전쪽 최저 Native 97.93 / WASM 97.93(4쪽, 한컴 PDF 그림 띠 압축). 수정 전 devel eada9623a7 Native 3쪽 28.05, 6쪽 1.75, 19쪽 68.70.
//!
//! 증거: `mydocs/pr/assets/issue_10019/{native,wasm,base-native}/franchise_survey_silhouette.tsv`. 좌표 고정 검사는 두지 않는다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::DocumentCore;
use serde_json::Value;
use std::{fs, path::PathBuf};

const SAMPLE: &str = "issue10019_franchise_survey.hwp";
/// 1 HWPUNIT = 1/7200 inch, 렌더 트리는 96 DPI px.
const PX_PER_HU: f64 = 96.0 / 7200.0;

fn core() -> DocumentCore {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("samples")
        .join(SAMPLE);
    let mut core = DocumentCore::from_bytes(&fs::read(path).unwrap()).unwrap();
    core.set_hangul2024_compat(true);
    core
}

fn page_tree(core: &DocumentCore, page: u32) -> Value {
    serde_json::from_str(&core.build_page_render_tree(page).unwrap().root.to_json()).unwrap()
}

fn children(node: &Value) -> impl Iterator<Item = &Value> {
    node.get("children")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
}

fn collect<'a>(node: &'a Value, kind: &str, out: &mut Vec<&'a Value>) {
    if node["type"] == kind {
        out.push(node);
    }
    for child in children(node) {
        collect(child, kind, out);
    }
}

fn span(node: &Value) -> (f64, f64) {
    let b = &node["bbox"];
    let y = b["y"].as_f64().unwrap();
    (y, y + b["h"].as_f64().unwrap())
}

fn nodes_of<'a>(tree: &'a Value, kind: &str, pi: u64) -> Vec<&'a Value> {
    let mut all = Vec::new();
    collect(tree, kind, &mut all);
    all.into_iter()
        .filter(|node| node["pi"].as_u64() == Some(pi))
        .collect()
}

/// 각 쪽에서 해당 문단의 `kind` 노드를 가진 쪽 번호(0부터).
fn owners(trees: &[Value], kind: &str, pi: u64) -> Vec<usize> {
    (0..trees.len())
        .filter(|&page| !nodes_of(&trees[page], kind, pi).is_empty())
        .collect()
}

fn trees(core: &DocumentCore) -> Vec<Value> {
    (0..core.page_count())
        .map(|page| page_tree(core, page))
        .collect()
}

/// pi=31 은 쪽 높이 TAC 목차 표(줄 0)와, `vpos 0` 으로 되감긴 줄 1의 전면 그림(용지 기준 글 뒤)을
/// 가진다. 한컴 2024 Print 는 그림을 목차 다음 쪽 단독으로 두고, rhwp 는 목차 쪽에 겹쳐 그렸다.
#[test]
fn reset_line_picture_starts_the_next_page() {
    let core = core();
    // 독립 한컴 2024 Print PDF(pdf/issue10019/franchise_survey-2024.pdf)의 전체 쪽수.
    assert_eq!(core.page_count(), 20);
    let trees = trees(&core);
    let table_pages = owners(&trees, "Table", 31);
    let picture_pages = owners(&trees, "Image", 31);
    assert_eq!(table_pages.len(), 1, "목차 표는 한 쪽에 놓인다");
    assert_eq!(picture_pages.len(), 1, "전면 그림은 한 쪽에 놓인다");
    assert_eq!(
        picture_pages[0],
        table_pages[0] + 1,
        "되감긴 줄의 그림은 목차 표 다음 쪽에 있다"
    );
    // 그림 쪽에는 다른 본문 문단이 없고, 다음 문단 pi=32 는 그 다음 쪽에서 시작한다.
    assert!(nodes_of(&trees[picture_pages[0]], "TextLine", 32).is_empty());
    assert_eq!(
        owners(&trees, "TextLine", 32).first(),
        Some(&(picture_pages[0] + 1))
    );
}

/// pi=67 은 그림(문단 기준 세로 29566HU, 자리차지)과 TAC 표를 한 줄에 가진다. 그림은 표 줄 끝
/// 아래에 있으므로 뒤 문단 pi=68·69 저장 줄은 그림 위에 남고(한컴 2024 Print 같은 쪽), 그림과
/// 겹치는 pi=70 뒤에서 pi=71 이 새 쪽(`vpos 0`)을 시작한다.
#[test]
fn picture_below_table_line_keeps_following_title_above_it() {
    let core = core();
    let trees = trees(&core);
    let chart_pages = owners(&trees, "Image", 67);
    assert_eq!(chart_pages.len(), 1);
    let page = chart_pages[0];
    let (chart_top, chart_bottom) = span(nodes_of(&trees[page], "Image", 67)[0]);
    let table_bottom = span(nodes_of(&trees[page], "Table", 67)[0]).1;
    assert!(table_bottom <= chart_top, "그림은 표 줄 아래에 있다");
    let title = nodes_of(&trees[page], "TextLine", 69);
    assert_eq!(title.len(), 1, "제목 pi=69 는 그림과 같은 쪽에 있다");
    let (title_top, title_bottom) = span(title[0]);
    assert!(
        table_bottom <= title_top && title_bottom <= chart_top + 0.5,
        "제목 {title_top:.1}..{title_bottom:.1} 은 표 아래·그림 {chart_top:.1}..{chart_bottom:.1} 위에 있다"
    );
    assert_eq!(owners(&trees, "Table", 71), vec![page + 1]);
}

/// pi=250 첫 줄은 글자(13pt)보다 작은 저장 줄 높이(lh 780·ls 548)를 가지지만 다음 줄 vpos 가
/// 정확히 그 전진(1328HU)에 있다. 한/글 저장 줄이므로 줄 간격을 글자 크기로 다시 뽑지 않는다.
#[test]
fn attested_short_stored_line_keeps_its_advance() {
    let core = core();
    let trees = trees(&core);
    let pages = owners(&trees, "TextLine", 250);
    assert_eq!(pages.len(), 1);
    let lines = nodes_of(&trees[pages[0]], "TextLine", 250);
    assert_eq!(lines.len(), 2);
    let pitch = span(lines[1]).0 - span(lines[0]).0;
    let stored = (780.0 + 548.0) * PX_PER_HU;
    assert!(
        (pitch - stored).abs() <= 0.5,
        "줄 간격 {pitch:.2}px 은 저장 전진 {stored:.2}px 와 같다"
    );
    // 다음 문단도 저장 사다리 위치에서 이어진다: pi=251 vpos 43498 − pi=250 첫 줄 vpos 39958.
    let next = nodes_of(&trees[pages[0]], "TextLine", 251);
    assert_eq!(next.len(), 1, "다음 빈 문단 pi=251 도 같은 쪽에 있다");
    let gap = span(next[0]).0 - span(lines[0]).0;
    let stored_gap = f64::from(43498 - 39958) * PX_PER_HU;
    assert!(
        (gap - stored_gap).abs() <= 0.5,
        "다음 문단 시작 {gap:.2}px 은 저장 사다리 {stored_gap:.2}px 와 같다"
    );
}
