//! 관계형·고정형. 칸 안 표가 쪽을 넘을 때 한/글과 달라지던 여섯 원인 (#10791~#10795, #10800).
//! 주석 갱신: 2026-12-25 16:23 KST (새 파일)
//! 측정: 2026-12-25, 한/글 2020 Print PDF와 96 DPI `silhouette_raw_match_percent`(색상 경계
//! 보정 전 2px 실루엣)로 비교했다. 전체 40쪽이고 `Native / fresh WASM` 순서다.
//! - 전쪽 최저: 99.58 / 99.46 (수정 전 Native 41쪽, 최저 6.26)
//! - 9쪽 99.95 / 99.86, 15쪽 99.89 / 99.95, 18쪽 99.76 / 99.89
//!
//! 증거: `mydocs/pr/assets/issue_10791/{native,wasm,base}/`.
//!
//! 견본은 10k 오라클 문서 39191의 글을 같은 길이의 중립 문자로, 그림을 같은 크기의 단색으로 바꾼
//! 파생본이다. 문단·표·글자모양 속성과 저장 줄은 원본 그대로다. 기준 PDF는 그 견본을 한/글
//! 2020(11.0.0.9172)으로 Print한 것이다. 기대값은 인쇄본의 쪽 소속과 저장 줄에서 정했다.
#![cfg(not(target_arch = "wasm32"))]

use std::io::{Cursor, Read, Write};

use rhwp::wasm_api::HwpDocument;
use serde_json::Value;

const HU: f64 = 96.0 / 7200.0;
const SAMPLE: &str = "samples/issue10791/regulatory-impact-analysis.hwp";

struct Node {
    kind: String,
    para: Option<u64>,
    cell: Option<(u64, u64)>,
    /// 가장 가까운 바깥 표의 순번. 본문이면 `None`.
    owner: Option<usize>,
    text: String,
    left: f64,
    top: f64,
    bottom: f64,
}

fn sample() -> Vec<u8> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    std::fs::read(&path).expect("견본 읽기")
}

fn load() -> HwpDocument {
    HwpDocument::from_bytes(&sample()).expect("견본 파싱")
}

/// 문단 7의 둘째 표만 넓힌 변형. 표 폭 22114와 첫 열 칸 폭을 8000씩 늘려, 두 표의 폭 합이
/// 줄 폭 47620을 넘는다. 한/글은 표의 선언 폭이 아니라 칸 폭을 따르므로 칸도 함께 넓힌다.
fn with_wide_second_table() -> HwpDocument {
    const STREAM: &str = "/BodyText/Section0";
    const CTRL_HEADER: u32 = 71;
    const LIST_HEADER: u32 = 72;
    let mut file = cfb::CompoundFile::open(Cursor::new(sample())).expect("CFB");
    let mut packed = Vec::new();
    let mut stream = file.open_stream(STREAM).expect("본문 스트림");
    stream.read_to_end(&mut packed).expect("본문 읽기");
    drop(stream);
    let mut body = Vec::new();
    flate2::read::DeflateDecoder::new(&packed[..])
        .read_to_end(&mut body)
        .expect("압축 해제");

    let word = |body: &[u8], at: usize| u32::from_le_bytes(body[at..at + 4].try_into().unwrap());
    let widen = |body: &mut [u8], at: usize| {
        let wide = word(body, at) + 8000;
        body[at..at + 4].copy_from_slice(&wide.to_le_bytes());
    };
    let (mut at, mut seen, mut cells, mut inside) = (0, 0, 0, None);
    while at < body.len() {
        let head = word(&body, at);
        let (tag, level, mut size) = (head & 0x3ff, head >> 10 & 0x3ff, head >> 20);
        at += 4;
        if size == 0xfff {
            size = word(&body, at);
            at += 4;
        }
        if inside.is_some_and(|table| level <= table) {
            inside = None;
        }
        // 표 개체: ctrl id, 속성, 세로·가로 위치, 폭. 칸: 문단 수, 속성, 열, 행, 병합, 폭.
        if tag == CTRL_HEADER && &body[at..at + 4] == b" lbt" && word(&body, at + 16) == 22114 {
            seen += 1;
            if seen == 2 {
                widen(&mut body, at + 16);
                inside = Some(level);
            }
        } else if tag == LIST_HEADER
            && inside == Some(level.wrapping_sub(1))
            && body[at + 8..at + 10] == [0, 0]
        {
            widen(&mut body, at + 16);
            cells += 1;
        }
        at += size as usize;
    }
    assert_eq!((seen, cells), (2, 10), "문단 7의 두 표와 둘째 표의 첫 열");

    let mut encoder = flate2::write::DeflateEncoder::new(Vec::new(), Default::default());
    encoder.write_all(&body).expect("압축");
    let packed = encoder.finish().expect("압축 마침");
    let mut stream = file.create_stream(STREAM).expect("본문 스트림 바꾸기");
    stream.write_all(&packed).expect("본문 쓰기");
    drop(stream);
    HwpDocument::from_bytes(&file.into_inner().into_inner()).expect("변형본 파싱")
}

