//! 고정형·관계형: 표의 마지막 줄 칸에서 ↓(`moveVerticalByPath`·`moveVertical`)가 한/글 2022 처럼
//! 「바로 아래 줄」로 가고, 아래에 아무것도 없으면 제자리에 머무는지 검사한다(#9748).
//! 주석 갱신: 2026-12-14 KST (+09:00). 새 파일.
//! 시각 측정: 비해당 — 조판·렌더러 코드를 바꾸지 않는다. 캐럿 좌표는 보지 않고 캐럿 주소(문단·칸 경로·
//! 논리 글자 자리)만 맞댄다.
//! 입력: `tests/fixtures/issue_9748/{down,up}_*.hwpx` — 한/글 2022 를 pyhwpx 자동화로 조작해 만든 합성
//! 견본(가짜 글). 칸마다 처음으로 글이 있는 문단에 칸 이름(t11, o12, a21 …)을 적어 두었고, 시험은 그
//! 이름으로 칸을 찾는다. 표는 모두 2×2. 작성자 정보(creator·lastsaveby)는 지웠다.
//! - `down_flow_text.hwpx`: 본문 「앞글 / [표 t] / 뒤글」.
//! - `down_flow_end.hwpx`: 본문 「앞글 / [표 t]」 — 표가 문서 끝(한/글이 표 뒤에 붙인 빈 문단을 XML 에서 지움.
//!   한/글이 다시 열어 저장해도 문단을 더하지 않았다).
//! - `down_tac_end.hwpx`: 본문 「앞글 / 가[글자처럼 취급한 표 t]」 — 문단 끝이자 문서 끝(같은 방법).
//! - `down_nested.hwpx`: 본문 「앞글 / [바깥 표 o] / 끝글」. o11 = 「o11 / [안쪽 표 a] / 다라」,
//!   o12 = 「o12 / [안쪽 표 b]」(칸이 표로 끝남, 아래 칸 o22 있음), o21 = 「o21」,
//!   o22 = 「o22 / [안쪽 표 c]」(칸이 표로 끝남, 바깥 표의 마지막 줄).
//! - `down_table_table.hwpx`: 본문 「앞글 / [표 t] / [표 u] / 끝글」.
//! - `up_doc_start.hwpx`: 본문 「[표 t] / 뒤글」 — 표가 문서 처음.
//! - `up_nested_first.hwpx`: 본문 「앞글 / [바깥 표 o] / 끝글」. o11 = 「[안쪽 표 f] / o11」,
//!   o12 = 「o12」, o21 = 「[안쪽 표 d] / o21」, o22 = 「o22」(안쪽 표가 칸의 첫 문단).
//!   표는 `down_tac_end` 의 t 말고 모두 글자처럼 취급하지 않는다.
//!
//! 고정형 기대값: 같은 견본을 한/글 2022 에서 열어 시작 칸에 캐럿을 두고(SetPos, 칸 끝은 MoveListEnd)
//! MoveDown·MoveUp 을 한 번 한 뒤 GetPos 로 읽은 자리. 편집 창에 보낸 실제 화살표 키 메시지
//! (WM_KEYDOWN)로도 재어 모두 같았다. 한/글 자리(UTF-16, 개체 8칸)는 저장본 XML 로 논리 자리
//! (글자 하나·글자처럼 취급한 개체 하나 = 한 칸)로 바꿨다. `DOWN_STEPS`·`UP_STEPS` 의 시작 자리는
//! 마우스로 누른 칸(칸 경로가 있는 자리)이다. 도착 글자 자리는 rhwp 가 x 로 고르는 값으로, 여기 적은
//! 걸음은 모두 한/글과 같다(다른 걸음이 생기면 `Step` 의 마지막 칸에 rhwp 값을 따로 적는다).
//!
//! 관계형: 깊이 1 표의 경계에서 경로 기반 이동은 평면 이동(키보드로 들어온 칸, 칸 경로 없음)과 같은
//! 자리로 가야 한다 — 원본의 「본문 탈출은 flat API 에서 처리」 설계. ↑ 로 깊이 1 표의 첫 줄을 나가면
//! 평면 이동은 표 문단 처음(#1481 의 「표 앞 조판부호 자리」)으로 간다. 한/글은 위 문단으로 가지만
//! (`UP_FLOW_HANCOM`) 그 규칙은 #1481 에서 정한 것이라 이 PR 은 바꾸지 않고 경로 기반 이동만 같게 한다.

