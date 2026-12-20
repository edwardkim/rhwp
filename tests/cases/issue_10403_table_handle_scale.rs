//! 고정형·관계형: 표 개체 손잡이(e·s·se) 끌기 엔진 연산(`scale_table_by_path_native`)이 한/글 2022 처럼 표의 열 너비·
//! 줄 높이를 비례로 바꾸는지(고정형, 허용 3 HWPUNIT), 표 안의 표에서 바깥 칸 크기는 그대로 두고 바깥 표 높이만
//! 따라가는지, 저장 → 다시 열기 뒤에도 같은지(관계형) 검사한다.
//! 주석 갱신 2026-12-19 08:47 KST. 직전 변경 2026-12-18 21:31:21 +0900, fbb25bffb75839e6bbf6b1e305fcb1c642908317.
//! 2026-12-19 한컴 2020 Print, Visual Sweep 96dpi 2px 색상 경계 보정 전 실루엣 일치율.
//! A·A2·B·C·D·M·Z 각 1쪽과 보호 대조 및 저장본 8개 각 1쪽 모두 Native/fresh WASM 100.00% (최저 동일).
//! 근거: mydocs/pr/assets/pr10518/pages.tsv, mydocs/pr/pr_10518_review.md. 화면 좌표를 고정하지 않는다.
//!
//! 입력: `tests/fixtures/issue_10403/table_handle_*.hwpx` — 한/글 2022 로 만든 가짜 표(「가11」 같은 칸 이름과
//! 「앞글/뒤글 가짜 견본」뿐)를 끌기 **전** 상태로 rhwp 가 다시 저장한 것(작성자 rhwp). A·A2·Z 는 3×3(A2 는 한 칸만 두 문단,
//! Z 는 표 안 여백이 큼), B 는 떠 있는 3×3, M 은 첫 줄 두 칸을 합친 3×3, C 는 3×3 가운데 칸 안의 2×2, D 는 3단 중첩.
//!
//! 고정형 기대값: 2026-12-15 같은 표를 한/글 2022 에서 손잡이로 실제 마우스로 끈 뒤 저장한 HWPX 의 칸 너비·높이와
//! 표 크기(`sz`)다. 엔진에 주는 목표는 한/글 결과의 표 크기다(마우스 거리를 크기로 바꾸는 것은 Studio 몫).
//! 최소에 막힌 경우는 막히기 전 목표를 준다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::table::Table;

const TOL: u32 = 3;

fn load(name: &str) -> DocumentCore {
    let path = format!(
        "{}/tests/fixtures/issue_10403/table_handle_{name}.hwpx",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("견본 {path} 없음: {e}"));
    DocumentCore::from_bytes(&bytes).unwrap()
}

/// 첫 본문 표에서 `depth` 단계 안쪽 표까지의 경로(첫 번째로 표를 품은 칸을 따라 내려간다).
fn table_path(core: &DocumentCore, depth: usize) -> (usize, Vec<(usize, usize, usize)>) {
    let (pi, ci) = core.document().sections[0]
        .paragraphs
        .iter()
        .enumerate()
        .find_map(|(pi, p)| {
            p.controls
                .iter()
                .position(|c| matches!(c, Control::Table(_)))
                .map(|ci| (pi, ci))
        })
        .expect("table");
    let mut path = vec![(ci, 0, 0)];
    for _ in 0..depth {
        let t = table_at(core, pi, &path);
        let (cell, cpi, ici) = t
            .cells
            .iter()
            .enumerate()
            .find_map(|(cell, c)| {
                c.paragraphs.iter().enumerate().find_map(|(cpi, p)| {
                    p.controls
                        .iter()
                        .position(|c| matches!(c, Control::Table(_)))
                        .map(|ici| (cell, cpi, ici))
                })
            })
            .expect("inner table");
        let last = path.len() - 1;
        path[last].1 = cell;
        path[last].2 = cpi;
        path.push((ici, 0, 0));
    }
    (pi, path)
}

fn table_at<'a>(core: &'a DocumentCore, pi: usize, path: &[(usize, usize, usize)]) -> &'a Table {
    let as_table = |c: &'a Control| -> &'a Table {
        let Control::Table(t) = c else { unreachable!() };
        t
    };
    let mut t = as_table(&core.document().sections[0].paragraphs[pi].controls[path[0].0]);
    for k in 1..path.len() {
        let (_, cell, cpi) = path[k - 1];
        t = as_table(&t.cells[cell].paragraphs[cpi].controls[path[k].0]);
    }
    t
}

