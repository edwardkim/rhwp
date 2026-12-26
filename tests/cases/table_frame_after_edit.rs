//! 검사 유형 관계형·고정형. 편집과 재열기 전후의 본문 표 위치·폭을 비교하고 원본의 표 개수 8개와 26개를 확인한다.
//! 주석 갱신 2026-12-26T23:28:34+09:00.
//! 직전 파일 변경 2026-12-26T22:46:04+09:00 (`ea5ea3ba2784ec74f8772f3d6a2db9b094fb9148`).
//! 2026-12-26 통합 측정. 독립 한컴 인쇄본, 96 DPI, 색상 경계 보정 전 2px 이웃 raw 실루엣 일치율.
//! 원본에 글자를 입력했다가 삭제한 직후의 결과를 원본 인쇄본과 대조했다.
//! 원본 `samples/issue9817/18287769_food_truck_form.hwp`, 기준 `pdf/issue9817/18287769_food_truck_form-2020.pdf`.
//! 1쪽 Native 100.00% / fresh WASM 99.99% · 2쪽 Native 100.00% / fresh WASM 100.00%.
//! 전체 2쪽 최저 Native 100.00%(1쪽) / fresh WASM 99.99%(1쪽).
//! 원본 `samples/hwpx/hancom-hwp/hwpx-01.hwp`, 기준 `pdf/integration_10838_10875_20261226/hwpx-01-2024.pdf`.
//! 1쪽 Native 100.00% / fresh WASM 100.00%.
//! 전체 9쪽 최저 Native 99.20%(9쪽) / fresh WASM 99.23%(9쪽).
//! 표 앞에 빈 문단을 추가한 뒤 HWPX로 저장하고 다시 연 결과는 `pdf/integration_10838_10875_20261226/form-before-2020.pdf`와 대조했다.
//! 1쪽 Native 100.00% / fresh WASM 99.99%, 전체 3쪽 최저 Native 100.00%(1쪽) / fresh WASM 99.99%(1쪽).
//! 입력별 근거 `mydocs/pr/assets/integration_10838_10875_20261226/form-evidence/README.md` 및 `mydocs/pr/assets/integration_10838_10875_20261226/format-conversion/cross-format.tsv`.
//! 아래는 원 PR의 측정 이력이다. 보도자료의 한글 2022 출력은 이번 판정에 사용하지 않았다.
//!
//! 관계형: 다른 문단을 편집해도 저장 줄이 그대로인 표는 연 자리와, 저장해 다시 연 자리에 남는다.
//! 주석 갱신: 2026-12-26 08:39 KST (UTC+09:00).
//! 측정일 2026-12-26, `scripts/visual_sweep.py --silhouette-only`의 색상 경계 보정 전 2px 실루엣 일치율, 96 DPI.
//! 글자 하나를 넣었다 지운 뒤의 출력을 원본의 한컴 PDF와 비교했다. 내용이 원본과 같으므로 기준이 된다.
//!
//! `samples/issue9817/18287769_food_truck_form.hwp`(넷째 문단 편집), 기준
//! `pdf/issue9817/18287769_food_truck_form-2020.pdf`(한컴 2020 Print, 전체 2쪽).
//! 1쪽 Native 98.88% / fresh WASM 98.89%, 2쪽 Native 99.89% / fresh WASM 99.89%. 전쪽 최저는 1쪽.
//!
//! `samples/hwpx/hancom-hwp/hwpx-01.hwp`(일곱째 문단 편집), 기준
//! `pdf/hwpx/hancom-hwp/hwpx-01-hwp-2020.pdf`(`Creator: Hwp 2022`, 전체 9쪽).
//! 1쪽 Native 99.93% / fresh WASM 99.93%. 전쪽 최저 Native 98.59% / fresh WASM 98.62%, 둘 다 9쪽.
//!
//! 근거: `mydocs/pr/assets/table-frame-after-edit/README.md`.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/issue9817/18287769_food_truck_form.hwp";
/// 칸에 1단 단 정의가 든 표가 있는 문서.
const COLUMN_DEF_SAMPLE: &str = "samples/hwpx/hancom-hwp/hwpx-01.hwp";

/// 본문 표의 쪽, 문단, 컨트롤, 위끝.
type TableTops = Vec<(u32, Option<usize>, Option<usize>, f64)>;

