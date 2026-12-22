//! 관계형·고정형: RowBreak 표 쪽 끝의 병합 묶음 마지막 행은 선언 높이(병합 부족분 포함)가 남은 띠를 넘어도 내용이 비끝 조각 닫는 선 안에 들면 그 쪽에서 닫히고 다음 쪽은 다음 행부터 잇는다(관계형). 내용이 닫는 선을 넘으면 그 쪽에서 닫지 않고 다음 쪽이 같은 행을 이어받는다(관계형 반례). 전체 쪽수 71쪽은 고정형이다.
//! 주석 갱신: 2026-12-22T03:03:57+09:00 (새 파일, 직전 파일 커밋 없음).
//! 측정: 2026-12-22, 96dpi, scripts/visual_sweep.py --silhouette-only 의 silhouette_raw_match_percent(2px 실루엣), 기준 PDF 는 한/글 2020 Print(pdf/issue10623/procurement_tech_advisory_rules-2020.pdf, 전 71쪽, 저장 제품 한/글 2020 11.0.0.8808).
//! 대상 쪽 Native / fresh WASM: 58쪽 100.00 / 100.00(수정 전 Native 98.22), 59쪽 100.00 / 100.00(수정 전 56.73 — 수정 전에는 행 59 가 59쪽으로 넘어가 59~72쪽이 한 행씩 밀렸다). 58쪽은 양쪽 100.00% 지만 px 좌표는 고정하지 않고 조각 행 범위·컷·내용 순서만 본다.
//! 전 71쪽 최저: Native 99.71%(63쪽), fresh WASM 99.72%(63쪽), 98% 미만 0쪽. 수정 전 devel 2e6d839302 Native 는 72쪽(쪽수 불일치)으로 1~71쪽 비교 최저 21.59%(62쪽), 59~71쪽 21~62%; 수정 전 대비 쪽별 하락 0쪽(수정 전 WASM 전쪽은 측정하지 않았다).
//! 측정 source: 1c1755852f(수정) 위 시험 커밋, base devel 2e6d839302. 증거: mydocs/pr/assets/issue_10623/{native,wasm,base-native}/procurement_tech_advisory_rules_silhouette.tsv, png/review_05{8,9}.png·overlay_05{8,9}.png.
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;

const SAMPLE: &str = "samples/issue10623/procurement_tech_advisory_rules.hwpx";
/// 독립 한컴 Print PDF 전체 쪽수.
const PDF_PAGES: u32 = 71;
/// 117×3 RowBreak 평가항목 표를 가진 문단(구역 2).
const SECTION: usize = 2;
const TABLE_PARA: u64 = 369;
/// 행 58~59 묶음이 끝나는 쪽(0 기반 57 = 58쪽).
const PAGE: u32 = 57;
/// 병합 부족분 1132HU 를 받는 묶음 끝 행.
const SPAN_END_ROW: u64 = 59;

fn load() -> DocumentCore {
    let bytes = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE))
        .expect("#10623 원본 읽기");
    DocumentCore::from_bytes(&bytes).expect("문서 로드")
}

/// (startRow, endRow, startCut, endCut) — 쪽 `page`(0 기반)에 놓인 표 조각.
fn table_fragment(core: &DocumentCore, page: u32) -> (u64, u64, Vec<u64>, Vec<u64>) {
    let items = core.dump_page_items_json(Some(page));
    let cut = |item: &serde_json::Value, key: &str| -> Vec<u64> {
        item.get(key)
            .and_then(|v| v.as_array())
            .map(|cut| cut.iter().filter_map(|u| u.as_u64()).collect())
            .unwrap_or_default()
    };
    items
        .as_array()
        .and_then(|pages| pages.first())
        .and_then(|page| page.get("columns"))
        .and_then(|columns| columns.as_array())
        .into_iter()
        .flatten()
        .filter_map(|column| column.get("items").and_then(|items| items.as_array()))
        .flatten()
        .find(|item| {
            item.get("paraIndex").and_then(|v| v.as_u64()) == Some(TABLE_PARA)
                && item.get("kind").and_then(|v| v.as_str()) == Some("partialTable")
        })
        .map(|item| {
            (
                item.get("startRow").and_then(|v| v.as_u64()).unwrap_or(0),
                item.get("endRow").and_then(|v| v.as_u64()).unwrap_or(0),
                cut(item, "startCut"),
                cut(item, "endCut"),
            )
        })
        .unwrap_or_else(|| panic!("{}쪽에 표 pi={TABLE_PARA} 조각이 없다", page + 1))
}