/// 칸마다 (줄, 칸, 너비, 높이) — 줄·칸 순.
fn cells(t: &Table) -> Vec<(u16, u16, u32, u32)> {
    let mut v: Vec<_> = t
        .cells
        .iter()
        .map(|c| (c.row, c.col, c.width, c.height))
        .collect();
    v.sort();
    v
}

/// 줄 하나의 열 너비(그 줄 칸 순서).
fn row_widths(t: &Table, row: u16) -> Vec<u32> {
    cells(t)
        .into_iter()
        .filter(|c| c.0 == row)
        .map(|c| c.2)
        .collect()
}

/// 칸 하나 열의 줄 높이(위에서부터).
fn col_heights(t: &Table, col: u16) -> Vec<u32> {
    cells(t)
        .into_iter()
        .filter(|c| c.1 == col)
        .map(|c| c.3)
        .collect()
}

fn assert_near(what: &str, got: &[u32], want: &[u32]) {
    assert!(
        got.len() == want.len() && got.iter().zip(want).all(|(g, w)| g.abs_diff(*w) <= TOL),
        "{what}: 우리 {got:?} / 한글 {want:?}"
    );
}

fn scale(
    core: &mut DocumentCore,
    pi: usize,
    path: &[(usize, usize, usize)],
    w: Option<u32>,
    h: Option<u32>,
) {
    let r = core
        .scale_table_by_path_native(0, pi, path, w, h)
        .expect("scale");
    assert!(r.contains("\"ok\":true"), "{r}");
}

/// 3×3 표(A·B) 한 경우: 목표 → 열 너비·줄 높이·표 크기.
#[allow(clippy::too_many_arguments)]
fn check_3x3(
    name: &str,
    w: Option<u32>,
    h: Option<u32>,
    want_w: [u32; 3],
    want_h: [u32; 3],
    want_sz: (u32, u32),
) {
    let mut core = load(name);
    let (pi, path) = table_path(&core, 0);
    scale(&mut core, pi, &path, w, h);
    let t = table_at(&core, pi, &path);
    for r in 0..3 {
        assert_near(
            &format!("{name} {w:?}/{h:?} 줄{r} 너비"),
            &row_widths(t, r),
            &want_w,
        );
    }
    for c in 0..3 {
        assert_near(
            &format!("{name} {w:?}/{h:?} 열{c} 높이"),
            &col_heights(t, c),
            &want_h,
        );
    }
    assert_near(
        &format!("{name} {w:?}/{h:?} 표 크기"),
        &[t.common.width, t.common.height],
        &[want_sz.0, want_sz.1],
    );
}

#[test]
fn a_corner_edge_and_bottom_handles_scale_all_columns_and_rows() {
    // Q1 A_se_grow +20/+10 · A_se_shrink −15/−6, Q2 A_e_grow · A_s_grow(한 방향만).
    let w0 = [6689, 9524, 15193];
    let h0 = [2550, 3684, 4817];
    check_3x3(
        "A",
        Some(36783),
        Some(13598),
        [7834, 11155, 17794],
        [3138, 4533, 5927],
        (36783, 13598),
    );
    check_3x3(
        "A",
        Some(27161),
        Some(9353),
        [5786, 8238, 13137],
        [2159, 3119, 4075],
        (27161, 9353),
    );
    check_3x3(
        "A",
        Some(36783),
        None,
        [7834, 11155, 17794],
        h0,
        (36783, 11051),
    );
    check_3x3(
        "A",
        None,
        Some(13598),
        w0,
        [3138, 4533, 5927],
        (31406, 13598),
    );
    // 떠 있는 표(B)도 숫자가 같다.
    check_3x3(
        "B",
        Some(36783),
        Some(13598),
        [7834, 11155, 17794],
        [3138, 4533, 5927],
        (36783, 13598),
    );
}

