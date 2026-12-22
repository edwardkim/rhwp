//! 관계형: (1) 칸 문단 첫 줄에 공백과 글자처럼 취급 표만 있으면 그 줄이 표 자리라 표는 둘째 글줄 앞에 놓이고 조각 높이에 다시 더해지지 않는다. (2) 앞 쪽에서 나뉘어 이어받은 행의 남은 상자가 남은 띠에는 들지만 비끝 조각 닫는 선을 넘으면 그 선에서 다시 가르고 다음 쪽이 앞 조각의 끝 컷에서 잇는다. (3) 저장 줄이 폭을 품지 못한 중첩 표는 부모 셀 밖으로 나간 몫을 부모 경계에서 자른다. 절대 px 좌표·쪽수는 고정하지 않는다.
//! 주석 갱신: 2026-12-22T12:58:01+09:00 (새 파일, 직전 파일 커밋 없음).
//! 원 기여자의 최초 측정: 2026-12-22, 96dpi, scripts/visual_sweep.py --silhouette-only 의 silhouette_raw_match_percent(2px 실루엣), 기준 PDF 는 한/글 2020 Print(pdf/issue10639/gwangju_redevelopment_forms-2020.pdf, 전 27쪽 = rhwp 27쪽, 원본 lastSavedWith 9.6.1.8619 · 제품 미표기 → 엔진 2020).
//! 최초 검사 범위(6·15·16·18쪽) Native / fresh WASM: 6쪽 95.75 / 94.98(수정 전 Native 23.24), 15쪽 95.27 / 93.95(수정 전 89.18), 16쪽 96.67 / 96.66(수정 전 28.41), 18쪽 96.65 / 96.45(수정 전 96.16). 검사 범위 최저 93.95%(WASM 15쪽). 남은 차이는 글리프 폭뿐 — 문서 본문 face 「나눔명조」를 한/글 Print 가 Haansoft Batang 으로 대체했다(쪽별 괘선 위치 ±2px 일치).
//! 최초 전 27쪽 최저: Native 88.42%(4쪽), fresh WASM 89.13%(4쪽) — 글꼴 대체만 남은 쪽으로 font_mismatch_exception(1~25쪽). 4쪽이 90% 미만이라 이 시험은 쪽수(전쪽 비교)를 고정하지 않고 검사 범위를 위 네 쪽으로 한정한다.
//! 원 기여자의 최초 측정 source: 322b70d532(수정 cdf74eaddd 위 시험·baseline·증거 커밋, devel 11cf24faa9 위로 rebase — 이전 base 71722cf496·2304f2b694·c89c19eca7 기준 TSV 와 바이트 동일), base devel 11cf24faa9. 증거: mydocs/pr/assets/issue_10639/{native,wasm,base-native}/gwangju_redevelopment_forms_silhouette.tsv, png/review_0{06,16,18}.png·overlay_0{06,16,18}.png, font_mismatch_evidence.json.
//! 메인터너는 실제 나눔명조 공급 한컴 2020 Print(pdf/issue10639/gwangju_redevelopment_forms-nanum-2020.pdf)로 전 27쪽을 재검증했다. Native/fresh WASM 최저 99.93%/99.93%; 4·7쪽은 100.00%.
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue10639/gwangju_redevelopment_forms.hwp";
/// 구역 1 의 3×1 RowBreak 표(별지 제1호서식) 문단.
const FORM1_PARA: u64 = 5;

fn load() -> DocumentCore {
    let bytes = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE))
        .expect("#10639 원본 읽기");
    DocumentCore::from_bytes(&bytes).expect("문서 로드")
}

fn walk<'a>(node: &'a RenderNode, out: &mut Vec<&'a RenderNode>) {
    out.push(node);
    for child in &node.children {
        walk(child, out);
    }
}

fn nodes(core: &DocumentCore, page: u32) -> Vec<RenderNode> {
    let tree = core.build_page_render_tree(page).expect("쪽 배치");
    let mut flat = Vec::new();
    walk(&tree.root, &mut flat);
    flat.into_iter().cloned().collect()
}

fn line_text(node: &RenderNode) -> String {
    let mut runs = Vec::new();
    walk(node, &mut runs);
    runs.iter()
        .filter_map(|n| match &n.node_type {
            RenderNodeType::TextRun(run) => Some(run.text.as_str()),
            _ => None,
        })
        .collect()
}

fn bottom(node: &RenderNode) -> f64 {
    node.bbox.y + node.bbox.height
}