fn collect(node: &RenderNode, page: u32, tops: &mut TableTops) {
    if let RenderNodeType::Table(table) = &node.node_type {
        tops.push((page, table.para_index, table.control_index, node.bbox.y));
        return;
    }
    for child in &node.children {
        collect(child, page, tops);
    }
}

fn table_tops(core: &DocumentCore) -> TableTops {
    let mut tops = Vec::new();
    for page in 0..core.page_count() {
        let tree = core.build_page_render_tree(page).expect("렌더 트리");
        collect(&tree.root, page, &mut tops);
    }
    tops
}

fn open(bytes: &[u8]) -> DocumentCore {
    DocumentCore::from_bytes(bytes).expect("문서 열기")
}

fn sample() -> DocumentCore {
    sample_at(SAMPLE)
}

fn sample_at(relative: &str) -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    open(&std::fs::read(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display())))
}

/// 첫 본문 문단. 앞의 세 문단은 표만 있는 빈 문단이다.
const BODY: usize = 3;

fn assert_same_tops(actual: &TableTops, expected: &TableTops, what: &str) {
    assert_eq!(actual.len(), expected.len(), "{what}: 표 수");
    for (a, e) in actual.iter().zip(expected) {
        assert!(
            (a.0, a.1, a.2) == (e.0, e.1, e.2) && (a.3 - e.3).abs() <= 0.1,
            "{what}: {a:?}, 기대 {e:?}"
        );
    }
}

/// 넣은 글자를 도로 지우면 내용이 원본과 같으므로 표의 자리도 원본과 같아야 한다.
#[test]
fn tables_return_to_their_opened_places_after_an_undone_edit() {
    for (path, para, tables) in [(SAMPLE, BODY, 8), (COLUMN_DEF_SAMPLE, 6, 26)] {
        let mut core = sample_at(path);
        let opened = table_tops(&core);
        assert_eq!(opened.len(), tables, "{path}: 본문 표 수");

        core.insert_text_native(0, para, 0, "가").expect("입력");
        core.delete_text_native(0, para, 0, 1).expect("삭제");

        assert_same_tops(&table_tops(&core), &opened, path);
    }
}

/// 편집한 화면과, 그 문서를 저장해 다시 연 화면에서 표가 같은 자리에 있어야 한다. 편집한 문단
/// 앞의 표는 움직이지 않고, 문단이 길어지면 뒤의 표는 그만큼 내려간다.
#[test]
fn edited_tables_match_the_saved_and_reopened_document() {
    type Edit = fn(&mut DocumentCore);
    let edits: [(&str, Edit); 3] = [
        ("글자 입력", |core| {
            core.insert_text_native(0, BODY, 0, "가").expect("입력");
        }),
        ("여러 줄 입력", |core| {
            let text = "가나다라 ".repeat(40);
            core.insert_text_native(0, BODY, 0, &text).expect("입력");
        }),
        ("문단 나누기", |core| {
            core.split_paragraph_native(0, BODY, 0, None)
                .expect("나누기");
        }),
    ];
    for (what, edit) in edits {
        let mut core = sample();
        let opened = table_tops(&core);
        edit(&mut core);
        let edited = table_tops(&core);
        let saved = core.export_hwp_with_adapter().expect("HWP 저장");

        assert_same_tops(&edited, &table_tops(&open(&saved)), what);
        assert_same_tops(&edited[..3].to_vec(), &opened[..3].to_vec(), what);
        assert!(
            edited[3].3 > opened[3].3 + 10.0,
            "{what}: 뒤의 표가 내려간다"
        );
    }
}

