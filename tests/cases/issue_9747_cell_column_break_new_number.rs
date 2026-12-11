//! 관계형·고정형. #9747 표 셀(중첩 표 포함) 문단의 단 나누기·새 번호 경로 API.
//! 주석 갱신 2026-12-11 KST (+0900). 직전 파일 변경 33e8a5a184 2026-12-11T09:14:42+09:00.
//! 조판 출력을 바꾸지 않는 편집 API 계약이라 Native/fresh WASM 시각 수치는 비대상이다.
//! 고정형 기대값은 한/글 2022가 같은 조작으로 저장한 HWPX(`tests/fixtures/issue_9747/hancom2022_*`)의
//! 셀 XML이다. 새 문서의 2×2 표 A1 셀 「n11」에서 `n` 뒤에 (1) 단 나누기(BreakColumn)
//! (2) 새 번호(쪽 번호, 5부터)를 넣고 저장했다. 셀 문단이 `n` / `11` 로 나뉘고 둘째 문단에
//! `columnBreak="1"`, 또는 같은 문단 `n` 과 `11` 사이에 `<hp:newNum num="5" numType="PAGE"/>`가 있다.
//! 관계형 검사는 표 밖 본문·다른 셀의 글이 그대로인지와 편집 → 저장 → 다시 열기 → 재저장 →
//! 다시 열기(HWP·HWPX) 뒤에도 같은 셀 문단에 남는지를 본다. 중첩 표 입력
//! `nested_table_cells.hwpx`는 한/글 2022로 만든 바깥 2×2 표의 셀 0 안에 3×3 표가 있고,
//! 글은 셀 이름(`n00`…`n22`)뿐이다.
//! 리뷰 보완(인라인 개체가 든 셀): 대상 셀 문단 맨 앞에 글자처럼 취급한 수식을 붙여 `[수식]n11`로
//! 만든다. Studio 캐럿은 수식도 한 칸으로 세므로 끝은 4, 수식 직후는 1이다. 관계형 검사로 그 캐럿이
//! 수식·글·새 번호(또는 단 나누기)의 순서와 셀 문단 소속을 맞게 만드는지 보고, 수식 없는 대조군은
//! 같은 경계(끝 3, 맨 앞 0)를 본다. 조판 출력은 바꾸지 않아 시각 수치는 비대상이다.

#![cfg(not(target_arch = "wasm32"))]

use std::io::Read;

use rhwp::document_core::DocumentCore;
use rhwp::model::control::{AutoNumberType, Control};
use rhwp::model::paragraph::{ColumnBreakType, Paragraph};

type CellPath = Vec<(usize, usize, usize)>;

