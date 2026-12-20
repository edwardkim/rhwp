//! 고정형·관계형: `getHorizontalTableStep`(←/→ 가 글자처럼 취급한 표를 지나는 자리의 캐럿 이동 조회)이
//! 한/글 2022 의 MoveRight·MoveLeft 길과 같은 자리로 표 안팎을 드나들고, 그 밖의 모든 자리와 글자처럼
//! 취급하지 않은 표에서는 옮기지 않으며(`moved:false` — 기존 글자 이동이 맡음), 잘못된 주소를 거절하고,
//! 저장 → 다시 열기 뒤에도 같은 답을 내는지 검사한다(#9748).
//! 주석 갱신: 2026-12-14 KST (+09:00). 새 파일.
//! 시각 측정: 비해당 — 조판·렌더러 코드를 바꾸지 않는다. 캐럿 좌표는 보지 않고 캐럿 주소(문단·칸 경로·
//! 논리 글자 자리)만 맞댄다.
//! 입력: `tests/fixtures/issue_9748/nav_*.hwpx` — 한/글 2022 를 pyhwpx 자동화로 조작해 만든 합성 견본
//! (가짜 글). 칸마다 첫 문단에 칸 이름(t11, o12, a11 …)을 적어 두었고, 시험은 그 이름으로 칸을 찾는다.
//! - `nav_tac_body.hwpx`: 본문 「앞글 / 가[표 t]나 / [표 u]뒤 / 앞[표 v] / 수[수식]식[표 w]끝 / 끝글」,
//!   표는 모두 글자처럼 취급(문단 가운데·처음·끝, 수식 뒤).
//! - `nav_tac_nested.hwpx`: 본문 「앞글 / 가[바깥 2×2 표 o]나 / 끝글」. 바깥 칸 o12 = 「o12 / [안쪽 표 a] /
//!   다라」, o21 = 「o21 / 앞[안쪽 표 b]」(칸이 표로 끝남), o22 = 「o22 / 수[수식]식[안쪽 표 c]끝 / (빈 문단)」.
//!   표는 모두 글자처럼 취급.
//! - `nav_flow.hwpx`(대조군): 본문 「앞글 / [글자처럼 취급 아닌 2×2 표 f] / 뒤글」, f12 안에 글자처럼 취급
//!   아닌 안쪽 표 d, f21 = 「f21 / 앞[글자처럼 취급 안쪽 표 g]뒤」.
//!
//! 작성자 정보(creator·lastsaveby)는 지웠다.
//!
//! 고정형 기대값: 같은 견본을 한/글 2022 에서 열어 문서 처음에서 MoveRight, 문서 끝에서 MoveLeft 를
//! 끝까지 되풀이하며(대조군은 칸 안 시작점 8곳도) 걸음마다 GetPos 를 적은 길. 편집 창에 보낸 실제 화살표
//! 키 메시지(WM_KEYDOWN)로도 재어 모든 길이 같았다. 한/글 자리(UTF-16, 개체 8칸)는 저장본 XML 로 논리
//! 자리(글자 하나·글자처럼 취급한 개체 하나 = 한 칸)로 바꿨다. 아래 `*_STEPS` 는 그 길 가운데 표를
//! 지나는 걸음 — 표 깊이가 바뀌는 걸음과, 칸 안에서 ← 가 글자처럼 취급한 표로 끝나는 앞 문단(앞 칸)의
//! 끝에 닿는 걸음 — 이다. 한/글은 글자처럼 취급 아닌 표(d·f)의 첫 칸 처음 ← 와 마지막 칸 끝 → 에서
//! 제자리에 머문다(`FLOW_STAYS`). 이 조회는 그 자리를 다루지 않는다(기존 동작 그대로).
//!
//! 관계형: 본문의 보통 걸음(표를 지나지 않는 걸음)은 기존 `navigateNextEditable` 이 한/글과 같은 자리로
//! 가는지 함께 본다 — 이 조회가 `moved:false` 를 돌려줄 때 맡는 길이다.