#[test]
fn a_column_floor_water_fill_and_no_upper_limit() {
    // Q6: 열 최소 = 좌우 여백 + 283. A_e_min90 · A_e_min80 · A_e_min(두 열 최소) · A_e_min105(모두 최소) · A_e_huge100.
    let cases: [(u32, [u32; 3]); 5] = [
        (5974, [1303, 1801, 2870]),
        (8766, [1868, 2659, 4239]),
        (4106, [1303, 1303, 1500]),
        (1000, [1303, 1303, 1303]),
        (59706, [12716, 18106, 28884]),
    ];
    for (w, want) in cases {
        let mut core = load("A");
        let (pi, path) = table_path(&core, 0);
        scale(&mut core, pi, &path, Some(w), None);
        let t = table_at(&core, pi, &path);
        assert_near(&format!("A e {w}"), &row_widths(t, 0), &want);
        assert_near(
            &format!("A e {w} 선언 높이 그대로"),
            &col_heights(t, 0),
            &[2550, 3684, 4817],
        );
        let sum: u32 = want.iter().sum();
        assert!(
            t.common.width.abs_diff(sum) <= TOL,
            "A e {w}: 표 너비 {}",
            t.common.width
        );
    }
    // Z: 표 안 여백 850+850 → 열 최소 1983(Z_e_min).
    let mut core = load("Z");
    let (pi, path) = table_path(&core, 0);
    scale(&mut core, pi, &path, Some(1642), None);
    assert_eq!(
        row_widths(table_at(&core, pi, &path), 0),
        vec![1983, 1983, 1983]
    );
}

#[test]
fn a_narrow_columns_wrap_text_and_table_height_follows_content() {
    // Q6 A_e_min: 글자는 너비를 막지 않는다 — 줄바꿈되고 표가 길어진다(cellSz.h 는 그대로, sz.h 만 그려진 높이).
    // 한/글 sz.h = 18581. 줄바꿈 자리는 글꼴 너비에 달려 우리 값은 기록만 하고, 「선언 높이 그대로·표가 길어짐」만 본다.
    let mut core = load("A");
    let (pi, path) = table_path(&core, 0);
    scale(&mut core, pi, &path, Some(4106), None);
    let t = table_at(&core, pi, &path);
    assert_eq!(col_heights(t, 0), vec![2550, 3684, 4817]);
    assert!(t.common.height > 11051, "표 높이 {}", t.common.height);
}

#[test]
fn a_row_floor_is_each_cells_own_content() {
    // Q6 A_s_min: 줄 셋 다 1282(글줄 1000 + 위아래 141). A2_s_min: 두 문단 칸만 2882, 같은 줄 다른 칸 1282.
    check_3x3(
        "A",
        None,
        Some(1130),
        [6689, 9524, 15193],
        [1282, 1282, 1282],
        (31406, 3846),
    );
    let mut core = load("A2");
    let (pi, path) = table_path(&core, 0);
    scale(&mut core, pi, &path, None, Some(1130));
    let t = table_at(&core, pi, &path);
    let hs: Vec<u32> = cells(t).iter().map(|c| c.3).collect();
    assert_near(
        "A2_s_min 칸 높이",
        &hs,
        &[1282, 1282, 1282, 2882, 1282, 1282, 1282, 1282, 1282],
    );
    assert!(
        t.common.height.abs_diff(5446) <= TOL,
        "A2_s_min 표 높이 {}",
        t.common.height
    );
    // Z: 위아래 여백 425+425 → 1850(Z_s_min).
    check_3x3(
        "Z",
        None,
        Some(1130),
        [6689, 9524, 15193],
        [1850, 1850, 1850],
        (31406, 5550),
    );
}