const TARGET: &str = "n11";

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(format!(
        "{}/tests/fixtures/issue_9747/{name}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn section_xml(hwpx: &[u8]) -> String {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(hwpx)).expect("HWPX zip");
    let mut xml = String::new();
    zip.by_name("Contents/section0.xml")
        .expect("section0.xml")
        .read_to_string(&mut xml)
        .unwrap();
    xml
}

/// 안쪽에 다른 셀이 없는 `<hp:tc>` 본문들.
fn innermost_cells(xml: &str) -> Vec<&str> {
    let mut cells = Vec::new();
    let mut stack = Vec::new();
    let mut i = 0;
    while i < xml.len() {
        let rest = &xml[i..];
        if rest.starts_with("<hp:tc ") || rest.starts_with("<hp:tc>") {
            stack.push((i, false));
            i += 6;
        } else if rest.starts_with("</hp:tc>") {
            let (start, has_child) = stack.pop().expect("짝 없는 </hp:tc>");
            if let Some(parent) = stack.last_mut() {
                parent.1 = true;
            }
            if !has_child {
                cells.push(&xml[start..i]);
            }
            i += 8;
        } else {
            i += rest.chars().next().unwrap().len_utf8();
        }
    }
    cells
}

/// 셀 XML의 문단 경계·글·새 번호를 차례로 적는다.
/// `P0`/`P1` = 문단(`columnBreak` 값), `T(..)` = `<hp:t>` 글, `NEWNUM(num,type)`, `EQ` = 수식.
fn cell_tokens(cell: &str) -> Vec<String> {
    let attr = |tag: &str, name: &str| -> String {
        let key = format!("{name}=\"");
        tag.find(&key)
            .map(|at| {
                let value = &tag[at + key.len()..];
                value[..value.find('"').unwrap()].to_string()
            })
            .unwrap_or_default()
    };
    let mut tokens = Vec::new();
    let mut i = 0;
    while let Some(at) = cell[i..].find('<') {
        let start = i + at;
        let end = start + cell[start..].find('>').expect("닫히지 않은 태그");
        let tag = &cell[start..=end];
        if tag.starts_with("<hp:p ") {
            tokens.push(format!("P{}", attr(tag, "columnBreak")));
        } else if tag == "<hp:t>" {
            let close = end + cell[end..].find("</hp:t>").expect("</hp:t>");
            tokens.push(format!("T({})", &cell[end + 1..close]));
        } else if tag.starts_with("<hp:newNum ") {
            tokens.push(format!(
                "NEWNUM({},{})",
                attr(tag, "num"),
                attr(tag, "numType")
            ));
        } else if tag.starts_with("<hp:equation ") {
            tokens.push("EQ".to_string());
        }
        i = end + 1;
    }
    tokens
}

/// 글을 이어 붙이면 `text`인 가장 안쪽 셀의 토큰.
fn target_cell_tokens(hwpx: &[u8]) -> Vec<String> {
    let xml = section_xml(hwpx);
    let found: Vec<Vec<String>> = innermost_cells(&xml)
        .into_iter()
        .map(cell_tokens)
        .filter(|tokens| {
            tokens
                .iter()
                .filter_map(|t| t.strip_prefix("T(")?.strip_suffix(')'))
                .collect::<String>()
                == TARGET
        })
        .collect();
    assert_eq!(found.len(), 1, "「{TARGET}」 셀은 하나: {found:?}");
    found.into_iter().next().unwrap()
}

/// 한/글 2022 저장본의 셀 토큰(독립 기대값).
fn hancom_tokens(name: &str) -> Vec<String> {
    target_cell_tokens(&fixture(name))
}

/// 본문 문단 `parent`의 셀 경로 중 문단 글이 `TARGET`인 곳.
fn find_target(core: &DocumentCore) -> (usize, CellPath) {
    fn walk(paras: &[Paragraph], path: &mut CellPath) -> bool {
        for (cpi, para) in paras.iter().enumerate() {
            if !path.is_empty() && para.text == TARGET {
                path.last_mut().unwrap().2 = cpi;
                return true;
            }
            for (ci, ctrl) in para.controls.iter().enumerate() {
                if let Control::Table(table) = ctrl {
                    if let Some(last) = path.last_mut() {
                        last.2 = cpi;
                    }
                    for (cell_idx, cell) in table.cells.iter().enumerate() {
                        path.push((ci, cell_idx, 0));
                        if walk(&cell.paragraphs, path) {
                            return true;
                        }
                        path.pop();
                    }
                }
            }
        }
        false
    }
    for (pi, para) in core.document().sections[0].paragraphs.iter().enumerate() {
        let mut path = Vec::new();
        if walk(std::slice::from_ref(para), &mut path) {
            return (pi, path);
        }
    }
    panic!("「{TARGET}」 셀 문단 없음");
}

/// 경로 끝 셀의 문단들.
fn cell_paragraphs<'a>(
    core: &'a DocumentCore,
    parent: usize,
    path: &[(usize, usize, usize)],
) -> &'a [Paragraph] {
    let mut para = &core.document().sections[0].paragraphs[parent];
    for (depth, &(ci, cell, cpi)) in path.iter().enumerate() {
        let Control::Table(table) = &para.controls[ci] else {
            panic!("경로 {depth}: 표가 아님");
        };
        let paras = &table.cells[cell].paragraphs;
        if depth + 1 == path.len() {
            return paras;
        }
        para = &paras[cpi];
    }
    unreachable!()
}