use rhwp::model::control::Control;
use rhwp::model::paragraph::Paragraph;
use rhwp::wasm_api::HwpDocument;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

type Path = Vec<(usize, usize, usize)>;
/// (칸 이름, 문단, 논리 자리, 방향, 도착 칸 이름, 문단, 논리 자리). 칸 이름 `B` 는 본문.
type Step = (&'static str, usize, usize, i32, &'static str, usize, usize);

/// 한/글 2022: `nav_tac_body.hwpx` 의 표를 지나는 걸음.
const BODY_STEPS: &[Step] = &[
    ("B", 1, 1, 1, "t11", 0, 0),
    ("B", 1, 2, -1, "t22", 0, 3),
    ("B", 2, 0, 1, "u11", 0, 0),
    ("B", 2, 1, -1, "u12", 0, 3),
    ("B", 3, 1, 1, "v11", 0, 0),
    ("B", 3, 2, -1, "v12", 0, 3),
    ("B", 4, 3, 1, "w11", 0, 0),
    ("B", 4, 4, -1, "w12", 0, 3),
    ("t11", 0, 0, -1, "B", 1, 1),
    ("t22", 0, 3, 1, "B", 1, 2),
    ("u11", 0, 0, -1, "B", 2, 0),
    ("u12", 0, 3, 1, "B", 2, 1),
    ("v11", 0, 0, -1, "B", 3, 1),
    ("v12", 0, 3, 1, "B", 3, 2),
    ("w11", 0, 0, -1, "B", 4, 3),
    ("w12", 0, 3, 1, "B", 4, 4),
];

/// 한/글 2022: `nav_tac_nested.hwpx` 의 표를 지나는 걸음.
const NESTED_STEPS: &[Step] = &[
    ("B", 1, 1, 1, "o11", 0, 0),
    ("B", 1, 2, -1, "o22", 2, 0),
    ("a11", 0, 0, -1, "o12", 1, 0),
    ("a22", 0, 3, 1, "o12", 1, 1),
    ("b11", 0, 0, -1, "o21", 1, 1),
    ("b12", 0, 3, 1, "o21", 1, 2),
    ("c11", 0, 0, -1, "o22", 1, 3),
    ("c12", 0, 3, 1, "o22", 1, 4),
    ("o11", 0, 0, -1, "B", 1, 1),
    ("o12", 1, 0, 1, "a11", 0, 0),
    ("o12", 1, 1, -1, "a22", 0, 3),
    ("o12", 2, 0, -1, "o12", 1, 1),
    ("o21", 1, 1, 1, "b11", 0, 0),
    ("o21", 1, 2, -1, "b12", 0, 3),
    ("o22", 0, 0, -1, "o21", 1, 2),
    ("o22", 1, 3, 1, "c11", 0, 0),
    ("o22", 1, 4, -1, "c12", 0, 3),
    ("o22", 2, 0, 1, "B", 1, 2),
];

/// 한/글 2022: `nav_flow.hwpx` 의 표를 지나는 걸음(글자처럼 취급한 안쪽 표 g 만).
const FLOW_STEPS: &[Step] = &[
    ("f21", 1, 1, 1, "g11", 0, 0),
    ("f21", 1, 2, -1, "g12", 0, 3),
    ("g11", 0, 0, -1, "f21", 1, 1),
    ("g12", 0, 3, 1, "f21", 1, 2),
];

/// 한/글 2022: `nav_flow.hwpx` 에서 글자처럼 취급 아닌 표의 경계에서 제자리에 머무는 자리.
const FLOW_STAYS: &[(&str, usize, usize, i32)] = &[
    ("d11", 0, 0, -1),
    ("d22", 0, 3, 1),
    ("f11", 0, 0, -1),
    ("f22", 0, 3, 1),
];

