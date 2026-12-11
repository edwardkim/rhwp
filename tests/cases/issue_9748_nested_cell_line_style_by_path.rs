//! 고정형·관계형: 표 안의 표 칸(셀 경로 깊이 2) 경로판 4개 — `getLineInfoInCellByPath`·
//! `getCursorRectOnLineByPath`·`getCellStyleAtByPath`·`applyCellStyleByPath` — 가 한/글 2022 의
//! Home/End 줄 경계와 스타일 적용 저장본과 같은 결과를 내고, 깊이 1 은 평면 호출과 같으며,
//! 거절·되돌리기(스냅숏)·반복 저장(HWP·HWPX) 뒤에도 문서를 지키는지 검사한다.
//! 주석 갱신: 2026-12-11 KST (+09:00). 새 파일.
//! 시각 측정: 비해당 — 조판·렌더러 코드를 바꾸지 않는다. 줄 캐럿 좌표는 절대값으로 고정하지 않고
//! 같은 줄의 다른 캐럿과의 관계(같은 줄 높이, 줄의 맨 앞·맨 끝)로만 검사한다.
//! 입력: `tests/fixtures/issue_9748/nested_lines.hwpx` — 한/글 2022 를 pyhwpx 자동화로 조작해 만든
//! 합성 견본(가짜 글). 본문 「표 앞 본문」 + 바깥 2×2 표, 바깥 A1 칸 = 「바깥 칸」 문단 + 안쪽 3×3
//! 표(글자처럼 취급), 안쪽 B2 칸 = 여러 줄 문단 둘, 바깥 B1 칸 = 여러 줄 문단 하나.
//! `nested_lines_hancom2022_style_<경우>.hwpx` 는 같은 견본의 안쪽 B2 문단에 한/글 스타일을 적용해
//! 저장한 독립 기대값이다(`outline1_p0` = 문단 0 에 개요 1, `body_p1` = 문단 1 에 본문,
//! `outline2_p1` = 문단 1 에 개요 2). 작성자 정보(creator·lastsaveby)는 지웠다.
//!
//! 고정형 기대값(줄): 같은 견본을 한/글 2022 에서 열어 안쪽 B2 문단의 글자 자리마다 SetPos 뒤
//! MoveLineBegin(Home)·MoveLineEnd(End)를 실행해 얻은 자리(아래 `HANCOM_LINES`). 줄 경계 자리에서
//! 한/글은 Home 을 앞 줄 처음으로, End 를 다음 줄 끝으로 보냈다(그 자리가 앞 줄 끝이자 다음 줄
//! 처음이기 때문). 첫 줄 가운데에서 End·End·Home 을 누르면 End 는 같은 자리(앞 줄 끝)에 머물고
//! Home 은 그 줄 처음(0)으로 갔다.
//! 고정형 기대값(스타일): 한/글 저장본의 문단 스타일 번호, 문단 모양의 뜻(머리 종류·수준·번호
//! 참조·여백·간격·정렬), 글자 모양 참조와 다른 문단 전부(바깥·안쪽 다른 칸, 본문). 문단 모양
//! 번호는 맞대지 않는다 — 한/글은 「개요 1」 스타일의 문단 모양(2)을 그대로 쓰고, rhwp 는 본문
//! `applyStyle` 과 같은 규칙으로 같은 뜻의 문단 모양을 새로 더한다. 이 번호가 본문 `applyStyle` 과
//! 같은지는 관계로 검사한다.
//!
//! 한/글로 재지 않은 것: 글자 스타일(「쪽 번호」) — 한/글 2022 에서 문단 전체를 블록으로 잡고
//! 적용해도 저장본 본문이 바뀌지 않아 기대값으로 쓰지 않았다. 이 경우는 평면 `applyCellStyle` 과 같은
//! 규칙(문단 글자 전체에 그 스타일의 글자 모양, 문단 스타일 번호는 그대로)으로 검사한다.

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::table::Table;
use rhwp::wasm_api::HwpDocument;
use serde_json::Value;

type Path = Vec<(usize, usize, usize)>;

/// 한/글 2022 의 줄: 안쪽 B2 문단마다 (글자 수, 줄 처음 자리들).
const HANCOM_LINES: [(usize, &[usize]); 2] = [(38, &[0, 6, 13, 19, 25, 32]), (33, &[0, 8, 18, 28])];