/// 표 밖 본문 글과, 대상 셀을 뺀 모든 셀 문단 글(문서 차례).
fn untouched_text(core: &DocumentCore) -> (Vec<String>, Vec<String>) {
    fn walk(paras: &[Paragraph], out: &mut Vec<String>) {
        for para in paras {
            for ctrl in &para.controls {
                if let Control::Table(table) = ctrl {
                    for cell in &table.cells {
                        let joined: String =
                            cell.paragraphs.iter().map(|p| p.text.as_str()).collect();
                        if joined != TARGET {
                            out.extend(cell.paragraphs.iter().map(|p| p.text.clone()));
                        }
                        walk(&cell.paragraphs, out);
                    }
                }
            }
        }
    }
    let paras = &core.document().sections[0].paragraphs;
    let mut cells = Vec::new();
    walk(paras, &mut cells);
    (paras.iter().map(|p| p.text.clone()).collect(), cells)
}

/// 새 문서의 2×2 표 A1 셀에 「n11」 — 한/글 실측과 같은 출발점.
fn blank_doc_with_table() -> DocumentCore {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    let table: serde_json::Value =
        serde_json::from_str(&core.create_table_native(0, 0, 0, 2, 2).unwrap()).unwrap();
    let pi = table["paraIdx"].as_u64().unwrap() as usize;
    let ci = table["controlIdx"].as_u64().unwrap() as usize;
    core.insert_text_in_cell_native(0, pi, ci, 0, 0, 0, TARGET)
        .unwrap();
    core
}

fn nested_doc() -> DocumentCore {
    DocumentCore::from_bytes(&fixture("nested_table_cells.hwpx")).expect("중첩 표 견본")
}

/// 편집 → 저장 → 다시 열기 → 재저장 → 다시 열기를 HWP·HWPX 각각 한다.
/// 각 단계의 문서에서 `check`를 부르고, 마지막 문서를 HWPX로 내보낸 셀 토큰도 돌려준다.
fn round_trips(core: &DocumentCore, check: impl Fn(&str, &DocumentCore)) -> Vec<Vec<String>> {
    let mut tokens = Vec::new();
    for format in ["hwp", "hwpx"] {
        let save = |doc: &DocumentCore| match format {
            "hwp" => doc.export_hwp_native().unwrap(),
            _ => doc.export_hwpx_native().unwrap(),
        };
        let first = DocumentCore::from_bytes(&save(core))
            .unwrap_or_else(|e| panic!("{format} 다시 열기: {e:?}"));
        check(&format!("{format} 1회"), &first);
        let second = DocumentCore::from_bytes(&save(&first))
            .unwrap_or_else(|e| panic!("{format} 재저장 뒤 다시 열기: {e:?}"));
        check(&format!("{format} 2회"), &second);
        tokens.push(target_cell_tokens(&second.export_hwpx_native().unwrap()));
    }
    tokens
}

fn check_column_break(
    label: &str,
    core: &DocumentCore,
    before: &(Vec<String>, Vec<String>),
    expected: &[&str],
) {
    let (parent, path) = find_split_target(core);
    let paras = cell_paragraphs(core, parent, &path);
    let texts: Vec<String> = paras.iter().map(marked).collect();
    assert_eq!(texts, expected, "{label}: 셀 문단이 캐럿 자리에서 나뉨");
    assert_eq!(
        paras[0].column_type,
        ColumnBreakType::None,
        "{label}: 앞 문단"
    );
    assert_eq!(
        paras[1].column_type,
        ColumnBreakType::Column,
        "{label}: 뒤 문단에 단 나누기"
    );
    assert_eq!(
        &untouched_text(core),
        before,
        "{label}: 본문·다른 셀 그대로"
    );
}

/// 나뉜 뒤의 대상 셀(문단 글 「n」 다음 「11」) 경로.
fn find_split_target(core: &DocumentCore) -> (usize, CellPath) {
    fn walk(paras: &[Paragraph], path: &mut CellPath) -> bool {
        for (cpi, para) in paras.iter().enumerate() {
            for (ci, ctrl) in para.controls.iter().enumerate() {
                if let Control::Table(table) = ctrl {
                    if let Some(last) = path.last_mut() {
                        last.2 = cpi;
                    }
                    for (cell_idx, cell) in table.cells.iter().enumerate() {
                        let joined: String =
                            cell.paragraphs.iter().map(|p| p.text.as_str()).collect();
                        path.push((ci, cell_idx, 0));
                        if joined == TARGET {
                            return true;
                        }
                        if walk(&cell.paragraphs, path) {
                            return true;
                        }
                        path.pop();
                    }
                }
            }
        }
        false
    }
    for (pi, para) in core.document().sections[0].paragraphs.iter().enumerate() {
        let mut path = Vec::new();
        if walk(std::slice::from_ref(para), &mut path) {
            return (pi, path);
        }
    }
    panic!("대상 셀 없음");
}

