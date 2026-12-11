//! 관계형·고정형: 글머리표·기호 경계 문단의 저장 줄 소속(관계), 독립 Print 전체 쪽수·쪽 소속(고정).
//! 주석 갱신: 2026-12-11 03:00 (KST). 직전 파일 변경 커밋: 9792dbf651 (2026-12-10 20:44:55 +0900).
//! 측정: 2026-12-10, head 9792dbf651, base upstream/devel a1a37d0ad7.
//! scripts/visual_sweep.py --silhouette-only 의 silhouette_raw_match_percent
//! (색상 경계 보정 전 2px 실루엣), 96 DPI, --compat 2022,
//! 기준 pdf/issue10087/seongbuk_recycling_plan-hwp2020.pdf(한/글 2020 Print, 172쪽).
//! 검사 대상 25쪽(문단 292 기호 경계): Native 99.96 / fresh WASM 100.00.
//! 검사 대상 156쪽(글머리표 문단): Native 99.58 / fresh WASM 99.88.
//! 전체 172쪽 — Native·fresh WASM 모두 172쪽. 전쪽 최저: Native 98.13 / fresh WASM 98.18
//! (둘 다 39쪽). 글꼴 예외 쪽 없음.
//! 증거: mydocs/pr/assets/issue_10087/native/seongbuk_silhouette.tsv,
//! mydocs/pr/assets/issue_10087/wasm/seongbuk_silhouette.tsv.
//!
//! #10087: 「성북구 자원순환집행계획」(한/글 2010 저장 HWP)을 한/글 2020 Print 는 172쪽으로
//! 인쇄한다. 수정 전 rhwp 는 표 앵커·저장 줄·각주 예약 차이로 175쪽이었다.
//!
//! 글머리표 문단의 저장 줄 분할: 마커가 자기 줄(첫 줄)의 본문 시작을 바꾸지 않아 첫 줄 경계를
//! 저장 줄이 재현하면 뒤 줄 경계도 저장 분할을 따른다. 글꼴 폭이 원본과 달라도(대체 글꼴) 한/글
//! Print 와 같은 줄에 같은 글자가 놓인다(156쪽 문단 「…의무적으로」).
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use serde_json::Value;

const FIXTURE: &str = "samples/issue10087/seongbuk_recycling_plan.hwp";
/// 한컴 2020 Print PDF(pdf/issue10087/seongbuk_recycling_plan-hwp2020.pdf)의 전체 쪽수.
const HANCOM_PRINT_PAGES: u32 = 172;

fn fixture() -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(FIXTURE);
    DocumentCore::from_bytes(&std::fs::read(path).expect("성북구 fixture")).expect("열기")
}

/// 본문 문단 중 `needle` 을 포함하는 첫 문단 번호.
fn paragraph_with(core: &DocumentCore, needle: &str) -> usize {
    core.document().sections[0]
        .paragraphs
        .iter()
        .position(|para| para.text.contains(needle))
        .unwrap_or_else(|| panic!("「{needle}」 문단"))
}

fn page_of(core: &DocumentCore, para_idx: usize) -> u32 {
    let json: Value =
        serde_json::from_str(&core.get_page_of_position_native(0, para_idx).unwrap()).unwrap();
    json["page"].as_u64().unwrap() as u32
}

#[test]
fn page_count_matches_hancom_print() {
    assert_eq!(fixture().page_count(), HANCOM_PRINT_PAGES);
}

/// `needle` 문단의 렌더 줄이 원본 저장 줄(LineSeg 시작)과 같은 글을 담는지 검사한다.
fn assert_rows_follow_stored_lines(core: &DocumentCore, needle: &str) {
    let para_idx = paragraph_with(core, needle);
    let para = &core.document().sections[0].paragraphs[para_idx];
    assert!(para.line_segs.len() >= 2, "여러 줄 문단");
    // 저장 줄 시작(UTF-16)을 글자 위치로 옮겨 줄마다의 글을 만든다.
    let chars: Vec<char> = para.text.chars().collect();
    let char_at = |utf16: u32| {
        para.char_offsets
            .iter()
            .position(|&offset| offset >= utf16)
            .unwrap_or(chars.len())
    };
    let starts: Vec<usize> = para
        .line_segs
        .iter()
        .map(|seg| char_at(seg.text_start))
        .collect();
    let stored: Vec<String> = starts
        .iter()
        .enumerate()
        .map(|(i, &start)| {
            let end = starts.get(i + 1).copied().unwrap_or(chars.len());
            chars[start..end]
                .iter()
                .filter(|c| !c.is_whitespace())
                .collect()
        })
        .collect();

    let page = page_of(core, para_idx);
    let layout: Value =
        serde_json::from_str(&core.get_page_text_layout_native(page).unwrap()).unwrap();
    // 이 문단의 글 조각을 기준선(y)별 줄로 묶는다.
    let mut rows: Vec<(f64, String)> = Vec::new();
    for run in layout["runs"].as_array().unwrap() {
        if run["secIdx"] != 0 || run["paraIdx"] != para_idx || run.get("cellIdx").is_some() {
            continue;
        }
        let y = run["y"].as_f64().unwrap();
        let text: String = run["text"]
            .as_str()
            .unwrap()
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();
        match rows.iter_mut().find(|(row_y, _)| (row_y - y).abs() < 1.0) {
            Some((_, row)) => row.push_str(&text),
            None => rows.push((y, text)),
        }
    }
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    let rendered: Vec<String> = rows.into_iter().map(|(_, text)| text).collect();
    // 첫 줄은 마커 글을 앞에 가질 수 있으므로 본문 글로 끝나는지만 본다.
    assert_eq!(rendered.len(), stored.len(), "줄 수: {rendered:?}");
    assert!(
        rendered[0].ends_with(&stored[0]),
        "첫 줄: {rendered:?} / {stored:?}"
    );
    assert_eq!(&rendered[1..], &stored[1..], "저장 줄 소속(쪽 {page})");
}

#[test]
fn bullet_paragraph_keeps_stored_row_membership() {
    let core = fixture();
    let para_idx = paragraph_with(&core, "의무적으로");
    assert!(
        core.document().sections[0].paragraphs[para_idx]
            .line_segs
            .len()
            >= 4,
        "네 줄 이상"
    );
    assert_rows_follow_stored_lines(&core, "의무적으로");
}

/// 25쪽 구역 0 문단 292: 저장 둘째 줄은 UTF-16 53 `∼127°07'…`에서 시작한다. 글자 단위 문단에서
/// 기호 `∼`와 그 앞 `'` 사이가 줄 경계 후보이므로 `126°97'`은 첫 줄에 남는다(한/글 2020 Print
/// 25쪽도 같은 줄 소속). 수정 전 rhwp 는 이 경계를 끊지 못해 `126°97'`을 둘째 줄로 보냈다.
#[test]
fn symbol_boundary_keeps_stored_second_line_start() {
    let core = fixture();
    let para_idx = paragraph_with(&core, "동경 126°97'");
    assert_eq!(page_of(&core, para_idx), 24, "0 기준 쪽 번호(25쪽)");
    let para = &core.document().sections[0].paragraphs[para_idx];
    assert_eq!(para.line_segs.len(), 2, "저장 두 줄");
    assert_eq!(para.line_segs[1].text_start, 53, "저장 둘째 줄 시작");
    assert_rows_follow_stored_lines(&core, "동경 126°97'");
}