/// (startRow, endRow, startCut, endCut) — 쪽 `page`(0 기반)에 놓인 별지 제1호서식 조각.
fn form1_fragment(core: &DocumentCore, page: u32) -> (u64, u64, Vec<u64>, Vec<u64>) {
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
            item.get("section").and_then(|v| v.as_u64()).unwrap_or(1) == 1
                && item.get("paraIndex").and_then(|v| v.as_u64()) == Some(FORM1_PARA)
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
        .unwrap_or_else(|| panic!("{}쪽에 별지 제1호서식 조각이 없다", page + 1))
}

/// 6쪽: 칸 문단의 첫 저장 줄(8257HU)은 공백 두 칸과 3×7 호수밀도 표뿐이고 둘째 줄이
/// 「2) 주택접도율 현황」이다. 한/글 2020 Print 는 표를 쪽 맨 위 첫 줄 자리에, 제목을 그
/// 아래에, 다음 주택접도율 표를 제목 아래에 둔다. 조각 아래 괘선은 마지막 글줄
/// 「5) 건축물의 노후·불량 등의 현황」 바로 아래다. 수정 전에는 첫 줄 자리를 비워 둔 채
/// 표를 제목 뒤에 다시 그렸고(제목 → 호수밀도 → 주택접도율), 칸 높이 측정도 표 높이를
/// 한 번 더 세어 조각 아래 괘선이 표 높이만큼 더 내려갔다.
#[test]
fn first_line_tac_table_owns_its_line_in_a_split_fragment() {
    let core = load();
    let page = nodes(&core, 5);
    let tables: Vec<&RenderNode> = page
        .iter()
        .filter(|n| {
            matches!(&n.node_type, RenderNodeType::Table(t) if t.row_count == 3 && t.col_count == 7)
        })
        .collect();
    assert_eq!(tables.len(), 1, "6쪽에 호수밀도 3×7 표 하나");
    let density = tables[0];
    let heading = page
        .iter()
        .find(|n| {
            matches!(n.node_type, RenderNodeType::TextLine(_))
                && line_text(n).contains("주택접도율 현황")
        })
        .expect("6쪽에 「2) 주택접도율 현황」 글줄");
    let road = page
        .iter()
        .find(|n| {
            matches!(&n.node_type, RenderNodeType::Table(t) if t.row_count == 2 && t.col_count == 4)
        })
        .expect("6쪽에 주택접도율 2×4 표");
    assert!(
        bottom(density) <= heading.bbox.y + 0.5,
        "호수밀도 표({:.1}..{:.1})는 제목 글줄({:.1}) 앞 첫 줄 자리에 있어야 한다",
        density.bbox.y,
        bottom(density),
        heading.bbox.y
    );
    assert!(
        bottom(heading) <= road.bbox.y + 0.5,
        "주택접도율 표({:.1})는 제목 글줄({:.1}) 뒤에 온다",
        road.bbox.y,
        bottom(heading)
    );

    let form = page
        .iter()
        .find(|n| {
            matches!(&n.node_type, RenderNodeType::Table(t)
                if t.row_count == 3 && t.col_count == 1 && t.cell_context.is_none())
        })
        .expect("6쪽 별지 제1호서식 조각");
    let last_text = page
        .iter()
        .filter(|n| {
            matches!(n.node_type, RenderNodeType::TextLine(_)) && !line_text(n).trim().is_empty()
        })
        .map(|n| bottom(n))
        .fold(f64::MIN, f64::max);
    assert!(
        bottom(form) - last_text < density.bbox.height,
        "조각 아래({:.1})와 마지막 글줄 아래({:.1})의 틈은 표 높이({:.1})를 한 번 더 센 값보다 작아야 한다",
        bottom(form),
        last_text,
        density.bbox.height
    );
}

/// 15→16쪽: 행 1 의 남은 상자(944.19px)는 남은 948.69px 에는 들지만 비끝 조각 닫는 선
/// (본문 아래 − 바깥 아래 여백 − 100HU = 943.59px)을 넘는다. 한/글 2020 은 마지막 빈 문단을
/// 16쪽 첫머리로 넘기고(저장 줄 vpos 0) 16쪽에서 행 1 을 닫은 뒤 행 2(용지 규격)를 잇는다.
/// 수정 전에는 15쪽이 행 1 을 끝까지 받아 16쪽에 행 2 만 남았다.
#[test]
fn row_crossing_the_closing_line_is_split_before_the_next_row() {
    let core = load();
    let (_, end15, _, end_cut15) = form1_fragment(&core, 14);
    let (start16, end16, start_cut16, _) = form1_fragment(&core, 15);
    assert_eq!(end15, 2, "15쪽은 행 1 을 담는다");
    assert!(
        end_cut15.iter().any(|units| *units > 0),
        "15쪽은 행 1 을 끝까지 받지 않고 내용 컷에서 끊는다: 끝 컷 {end_cut15:?}"
    );
    assert_eq!(
        (start16, end16),
        (1, 3),
        "16쪽은 행 1 의 나머지와 행 2 를 잇는다"
    );
    assert_eq!(start_cut16, end_cut15, "앞 조각의 끝 컷에서 잇는다");
    let page16 = core.extract_page_text_native(15).unwrap_or_default();
    assert!(
        page16.contains("백상지"),
        "16쪽에 행 2 「210㎜×297㎜ 백상지」"
    );
    assert!(
        !core
            .extract_page_text_native(14)
            .unwrap_or_default()
            .contains("백상지"),
        "행 2 는 15쪽에 오지 않는다"
    );
}