fn page_new_numbers(para: &Paragraph) -> Vec<u16> {
    para.controls
        .iter()
        .filter_map(|c| match c {
            Control::NewNumber(n) if n.number_type == AutoNumberType::Page => Some(n.number),
            _ => None,
        })
        .collect()
}

fn check_new_number(
    label: &str,
    core: &DocumentCore,
    before: &(Vec<String>, Vec<String>),
    expected: &str,
) {
    let (parent, path) = find_target(core);
    let paras = cell_paragraphs(core, parent, &path);
    assert_eq!(paras.len(), 1, "{label}: 셀 문단 수 그대로");
    assert_eq!(paras[0].text, TARGET, "{label}: 셀 글 그대로");
    assert_eq!(marked(&paras[0]), expected, "{label}: 수식·글·새 번호 차례");
    assert_eq!(
        page_new_numbers(&paras[0]),
        [5],
        "{label}: 그 셀 문단에 쪽 새 번호 5"
    );
    let body: Vec<u16> = core.document().sections[0]
        .paragraphs
        .iter()
        .flat_map(page_new_numbers)
        .collect();
    assert!(body.is_empty(), "{label}: 본문 문단에는 없음");
    assert_eq!(
        &untouched_text(core),
        before,
        "{label}: 본문·다른 셀 그대로"
    );
}

const COLUMN_BREAK_TOKENS: [&str; 4] = ["P0", "T(n)", "P1", "T(11)"];
const NEW_NUMBER_TOKENS: [&str; 4] = ["P0", "T(n)", "NEWNUM(5,PAGE)", "T(11)"];

/// 한/글 저장본이 위 기대값을 실제로 담고 있다(기대값의 출처 확인).
#[test]
fn hancom_reference_cells_hold_expected_xml() {
    assert_eq!(
        hancom_tokens("hancom2022_cell_column_break.hwpx"),
        COLUMN_BREAK_TOKENS
    );
    assert_eq!(
        hancom_tokens("hancom2022_cell_new_number.hwpx"),
        NEW_NUMBER_TOKENS
    );
}

/// 표 셀 단 나누기: 한/글 2022와 같은 셀 XML, 본문 문단은 나뉘지 않는다.
#[test]
fn column_break_by_path_matches_hancom_in_table_cell() {
    for (label, mut core) in [
        ("깊이 1", blank_doc_with_table()),
        ("중첩 표", nested_doc()),
    ] {
        let before = untouched_text(&core);
        let (parent, path) = find_target(&core);
        let result: serde_json::Value = serde_json::from_str(
            &core
                .insert_column_break_by_path_native(0, parent, &path, 1)
                .expect("셀 단 나누기"),
        )
        .unwrap();
        assert_eq!(result["ok"], true, "{label}: {result}");
        assert_eq!(
            result["cellParaIndex"].as_u64(),
            Some(path.last().unwrap().2 as u64 + 1),
            "{label}: 새 셀 문단 번호 {result}"
        );
        assert_eq!(result["charOffset"], 0, "{label}: {result}");
        check_column_break(label, &core, &before, &["n", "11"]);
        assert_eq!(
            target_cell_tokens(&core.export_hwpx_native().unwrap()),
            COLUMN_BREAK_TOKENS,
            "{label}: 첫 저장 HWPX 셀 XML = 한/글"
        );
        for tokens in round_trips(&core, |l, doc| {
            check_column_break(&format!("{label} {l}"), doc, &before, &["n", "11"])
        }) {
            assert_eq!(
                tokens, COLUMN_BREAK_TOKENS,
                "{label}: 왕복 뒤 셀 XML = 한/글"
            );
        }
    }
}