/// 표를 가진 빈 문단 앞에 줄이 생기면 저장 프레임은 더는 맞지 않는다. 표가 새 줄 아래로 내려간다.
#[test]
fn table_moves_down_when_a_line_is_added_before_it() {
    let mut core = sample();
    let opened = table_tops(&core);
    let anchor = &core.document().sections[0].paragraphs[0].line_segs[0];
    let advance = rhwp::renderer::hwpunit_to_px(anchor.line_height + anchor.line_spacing, 96.0);
    core.split_paragraph_native(0, 0, 0, None).expect("나누기");
    let edited = table_tops(&core);
    let saved = core.export_hwp_with_adapter().expect("HWP 저장");

    assert_same_tops(&edited, &table_tops(&open(&saved)), "앞 줄 추가");
    let hwpx = core.export_hwpx_native().expect("HWPX 저장");
    let converted = open(&hwpx);
    assert_same_tops(
        &edited,
        &table_tops(&converted),
        "앞 줄 추가 후 HWPX 재열기",
    );
    let hwp = converted.export_hwp_with_adapter().expect("HWP 재저장");
    assert_same_tops(&edited, &table_tops(&open(&hwp)), "HWPX에서 HWP로 복귀");
    assert!(
        (edited[1].3 - opened[1].3 - advance).abs() <= 0.1,
        "표 뒤 빈 줄의 앞 간격을 다시 더하지 않는다"
    );
}
/// 전폭 인라인 표 앞에 한 줄이나 여러 줄을 넣어도 표 아래 글의 줄 경계와
/// 각 줄의 높이는 변하지 않는다. 저장본도 같은 UTF-16 경계를 가져야 한다.
#[test]
fn inserted_prefix_preserves_full_width_table_suffix_rows() {
    fn suffix(core: &DocumentCore, prefix: u32) -> Vec<(u32, i32, i32)> {
        let para = &core.document().sections[0].paragraphs[BODY];
        para.line_segs
            .iter()
            .filter(|line| line.text_start > prefix)
            .map(|line| {
                (
                    line.text_start - prefix,
                    line.line_height,
                    line.line_spacing,
                )
            })
            .collect()
    }
    for text in ["가".to_string(), "가나다라 ".repeat(40)] {
        let mut core = sample();
        let expected = suffix(&core, 0);
        assert!(!expected.is_empty());
        let prefix = text.encode_utf16().count() as u32;
        core.insert_text_native(0, BODY, 0, &text).unwrap();
        assert_eq!(suffix(&core, prefix), expected, "편집 직후");
        let saved = core.export_hwp_with_adapter().unwrap();
        assert_eq!(suffix(&open(&saved), prefix), expected, "저장 후 재열기");
    }
}

/// 처리절차 표가 다음 쪽으로 넘어가도, 여백용 끝 칸을 제외한 열의 너비는
/// 표에 적힌 너비로 닫힌다. 칸 안 글자와 수직 괘선이 같은 경계를 사용한다.
#[test]
fn nested_flowchart_keeps_nonempty_columns_when_only_tail_space_overflows() {
    use rhwp::model::control::Control;
    fn check(core: &DocumentCore) {
        let chart = core.document().sections[0]
            .paragraphs
            .iter()
            .flat_map(|p| &p.controls)
            .filter_map(|c| match c {
                Control::Table(t) => Some(t),
                _ => None,
            })
            .flat_map(|t| &t.cells)
            .flat_map(|cell| &cell.paragraphs)
            .flat_map(|p| &p.controls)
            .find_map(|c| match c {
                Control::Table(t)
                    if t.cells.iter().any(|cell| {
                        cell.paragraphs
                            .iter()
                            .any(|p| p.text.contains("신고서 작성"))
                    }) =>
                {
                    Some(t)
                }
                _ => None,
            })
            .expect("중첩 처리절차 표");
        let tree = core.build_page_render_tree(1).unwrap();
        let mut tables = Vec::new();
        fn collect<'a>(node: &'a RenderNode, tables: &mut Vec<&'a RenderNode>) {
            if matches!(node.node_type, RenderNodeType::Table(_)) {
                tables.push(node);
            }
            for child in &node.children {
                collect(child, tables);
            }
        }
        collect(&tree.root, &mut tables);
        let row = tables.iter().find(|node| {
            matches!(&node.node_type, RenderNodeType::Table(t) if t.col_count == chart.col_count)
        }).expect("2쪽의 처리절차 표");
        let mut checked = 0;
        for node in &row.children {
            let RenderNodeType::TableCell(cell) = &node.node_type else {
                continue;
            };
            if cell.row != 0 || cell.col + 1 == chart.col_count {
                continue;
            }
            let declared = chart
                .cells
                .iter()
                .find(|c| c.row == cell.row && c.col == cell.col)
                .unwrap();
            let expected = rhwp::renderer::hwpunit_to_px(declared.width as i32, 96.0);
            assert!((node.bbox.width - expected).abs() < 0.1, "열 {}", cell.col);
            checked += 1;
        }
        assert_eq!(checked, chart.col_count - 1);
    }
    let mut core = sample();
    core.insert_text_native(0, BODY, 0, &"가나다라 ".repeat(40))
        .unwrap();
    check(&core);
    check(&open(&core.export_hwp_with_adapter().unwrap()));
}