/// 쪽의 렌더 노드를 그리는 순서대로 편다. 바깥 표는 그 노드의 순번으로 가리킨다.
fn nodes(doc: &HwpDocument, page: u32) -> Vec<Node> {
    fn walk(node: &Value, owner: Option<usize>, out: &mut Vec<Node>) {
        let edge = |key: &str| node["bbox"][key].as_f64().unwrap_or_default();
        let kind = node["type"].as_str().unwrap_or_default().to_string();
        let index = out.len();
        let inner = if kind == "Table" { Some(index) } else { owner };
        out.push(Node {
            para: node["pi"].as_u64(),
            cell: node["row"].as_u64().zip(node["col"].as_u64()),
            owner,
            text: node["text"].as_str().unwrap_or_default().to_string(),
            left: edge("x"),
            top: edge("y"),
            bottom: edge("y") + edge("h"),
            kind,
        });
        for child in node["children"].as_array().into_iter().flatten() {
            walk(child, inner, out);
        }
    }
    let tree = doc.get_page_render_tree(page).expect("렌더 트리");
    let mut out = Vec::new();
    walk(&serde_json::from_str(&tree).expect("JSON"), None, &mut out);
    out
}

/// `owner` 바로 안의 문단 `para`에 놓인 표들의 순번.
fn tables(nodes: &[Node], owner: Option<usize>, para: u64) -> Vec<usize> {
    (0..nodes.len())
        .filter(|&i| {
            let node = &nodes[i];
            node.kind == "Table" && node.owner == owner && node.para == Some(para)
        })
        .collect()
}

fn only(found: Vec<usize>, what: &str) -> usize {
    assert_eq!(found.len(), 1, "{what}");
    found[0]
}

#[test]
fn page_count_matches_hancom() {
    assert_eq!(load().page_count(), 40, "한/글 2020 Print 전체 쪽수");
}

/// #10791: 저장 줄 하나(16602)를 나눠 쓰는 두 표는 그 줄을 한 번만 차지한다.
#[test]
fn side_by_side_tables_take_one_stored_line() {
    let doc = load();
    let page = nodes(&doc, 8);
    let host = only(tables(&page, None, 102), "9쪽 바깥 표");
    let pair = tables(&page, Some(host), 7);
    assert_eq!(pair.len(), 2, "한 문단의 두 표");
    let (tall, low) = (&page[pair[0]], &page[pair[1]]);
    assert!(
        tall.left < low.left && low.top < tall.bottom,
        "나란히 놓인다"
    );

    // 낮은 표는 높은 표의 85% 기준선에 앉는다. 두 표의 바깥 여백은 같다.
    let drop = 0.85 * ((tall.bottom - tall.top) - (low.bottom - low.top));
    assert!(drop > 1.0, "두 표의 높이가 다르다");
    assert!((low.top - tall.top - drop).abs() <= 0.5, "기준선 {drop:.2}");

    // 뒤 중첩 표들은 순서대로 같은 쪽, 바깥 표 안에 남는다.
    let middle = &page[only(tables(&page, Some(host), 9), "문단 9의 표")];
    let last = &page[only(tables(&page, Some(host), 16), "문단 16의 표")];
    assert!(tall.bottom <= middle.top && middle.bottom <= last.top);
    assert!(last.bottom <= page[host].bottom);
    assert!(
        tables(&nodes(&doc, 9), None, 102).is_empty(),
        "10쪽에는 없다"
    );
}