/// 표 셀 새 번호: 한/글 2022와 같은 셀 XML, 본문 문단에는 들어가지 않는다.
#[test]
fn new_number_by_path_matches_hancom_in_table_cell() {
    for (label, mut core) in [
        ("깊이 1", blank_doc_with_table()),
        ("중첩 표", nested_doc()),
    ] {
        let before = untouched_text(&core);
        let (parent, path) = find_target(&core);
        let result: serde_json::Value = serde_json::from_str(
            &core
                .insert_new_number_by_path_native(0, parent, &path, 1, 5)
                .expect("셀 새 번호"),
        )
        .unwrap();
        assert_eq!(result["ok"], true, "{label}: {result}");
        check_new_number(label, &core, &before, "n[nn]11");
        assert_eq!(
            target_cell_tokens(&core.export_hwpx_native().unwrap()),
            NEW_NUMBER_TOKENS,
            "{label}: 첫 저장 HWPX 셀 XML = 한/글"
        );
        for tokens in round_trips(&core, |l, doc| {
            check_new_number(&format!("{label} {l}"), doc, &before, "n[nn]11")
        }) {
            assert_eq!(tokens, NEW_NUMBER_TOKENS, "{label}: 왕복 뒤 셀 XML = 한/글");
        }
    }
}

/// WASM 표면(`insertColumnBreakByPath`·`insertNewNumberByPath`)이 셀 경로 JSON을 받는다.
#[test]
fn wasm_by_path_bindings_accept_cell_path_json() {
    use rhwp::wasm_api::HwpDocument;

    let core = nested_doc();
    let (parent, path) = find_target(&core);
    let path_json = serde_json::to_string(
        &path
            .iter()
            .map(|&(c, cell, p)| {
                serde_json::json!({"controlIndex": c, "cellIndex": cell, "cellParaIndex": p})
            })
            .collect::<Vec<_>>(),
    )
    .unwrap();
    let bytes = fixture("nested_table_cells.hwpx");

    let mut doc = HwpDocument::from_bytes(&bytes).unwrap();
    let result = doc
        .insert_column_break_by_path(0, parent as u32, &path_json, 1)
        .expect("insertColumnBreakByPath");
    assert!(result.contains("\"cellParaIndex\""), "{result}");
    assert_eq!(
        target_cell_tokens(&doc.export_hwpx_native().unwrap()),
        COLUMN_BREAK_TOKENS
    );

    let mut doc = HwpDocument::from_bytes(&bytes).unwrap();
    let result = doc
        .insert_new_number_by_path(0, parent as u32, &path_json, 1, 5)
        .expect("insertNewNumberByPath");
    assert!(result.contains("\"controlIdx\""), "{result}");
    assert_eq!(
        target_cell_tokens(&doc.export_hwpx_native().unwrap()),
        NEW_NUMBER_TOKENS
    );
}

/// 빈 경로와 글자 자리 범위 밖은 거절하고 문서를 바꾸지 않는다.
#[test]
fn by_path_rejects_empty_path_and_out_of_range_offset() {
    let mut core = blank_doc_with_table();
    let before = untouched_text(&core);
    let (parent, path) = find_target(&core);
    assert!(core
        .insert_column_break_by_path_native(0, parent, &[], 1)
        .is_err());
    assert!(core
        .insert_new_number_by_path_native(0, parent, &[], 1, 5)
        .is_err());
    assert!(core
        .insert_new_number_by_path_native(0, parent, &path, TARGET.len() + 1, 5)
        .is_err());
    assert_eq!(untouched_text(&core), before);
    let paras = cell_paragraphs(&core, parent, &path);
    assert_eq!(paras.len(), 1);
    assert_eq!(paras[0].text, TARGET);
    assert!(page_new_numbers(&paras[0]).is_empty());
}