/// 한/글 2022: 본문의 보통 걸음(문단 사이·글자 사이, 표 문단 앞뒤). `navigateNextEditable` 이 맡는다.
const BODY_PLAIN_STEPS: &[Step] = &[
    ("B", 0, 2, 1, "B", 1, 0),
    ("B", 1, 0, 1, "B", 1, 1),
    ("B", 1, 3, 1, "B", 2, 0),
    ("B", 2, 2, 1, "B", 3, 0),
    ("B", 3, 2, 1, "B", 4, 0),
    ("B", 4, 1, 1, "B", 4, 2),
    ("B", 4, 2, 1, "B", 4, 3),
    ("B", 4, 5, 1, "B", 5, 0),
    ("B", 5, 0, -1, "B", 4, 5),
    ("B", 4, 3, -1, "B", 4, 2),
    ("B", 4, 0, -1, "B", 3, 2),
    ("B", 3, 0, -1, "B", 2, 2),
    ("B", 2, 0, -1, "B", 1, 3),
    ("B", 1, 1, -1, "B", 1, 0),
    ("B", 1, 0, -1, "B", 0, 2),
];

const CASES: [(&str, &[Step]); 3] = [
    ("nav_tac_body.hwpx", BODY_STEPS),
    ("nav_tac_nested.hwpx", NESTED_STEPS),
    ("nav_flow.hwpx", FLOW_STEPS),
];

