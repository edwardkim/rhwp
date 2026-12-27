//! 관계형 — 칸 자기 여백 RowBreak 표의 쪽 소속·내용 순서(#10831). 쪽수는 고정형(57쪽).
//! 주석 갱신: 2026-12-25 17:30 KST
//!
//! 측정일 2026-12-25, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`,
//! 판정값 `silhouette_raw_match_percent`. 원본 `samples/issue10831/public_data_open_plan.hwp`
//! (행정안전부 공개 문서, HWP 5.0.3.4), 기준 `pdf/issue10831/public_data_open_plan-2020.pdf`
//! (한컴 2020 Print, 57쪽).
//!
//! - devel `dd02c9d02b` Native: 51·52·53·54쪽 68.32 / 36.94 / 37.24 / 35.36, 57/57쪽.
//! - 수정 후 Native: 51~54쪽 100.00 / 100.00 / 100.00 / 100.00, 전쪽 최저 98.73, 57/57쪽.
//! - 수정 후 fresh WASM: PR 본문의 전쪽 TSV 를 따른다.
//!
//! 문단 604(18×2)·606(17×2) 표는 칸 자기 여백 566HU(`apply_inner_margin`)를 쓴다. 두 줄 행은
//! 내용 34.7px + 여백 15.1px = 49.8px 이고, 개체 선언 높이(679.9 / 631.3px)는 한/글이 51→52쪽,
//! 52→53쪽에서 나눈 **첫 조각** 높이다. 종전에는 측정 887.0 / 830.4px 를 선언 높이로 0.77배
//! 비례 축소해 행이 38px 로 눌리고 둘째 줄이 칸에 잘렸으며, 표가 나뉘지 않아 뒤 내용이
//! 한 쪽씩 앞당겨졌다. 기대값은 한컴 2020 Print 의 쪽별 글자에서 정했다.
#![cfg(not(target_arch = "wasm32"))]

use std::process::Command;

const SAMPLE: &str = "samples/issue10831/public_data_open_plan.hwp";

fn rhwp_bin() -> String {
    std::env::var("CARGO_BIN_EXE_rhwp").unwrap_or_else(|_| env!("CARGO_BIN_EXE_rhwp").to_string())
}

fn repo_root() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn export_text() -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("rhwp_issue_10831_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("출력 디렉토리 생성");
    let done = Command::new(rhwp_bin())
        .current_dir(repo_root())
        .args(["export-text", SAMPLE, "-o", dir.to_str().expect("경로")])
        .output()
        .expect("rhwp 실행");
    assert!(
        done.status.success(),
        "export-text 실패: {}",
        String::from_utf8_lossy(&done.stderr)
    );
    dir
}

fn page_files(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .expect("출력 디렉토리")
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().is_some_and(|ext| ext == "txt"))
        .collect();
    files.sort();
    files
}

fn compact(text: &str) -> String {
    text.chars().filter(|ch| !ch.is_whitespace()).collect()
}

#[test]
fn own_margin_rowbreak_tables_split_where_hancom_splits() {
    let dir = export_text();
    let files = page_files(&dir);
    assert_eq!(files.len(), 57, "한컴 2020 Print 는 57쪽이다");
    let page = |n: usize| compact(&std::fs::read_to_string(&files[n - 1]).expect("쪽 텍스트"));
    let (p51, p52, p53) = (page(51), page(52), page(53));

    // 문단 604 표: 51쪽은 전라북도 행으로 끝나고 전라남도 행부터 52쪽으로 이어진다.
    let jeonbuk = compact("공연문화정보 서비스(OpenAPI) 등");
    let jeonnam = compact("CCTV위치도, 천일염 생산지");
    assert!(p51.contains(&jeonbuk), "51쪽에 전라북도 행이 있어야 한다");
    assert!(
        !p51.contains(&jeonnam),
        "전라남도 행이 51쪽에 있다 — 표를 선언 높이로 눌러 나누지 않은 상태다"
    );
    assert!(p52.contains(&jeonnam), "전라남도 행은 52쪽 첫머리다");
    assert!(
        p52.find(&jeonnam) < p52.find(&compact("연수협력기관 안내")),
        "52쪽은 앞 표의 이어진 조각 뒤에 교육행정기관 표가 온다"
    );

    // 문단 606 표: 52쪽은 전라남도 교육청 행으로 끝나고 경상북도 교육청 행부터 53쪽.
    let jeonnam_edu = compact("전라남도학생교육원 교육과정 안내");
    let gyeongbuk_edu = compact("교육비특별회계예산서");
    assert!(
        p52.contains(&jeonnam_edu),
        "52쪽에 전라남도 교육청 행이 있어야 한다"
    );
    assert!(
        !p52.contains(&gyeongbuk_edu),
        "경상북도 교육청 행이 52쪽에 있다 — 행을 눌러 한 쪽에 담은 상태다"
    );
    assert!(
        p53.contains(&gyeongbuk_edu),
        "경상북도 교육청 행은 53쪽이다"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