/// 18쪽(별지 제3호 서식): 바깥 7×5 표의 행 4 칸(폭 48102HU)에 든 성명·권리내역 중첩 표는
/// 들여쓰기 500HU 뒤에서 시작하고 폭이 47617HU 라 부모 셀 오른쪽 괘선을 약 4px 넘는다.
/// 호스트 저장 줄 폭은 46820HU 로 그 폭을 품지 않는다. 한/글 2020 Print 는 중첩 표의 가로선을
/// 부모 괘선(718px)에서 끊는다. 수정 전에는 셀 clip 을 중첩 표 오른쪽 괘선까지 넓혀 722px
/// 에 세로선이 하나 더 그려졌다.
#[test]
fn unreserved_nested_table_is_clipped_at_the_parent_cell() {
    let core = load();
    let page = nodes(&core, 17);
    let outer_cells: Vec<&RenderNode> = page
        .iter()
        .filter(|n| matches!(&n.node_type, RenderNodeType::TableCell(c) if c.col_span == 5 && c.row == 4))
        .collect();
    assert_eq!(outer_cells.len(), 1, "18쪽 바깥 표 행 4 칸 하나");
    let host = outer_cells[0];
    let grid_right = page
        .iter()
        .filter_map(|n| match &n.node_type {
            RenderNodeType::TableCell(c) if c.row == 0 && c.col == 4 && c.col_span == 1 => {
                Some(n.bbox.x + n.bbox.width)
            }
            _ => None,
        })
        .next()
        .expect("바깥 표 행 0 마지막 칸");
    let nested_right = host
        .children
        .iter()
        .filter(|n| matches!(n.node_type, RenderNodeType::Table(_)))
        .map(|n| n.bbox.x + n.bbox.width)
        .fold(f64::MIN, f64::max);
    assert!(
        nested_right > grid_right + 2.0,
        "전제: 중첩 표({nested_right:.1})는 부모 격자 오른쪽({grid_right:.1})을 넘는다"
    );
    assert!(
        host.bbox.x + host.bbox.width <= grid_right + 0.5,
        "행 4 칸 clip 오른쪽({:.1})은 부모 격자 오른쪽({grid_right:.1})을 넘지 않는다",
        host.bbox.x + host.bbox.width
    );
}

/// 독립 한컴 2020 Print 4·7쪽의 한점 리더와 전각 큰따옴표의 원 전진을 보존한다.
#[test]
fn nanum_myeongjo_missing_leader_and_fullwidth_quotes_keep_print_advances() {
    let core = load();
    let mut leaders = 0;
    let mut quotes = 0;
    for page in [3, 6] {
        let trace: serde_json::Value = serde_json::from_str(
            &core
                .get_font_decision_trace_native(page, r#"{"maxCharacters":4096}"#)
                .unwrap(),
        )
        .unwrap();
        for record in trace["records"].as_array().unwrap() {
            if record["document"]["face"] != "나눔명조" {
                continue;
            }
            let id = record["source"]["charShapeId"].as_u64().unwrap() as usize;
            let em = core.document().doc_info.char_shapes[id].base_size;
            let decision = &record["layoutMetric"];
            match record["source"]["codePoint"].as_u64() {
                Some(0x2024) => {
                    assert_eq!(decision["widthSource"], "metricGlyphFallback");
                    assert_eq!(decision["aliasResolvedFace"], "Haansoft Batang");
                    let advance = decision["baseAdvanceHwpunit"].as_f64().unwrap();
                    assert!((advance - f64::from(em) * 178.0 / 1024.0).abs() <= 1.0);
                    leaders += 1;
                }
                Some(0xF0852 | 0xF0853) => {
                    assert_eq!(decision["baseAdvanceHwpunit"], em);
                    quotes += 1;
                }
                _ => {}
            }
        }
    }
    assert_eq!((leaders, quotes), (9, 2));
}