use rhwp::model::control::Control;
use rhwp::model::paragraph::Paragraph;
use rhwp::wasm_api::HwpDocument;
use serde_json::Value;
use std::collections::BTreeMap;

type Path = Vec<(usize, usize, usize)>;
/// (칸 이름, 문단, 논리 자리). 칸 이름 `B` 는 본문.
type At = (&'static str, usize, usize);
/// (견본, 시작 자리, 방향, 한/글 도착 자리, rhwp 글자 자리가 한/글과 다르면 그 값).
type Step = (&'static str, At, i32, At, Option<usize>);

/// 한/글 2022: 표 마지막 줄 칸(누른 칸)에서 ↓ 한 번.
const DOWN_STEPS: &[Step] = &[
    // S1 본문 표, 뒤에 글 문단
    ("down_flow_text.hwpx", ("t21", 0, 0), 1, ("B", 2, 1), None),
    ("down_flow_text.hwpx", ("t22", 0, 0), 1, ("B", 2, 2), None),
    ("down_flow_text.hwpx", ("t22", 0, 3), 1, ("B", 2, 2), None),
    // S2 문서 끝 표 — 제자리
    ("down_flow_end.hwpx", ("t21", 0, 0), 1, ("t21", 0, 0), None),
    ("down_flow_end.hwpx", ("t22", 0, 0), 1, ("t22", 0, 0), None),
    ("down_flow_end.hwpx", ("t22", 0, 3), 1, ("t22", 0, 3), None),
    // S4 문서 끝의 글자처럼 취급한 표 — 제자리
    ("down_tac_end.hwpx", ("t21", 0, 0), 1, ("t21", 0, 0), None),
    ("down_tac_end.hwpx", ("t22", 0, 0), 1, ("t22", 0, 0), None),
    ("down_tac_end.hwpx", ("t22", 0, 3), 1, ("t22", 0, 3), None),
    // S5 칸 o11 안의 표 a, 그 칸에 뒤 문단 있음(원본도 이미 같음 — 회귀 지킴)
    ("down_nested.hwpx", ("a21", 0, 0), 1, ("o11", 2, 1), None),
    ("down_nested.hwpx", ("a22", 0, 0), 1, ("o11", 2, 2), None),
    ("down_nested.hwpx", ("a22", 0, 3), 1, ("o11", 2, 2), None),
    // S6 칸 o12 끝의 표 b — 바깥 표의 아래 칸 o22
    ("down_nested.hwpx", ("b21", 0, 0), 1, ("o22", 0, 1), None),
    ("down_nested.hwpx", ("b22", 0, 0), 1, ("o22", 0, 3), None),
    ("down_nested.hwpx", ("b22", 0, 3), 1, ("o22", 0, 3), None),
    // S6b 칸 o22 끝의 표 c, 바깥 표도 마지막 줄 — 바깥 표 밖 다음 문단
    ("down_nested.hwpx", ("c21", 0, 0), 1, ("B", 2, 2), None),
    ("down_nested.hwpx", ("c22", 0, 0), 1, ("B", 2, 2), None),
    ("down_nested.hwpx", ("c22", 0, 3), 1, ("B", 2, 2), None),
    // S7 다음 문단이 또 표 — 그 표의 첫 줄 칸(왼칸. 오른칸은 `ENTER_FIRST_CELL_HANCOM`)
    (
        "down_table_table.hwpx",
        ("t21", 0, 0),
        1,
        ("u11", 0, 0),
        None,
    ),
];

/// 한/글 2022: 안쪽 표 첫 줄 칸(누른 칸)에서 ↑ 한 번 — 바깥 칸의 앞 문단·바깥 표의 위 칸.
const UP_STEPS: &[Step] = &[
    // 칸 o11 안의 표 a, 그 칸에 앞 문단 있음(원본도 이미 같음 — 회귀 지킴)
    ("down_nested.hwpx", ("a11", 0, 0), -1, ("o11", 0, 1), None),
    ("down_nested.hwpx", ("a12", 0, 0), -1, ("o11", 0, 3), None),
    ("down_nested.hwpx", ("a12", 0, 3), -1, ("o11", 0, 3), None),
    // 칸 o21 의 첫 문단인 표 d — 바깥 표의 위 칸 o11 의 마지막 문단
    (
        "up_nested_first.hwpx",
        ("d11", 0, 0),
        -1,
        ("o11", 1, 1),
        None,
    ),
    (
        "up_nested_first.hwpx",
        ("d12", 0, 0),
        -1,
        ("o11", 1, 3),
        None,
    ),
    (
        "up_nested_first.hwpx",
        ("d12", 0, 3),
        -1,
        ("o11", 1, 3),
        None,
    ),
];

/// 깊이 1 표 경계를 나가는 경로 기반 이동 — 평면 이동과 같은 자리로 가야 한다.
/// (견본, 시작 칸, 방향). 시작 칸이 안쪽 표면 바깥 표를 나가는 자리까지 올라간 뒤 맞댄다.
const FLAT_PARITY: &[(&str, At, i32)] = &[
    ("down_flow_text.hwpx", ("t21", 0, 0), 1),
    ("down_flow_text.hwpx", ("t22", 0, 3), 1),
    ("down_flow_end.hwpx", ("t21", 0, 0), 1),
    ("down_tac_end.hwpx", ("t22", 0, 3), 1),
    ("down_table_table.hwpx", ("t21", 0, 0), 1),
    ("down_table_table.hwpx", ("t22", 0, 3), 1),
    ("down_flow_text.hwpx", ("t11", 0, 0), -1),
    ("down_flow_text.hwpx", ("t12", 0, 3), -1),
    ("down_table_table.hwpx", ("u11", 0, 0), -1),
    ("up_doc_start.hwpx", ("t11", 0, 0), -1),
    ("down_nested.hwpx", ("o11", 0, 0), -1),
];

/// 안쪽 표에서 바깥 표 경계까지 올라가 나가는 경로 기반 이동 — 바깥 칸의 평면 이동과 같은 자리.
/// (견본, 안쪽 시작 칸, 방향, 같은 자리로 가야 할 바깥 칸(평면)).
const NESTED_FLAT_PARITY: &[(&str, At, i32, At)] = &[
    ("down_nested.hwpx", ("c21", 0, 0), 1, ("o22", 1, 0)),
    ("up_nested_first.hwpx", ("f11", 0, 0), -1, ("o11", 0, 0)),
];

/// 한/글 2022: 깊이 1 표 첫 줄에서 ↑ — 위 문단(없으면 제자리). rhwp 평면 이동은 #1481 규칙대로 표 문단
/// 처음으로 간다(이 PR 은 바꾸지 않음). 기록용 — 시험은 rhwp 가 이 값과 다르다는 것만 확인한다.
const UP_FLOW_HANCOM: &[(&str, At, At)] = &[
    ("down_flow_text.hwpx", ("t11", 0, 0), ("B", 0, 1)),
    ("down_table_table.hwpx", ("u11", 0, 0), ("t21", 0, 0)),
    ("up_doc_start.hwpx", ("t11", 0, 0), ("t11", 0, 0)),
    ("up_nested_first.hwpx", ("f11", 0, 0), ("B", 0, 2)),
];

/// 한/글 2022: S7 오른칸에서 ↓ 는 아래 표의 같은 열 칸(u12)으로 간다. rhwp 는 평면 이동의 기존
/// `enter_paragraph` 대로 아래 표의 첫 칸(u11)으로 들어간다 — 표 들어가기 쪽 일이라 이 PR 범위 밖.
/// 기록용 — 시험은 rhwp 가 u11 로 가고 한/글 값과 다르다는 것만 확인한다.
const ENTER_FIRST_CELL_HANCOM: &[(&str, At, At)] = &[
    ("down_table_table.hwpx", ("t22", 0, 0), ("u12", 0, 0)),
    ("down_table_table.hwpx", ("t22", 0, 3), ("u12", 0, 2)),
];

const FIXTURES: [&str; 7] = [
    "down_flow_text.hwpx",
    "down_flow_end.hwpx",
    "down_tac_end.hwpx",
    "down_nested.hwpx",
    "down_table_table.hwpx",
    "up_doc_start.hwpx",
    "up_nested_first.hwpx",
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

/// 칸 이름(처음으로 글이 있는 칸 문단의 글) → (본문 문단, 칸 경로 — 마지막 단계의 칸 문단은 0).
fn cells(doc: &HwpDocument) -> BTreeMap<String, (usize, Path)> {
    fn walk(p: &Paragraph, top: usize, path: &Path, out: &mut BTreeMap<String, (usize, Path)>) {
        for (ci, ctrl) in p.controls.iter().enumerate() {
            let Control::Table(t) = ctrl else { continue };
            for (cell_idx, cell) in t.cells.iter().enumerate() {
                let label = cell
                    .paragraphs
                    .iter()
                    .map(|cp| cp.text.trim())
                    .find(|s| !s.is_empty())
                    .unwrap_or("")
                    .to_string();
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
    let (top, mut path) = cells
        .get(label)
        .unwrap_or_else(|| panic!("칸 {label} 없음"))
        .clone();
    path.last_mut().unwrap().2 = para;
    (top, path)
}

fn path_json(path: &Path) -> String {
    let entries: Vec<String> = path
        .iter()
        .map(|(c, e, p)| {
            format!("{{\"controlIndex\":{c},\"cellIndex\":{e},\"cellParaIndex\":{p}}}")
        })
        .collect();
    format!("[{}]", entries.join(","))
}

/// 결과 JSON → (본문 문단, 경로, 글자 자리). 평면 결과(칸 경로 없음)도 같은 꼴로 바꾼다.
fn landing(v: &Value) -> (usize, Path, usize) {
    let n = |x: &Value| x.as_u64().unwrap() as usize;
    let offset = n(&v["charOffset"]);
    assert_eq!(v["sectionIndex"], 0, "{v}");
    if let Some(entries) = v["cellPath"].as_array() {
        let path = entries
            .iter()
            .map(|e| {
                (
                    n(&e["controlIndex"]),
                    n(&e["cellIndex"]),
                    n(&e["cellParaIndex"]),
                )
            })
            .collect();
        (n(&v["parentParaIndex"]), path, offset)
    } else if v["parentParaIndex"].is_u64() {
        let path = vec![(
            n(&v["controlIndex"]),
            n(&v["cellIndex"]),
            n(&v["cellParaIndex"]),
        )];
        (n(&v["parentParaIndex"]), path, offset)
    } else {
        (n(&v["paragraphIndex"]), Vec::new(), offset)
    }
}

/// 누른 칸(칸 경로가 있는 자리)에서의 ↑↓ — Studio `moveVertical` 이 `cellPath` 로 부르는 길.
fn move_by_path(doc: &HwpDocument, at: &(usize, Path), offset: usize, delta: i32) -> Value {
    let raw = doc
        .move_vertical_by_path(
            0,
            at.0 as u32,
            &path_json(&at.1),
            offset as u32,
            delta,
            -1.0,
        )
        .unwrap_or_else(|_| panic!("moveVerticalByPath {at:?} {offset} {delta}"));
    serde_json::from_str(&raw).unwrap_or_else(|e| panic!("{raw}: {e}"))
}

/// 칸 경로 없는 평면 자리(키보드로 들어온 칸)에서의 ↑↓. 깊이 1 칸만.
fn move_flat(doc: &HwpDocument, at: &(usize, Path), offset: usize, delta: i32) -> Value {
    let raw = match at.1[..] {
        [] => doc.move_vertical(
            0,
            at.0 as u32,
            offset as u32,
            delta,
            -1.0,
            u32::MAX,
            u32::MAX,
            u32::MAX,
            u32::MAX,
        ),
        [(ci, cei, cpi)] => doc.move_vertical(
            0,
            cpi as u32,
            offset as u32,
            delta,
            -1.0,
            at.0 as u32,
            ci as u32,
            cei as u32,
            cpi as u32,
        ),
        _ => panic!("평면 이동은 깊이 1 칸만: {at:?}"),
    }
    .unwrap_or_else(|_| panic!("moveVertical {at:?} {offset} {delta}"));
    serde_json::from_str(&raw).unwrap_or_else(|e| panic!("{raw}: {e}"))
}

fn check_steps(doc: &HwpDocument, tag: &str, name: &str, steps: &[Step]) {
    let cells = cells(doc);
    for &(file, (fw, fp, fo), delta, (tw, tp, to), rhwp_offset) in steps {
        if file != name {
            continue;
        }
        let from = place(&cells, fw, fp);
        let got = landing(&move_by_path(doc, &from, fo, delta));
        let want = place(&cells, tw, tp);
        let label = format!("{tag} {fw}:{fp}:{fo} {delta:+}");
        assert_eq!(
            (got.0, got.1.clone()),
            want,
            "{label}: 도착 칸·문단 (한/글 {tw}:{tp}:{to}) — 받은 값 {got:?}"
        );
        assert_eq!(
            got.2,
            rhwp_offset.unwrap_or(to),
            "{label}: 도착 글자 자리 (한/글 {tw}:{tp}:{to})"
        );
    }
}

#[test]
fn down_from_clicked_last_row_matches_hancom_2022() {
    for name in FIXTURES {
        check_steps(&open(&fixture(name)), name, name, DOWN_STEPS);
    }
}

#[test]
fn up_from_clicked_first_row_of_nested_table_matches_hancom_2022() {
    for name in FIXTURES {
        check_steps(&open(&fixture(name)), name, name, UP_STEPS);
    }
}

#[test]
fn keyboard_entered_last_row_down_stays_at_document_end() {
    // 평면 자리(키보드로 들어온 칸)의 ↓ 도 문서 끝 표에서 문서 처음으로 튀지 않고 제자리.
    for (name, label, offset) in [
        ("down_flow_end.hwpx", "t21", 0),
        ("down_flow_end.hwpx", "t22", 3),
        ("down_tac_end.hwpx", "t21", 0),
        ("down_tac_end.hwpx", "t22", 3),
    ] {
        let doc = open(&fixture(name));
        let at = place(&cells(&doc), label, 0);
        let got = landing(&move_flat(&doc, &at, offset, 1));
        assert_eq!(
            got,
            (at.0, at.1.clone(), offset),
            "{name} {label}:0:{offset} ↓ (평면): 제자리여야 함"
        );
    }
}

#[test]
fn leaving_depth_one_table_by_path_matches_flat_navigation() {
    for &(name, (w, p, o), delta) in FLAT_PARITY {
        let doc = open(&fixture(name));
        let at = place(&cells(&doc), w, p);
        assert_eq!(at.1.len(), 1, "{name} {w}: 깊이 1 칸이어야 함");
        let by_path = landing(&move_by_path(&doc, &at, o, delta));
        let flat = landing(&move_flat(&doc, &at, o, delta));
        assert_eq!(
            by_path, flat,
            "{name} {w}:{p}:{o} {delta:+}: 경로 기반 = 평면"
        );
    }
}

#[test]
fn leaving_outer_table_from_nested_table_matches_flat_navigation() {
    for &(name, (w, p, o), delta, (ow, op, oo)) in NESTED_FLAT_PARITY {
        let doc = open(&fixture(name));
        let cells = cells(&doc);
        let at = place(&cells, w, p);
        assert_eq!(at.1.len(), 2, "{name} {w}: 깊이 2 칸이어야 함");
        let outer = place(&cells, ow, op);
        let by_path = landing(&move_by_path(&doc, &at, o, delta));
        let flat = landing(&move_flat(&doc, &outer, oo, delta));
        assert_eq!(
            by_path, flat,
            "{name} {w}:{p}:{o} {delta:+}: 바깥 칸 {ow}:{op}:{oo} 평면 이동과 같아야 함"
        );
        assert!(
            by_path.1.is_empty(),
            "{name} {w}: 바깥 표 밖(본문)으로: {by_path:?}"
        );
    }
}

#[test]
fn up_from_depth_one_first_row_keeps_issue_1481_rule() {
    // 평면 ↑ 는 #1481 대로 표 문단 처음(표 앞 조판부호 자리)으로 간다. 한/글 2022 는 위 문단으로 가며
    // 문서 처음 표에서는 제자리다(`UP_FLOW_HANCOM`). 이 차이는 이 PR 에서 바꾸지 않는다.
    for &(name, (w, p, o), (hw, hp, ho)) in UP_FLOW_HANCOM {
        let doc = open(&fixture(name));
        let cells = cells(&doc);
        let at = place(&cells, w, p);
        let got = landing(&move_by_path(&doc, &at, o, -1));
        assert_eq!(
            (got.1.len(), got.2),
            (0, 0),
            "{name} {w}: 본문 표 문단 처음으로 — {got:?}"
        );
        assert_eq!(got.0, at.0, "{name} {w}: 바깥 표 문단 — {got:?}");
        let hancom = place(&cells, hw, hp);
        assert_ne!(
            (got.0, got.1, got.2),
            (hancom.0, hancom.1, ho),
            "{name} {w}: 한/글 값과 같아졌다면 기록을 고칠 것"
        );
    }
}

#[test]
fn down_into_next_table_keeps_entering_its_first_cell() {
    for &(name, (w, p, o), (hw, hp, ho)) in ENTER_FIRST_CELL_HANCOM {
        let doc = open(&fixture(name));
        let cells = cells(&doc);
        let got = landing(&move_by_path(&doc, &place(&cells, w, p), o, 1));
        let first = place(&cells, "u11", 0);
        assert_eq!(
            (got.0, got.1.clone()),
            first,
            "{name} {w}:{p}:{o} ↓: 아래 표의 첫 칸 — {got:?}"
        );
        let hancom = place(&cells, hw, hp);
        assert_ne!(
            (got.0, got.1, got.2),
            (hancom.0, hancom.1, ho),
            "{name} {w}: 한/글 값과 같아졌다면 기록을 고칠 것"
        );
    }
}

#[test]
fn answers_survive_save_and_reopen() {
    for name in FIXTURES {
        let doc = open(&fixture(name));
        for (fmt, bytes) in [
            ("hwp", doc.export_hwp_native().expect("export hwp")),
            ("hwpx", doc.export_hwpx_native().expect("export hwpx")),
        ] {
            let again = open(&bytes);
            let tag = format!("{name}→{fmt}");
            check_steps(&again, &tag, name, DOWN_STEPS);
            check_steps(&again, &tag, name, UP_STEPS);
        }
    }
}
