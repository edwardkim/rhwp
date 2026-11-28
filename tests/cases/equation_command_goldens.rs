//! 관계형과 고정형 검사 — 카탈로그의 소속·순서·수식 구조·쪽수.
//! 주석 갱신 2026-11-29T04:42:14+09:00.
//! 직전 파일 변경 2026-10-19 01:29:43 +0900, a76bec2c58282bf6932633a27da73892133a75aa.
//! 독립 한컴 Print PDF와 96 DPI·2px raw 실루엣을 비교했다.
//! 전 66쪽 Native 98.49% / fresh WASM 97.74%가 전쪽 최저값이다.
//! 대표 쪽의 Native/WASM 값은 9쪽 100.00%/100.00%, 12쪽 100.00%/100.00%, 24쪽 99.75%/99.79%, 49쪽 100.00%/100.00%, 65쪽 99.77%/100.00%다.
//! 전쪽 TSV와 대표 PNG는 mydocs/pr/assets/issue7445/subissue-completion/8046/에 보존한다.
//! 렌더링 소스 5e1a5bfb713306d2bbc0ff1a9d0ee167e5bd1ec9.
//! 이전 엔진 스냅샷 원문은 mydocs/pr/assets/issue7445/remaining-regressions-20261019/에 보존한다.

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::renderer::equation::layout::LayoutKind;
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use std::path::{Path, PathBuf};

const FIXTURE_ROOT: &str = "src/renderer/equation/fixtures";
const CATALOG_FILE: &str = "catalog.tsv";

/// M09-1 원본 31종 id. 확장 카탈로그가 이 집합을 반드시 포함한다.
const M09_1_IDS: &[&str] = &[
    "over_simple",
    "over_grouped",
    "over_nested",
    "over_glued_denom",
    "over_in_paren",
    "sqrt_ident",
    "sqrt_group",
    "sqrt_index_paren",
    "sqrt_index_brace",
    "root_ident",
    "root_group",
    "root_index",
    "matrix_2x2",
    "matrix_col",
    "matrix_row",
    "matrix_no_brace",
    "pmatrix_2x2",
    "pmatrix_1x1",
    "pmatrix_frac",
    "bmatrix_2x2",
    "bmatrix_identity",
    "bmatrix_1x2",
    "dmatrix_2x2",
    "dmatrix_col",
    "dmatrix_1x1",
    "eqalign_two",
    "eqalign_one",
    "eqalign_no_amp",
    "pile_center",
    "lpile_left",
    "rpile_right",
];

const REQUIRED_COMMANDS: &[&str] = &[
    "OVER", "SQRT", "ROOT", "MATRIX", "PMATRIX", "BMATRIX", "DMATRIX", "EQALIGN", "PILE",
];

struct GoldenCase {
    id: String,
    dir: String,
    command: String,
    honesty: String,
}

fn fixture_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(FIXTURE_ROOT)
}

fn catalog_path() -> PathBuf {
    fixture_root().join(CATALOG_FILE)
}

fn load_catalog() -> Vec<GoldenCase> {
    let raw = std::fs::read_to_string(catalog_path())
        .unwrap_or_else(|e| panic!("read catalog {}: {e}", catalog_path().display()));
    let mut cases = Vec::new();
    for (lineno, line) in raw.lines().enumerate() {
        let line = line.trim_end();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        assert_eq!(
            cols.len(),
            5,
            "catalog.tsv:{}: expected 5 TAB columns, got {}",
            lineno + 1,
            cols.len()
        );
        cases.push(GoldenCase {
            id: cols[0].to_string(),
            dir: cols[1].to_string(),
            command: cols[2].to_string(),
            honesty: cols[3].to_string(),
        });
    }
    cases
}

#[test]
fn equation_command_goldens_honesty_tags_are_known() {
    const KNOWN: &[&str] = &[
        "implemented",
        "implemented-variant",
        "root-aliases-sqrt",
        "pile-layout-as-row",
        "matrix-no-brace-empty",
        "missing-operand",
        "case-insensitive",
        "atop-vs-over",
        "latex-frac",
        "vmatrix-unimpl-text",
        "smallmatrix-unimpl-text",
        "ladder-fallback-matrix",
        "benzene-placeholder",
        "bigg-size-ignored",
        "choose-empty-top",
        "longdiv-simplified-row",
        "color-passthrough",
        "unknown-command-text",
        "cases-related",
        "rel-buildrel",
        "phantom-space",
        "latex-env-partial",
        "latex-space",
        "latex-text",
        "latex-stack",
        "limit-cmd",
        "left-script",
    ];
    let cases = load_catalog();
    assert!(
        cases.len() >= 200,
        "M09-g 카탈로그가 너무 작다 ({}건)",
        cases.len()
    );

    let m09_1: Vec<_> = cases.iter().filter(|c| c.dir == "m09_1").collect();
    assert_eq!(m09_1.len(), 31, "M09-1 원본 31종이 카탈로그에 없다");
    for id in M09_1_IDS {
        assert!(
            cases.iter().any(|c| c.id == *id && c.dir == "m09_1"),
            "M09-1 id {id} 가 카탈로그에 없다"
        );
    }
    for command in REQUIRED_COMMANDS {
        assert!(
            cases.iter().any(|c| c.command == *command),
            "명령 {command} 골든이 없다"
        );
    }
    let mut ids = cases.iter().map(|c| c.id.as_str()).collect::<Vec<_>>();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), cases.len(), "골든 id 가 중복된다");

    for case in &cases {
        assert!(
            KNOWN.contains(&case.honesty.as_str()),
            "{}: unknown honesty tag {}",
            case.id,
            case.honesty
        );
    }
    let expand = cases.iter().filter(|c| c.dir == "m09_expand").count();
    assert!(expand >= 160, "확장 골든이 부족하다 ({expand})");
}