#[test]
fn m_merged_cell_and_content_overflow_row() {
    // Q9 M_se_grow: 합친 칸 = 두 열 합, 첫 줄(내용 2882 > 선언 2550) = 2550×비율 + 332.
    // 목표 높이 = 그려진 11383 + A 와 같은 끈 만큼(+2547).
    let mut core = load("M");
    let (pi, path) = table_path(&core, 0);
    scale(&mut core, pi, &path, Some(36783), Some(13930));
    let t = table_at(&core, pi, &path);
    let got: Vec<u32> = cells(t).iter().flat_map(|c| [c.2, c.3]).collect();
    let want = [
        18989, 3470, 17794, 3470, // 0줄: 합친 칸, 3열
        7834, 4533, 11155, 4533, 17794, 4533, // 1줄
        7834, 5927, 11155, 5927, 17794, 5927, // 2줄
    ];
    assert_near("M_se_grow 칸", &got, &want);
    assert_near(
        "M_se_grow 표",
        &[t.common.width, t.common.height],
        &[36783, 13930],
    );

    // M_se_shrink: 목표 = 11383 − 1698. 1·2줄은 A 와 같고, 첫 줄은 내용(2882)에 막혀 그려진 높이 그대로.
    // 한/글은 첫 줄 칸을 합친 칸 2550·옆 칸 2882 로 적는다(칸마다 값이 엇갈림) — 그려진 줄 높이(2882)·표 높이로 본다.
    let mut core = load("M");
    let (pi, path) = table_path(&core, 0);
    scale(&mut core, pi, &path, Some(27161), Some(9685));
    let t = table_at(&core, pi, &path);
    assert_near(
        "M_se_shrink 합친 칸·3열 너비",
        &row_widths(t, 0),
        &[14024, 13137],
    );
    assert_near(
        "M_se_shrink 1줄 너비",
        &row_widths(t, 1),
        &[5786, 8238, 13137],
    );
    assert_near("M_se_shrink 1·2줄 높이", &col_heights(t, 1), &[3119, 4075]);
    let first_row = cells(t)
        .iter()
        .filter(|c| c.0 == 0)
        .map(|c| c.3)
        .max()
        .unwrap();
    assert_eq!(first_row, 2882, "M_se_shrink 첫 줄 그려진 높이");
    assert!(
        t.common.height.abs_diff(10076) <= TOL,
        "M_se_shrink 표 높이 {}",
        t.common.height
    );
}

#[test]
fn c_nested_table_grows_past_outer_cell_without_changing_outer_widths() {
    // Q5 C_in_se_grow: 안쪽 2×2 가 바깥 칸을 넘어도 바깥 열 너비·바깥 칸 선언 높이 그대로, 바깥 표 높이(sz)만 늘어난다.
    let mut core = load("C");
    let (pi, inner) = table_path(&core, 1);
    let outer = inner[..1].to_vec();
    let outer_before = cells(table_at(&core, pi, &outer));
    scale(&mut core, pi, &inner, Some(24420), Some(8778));
    let t = table_at(&core, pi, &inner);
    assert_near("C_in_se_grow 안쪽 너비", &row_widths(t, 0), &[10075, 14345]);
    assert_near("C_in_se_grow 안쪽 높이", &col_heights(t, 1), &[3614, 5164]);
    assert_near(
        "C_in_se_grow 안쪽 표",
        &[t.common.width, t.common.height],
        &[24420, 8778],
    );
    let o = table_at(&core, pi, &outer);
    assert_eq!(cells(o), outer_before, "바깥 칸 크기는 그대로");
    assert_eq!(o.common.width, 39911, "바깥 표 너비 그대로");
    assert!(
        o.common.height.abs_diff(17460) <= TOL,
        "바깥 표 높이 {}",
        o.common.height
    );

    // C_in_se_shrink: 바깥 그대로.
    let mut core = load("C");
    let (pi, inner) = table_path(&core, 1);
    scale(&mut core, pi, &inner, Some(11968), Some(3401));
    let t = table_at(&core, pi, &inner);
    assert_near("C_in_se_shrink 안쪽 너비", &row_widths(t, 0), &[4939, 7029]);
    assert_near(
        "C_in_se_shrink 안쪽 높이",
        &col_heights(t, 1),
        &[1401, 2000],
    );
    let o = table_at(&core, pi, &inner[..1]);
    assert_eq!((o.common.width, o.common.height), (39911, 15020));
    assert_eq!(cells(o), outer_before);

    // C_in_e_grow: 높이 그대로, 바깥 전혀 안 바뀜.
    let mut core = load("C");
    let (pi, inner) = table_path(&core, 1);
    scale(&mut core, pi, &inner, Some(24420), None);
    let t = table_at(&core, pi, &inner);
    assert_near("C_in_e_grow 안쪽 너비", &row_widths(t, 0), &[10075, 14345]);
    assert_near("C_in_e_grow 안쪽 높이", &col_heights(t, 1), &[1983, 2833]);
    let o = table_at(&core, pi, &inner[..1]);
    assert_eq!((o.common.width, o.common.height), (39911, 15020));
}