fn fixture(name: &str) -> Vec<u8> {
    let path = format!(
        "{}/tests/fixtures/issue_9748/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn open_bytes(bytes: &[u8]) -> HwpDocument {
    HwpDocument::from_bytes(bytes).expect("open")
}

fn base() -> HwpDocument {
    open_bytes(&fixture("nested_lines.hwpx"))
}

fn hancom(case: &str) -> HwpDocument {
    open_bytes(&fixture(&format!(
        "nested_lines_hancom2022_style_{case}.hwpx"
    )))
}

type Export = fn(&HwpDocument) -> Vec<u8>;

/// 저장 형식: (이름, 저장 함수).
const FORMATS: [(&str, Export); 2] = [
    ("hwp", |d| d.export_hwp_native().expect("export hwp")),
    ("hwpx", |d| d.export_hwpx_native().expect("export hwpx")),
];

fn json(s: &str) -> Value {
    serde_json::from_str(s).unwrap_or_else(|e| panic!("json {s}: {e}"))
}

fn path_json(path: &[(usize, usize, usize)]) -> String {
    let steps: Vec<String> = path
        .iter()
        .map(|(c, i, p)| format!(r#"{{"controlIndex":{c},"cellIndex":{i},"cellParaIndex":{p}}}"#))
        .collect();
    format!("[{}]", steps.join(","))
}

/// 본문 첫 표: (문단, 컨트롤, 표).
fn body_table(doc: &DocumentCore) -> (usize, usize, &Table) {
    for (para, p) in doc.document().sections[0].paragraphs.iter().enumerate() {
        for (control, c) in p.controls.iter().enumerate() {
            if let Control::Table(t) = c {
                return (para, control, t);
            }
        }
    }
    panic!("본문 표가 없습니다")
}

fn cell_index(t: &Table, row: u16, col: u16) -> usize {
    t.cells
        .iter()
        .position(|c| c.row == row && c.col == col)
        .unwrap_or_else(|| panic!("칸 ({row},{col}) 없음"))
}

/// 안쪽 B2 칸 문단 경로: (본문 문단, 경로). 문단 번호는 `cell_para` 로 고른다.
fn inner_b2(doc: &DocumentCore, cell_para: usize) -> (usize, Path) {
    let (para, control, outer) = body_table(doc);
    let a1 = cell_index(outer, 0, 0);
    for (host, p) in outer.cells[a1].paragraphs.iter().enumerate() {
        for (inner, c) in p.controls.iter().enumerate() {
            if let Control::Table(t) = c {
                let b2 = cell_index(t, 1, 1);
                return (para, vec![(control, a1, host), (inner, b2, cell_para)]);
            }
        }
    }
    panic!("안쪽 표가 없습니다")
}

/// 바깥 B1 칸 문단 경로(깊이 1): (본문 문단, 경로).
fn outer_b1(doc: &DocumentCore) -> (usize, Path) {
    let (para, control, outer) = body_table(doc);
    (para, vec![(control, cell_index(outer, 0, 1), 0)])
}

/// 문서 안 모든 문단의 (자리 이름, 스타일, 문단 모양, 글자 모양 참조, 글). 표 칸 안까지 내려간다.
fn paragraphs(doc: &DocumentCore) -> Vec<(String, u8, u16, Vec<(u32, u32)>, String)> {
    fn walk(
        name: String,
        paras: &[rhwp::model::paragraph::Paragraph],
        out: &mut Vec<(String, u8, u16, Vec<(u32, u32)>, String)>,
    ) {
        for (i, p) in paras.iter().enumerate() {
            let here = format!("{name}/{i}");
            out.push((
                here.clone(),
                p.style_id,
                p.para_shape_id,
                p.char_shapes
                    .iter()
                    .map(|r| (r.start_pos, r.char_shape_id))
                    .collect(),
                p.text.clone(),
            ));
            for (ci, c) in p.controls.iter().enumerate() {
                if let Control::Table(t) = c {
                    for (k, cell) in t.cells.iter().enumerate() {
                        walk(format!("{here}/t{ci}/c{k}"), &cell.paragraphs, out);
                    }
                }
            }
        }
    }
    let mut out = Vec::new();
    walk(
        "s0".into(),
        &doc.document().sections[0].paragraphs,
        &mut out,
    );
    out
}

/// 문단 모양의 뜻: 머리 종류·수준·번호 참조, 여백·들여쓰기·문단 간격, 줄 간격, 정렬, 탭·테두리 참조.
/// 문단 모양 번호는 문서마다 달리 붙을 수 있어(rhwp 는 스타일의 개요 수준을 적용할 때 같은 뜻의
/// 문단 모양을 새로 더한다 — 아래 `styles_match_hancom_2022`) 한/글 저장본과는 이 뜻으로 맞댄다.
fn para_shape_meaning(doc: &DocumentCore, id: u16) -> String {
    let ps = &doc.document().doc_info.para_shapes[id as usize];
    format!(
        "{:?}",
        (
            ps.head_type,
            ps.para_level,
            ps.numbering_id,
            (ps.margin_left, ps.margin_right, ps.indent),
            (ps.spacing_before, ps.spacing_after),
            (ps.line_spacing, ps.line_spacing_type),
            ps.alignment,
            (ps.tab_def_id, ps.border_fill_id),
        )
    )
}

/// `paragraphs` 의 문단 모양 번호를 그 뜻으로 바꾼 것 — 한/글 저장본과 맞댈 때 쓴다.
fn styled(doc: &DocumentCore) -> Vec<(String, u8, String, Vec<(u32, u32)>, String)> {
    paragraphs(doc)
        .into_iter()
        .map(|(path, style, shape, chars, text)| {
            (path, style, para_shape_meaning(doc, shape), chars, text)
        })
        .collect()
}

fn line_info(doc: &HwpDocument, para: usize, path: &[(usize, usize, usize)], o: usize) -> Value {
    json(
        &doc.get_line_info_in_cell_by_path(0, para as u32, &path_json(path), o as u32)
            .expect("line info by path"),
    )
}

fn line_rect(
    doc: &HwpDocument,
    para: usize,
    path: &[(usize, usize, usize)],
    line: usize,
    at_end: bool,
) -> Value {
    json(
        &doc.get_cursor_rect_on_line_by_path(0, para as u32, &path_json(path), line as u32, at_end)
            .expect("rect on line by path"),
    )
}

fn exact_rect(doc: &HwpDocument, para: usize, path: &[(usize, usize, usize)], o: usize) -> Value {
    json(
        &doc.get_cursor_rect_by_path(0, para as u32, &path_json(path), o as u32)
            .expect("rect by path"),
    )
}

fn f(v: &Value, key: &str) -> f64 {
    v[key].as_f64().unwrap_or_else(|| panic!("{key} 없음: {v}"))
}

/// 한/글이 그 자리에서 Home·End 로 보낸 자리.
fn hancom_home_end(starts: &[usize], len: usize, o: usize) -> (usize, usize) {
    let ends: Vec<usize> = starts.iter().skip(1).copied().chain([len]).collect();
    let line = starts.iter().rposition(|&s| s <= o).unwrap();
    if o > 0 && starts.contains(&o) {
        // 줄 경계: Home 은 앞 줄 처음, End 는 다음 줄 끝.
        (starts[line - 1], ends[line])
    } else {
        (starts[line], ends[line])
    }
}

#[test]
fn line_info_matches_hancom_home_end() {
    let doc = base();
    for (cell_para, (len, starts)) in HANCOM_LINES.iter().enumerate() {
        let (para, path) = inner_b2(&doc, cell_para);
        for o in 0..=*len {
            let info = line_info(&doc, para, &path, o);
            assert_eq!(
                info["lineCount"],
                starts.len(),
                "문단 {cell_para} 자리 {o}: {info}"
            );
            let line = starts.iter().rposition(|&s| s <= o).unwrap();
            assert_eq!(info["lineIndex"], line, "문단 {cell_para} 자리 {o}: {info}");
            let (home, end) = hancom_home_end(starts, *len, o);
            // 줄 경계 자리는 두 줄에 걸친다: Home 은 앞 자리(o-1)가 속한 줄의 처음.
            let home_info = if o > 0 && starts.contains(&o) {
                line_info(&doc, para, &path, o - 1)
            } else {
                info.clone()
            };
            assert_eq!(
                (home_info["charStart"].as_u64(), info["charEnd"].as_u64()),
                (Some(home as u64), Some(end as u64)),
                "문단 {cell_para} 자리 {o}: 한/글 Home {home} End {end}, rhwp {home_info} {info}"
            );
        }
        // 한/글: 첫 줄 가운데에서 End → 첫 줄 끝, 다시 End → 그대로, Home → 0.
        let first_end = line_info(&doc, para, &path, 2)["charEnd"].as_u64().unwrap() as usize;
        assert_eq!(first_end, starts[1]);
        let back = line_info(&doc, para, &path, first_end - 1);
        assert_eq!(
            (back["charStart"].as_u64(), back["charEnd"].as_u64()),
            (Some(0), Some(first_end as u64))
        );
    }
}

#[test]
fn line_carets_sit_on_the_requested_line() {
    let doc = base();
    for (cell_para, (len, starts)) in HANCOM_LINES.iter().enumerate() {
        let (para, path) = inner_b2(&doc, cell_para);
        let ends: Vec<usize> = starts.iter().skip(1).copied().chain([*len]).collect();
        let mut prev_end: Option<Value> = None;
        for (line, (&s, &e)) in starts.iter().zip(&ends).enumerate() {
            let start = line_rect(&doc, para, &path, line, false);
            let end = line_rect(&doc, para, &path, line, true);
            // 줄 안쪽 자리(경계가 아닌 자리)의 캐럿이 그 줄의 기준이다.
            let inside: Vec<Value> = (s + 1..e)
                .map(|o| exact_rect(&doc, para, &path, o))
                .collect();
            assert!(
                !inside.is_empty(),
                "문단 {cell_para} 줄 {line} 가 너무 짧다"
            );
            for r in &inside {
                for caret in [&start, &end] {
                    assert_eq!(caret["pageIndex"], r["pageIndex"]);
                    assert!(
                        (f(caret, "y") - f(r, "y")).abs() < 0.5,
                        "문단 {cell_para} 줄 {line}: 줄 캐럿 {caret} 이 같은 줄의 {r} 과 다른 줄"
                    );
                }
                assert!(f(&start, "x") < f(r, "x"), "줄 처음 {start} 은 {r} 보다 앞");
                assert!(f(&end, "x") > f(r, "x"), "줄 끝 {end} 은 {r} 보다 뒤");
            }
            if let Some(p) = &prev_end {
                // 같은 글자 자리(앞 줄 끝 = 이 줄 처음)를 두 줄에 그린다.
                assert!(
                    f(&start, "y") > f(p, "y") + 1.0,
                    "줄 {line}: {start} / 앞 줄 끝 {p}"
                );
                // 자리만 받는 조회는 경계 자리를 앞 줄 끝에 그린다 — Home 은 이 API 로만 그린다.
                let exact = exact_rect(&doc, para, &path, s);
                assert!(
                    (f(&exact, "y") - f(p, "y")).abs() < 0.5,
                    "경계 {s}: {exact} / {p}"
                );
            }
            prev_end = Some(end);
        }
        // 줄 번호가 줄 수를 넘으면 마지막 줄(평면판과 같은 규칙).
        assert_eq!(
            line_rect(&doc, para, &path, starts.len() + 3, true),
            line_rect(&doc, para, &path, starts.len() - 1, true)
        );
    }
}

#[test]
fn a_one_step_path_is_the_flat_call() {
    let doc = base();
    for (para, path) in [outer_b1(&doc), {
        // 바깥 A1 문단 0(안쪽 표를 품은 칸의 첫 문단)
        let (para, mut path) = inner_b2(&doc, 0);
        path.truncate(1);
        path[0].2 = 0;
        (para, path)
    }] {
        let (control, cell, cell_para) = path[0];
        let (p, c, ci, cp) = (para as u32, control as u32, cell as u32, cell_para as u32);
        let (_, _, outer) = body_table(&doc);
        let len = outer.cells[cell].paragraphs[cell_para].text.chars().count();
        assert!(len > 0, "{path:?}");
        for o in 0..=len as u32 {
            assert_eq!(
                doc.get_line_info_in_cell_by_path(0, p, &path_json(&path), o)
                    .unwrap(),
                doc.get_line_info_in_cell(0, p, c, ci, cp, o).unwrap(),
                "{path:?} 자리 {o}"
            );
        }
        let lines = json(&doc.get_line_info_in_cell(0, p, c, ci, cp, 0).unwrap())["lineCount"]
            .as_u64()
            .unwrap() as u32;
        for line in 0..lines {
            for at_end in [false, true] {
                assert_eq!(
                    doc.get_cursor_rect_on_line_by_path(0, p, &path_json(&path), line, at_end)
                        .unwrap(),
                    doc.get_cursor_rect_on_line(0, p, line, at_end, p, c, ci, cp)
                        .unwrap(),
                    "{path:?} 줄 {line} {at_end}"
                );
            }
        }
        assert_eq!(
            doc.get_cell_style_at_by_path(0, p, &path_json(&path))
                .unwrap(),
            doc.get_cell_style_at(0, p, c, ci, cp)
        );
        for style in [1u32, 2, 12] {
            let mut flat = base();
            let mut by_path = base();
            assert_eq!(
                by_path
                    .apply_cell_style_by_path(0, p, &path_json(&path), style)
                    .unwrap(),
                flat.apply_cell_style(0, p, c, ci, cp, style).unwrap()
            );
            assert_eq!(
                paragraphs(&by_path),
                paragraphs(&flat),
                "{path:?} 스타일 {style}"
            );
            assert_eq!(
                by_path.document().doc_info.para_shapes.len(),
                flat.document().doc_info.para_shapes.len()
            );
        }
    }
}

/// (경우, 안쪽 B2 문단, 스타일 이름)
const STYLE_CASES: [(&str, usize, &str); 3] = [
    ("outline1_p0", 0, "개요 1"),
    ("body_p1", 1, "본문"),
    ("outline2_p1", 1, "개요 2"),
];

fn style_id(doc: &DocumentCore, name: &str) -> u32 {
    doc.document()
        .doc_info
        .styles
        .iter()
        .position(|s| s.local_name == name)
        .unwrap_or_else(|| panic!("스타일 {name} 없음")) as u32
}

#[test]
fn styles_match_hancom_2022() {
    for (case, cell_para, name) in STYLE_CASES {
        let mut doc = base();
        let (para, path) = inner_b2(&doc, cell_para);
        let id = style_id(&doc, name);
        let answer = json(
            &doc.apply_cell_style_by_path(0, para as u32, &path_json(&path), id)
                .expect("apply style by path"),
        );
        assert_eq!(answer["ok"], true);
        let expected = hancom(case);
        assert_eq!(styled(&doc), styled(&expected), "{case}: 편집 직후");
        // 문단 모양 번호는 rhwp 본문 스타일 적용과 같은 규칙으로 고른다: 본문 문단에 같은 스타일을
        // 평면 `applyStyle` 로 적용하면 같은 번호가 된다.
        let mut body = base();
        body.apply_style(0, 0, id).expect("apply body style");
        let applied = |d: &DocumentCore| {
            let (para, path) = inner_b2(d, cell_para);
            let mut target = d.document().sections[0].paragraphs[para].clone();
            for (control, cell, cell_para) in path {
                let Control::Table(t) = &target.controls[control] else {
                    panic!("표 아님")
                };
                target = t.cells[cell].paragraphs[cell_para].clone();
            }
            target.para_shape_id
        };
        assert_eq!(
            applied(&doc),
            body.document().sections[0].paragraphs[0].para_shape_id,
            "{case}: 본문 applyStyle 과 같은 문단 모양"
        );
        assert_eq!(
            json(
                &doc.get_cell_style_at_by_path(0, para as u32, &path_json(&path))
                    .unwrap()
            ),
            serde_json::json!({ "id": id, "name": name })
        );
        for (format, export) in FORMATS {
            let saved = open_bytes(&export(&doc));
            assert_eq!(styled(&saved), styled(&expected), "{case}: {format} 저장");
        }
        // 바깥 칸 줄 정보·스타일은 그대로다(평면 조회).
        let (bpara, b1) = outer_b1(&doc);
        assert_eq!(
            doc.get_cell_style_at_by_path(0, bpara as u32, &path_json(&b1))
                .unwrap(),
            base()
                .get_cell_style_at_by_path(0, bpara as u32, &path_json(&b1))
                .unwrap()
        );
    }
}

#[test]
fn a_character_style_follows_the_flat_rule() {
    let mut doc = base();
    let (para, path) = inner_b2(&doc, 0);
    let id = style_id(&doc, "쪽 번호");
    let style = doc.document().doc_info.styles[id as usize].clone();
    assert_eq!(style.style_type, 1, "글자 스타일");
    let before = paragraphs(&doc);
    doc.apply_cell_style_by_path(0, para as u32, &path_json(&path), id)
        .unwrap();
    let after = paragraphs(&doc);
    let target = before
        .iter()
        .position(|p| p.4.starts_with("가짜 문장"))
        .unwrap();
    for (i, (b, a)) in before.iter().zip(&after).enumerate() {
        if i == target {
            assert_eq!(a.1, b.1, "문단 스타일 번호는 그대로");
            assert_eq!(a.2, b.2, "문단 모양은 그대로");
            assert_eq!(
                a.3,
                vec![(0, style.char_shape_id as u32)],
                "글자 전체가 그 스타일 글자 모양"
            );
        } else {
            assert_eq!(a, b, "다른 문단 그대로");
        }
    }
}

#[test]
fn a_style_with_space_before_moves_the_first_line_like_the_flat_call() {
    // 셀 첫 문단의 저장 첫 줄에는 문단 앞 간격이 들어 있다. 평면판은 스타일을 바꿀 때 그 차이만큼
    // 첫 줄 원점을 옮긴다(`restamp_cell_format_origin`). 경로판도 같은 만큼 옮겨야 한다.
    fn with_spaced_style(doc: &mut HwpDocument) -> u32 {
        let d = doc.document_mut();
        let mut shape = d.doc_info.para_shapes[0].clone();
        shape.raw_data = None;
        shape.spacing_before = 2000;
        d.doc_info.para_shapes.push(shape);
        let id = (d.doc_info.para_shapes.len() - 1) as u16;
        let body = d
            .doc_info
            .styles
            .iter()
            .position(|s| s.local_name == "본문")
            .unwrap();
        d.doc_info.styles[body].para_shape_id = id;
        d.doc_info.styles[body].raw_data = None;
        body as u32
    }
    fn first_vpos(doc: &HwpDocument, para: usize, path: &[(usize, usize, usize)]) -> i32 {
        let mut p = &doc.document().sections[0].paragraphs[para];
        for &(control, cell, cell_para) in path {
            p = match &p.controls[control] {
                Control::Table(t) => &t.cells[cell].paragraphs[cell_para],
                _ => panic!("표 아님"),
            };
        }
        p.line_segs[0].vertical_pos
    }

    // 평면: 바깥 A1 첫 문단(깊이 1). 경로: 안쪽 B2 첫 문단(깊이 2).
    let mut flat = base();
    let style = with_spaced_style(&mut flat);
    let (para, mut a1) = inner_b2(&flat, 0);
    a1.truncate(1);
    a1[0].2 = 0;
    let before = first_vpos(&flat, para, &a1);
    let (c, ci, cp) = a1[0];
    flat.apply_cell_style(0, para as u32, c as u32, ci as u32, cp as u32, style)
        .unwrap();
    let flat_delta = first_vpos(&flat, para, &a1) - before;

    let mut nested = base();
    let style = with_spaced_style(&mut nested);
    let (para, b2) = inner_b2(&nested, 0);
    let before = first_vpos(&nested, para, &b2);
    nested
        .apply_cell_style_by_path(0, para as u32, &path_json(&b2), style)
        .unwrap();
    let nested_delta = first_vpos(&nested, para, &b2) - before;

    assert_ne!(flat_delta, 0, "평면판이 첫 줄 원점을 옮긴다");
    assert_eq!(nested_delta, flat_delta, "경로판도 같은 만큼 옮긴다");
}

#[test]
fn refused_calls_change_nothing() {
    let core = base();
    let (para, b2) = inner_b2(&core, 0);
    let (control, a1, host) = b2[0];
    let (inner, b2_cell, _) = b2[1];
    // 스타일 경로판의 native 는 해석된 경로를 받으므로 문자열과 해석본을 함께 둔다.
    let bad_steps: [Vec<(usize, usize, usize)>; 6] = [
        vec![],
        vec![(control, a1, host), (inner, b2_cell, 9)],
        vec![(control, a1, host), (inner, 99, 0)],
        vec![(control, a1, host), (inner + 5, 0, 0)],
        vec![(control, a1, 0), (0, 0, 0)],
        vec![(control + 7, 0, 0)],
    ];
    let mut bad_paths: Vec<(String, Option<Vec<(usize, usize, usize)>>)> = bad_steps
        .iter()
        .map(|steps| (path_json(steps), Some(steps.clone())))
        .collect();
    bad_paths.push(("not json".to_string(), None));
    let mut doc = base();
    let before = paragraphs(&doc);
    let shapes = doc.document().doc_info.para_shapes.len();
    let reference = doc.export_hwpx_native().unwrap();
    for (bad, parsed) in &bad_paths {
        assert!(
            doc.get_line_info_in_cell_by_path_native(0, para, bad, 0)
                .is_err(),
            "{bad}"
        );
        assert!(
            doc.get_cursor_rect_on_line_by_path_native(0, para, bad, 0, false)
                .is_err(),
            "{bad}"
        );
        if let Some(path) = parsed {
            assert!(
                doc.get_cell_style_at_by_path_native(0, para, path).is_err(),
                "{bad}"
            );
            assert!(
                doc.apply_cell_style_by_path_native(0, para, path, 1)
                    .is_err(),
                "{bad}"
            );
        }
    }
    // 없는 스타일
    assert!(doc
        .apply_cell_style_by_path_native(0, para, &b2, 9999)
        .is_err());
    assert_eq!(paragraphs(&doc), before);
    assert_eq!(doc.document().doc_info.para_shapes.len(), shapes);
    assert_eq!(
        paragraphs(&open_bytes(&doc.export_hwpx_native().unwrap())),
        paragraphs(&open_bytes(&reference))
    );
}

#[test]
fn a_snapshot_undo_restores_the_style() {
    // 편집기는 스타일 적용을 `executeOperation({ kind: 'snapshot' })` 으로 되돌린다.
    for (case, cell_para, name) in STYLE_CASES {
        let mut doc = base();
        let (para, path) = inner_b2(&doc, cell_para);
        let id = style_id(&doc, name);
        let original = paragraphs(&doc);
        let snapshot = doc.save_snapshot();
        doc.apply_cell_style_by_path(0, para as u32, &path_json(&path), id)
            .unwrap();
        let redo = doc.save_snapshot();
        doc.restore_snapshot(snapshot).unwrap();
        assert_eq!(paragraphs(&doc), original, "{case}: 되돌리기");
        for (format, export) in FORMATS {
            assert_eq!(
                paragraphs(&open_bytes(&export(&doc))),
                original,
                "{case}: 되돌린 뒤 {format}"
            );
        }
        doc.restore_snapshot(redo).unwrap();
        assert_eq!(styled(&doc), styled(&hancom(case)), "{case}: 다시 실행");
    }
}

#[test]
fn styles_and_lines_survive_repeated_saves() {
    for (case, cell_para, name) in STYLE_CASES {
        for (format, export) in FORMATS {
            let mut doc = base();
            let (para, path) = inner_b2(&doc, cell_para);
            let id = style_id(&doc, name);
            doc.apply_cell_style_by_path(0, para as u32, &path_json(&path), id)
                .unwrap();
            let once = open_bytes(&export(&doc));
            let twice = open_bytes(&export(&once));
            let expected = styled(&hancom(case));
            assert_eq!(styled(&once), expected, "{case}: {format} 1회");
            assert_eq!(styled(&twice), expected, "{case}: {format} 2회");
            // 저장·다시 열기는 문단 모양 번호도 지킨다.
            assert_eq!(
                paragraphs(&twice),
                paragraphs(&once),
                "{case}: {format} 번호"
            );
            let (para, path) = inner_b2(&twice, cell_para);
            assert_eq!(
                json(
                    &twice
                        .get_cell_style_at_by_path(0, para as u32, &path_json(&path))
                        .unwrap()
                )["id"],
                id
            );
            // 다시 연 문서에서도 경로판 줄 정보가 그 칸 문단을 읽는다.
            let info = line_info(&twice, para, &path, 0);
            assert_eq!(info["charStart"], 0);
            assert!(info["lineCount"].as_u64().unwrap() >= 1);
        }
    }
}
