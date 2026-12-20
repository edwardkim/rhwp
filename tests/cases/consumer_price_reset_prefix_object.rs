//! 관계형·고정형: 실제 원본 및 독립 기대값 검증.
//! 주석 갱신: 2026-12-20 21:57 KST (+0900). 이전 변경: 새 파일.
//! 측정일 2026-12-20, 96 DPI Visual Sweep raw 실루엣: pr10564, Native 2쪽 최저 98.47%, fresh WASM 2쪽 최저 98.47%.
//! Native 쪽별 점수: 99.77, 98.47%.
//! WASM 쪽별 점수: 99.78, 98.47%.
//! Native 근거: mydocs/pr/assets/issues-oldest-batch11-20261220/pr10564/native/silhouette.tsv.
//! WASM 근거: mydocs/pr/assets/issues-oldest-batch11-20261220/pr10564/wasm/silhouette.tsv.
//!
//! 관계형·고정형 회귀. 저장 리셋 앞 줄에 앵커된 문단 기준 자리차지 도형은 그 줄과 함께 앞 쪽에 남는다.
//! 주석 갱신: 2026-12-20 14:37 KST (새 파일)
//!
//! 입력: `samples/consumer-price-proposal/notice.hwpx` (SHA-256 `dc61b37785db1b505958ca183ccc08b399d7ad16a01fd30507a9e4843a30d297`,
//! 10k 코퍼스 `korea_downloads/농림축산식품부/156746464_…보도 참고자료(2.27. 10시).hwpx` 와 같은 바이트).
//! 기준: 한컴 2024 Print `pdf/consumer-price-proposal/notice.pdf` (`Hwp 2024 13.0.0.564`, Hancom PDF 1.3.0.404,
//! SHA-256 `57ca0303b1abaf2420b39e76c38d488ce4516383d9f4f4fb05ce26e556860c9b`, 2쪽).
//! 수정 전(devel `25f767ea95`) rhwp 는 3쪽: 리셋 앞 TAC 줄 fit 이 앞선 컨트롤에 비TAC 도형이 있으면
//! 적용되지 않아 문단 전체 높이로 판정, 문단 10 이 2쪽으로 넘어가 로고만 있는 쪽이 생겼다.
//! - 관계형: 로고 도형은 1쪽 담당 부서 표 아래에 있고 2쪽에 다시 그려지지 않는다. 2쪽은 「참 고」 표,
//!   배너 표 순서이며 배너는 「참 고」 표 아래에서 시작한다.
//! - 고정형: 전체 쪽수 2(독립 한컴 Print PDF).
//!
//! 측정: 2026-12-20, `scripts/visual_sweep.py --silhouette-only --compat 2024 --dpi 96 --font-path ttfs/opensource`
//! (`silhouette_raw_match_percent`, 색상 경계 보정 전 2px 내용 실루엣). 수정 source(`25f767ea95` + tac_fit 변경).
//! - 1쪽: Native 99.76, fresh WASM 99.69. 2쪽: Native 98.47, fresh WASM 98.47(배너 그림 래스터 농도 차이).
//! - 전체 2쪽(한컴 Print 와 같음). 전쪽 최저 Native 98.47·WASM 98.47.
//! - 증거: `mydocs/pr/assets/consumer-price-proposal/{native,wasm}.tsv`, 대표 review·overlay PNG.
use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};

/// 최상위 개체(문단, 컨트롤, 위끝, 아래끝): 표와 사각형 도형.
type Boxes = Vec<(usize, usize, f64, f64)>;

fn collect(node: &RenderNode, in_table: bool, tables: &mut Boxes, shapes: &mut Boxes) {
    let mut inside = in_table;
    let bottom = node.bbox.y + node.bbox.height;
    match &node.node_type {
        RenderNodeType::Table(table) => {
            if !in_table {
                if let (Some(para), Some(control)) = (table.para_index, table.control_index) {
                    tables.push((para, control, node.bbox.y, bottom));
                }
            }
            inside = true;
        }
        RenderNodeType::Rectangle(shape) if !in_table => {
            if let (Some(para), Some(control)) = (shape.para_index, shape.control_index) {
                shapes.push((para, control, node.bbox.y, bottom));
            }
        }
        _ => {}
    }
    for child in &node.children {
        collect(child, inside, tables, shapes);
    }
}

fn page(core: &DocumentCore, index: u32) -> (Boxes, Boxes) {
    let tree = core.build_page_render_tree(index).unwrap();
    let (mut tables, mut shapes) = (Vec::new(), Vec::new());
    collect(&tree.root, false, &mut tables, &mut shapes);
    tables.sort_by(|a, b| a.2.total_cmp(&b.2));
    (tables, shapes)
}

fn core() -> DocumentCore {
    DocumentCore::from_bytes(include_bytes!(
        "../../samples/consumer-price-proposal/notice.hwpx"
    ))
    .unwrap()
}

/// 문단 10 은 저장 줄 0(vpos 68684, 문단 기준 자리차지 로고 도형)과 줄 1(vpos 0 리셋,
/// 글자처럼 취급한 「참 고」 표)을 가진다. 한컴 2024 Print 는 로고를 1쪽 담당 부서 표 아래에,
/// 「참 고」 표와 배너 표를 2쪽에 둔다.
#[test]
fn logo_before_stored_reset_stays_under_contact_table_and_banner_opens_page_two() {
    let core = core();
    assert_eq!(core.page_count(), 2, "한컴 인쇄본과 같은 두 쪽");

    let (first_tables, first_shapes) = page(&core, 0);
    let contact = first_tables
        .iter()
        .find(|t| t.0 == 9 && t.1 == 0)
        .expect("1쪽 담당 부서 표");
    let logo = first_shapes
        .iter()
        .find(|s| s.0 == 10 && s.1 == 0)
        .expect("로고 도형은 1쪽에 남는다");
    assert!(
        logo.2 + 0.5 >= contact.3,
        "로고는 담당 부서 표 아래: 표 아래끝 {:.2}, 로고 위끝 {:.2}",
        contact.3,
        logo.2
    );
    assert!(
        first_tables.iter().all(|t| t.0 != 10 && t.0 != 11),
        "리셋 줄의 표와 배너 표는 1쪽에 없다: {first_tables:?}"
    );

    let (second_tables, second_shapes) = page(&core, 1);
    assert!(
        second_shapes.iter().all(|s| s.0 != 10),
        "로고는 2쪽에 다시 그려지지 않는다: {second_shapes:?}"
    );
    let order: Vec<_> = second_tables.iter().map(|t| (t.0, t.1)).collect();
    assert_eq!(
        order,
        vec![(10, 1), (11, 0)],
        "2쪽은 「참 고」 표, 배너 표 순서"
    );
    assert!(
        second_tables[0].3 <= second_tables[1].2 + 0.5,
        "배너 표는 「참 고」 표 아래에서 시작한다: {second_tables:?}"
    );
}