#[test]
fn c_outer_table_shrink_leaves_inner_table_alone() {
    // Q5 C_out_se_shrink: 바깥 가운데 열이 안쪽 표보다 좁아져도 막히지 않고 안쪽 표는 그대로.
    let mut core = load("C");
    let (pi, inner) = table_path(&core, 1);
    let inner_before = cells(table_at(&core, pi, &inner));
    let outer = inner[..1].to_vec();
    scale(&mut core, pi, &outer, Some(34251), Some(12756));
    let o = table_at(&core, pi, &outer);
    assert_near(
        "C_out_se_shrink 바깥 너비",
        &row_widths(o, 0),
        &[8174, 15472, 10605],
    );
    assert_near(
        "C_out_se_shrink 바깥 높이",
        &col_heights(o, 1),
        &[2648, 7463, 2645],
    );
    assert_near(
        "C_out_se_shrink 바깥 표",
        &[o.common.width, o.common.height],
        &[34251, 12756],
    );
    let t = table_at(&core, pi, &inner);
    assert_eq!(cells(t), inner_before, "안쪽 표 그대로");
    assert_eq!((t.common.width, t.common.height), (16213, 4816));
}

#[test]
fn d_three_levels_innermost_and_middle() {
    // Q5 D_in2_se_grow: 속 표를 키우면 가운데·바깥 표 sz.h 가 같이(+3006) 늘고 너비·칸은 그대로.
    let mut core = load("D");
    let (pi, p2) = table_path(&core, 2);
    let mid_before = cells(table_at(&core, pi, &p2[..2]));
    let out_before = cells(table_at(&core, pi, &p2[..1]));
    scale(&mut core, pi, &p2, Some(21586), Some(7927));
    let t = table_at(&core, pi, &p2);
    assert_near("D_in2_se_grow 속 너비", &row_widths(t, 0), &[8506, 13080]);
    assert_near("D_in2_se_grow 속 높이", &col_heights(t, 1), &[3397, 4530]);
    let m = table_at(&core, pi, &p2[..2]);
    let o = table_at(&core, pi, &p2[..1]);
    assert_eq!(cells(m), mid_before);
    assert_eq!(cells(o), out_before);
    assert_near(
        "D_in2_se_grow 가운데·바깥 표",
        &[
            m.common.width,
            m.common.height,
            o.common.width,
            o.common.height,
        ],
        &[26135, 12925, 45580, 21607],
    );

    // D_in2_se_shrink: 가운데·바깥 그대로.
    let mut core = load("D");
    let (pi, p2) = table_path(&core, 2);
    scale(&mut core, pi, &p2, Some(10549), Some(3116));
    let t = table_at(&core, pi, &p2);
    assert_near("D_in2_se_shrink 속 너비", &row_widths(t, 0), &[4158, 6391]);
    assert_near("D_in2_se_shrink 속 높이", &col_heights(t, 1), &[1336, 1780]);
    let m = table_at(&core, pi, &p2[..2]);
    let o = table_at(&core, pi, &p2[..1]);
    assert_eq!((m.common.width, m.common.height), (26135, 9919));
    assert_eq!((o.common.width, o.common.height), (45580, 18601));

    // D_in_se_grow: 가운데 표를 키워도 속 표는 그대로, 바깥 높이만.
    let mut core = load("D");
    let (pi, p2) = table_path(&core, 2);
    let p1 = p2[..2].to_vec();
    let inner_before = cells(table_at(&core, pi, &p2));
    scale(&mut core, pi, &p1, Some(31512), Some(12466));
    let m = table_at(&core, pi, &p1);
    assert_near(
        "D_in_se_grow 가운데 너비",
        &row_widths(m, 0),
        &[11483, 20029],
    );
    assert_near(
        "D_in_se_grow 가운데 높이",
        &col_heights(m, 1),
        &[3205, 9261],
    );
    // 경로가 가운데 표 칸 안 문단을 가리키므로 속 표는 그 칸에서 다시 찾는다.
    let (_, p2_after) = table_path(&core, 2);
    assert_eq!(cells(table_at(&core, pi, &p2_after)), inner_before);
    let o = table_at(&core, pi, &p2[..1]);
    assert_eq!(o.common.width, 45580);
    assert!(
        o.common.height.abs_diff(21148) <= TOL,
        "D_in_se_grow 바깥 높이 {}",
        o.common.height
    );
}