const PRINT_CATALOG: &[u8] = include_bytes!(
    "../../mydocs/pr/assets/issue7445/remaining-regressions-20261019/catalog-full-scope/equation-command-catalog-generated-saved-2024.hwp"
);

fn visit_print_nodes<'a>(node: &'a RenderNode, nodes: &mut Vec<&'a RenderNode>) {
    match &node.node_type {
        RenderNodeType::Equation(_) => nodes.push(node),
        RenderNodeType::TextRun(run) if !run.text.trim().is_empty() => nodes.push(node),
        _ => {}
    }
    for child in &node.children {
        visit_print_nodes(child, nodes);
    }
}

#[test]
fn equation_command_catalog_preserves_hancom_print_order_and_calculus_structure() {
    let mut core = DocumentCore::from_bytes(PRINT_CATALOG).unwrap();
    core.set_hangul2024_compat(true);
    assert_eq!(core.page_count(), 66, "독립 한컴 Print의 전체 쪽수");

    let cases = load_catalog();
    assert_eq!(cases.len(), 259, "독립 Print의 번호가 붙은 수식 목록");
    let mut expected = cases.iter().enumerate();
    let mut pending = None;
    let mut count = 0;
    for page in 0..core.page_count() {
        let tree = core.build_page_render_tree(page).unwrap();
        let mut nodes = Vec::new();
        visit_print_nodes(&tree.root, &mut nodes);
        for node in nodes {
            match &node.node_type {
                RenderNodeType::TextRun(run) => {
                    assert!(pending.is_none(), "이전 항목의 수식이 빠졌다");
                    let (index, case) = expected.next().expect("Print 목록 밖의 제목");
                    assert_eq!(run.text.trim(), format!("{:03}: {}", index + 1, case.id));
                    pending = Some((page, node.bbox.y, run.para_index.unwrap(), &case.id));
                }
                RenderNodeType::Equation(eq) => {
                    let (heading_page, heading_y, heading_para, id) =
                        pending.take().expect("제목 없이 중복되거나 앞선 수식");
                    let section = eq.section_index.unwrap();
                    let paragraph = eq.para_index.unwrap();
                    let control = eq.control_index.unwrap();
                    assert!(paragraph > heading_para, "{id} 수식의 문단 소속");
                    let saved = &core.document().sections[section].paragraphs[paragraph].controls;
                    let Control::Equation(source) = &saved[control] else {
                        panic!("{id} 원본 수식 컨트롤의 소속이 어긋났다");
                    };
                    assert_eq!(eq.script, source.script);
                    if id == "rpile_eight_frac" {
                        // Print에서는 머리말만 앞쪽에 남고 긴 수식은 다음 쪽부터 시작한다.
                        assert_eq!(page, heading_page + 1);
                    } else {
                        assert_eq!(page, heading_page, "{id}가 제목의 쪽에서 벗어났다");
                        assert!(node.bbox.y > heading_y, "{id}가 제목 위에 나타났다");
                    }
                    match id.as_str() {
                        "over_empty_numer" => {
                            assert!(eq.svg_content.is_empty(), "왼쪽 인자가 빠진 분수의 잉크");
                        }
                        "over_simple" | "over_empty_denom" => {
                            let LayoutKind::Fraction { numer, denom, .. } = &eq.layout_box.kind
                            else {
                                panic!("{id} 분수 구조");
                            };
                            assert!(numer.y < denom.y);
                        }
                        "eqalign_six_over" => {
                            let LayoutKind::EqAlign { rows } = &eq.layout_box.kind else {
                                panic!("{id} 정렬 구조");
                            };
                            assert!(rows.windows(2).all(|pair| pair[0].0.y < pair[1].0.y));
                            assert!(rows.iter().all(|(left, _)| left.x == rows[0].0.x));
                        }
                        "bmatrix_eqalign_cell" => {
                            check_nested_alignment_matrix(&eq.layout_box.kind)
                        }
                        _ => {}
                    }
                    count += 1;
                }
                _ => unreachable!(),
            }
        }
    }
    assert!(pending.is_none() && expected.next().is_none());
    assert_eq!(count, cases.len());
}

fn check_nested_alignment_matrix(kind: &LayoutKind) {
    let LayoutKind::Row(items) = kind else {
        panic!("마지막 숫자는 닫힌 대괄호 바깥에 있다");
    };
    let [matrix, last] = items.as_slice() else {
        panic!("행렬과 뒤의 수식 항 하나가 있어야 한다");
    };
    let LayoutKind::Paren { body, .. } = &matrix.kind else {
        panic!("행렬의 대괄호가 보존되어야 한다");
    };
    let LayoutKind::Matrix { cells, .. } = &body.kind else {
        panic!("대괄호 안쪽 행렬");
    };
    let [first, second] = cells.as_slice() else {
        panic!("대괄호 안쪽은 두 행이다");
    };
    assert_eq!((first.len(), second.len()), (2, 2));
    assert!(first[0].y < second[0].y);
    assert!(last.x >= matrix.x + matrix.width);
}
