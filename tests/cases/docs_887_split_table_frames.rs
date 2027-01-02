//! 관계형·고정형. 문서 #887: 나뉜 표의 조각이 저장된 닫는 선까지 온전한 행을 채우는지, 호스트 줄을 앞 쪽에 두고 새 쪽에서 여는 표가 세로 오프셋을 다시 쓰지 않는지 검사한다. 행 소속과 이어짐은 관계형, 전체 쪽수와 인쇄본에서 잰 ±2px 좌표는 고정형이다.
//! 주석 갱신 2027-01-01T16:26:00+09:00 (새 파일).
//! 측정 2027-01-01, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! balance-account-manual.hwp: 전체 140쪽(한글 2020 인쇄본과 같음).
//!   대상 쪽 Native / fresh WASM: 44·45·60·61·121·122·123쪽 모두 100.00 / 100.00.
//!   전쪽 최저: Native 97.15(27쪽), fresh WASM 97.17(27쪽). 27쪽은 그러데이션 차이이며 이 검사의 대상이 아니다.
//! 증거: mydocs/pr/assets/issue_887_split_table_frames/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

const SAMPLE: &str = "samples/docs887/balance-account-manual.hwp";
/// 한글 2020 인쇄본의 쪽수.
const PRINTED_PAGES: u32 = 140;

/// 한 쪽에 있는 표 조각. 행은 그 쪽에 칸이 그려진 것만 센다.
#[derive(Debug)]
struct Fragment {
    top: f64,
    bottom: f64,
    rows: Vec<u16>,
}

fn open() -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut core = DocumentCore::from_bytes(&bytes).expect("open");
    core.set_hangul2024_compat(false);
    assert_eq!(core.page_count(), PRINTED_PAGES, "{SAMPLE}");
    core
}

fn fragment(core: &DocumentCore, page: u32, para: usize) -> Fragment {
    let tree = core.build_page_render_tree(page).expect("page");
    let mut stack: Vec<&RenderNode> = vec![&tree.root];
    let mut found = Vec::new();
    while let Some(node) = stack.pop() {
        if matches!(&node.node_type, RenderNodeType::Table(table) if table.para_index == Some(para))
        {
            let mut rows: Vec<u16> = node
                .children
                .iter()
                .filter_map(|child| match &child.node_type {
                    RenderNodeType::TableCell(cell) if cell.row_span == 1 => Some(cell.row),
                    _ => None,
                })
                .collect();
            rows.sort_unstable();
            rows.dedup();
            found.push(Fragment {
                top: node.bbox.y,
                bottom: node.bbox.y + node.bbox.height,
                rows,
            });
        } else {
            stack.extend(node.children.iter());
        }
    }
    assert_eq!(found.len(), 1, "{page}: {found:?}");
    found.remove(0)
}

fn near(actual: f64, printed: f64) {
    assert!((actual - printed).abs() <= 2.0, "{actual} / {printed}");
}

/// 호스트의 빈 줄만 43쪽에 남긴 표는 44쪽 위에서 열리고, 나뉜 끝 행이 쪽 아래 닫는 선까지 찬다.
/// 저장된 첫 조각 높이는 오프셋(436HU)을 쓴 자리에서 잰 값이라 그만큼 짧다.
#[test]
fn docs_887_first_fragment_regains_the_offset_spent_by_its_host_line() {
    let core = open();
    let first = fragment(&core, 43, 303);
    near(first.top, 160.2);
    near(first.bottom, 1005.8);
    // 나뉜 끝 행은 다음 쪽에서 이어진다.
    let next = fragment(&core, 44, 303);
    assert_eq!(first.rows.last(), Some(&38), "{first:?}");
    assert!(
        next.rows.contains(&38) && next.rows.contains(&39),
        "{next:?}"
    );
}

/// 나뉜 표의 끝 조각 뒤에 줄을 남기고 넘어온 통째 표도 새 쪽 위에서 오프셋(529HU) 없이 열린다.
#[test]
fn docs_887_whole_table_after_a_split_tail_opens_without_its_offset() {
    let core = open();
    let table = fragment(&core, 59, 353);
    assert!(table.rows.starts_with(&[0]) && table.rows.ends_with(&[30]));
    near(table.top, 160.2);
    near(table.bottom, 914.0);
}

/// 다음 문단의 저장 원점이 말하는 마지막 조각에 이르도록 앞 조각은 닫는 선까지 온전한 행만 받는다.
#[test]
fn docs_887_fragments_keep_the_row_boundaries_of_the_stored_last_fragment() {
    let core = open();
    for (page, rows, printed_bottom) in [
        (120, 44..93u16, None),
        (121, 93..142, Some(988.8)),
        (122, 142..161, Some(476.0)),
    ] {
        let part = fragment(&core, page, 646);
        near(part.top, 134.3);
        if let Some(bottom) = printed_bottom {
            near(part.bottom, bottom);
        }
        // 첫 행은 되풀이한 머리행이다.
        assert_eq!(part.rows[0], 0, "{part:?}");
        assert_eq!(part.rows[1..], rows.collect::<Vec<_>>(), "{page}");
    }
}