#[test]
fn save_and_reopen_keeps_scaled_sizes() {
    // 저장(HWPX) → 다시 열기: 칸 크기·표 크기가 그대로(바깥 표 높이 포함).
    let mut core = load("C");
    let (pi, inner) = table_path(&core, 1);
    scale(&mut core, pi, &inner, Some(24420), Some(8778));
    let before_in = cells(table_at(&core, pi, &inner));
    let before_out = table_at(&core, pi, &inner[..1]).common.height;
    let bytes = core.export_hwpx_native().expect("hwpx");
    let reopened = DocumentCore::from_bytes(&bytes).expect("reopen");
    let (rpi, rin) = table_path(&reopened, 1);
    assert_eq!(cells(table_at(&reopened, rpi, &rin)), before_in);
    assert_eq!(
        table_at(&reopened, rpi, &rin[..1]).common.height,
        before_out
    );
}

#[test]
fn unchanged_targets_report_no_change() {
    let mut core = load("A");
    let (pi, path) = table_path(&core, 0);
    let r = core
        .scale_table_by_path_native(0, pi, &path, Some(31406), None)
        .unwrap();
    assert!(r.contains("\"changed\":false"), "{r}");
    let r = core
        .scale_table_by_path_native(0, pi, &path, None, None)
        .unwrap();
    assert!(r.contains("\"changed\":false"), "{r}");
}

#[test]
fn protected_table_handle_keeps_cells_and_ancestor_heights_after_reopen() {
    for (name, depth) in [("A", 0), ("B", 0), ("C", 1)] {
        let suffix = if depth == 0 {
            "protected"
        } else {
            "protected-inner"
        };
        let file = format!(
            "{}/tests/fixtures/issue_10403/review/table_handle_{name}-{suffix}.hwpx",
            env!("CARGO_MANIFEST_DIR")
        );
        let input = std::fs::read(file).unwrap();
        let snapshot = |doc: &DocumentCore| {
            let (pi, path) = table_path(doc, depth);
            (1..=path.len())
                .map(|n| {
                    let t = table_at(doc, pi, &path[..n]);
                    (
                        t.common.width,
                        t.common.height,
                        t.common.size_protect,
                        cells(t),
                    )
                })
                .collect::<Vec<_>>()
        };
        for hwpx in [false, true] {
            let mut core = DocumentCore::from_bytes(&input).unwrap();
            let before = snapshot(&core);
            assert!(before[depth].2);
            if depth > 0 {
                assert!(!before[0].2);
            }
            for _ in 0..2 {
                let (pi, path) = table_path(&core, depth);
                let result = core
                    .scale_table_by_path_native(0, pi, &path, Some(36000), Some(13800))
                    .unwrap();
                assert!(result.contains("\"changed\":false"), "{name}: {result}");
                assert_eq!(snapshot(&core), before);
                let props = core
                    .get_table_properties_by_path_native(0, pi, &path)
                    .unwrap();
                assert!(props.contains("\"sizeProtect\":true"), "{name}: {props}");
                let bytes = if hwpx {
                    core.export_hwpx_native()
                } else {
                    core.export_hwp_native()
                }
                .unwrap();
                core = DocumentCore::from_bytes(&bytes).unwrap();
                assert_eq!(snapshot(&core), before);
            }
        }
    }
}

#[test]
fn returning_handle_to_start_preserves_declared_heights_of_merged_cells() {
    let mut core = load("M");
    let (pi, path) = table_path(&core, 0);
    let table = table_at(&core, pi, &path);
    let (w, h) = (table.common.width, table.common.height);
    let before = cells(table);
    for width in [None, Some(w)] {
        let result = core
            .scale_table_by_path_native(0, pi, &path, width, Some(h))
            .unwrap();
        assert!(result.contains("\"changed\":false"), "{result}");
        assert_eq!(cells(table_at(&core, pi, &path)), before);
    }
}

#[test]
fn horizontal_corner_drag_matches_right_handle_on_merged_table() {
    let mut right = load("M");
    let mut corner = load("M");
    let (pi, path) = table_path(&right, 0);
    let table = table_at(&right, pi, &path);
    let (w, h) = (table.common.width, table.common.height);
    let before = cells(table);
    scale(&mut right, pi, &path, Some(w + 4500), None);
    scale(&mut corner, pi, &path, Some(w + 4500), Some(h));
    let after = cells(table_at(&corner, pi, &path));
    assert_ne!(after, before);
    assert_eq!(after, cells(table_at(&right, pi, &path)));
    assert!(before.iter().zip(&after).all(|(a, b)| a.3 == b.3));
}