fn fixture(name: &str) -> Vec<u8> {
    let path = format!(
        "{}/tests/fixtures/issue_9748/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn open(bytes: &[u8]) -> HwpDocument {
    HwpDocument::from_bytes(bytes).expect("open")
}

/// 칸 이름(칸 첫 문단의 글) → (본문 문단, 칸 경로 — 마지막 단계의 칸 문단은 0).
fn cells(doc: &HwpDocument) -> BTreeMap<String, (usize, Path)> {
    fn walk(p: &Paragraph, top: usize, path: &Path, out: &mut BTreeMap<String, (usize, Path)>) {
        for (ci, ctrl) in p.controls.iter().enumerate() {
            let Control::Table(t) = ctrl else { continue };
            for (cell_idx, cell) in t.cells.iter().enumerate() {
                let label = cell.paragraphs[0].text.trim().to_string();
                let mut here = path.clone();
                here.push((ci, cell_idx, 0));
                for (cpi, cp) in cell.paragraphs.iter().enumerate() {
                    let mut inner = path.clone();
                    inner.push((ci, cell_idx, cpi));
                    walk(cp, top, &inner, out);
                }
                assert!(
                    out.insert(label.clone(), (top, here)).is_none(),
                    "칸 이름 {label} 이 두 번 나옴"
                );
            }
        }
    }
    let mut out = BTreeMap::new();
    for (pi, p) in doc.document().sections[0].paragraphs.iter().enumerate() {
        walk(p, pi, &Vec::new(), &mut out);
    }
    out
}

/// (칸 이름, 문단) → (본문 문단, 경로).
fn place(cells: &BTreeMap<String, (usize, Path)>, label: &str, para: usize) -> (usize, Path) {
    if label == "B" {
        return (para, Vec::new());
    }
    let (top, path) = cells
        .get(label)
        .unwrap_or_else(|| panic!("칸 {label} 없음"))
        .clone();
    let mut path = path;
    path.last_mut().unwrap().2 = para;
    (top, path)
}

fn query(doc: &HwpDocument, at: &(usize, Path), offset: usize, delta: i32) -> Value {
    let raw = doc
        .get_horizontal_table_step_native(0, at.0, &at.1, offset, delta)
        .unwrap_or_else(|e| panic!("{at:?} {offset} {delta}: {e:?}"));
    serde_json::from_str(&raw).unwrap_or_else(|e| panic!("{raw}: {e}"))
}

fn path_of(v: &Value) -> Path {
    v["cellPath"]
        .as_array()
        .expect("cellPath")
        .iter()
        .map(|e| {
            let n = |k: &str| e[k].as_u64().unwrap() as usize;
            (n("controlIndex"), n("cellIndex"), n("cellParaIndex"))
        })
        .collect()
}

/// 표를 지나는 걸음마다 조회 결과가 한/글의 도착 자리와 같은지.
fn check_steps(doc: &HwpDocument, name: &str, steps: &[Step]) {
    let cells = cells(doc);
    for &(fw, fp, fo, delta, tw, tp, to) in steps {
        let from = place(&cells, fw, fp);
        let want = place(&cells, tw, tp);
        let got = query(doc, &from, fo, delta);
        let label = format!("{name} {fw}:{fp}:{fo} {delta:+}");
        assert_eq!(got["moved"], true, "{label}: 옮겨야 함 → {got}");
        assert_eq!(
            (
                got["parentParaIndex"].as_u64().unwrap() as usize,
                path_of(&got)
            ),
            want,
            "{label}: 도착 칸 (한/글 {tw}:{tp}:{to})"
        );
        assert_eq!(
            got["charOffset"].as_u64().unwrap() as usize,
            to,
            "{label}: 도착 글자 자리 (한/글 {tw}:{tp}:{to})"
        );
    }
}

/// 문서의 모든 문단(본문·모든 칸)의 모든 논리 자리 × ←·→ 에서 옮기는 자리의 모음.
fn moved_everywhere(doc: &HwpDocument) -> BTreeSet<(String, usize, usize, i32)> {
    let cells = cells(doc);
    let mut lists: Vec<(String, usize)> = (0..doc.document().sections[0].paragraphs.len())
        .map(|p| ("B".to_string(), p))
        .collect();
    for (label, (top, path)) in &cells {
        let count = cell_para_count(doc, *top, path);
        lists.extend((0..count).map(|p| (label.clone(), p)));
    }
    let mut moved = BTreeSet::new();
    let mut positions = 0;
    for (label, para) in lists {
        let at = place(&cells, &label, para);
        let mut offset = 0;
        // 문단 길이를 넘는 자리는 거절된다 — 거절이 나오는 곳까지가 그 문단의 자리다.
        while doc
            .get_horizontal_table_step_native(0, at.0, &at.1, offset, 1)
            .is_ok()
        {
            for delta in [1, -1] {
                positions += 1;
                if query(doc, &at, offset, delta)["moved"] == true {
                    moved.insert((label.clone(), para, offset, delta));
                }
            }
            offset += 1;
        }
    }
    assert!(positions > 100, "검사한 자리가 너무 적음: {positions}");
    moved
}

/// 경로 끝 칸의 문단 수(공개 모델로 센다).
fn cell_para_count(doc: &HwpDocument, top: usize, path: &Path) -> usize {
    let mut para = &doc.document().sections[0].paragraphs[top];
    let mut count = 0;
    for &(ci, cell, cpi) in path {
        let Control::Table(t) = &para.controls[ci] else {
            panic!("표가 아님: {path:?}");
        };
        let paras = &t.cells[cell].paragraphs;
        count = paras.len();
        para = &paras[cpi];
    }
    count
}

fn expected_moves(steps: &[Step]) -> BTreeSet<(String, usize, usize, i32)> {
    steps
        .iter()
        .map(|&(w, p, o, d, ..)| (w.to_string(), p, o, d))
        .collect()
}

#[test]
fn table_steps_match_hancom_2022() {
    for (name, steps) in CASES {
        check_steps(&open(&fixture(name)), name, steps);
    }
}

#[test]
fn only_hancom_table_steps_move() {
    for (name, steps) in CASES {
        let doc = open(&fixture(name));
        assert_eq!(
            moved_everywhere(&doc),
            expected_moves(steps),
            "{name}: 옮기는 자리는 한/글이 표를 지나는 걸음의 출발 자리뿐이어야 함"
        );
    }
}

#[test]
fn non_inline_tables_are_left_to_the_existing_moves() {
    let doc = open(&fixture("nav_flow.hwpx"));
    let cells = cells(&doc);
    for &(w, p, o, d) in FLOW_STAYS {
        let got = query(&doc, &place(&cells, w, p), o, d);
        assert_eq!(got["moved"], false, "{w}:{p}:{o} {d:+}: {got}");
    }
    // 본문의 글자처럼 취급 아닌 표 문단(1)은 캐럿 자리가 하나뿐이고 들어가지 않는다.
    for d in [1, -1] {
        let got = query(&doc, &(1, Vec::new()), 0, d);
        assert_eq!(got["moved"], false, "본문 표 문단 {d:+}: {got}");
    }
}

#[test]
fn plain_body_steps_stay_with_navigate_next_editable() {
    let doc = open(&fixture("nav_tac_body.hwpx"));
    for &(_, fp, fo, delta, _, tp, to) in BODY_PLAIN_STEPS {
        let got = query(&doc, &(fp, Vec::new()), fo, delta);
        assert_eq!(got["moved"], false, "B:{fp}:{fo} {delta:+}: {got}");
        let nav: Value = serde_json::from_str(
            &doc.navigate_next_editable_wasm(0, fp as u32, fo as u32, delta, "[]"),
        )
        .unwrap();
        assert_eq!(
            (nav["para"].as_u64(), nav["charOffset"].as_u64()),
            (Some(tp as u64), Some(to as u64)),
            "B:{fp}:{fo} {delta:+}: navigateNextEditable {nav} (한/글 B:{tp}:{to})"
        );
    }
}

#[test]
fn refused_queries_change_nothing() {
    let doc = open(&fixture("nav_tac_nested.hwpx"));
    let before = doc.export_hwpx_native().expect("export");
    let cells = cells(&doc);
    let (top, o12) = place(&cells, "o12", 1);
    let bad: Vec<(&str, usize, Path, usize, i32)> = vec![
        ("없는 본문 문단", 99, Vec::new(), 0, 1),
        ("본문 문단 길이 넘음", 1, Vec::new(), 4, 1),
        ("방향 0", 1, Vec::new(), 1, 0),
        ("방향 2", 1, Vec::new(), 1, 2),
        ("표가 아닌 컨트롤", top, vec![(99, 0, 0)], 0, 1),
        ("없는 칸", top, vec![(o12[0].0, 99, 0)], 0, 1),
        ("없는 칸 문단", top, vec![(o12[0].0, o12[0].1, 9)], 0, 1),
        ("칸 문단 길이 넘음", top, o12.clone(), 3, -1),
        (
            "안쪽 경로가 표 아닌 문단을 지남",
            top,
            vec![(o12[0].0, o12[0].1, 2), (0, 0, 0)],
            0,
            1,
        ),
    ];
    for (why, para, path, offset, delta) in bad {
        assert!(
            doc.get_horizontal_table_step_native(0, para, &path, offset, delta)
                .is_err(),
            "{why}: 거절해야 함"
        );
    }
    assert_eq!(doc.export_hwpx_native().expect("export"), before);
}

#[test]
fn answers_survive_save_and_reopen() {
    for (name, steps) in CASES {
        let doc = open(&fixture(name));
        let moved = moved_everywhere(&doc);
        for (fmt, bytes) in [
            ("hwp", doc.export_hwp_native().expect("export hwp")),
            ("hwpx", doc.export_hwpx_native().expect("export hwpx")),
        ] {
            let again = open(&bytes);
            check_steps(&again, &format!("{name}→{fmt}"), steps);
            assert_eq!(moved_everywhere(&again), moved, "{name}→{fmt}: 옮기는 자리");
            let twice = open(&match fmt {
                "hwp" => again.export_hwp_native().expect("re-export hwp"),
                _ => again.export_hwpx_native().expect("re-export hwpx"),
            });
            check_steps(&twice, &format!("{name}→{fmt}→{fmt}"), steps);
        }
    }
}