/// 한/글 2020 Print 는 58쪽에 행 58(「주요 설비 시공관리계획」)·행 59(「주요 설비
/// 품질관리계획」)를 함께 싣고 행 59 를 본문 바닥에서 닫는다. 59쪽은 행 60(「각종
/// 현황조사 및 관련계획」)부터다. 행 59 선언 2308HU 에 열 0·1 병합 칸 부족분 1132HU 가
/// 더해져 45.9px 이지만 남은 띠는 30.2px, 내용(한 줄)은 18.4px 다. 수정 전에는 HWPX 라는
/// 이유로 닫는 선 규칙이 꺼져 행 58 뒤에서 잘렸고 행 59 가 59쪽으로 넘어가 72쪽이 되었다.
#[test]
fn span_end_row_closes_at_the_page_bottom_in_hwpx() {
    let core = load();
    assert_eq!(core.page_count(), PDF_PAGES, "한컴 2020 Print 와 같은 71쪽");
    let (_, end, _, end_cut) = table_fragment(&core, PAGE);
    let (start, _, start_cut, _) = table_fragment(&core, PAGE + 1);
    assert_eq!(
        (end, start),
        (SPAN_END_ROW + 1, SPAN_END_ROW + 1),
        "58쪽은 행 59 까지 싣고 59쪽은 행 60 부터 잇는다"
    );
    assert!(
        end_cut.is_empty() && start_cut.is_empty(),
        "행 59 는 나뉘지 않고 58쪽에서 닫힌다: 끝 컷 {end_cut:?}, 시작 컷 {start_cut:?}"
    );
    let text = |page: u32| core.extract_page_text_native(page).unwrap_or_default();
    let page58 = text(PAGE);
    let construction = page58.find("주요 설비 시공관리계획").expect("58쪽에 행 58");
    let quality = page58.find("주요 설비 품질관리계획").expect("58쪽에 행 59");
    assert!(construction < quality, "행 58 → 행 59 순서");
    assert!(
        !text(PAGE + 1).contains("주요 설비 품질관리계획"),
        "행 59 는 59쪽에 다시 나오지 않는다"
    );
}

/// 반례: 행 59 칸 내용이 닫는 선을 넘으면(같은 줄을 한 번 더 둔 두 줄 내용) 닫는 선 규칙은
/// 행을 58쪽에서 닫지 않는다 — 선언 빈 꼬리만 자르는 규칙이지 내용을 자르는 규칙이 아니다
/// (1613000·76076·80168 HWP 반례와 같은 경계). 이때 행은 통째로 넘어가거나 첫 줄 뒤 컷으로
/// 나뉘는데(기존 걸침 칸 안 행 분할 규칙), 어느 쪽이든 59쪽이 행 59 를 다시 받고 나뉘면 앞
/// 조각의 끝 컷에서 이어 유닛 누락·중복이 없어야 한다.
#[test]
fn span_end_row_with_overflowing_content_is_not_closed() {
    let mut core = load();
    let mut doc = core.document().clone();
    let table = doc.sections[SECTION].paragraphs[TABLE_PARA as usize]
        .controls
        .iter_mut()
        .find_map(|c| match c {
            Control::Table(t) => Some(t),
            _ => None,
        })
        .expect("평가항목 표");
    let cell = table
        .cells
        .iter_mut()
        .find(|c| c.row as u64 == SPAN_END_ROW && c.col == 2)
        .expect("행 59 열 2 칸");
    let mut extra = cell.paragraphs[0].clone();
    let step = {
        let seg = &extra.line_segs[0];
        seg.line_height + seg.line_spacing
    };
    for seg in &mut extra.line_segs {
        seg.vertical_pos += step;
    }
    cell.paragraphs.push(extra);
    core.set_document(doc);

    let (_, end, _, end_cut) = table_fragment(&core, PAGE);
    let (start, _, start_cut, _) = table_fragment(&core, PAGE + 1);
    assert_eq!(start, SPAN_END_ROW, "59쪽은 행 59 를 다시 받는다");
    if end == SPAN_END_ROW + 1 {
        assert!(
            end_cut.iter().any(|units| *units > 0),
            "58쪽에 남긴 행 59 는 내용 컷으로 나뉘어야 한다: 끝 컷 {end_cut:?}"
        );
        assert_eq!(start_cut, end_cut, "앞 조각의 끝 컷에서 이어야 한다");
    } else {
        assert_eq!(end, SPAN_END_ROW, "통째 이월이면 58쪽은 행 58 에서 끝난다");
        assert!(
            start_cut.is_empty(),
            "통째 이월은 시작 컷이 없다: {start_cut:?}"
        );
    }
}

/// 한컴 2020 Print 34쪽 `신고⋅접수⋅처리`의 글자 전진은 모두 1em이다.
/// 명시 HFT 한양신명조의 기호 슬롯도 #10330의 전각 계약을 유지해야 한다.
#[test]
fn explicit_hft_dot_operator_retains_fullwidth_advance() {
    let core = load();
    let layout: serde_json::Value =
        serde_json::from_str(&core.get_page_text_layout_native(33).unwrap()).unwrap();
    let mut chars = Vec::new();
    for run in layout["runs"].as_array().unwrap() {
        if run["paraIdx"].as_u64() != Some(631) {
            continue;
        }
        let start = run["charStart"].as_u64().unwrap() as usize;
        let x = run["x"].as_f64().unwrap();
        for (i, ch) in run["text"].as_str().unwrap().chars().enumerate() {
            chars.push((start + i, ch, x + run["charX"][i].as_f64().unwrap()));
        }
    }
    chars.sort_by_key(|entry| entry.0);
    let window = chars
        .windows(4)
        .find(|w| w.iter().map(|c| c.1).collect::<String>() == "신고⋅접")
        .expect("34쪽의 신고⋅접수");
    let hangul_advance = window[1].2 - window[0].2;
    let dot_advance = window[3].2 - window[2].2;
    assert!(hangul_advance > 0.0);
    assert!(
        (dot_advance / hangul_advance - 1.0).abs() <= 0.03,
        "한글 {hangul_advance}, 기호 {dot_advance}"
    );
}
