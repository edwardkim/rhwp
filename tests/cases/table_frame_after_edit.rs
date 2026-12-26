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
    core.split_paragraph_native(0, 0, 0, None).expect("나누기");
    let edited = table_tops(&core);
    let saved = core.export_hwp_with_adapter().expect("HWP 저장");

    assert_same_tops(&edited, &table_tops(&open(&saved)), "앞 줄 추가");
    assert!(edited[1].3 > opened[1].3 + 10.0, "표가 새 줄만큼 내려간다");
}