/// 셀 문단의 글 사이에 컨트롤을 차례대로 끼워 읽는다. 수식 `[eq]`, 새 번호 `[nn]`, 그 밖 `[ob]`.
fn marked(para: &Paragraph) -> String {
    let positions = para.control_text_positions();
    let chars: Vec<char> = para.text.chars().collect();
    let mut out = String::new();
    for at in 0..=chars.len() {
        for (control, &position) in para.controls.iter().zip(&positions) {
            if position == at {
                out.push_str(match control {
                    Control::Equation(_) => "[eq]",
                    Control::NewNumber(_) => "[nn]",
                    _ => "[ob]",
                });
            }
        }
        if let Some(character) = chars.get(at) {
            out.push(*character);
        }
    }
    out
}

fn ok(text: &str) -> serde_json::Value {
    let value: serde_json::Value = serde_json::from_str(text).unwrap();
    assert_eq!(value["ok"], true, "{value}");
    value
}

/// 대상 셀 문단 맨 앞에 글자처럼 취급한 수식을 붙여 `[수식]n11`로 만든다.
/// 수식은 본문 끝에 새로 만든 문단에서 만들어 내부 클립보드로 옮긴다(Studio 붙이기와 같은 경로).
fn with_equation_before_target(mut core: DocumentCore) -> DocumentCore {
    let last = core.document().sections[0].paragraphs.len() - 1;
    let end = {
        let para = &core.document().sections[0].paragraphs[last];
        para.text.chars().count()
            + para
                .controls
                .iter()
                .filter(|c| c.is_logical_inline())
                .count()
    };
    ok(&core.split_paragraph_native(0, last, end, None).unwrap());
    let scratch = last + 1;
    ok(&core
        .insert_equation_native(0, scratch, 0, "x", 1000, 0)
        .unwrap());
    ok(&core
        .copy_selection_logical_native(0, scratch, 0, scratch, 1)
        .unwrap());
    let (parent, path) = find_target(&core);
    ok(&core
        .paste_internal_in_cell_by_path_native(0, parent, &path, 0)
        .unwrap());
    let (parent, path) = find_target(&core);
    let paras = cell_paragraphs(&core, parent, &path);
    assert_eq!(paras.len(), 1, "준비: 대상 셀 문단 하나");
    assert_eq!(marked(&paras[0]), "[eq]n11", "준비: 대상 셀 문단");
    core
}

/// 새 번호를 `caret`(Studio 캐럿: 글자처럼 취급한 개체도 한 칸)에 넣고, 편집 직후와 HWP·HWPX
/// 왕복 뒤의 수식·글·새 번호 차례와 셀 XML을 본다.
fn assert_new_number_at_caret(
    label: &str,
    mut core: DocumentCore,
    caret: usize,
    expected: &str,
    tokens: &[&str],
) {
    let before = untouched_text(&core);
    let (parent, path) = find_target(&core);
    let result = core
        .insert_new_number_by_path_native(0, parent, &path, caret, 5)
        .unwrap_or_else(|e| panic!("{label}: 캐럿 {caret} 새 번호: {e:?}"));
    ok(&result);
    check_new_number(label, &core, &before, expected);
    assert_eq!(
        target_cell_tokens(&core.export_hwpx_native().unwrap()),
        tokens,
        "{label}: 첫 저장 HWPX 셀 XML"
    );
    for round in round_trips(&core, |l, doc| {
        check_new_number(&format!("{label} {l}"), doc, &before, expected)
    }) {
        assert_eq!(round, tokens, "{label}: 왕복 뒤 셀 XML");
    }
}

/// 리뷰 1·2: 수식이 든 셀에서 끝(캐럿 4)은 거절하지 않고 글 뒤에, 수식 직후(캐럿 1)는
/// `수식 → 새 번호 → n11`, 수식 앞(캐럿 0)은 `새 번호 → 수식 → n11`이다. 깊이 1·중첩 표 모두.
#[test]
fn new_number_by_path_converts_caret_past_inline_equation() {
    let docs: [(&str, fn() -> DocumentCore); 2] =
        [("깊이 1", blank_doc_with_table), ("중첩 표", nested_doc)];
    for (doc_label, make) in docs {
        for (case, caret, expected, tokens) in [
            (
                "수식 뒤 n11 끝",
                4,
                "[eq]n11[nn]",
                &["P0", "EQ", "T(n11)", "NEWNUM(5,PAGE)"][..],
            ),
            (
                "수식 직후",
                1,
                "[eq][nn]n11",
                &["P0", "EQ", "NEWNUM(5,PAGE)", "T(n11)"][..],
            ),
            (
                "수식 앞",
                0,
                "[nn][eq]n11",
                &["P0", "NEWNUM(5,PAGE)", "EQ", "T(n11)"][..],
            ),
        ] {
            assert_new_number_at_caret(
                &format!("{doc_label} {case}"),
                with_equation_before_target(make()),
                caret,
                expected,
                tokens,
            );
        }
    }
}