/// 반례(#10791, #10795): 폭 합이 줄을 넘으면 한 줄로 세지 않는다. 변형본의 한/글 2020 Print는
/// 41쪽이고 문단 16의 표를 10쪽으로 넘긴다. 바깥 표가 세 쪽에 걸치므로 전체 행합에서 첫 상자를
/// 뺀 값은 마지막 조각의 높이가 아니다. 한/글은 10쪽에 표 뒤 본문을 이어 놓는다.
///
/// 두 표가 9쪽에서 위아래로 쌓이는 배치는 검사하지 않는다. 변형본은 저장 줄을 그대로 둔 채
/// 폭만 바꾼 입력이라 rhwp는 저장 줄을 따른다.
#[test]
fn closing_height_needs_exactly_two_fragments() {
    let doc = with_wide_second_table();
    assert_eq!(doc.page_count(), 41, "변형본의 한/글 2020 Print 전체 쪽수");
    let page = nodes(&doc, 8);
    let host = only(tables(&page, None, 102), "9쪽 바깥 표");
    only(tables(&page, Some(host), 9), "문단 9의 표는 9쪽에 남는다");
    assert!(tables(&page, Some(host), 16).is_empty(), "9쪽에는 없다");

    let page = nodes(&doc, 9);
    let host = only(tables(&page, None, 102), "10쪽 바깥 표");
    let last = &page[only(tables(&page, Some(host), 16), "문단 16의 표는 10쪽에 있다")];
    assert!(
        page[host].bottom - last.bottom < last.bottom - last.top,
        "마지막 조각은 남은 내용에서 닫힌다: {:.1}..{:.1}",
        page[host].top,
        page[host].bottom
    );
    let after = |para| {
        page.iter()
            .any(|n| n.kind == "TextLine" && n.owner.is_none() && n.para == Some(para))
    };
    assert!((103..=106).all(after), "표 뒤 문단 103~106도 10쪽이다");
}

/// #10795: 표가 끝난 쪽에서 다음 문단은 종료 조각 바로 아래, 같은 쪽에 놓인다.
#[test]
fn closing_fragment_keeps_its_stored_height() {
    let page = nodes(&load(), 8);
    let host = &page[only(tables(&page, None, 102), "9쪽 바깥 표")];
    let after = page
        .iter()
        .find(|n| n.kind == "TextLine" && n.owner.is_none() && n.para == Some(103))
        .expect("표 다음 문단 103이 9쪽에 있다");
    // 표의 바깥 아래 여백은 138이다.
    let gap = after.top - host.bottom;
    assert!((-0.5..=138.0 * HU + 0.5).contains(&gap), "간격 {gap:.2}");
}

/// #10793: 위 캡션은 저장 줄(22496 = 여백 566 + 캡션 1300 + 간격 850 + 표 19780) 안에서
/// 표 바로 위에 붙는다.
#[test]
fn top_caption_stays_inside_the_outer_margin() {
    let page = nodes(&load(), 8);
    let host = only(tables(&page, None, 102), "9쪽 바깥 표");
    let table = only(tables(&page, Some(host), 9), "캡션이 있는 표");
    let caption = page
        .iter()
        .find(|n| n.kind == "TextLine" && n.owner == Some(table) && n.top < page[table].top)
        .or_else(|| {
            page[table + 1..]
                .iter()
                .find(|n| n.kind == "TextLine" && n.bottom <= page[table].top)
        })
        .expect("캡션 줄");
    let lead = page[table].top - caption.top;
    assert!(
        (lead - 2150.0 * HU).abs() <= 0.5,
        "캡션과 표 위끝 {lead:.2}"
    );
}

/// #10792: 저장된 쪽 경계에서 나뉜 첫 조각의 높이는 표의 저장 높이(52687)다. 저장 되감김 앞
/// 내용(28718)은 그만큼 늘어난 행 상자의 가운데에 온다.
#[test]
fn split_row_centers_content_before_the_stored_rewind() {
    let page = nodes(&load(), 14);
    let host = only(tables(&page, None, 199), "15쪽 바깥 표");
    let cell = page
        .iter()
        .position(|n| n.kind == "Cell" && n.owner == Some(host) && n.cell == Some((6, 1)))
        .expect("나뉜 칸");
    let first = page[cell..]
        .iter()
        .find(|n| n.kind == "TextLine")
        .expect("첫 줄");
    let nested = &page[only(tables(&page, Some(host), 4), "칸 끝의 중첩 표")];
    // 첫 줄의 저장 위치는 1000, 중첩 표의 바깥 아래 여백은 283이다.
    let above = first.top - 1000.0 * HU - page[cell].top;
    let below = page[cell].bottom - (nested.bottom + 283.0 * HU);
    assert!(above > 1.0, "내용이 위끝에 붙지 않는다: {above:.2}");
    assert!(
        (above - below).abs() <= 1.0,
        "위 {above:.2}, 아래 {below:.2}"
    );
    let height = page[cell].bottom - page[host].top;
    assert!(
        (height - 52687.0 * HU).abs() <= 1.0,
        "첫 조각 높이 {height:.2}"
    );
}

/// #10794: HY중고딕에 없는 U+2024는 Haansoft Batang의 폭(178/1024em)으로 나아간다.
#[test]
fn one_dot_leader_uses_the_supplying_font_width() {
    let page = nodes(&load(), 17);
    let dots: Vec<_> = page
        .windows(2)
        .filter(|w| w[0].text == "\u{2024} " && w[1].kind == "TextRun")
        .collect();
    assert!(dots.len() >= 3, "18쪽의 글머리: {}", dots.len());
    for pair in dots {
        let advance = pair[1].left - pair[0].left;
        let em = pair[0].bottom - pair[0].top;
        // 글자 하나와 빈칸 하나. HY중고딕 전각 폭으로 재면 1.5em이 넘는다.
        assert!(advance < em, "전진 {advance:.2}, 글자 크기 {em:.2}");
    }
}

/// #10800: 한양신명조의 `≦`는 전각이다. 한/글 2020 Print는 네 곳 모두 17.33px·자간 -5%에서
/// 다음 숫자를 16.48px 뒤에 둔다.
#[test]
fn less_than_over_equal_takes_a_full_em() {
    let page = nodes(&load(), 8);
    let advances: Vec<f64> = page
        .windows(2)
        .filter(|w| w[0].text.contains('≦') && w[1].kind == "TextRun")
        .map(|w| {
            assert_eq!(w[0].text, "≦", "기호만 든 글자 묶음");
            assert!(
                w[1].text.starts_with('0'),
                "바로 뒤는 숫자다: {}",
                w[1].text
            );
            w[1].left - w[0].left
        })
        .collect();
    assert_eq!(advances.len(), 4, "왼쪽 표의 네 줄");
    for advance in advances {
        let stored = 1300.0 * HU * 0.95;
        assert!(
            (advance - stored).abs() <= 0.1,
            "전진 {advance:.2}, 1em {stored:.2}"
        );
    }
}