/// 대조군: 수식이 없는 같은 셀에서 끝(캐럿 3)과 맨 앞(캐럿 0).
#[test]
fn new_number_by_path_plain_cell_boundaries() {
    let docs: [(&str, fn() -> DocumentCore); 2] =
        [("깊이 1", blank_doc_with_table), ("중첩 표", nested_doc)];
    for (doc_label, make) in docs {
        for (case, caret, expected, tokens) in [
            ("끝", 3, "n11[nn]", &["P0", "T(n11)", "NEWNUM(5,PAGE)"][..]),
            (
                "맨 앞",
                0,
                "[nn]n11",
                &["P0", "NEWNUM(5,PAGE)", "T(n11)"][..],
            ),
        ] {
            assert_new_number_at_caret(
                &format!("대조군 {doc_label} {case}"),
                make(),
                caret,
                expected,
                tokens,
            );
        }
    }
}

/// 칸 안 단 나누기도 같은 캐럿 축을 쓰는지: 수식이 든 셀의 끝·수식 직후·수식 앞.
/// 빈 문단은 HWPX에 빈 `<hp:t></hp:t>`로 저장돼 `T()`로 읽힌다.
#[test]
fn column_break_by_path_splits_at_caret_past_inline_equation() {
    let docs: [(&str, fn() -> DocumentCore); 2] =
        [("깊이 1", blank_doc_with_table), ("중첩 표", nested_doc)];
    for (doc_label, make) in docs {
        for (case, caret, expected, tokens) in [
            (
                "수식 뒤 n11 끝",
                4,
                &["[eq]n11", ""][..],
                &["P0", "EQ", "T(n11)", "P1", "T()"][..],
            ),
            (
                "수식 직후",
                1,
                &["[eq]", "n11"][..],
                &["P0", "EQ", "P1", "T(n11)"][..],
            ),
            (
                "수식 앞",
                0,
                &["", "[eq]n11"][..],
                &["P0", "T()", "P1", "EQ", "T(n11)"][..],
            ),
        ] {
            let label = format!("{doc_label} {case}");
            let mut core = with_equation_before_target(make());
            let before = untouched_text(&core);
            let (parent, path) = find_target(&core);
            ok(&core
                .insert_column_break_by_path_native(0, parent, &path, caret)
                .unwrap_or_else(|e| panic!("{label}: 캐럿 {caret} 단 나누기: {e:?}")));
            check_column_break(&label, &core, &before, expected);
            assert_eq!(
                target_cell_tokens(&core.export_hwpx_native().unwrap()),
                tokens,
                "{label}: 첫 저장 HWPX 셀 XML"
            );
            for round in round_trips(&core, |l, doc| {
                check_column_break(&format!("{label} {l}"), doc, &before, expected)
            }) {
                assert_eq!(round, tokens, "{label}: 왕복 뒤 셀 XML");
            }
        }
    }
}

/// 수식이 든 셀도 캐럿이 문단 끝(4)을 넘으면 거절하고 문서를 바꾸지 않는다.
#[test]
fn new_number_by_path_rejects_caret_past_equation_cell_end() {
    let mut core = with_equation_before_target(blank_doc_with_table());
    let before = untouched_text(&core);
    let (parent, path) = find_target(&core);
    assert!(core
        .insert_new_number_by_path_native(0, parent, &path, 5, 5)
        .is_err());
    assert_eq!(untouched_text(&core), before);
    let paras = cell_paragraphs(&core, parent, &path);
    assert_eq!(paras.len(), 1);
    assert_eq!(marked(&paras[0]), "[eq]n11");
}
