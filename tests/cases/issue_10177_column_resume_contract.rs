//! 검사 유형: 관계형. 조판 반복문이 전달하는 상태와 스냅샷의 필드 대응을 검사한다.
//! 주석 갱신 2026-12-13T04:37:41+09:00. 직전 파일 커밋 2026-12-12T10:25:49+09:00 (2f29a41f77c27119f461e6d497e20f69ec0d3465).
//! 검사 입력은 `src/renderer/layout.rs`와 `src/renderer/layout/column_resume.rs`의 소스다.
//! 단 스냅샷에 누락된 상태, 되돌릴 때 빠진 필드, `used_height` 의존 여부를 확인하는 소스 계약 검사다.
//! 이 검사에는 실물 문서 원본과 래스터 측정값이 없다.
//! 변경 경로의 별도 실물 검증은 `mydocs/pr/assets/pr10219/README.md`에 기록한다.
//!
//! [#10177] 단 조판 이어 하기는 `build_single_column` 의 항목 반복이 항목 사이에 넘기는
//! 상태를 저장했다가 되돌린다. 저장에서 상태가 빠지는 것은 컴파일러가 봐 주지 않는다.
//! 여기서 본문을 읽어 고정한다.
//! - 항목 반복 전에 선언한 가변 지역 변수는 `ColumnFlowLocals` 의 필드와 같다.
//!   반복이 읽기만 하는 `shape_reserved` 는 뺀다.
//! - `LayoutEngine` 의 필드는 모두 `copy_flow_state_from` 의 구조 분해에 있다(옮길지 말지를
//!   정했다). 테스트 빌드에만 있는 필드가 있어 구조 분해가 `..` 을 쓰므로 컴파일러가 잡지 못한다.
//! - 이어 갈 때 `ColumnResumePoint` 의 필드는 모두 제자리에 넣는다. 구조 분해로 받아 두고 넣지
//!   않는 것은 컴파일러도 lint 도 잡지 못한다(저장소 설정이 쓰지 않는 변수를 허용한다).
//! - 단 조판은 `ColumnContent::used_height` 를 읽지 않는다. 이어 하기 판정이 이 값을 비교하지
//!   않기 때문이다.
#![cfg(not(target_arch = "wasm32"))]

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|error| panic!("read {path:?}: {error}"))
}

/// 반복이 읽기만 하는 지역 변수. 이어 간 재생은 이번 입력으로 다시 만든 값을 쓴다.
const READ_ONLY_IN_LOOP: [&str; 1] = ["shape_reserved"];

#[test]
fn column_flow_locals_cover_every_mutable_local_before_the_item_loop() {
    let layout = read(&repo().join("src/renderer/layout.rs"));
    let lines: Vec<&str> = layout.lines().collect();
    let start = lines
        .iter()
        .position(|line| line.trim_start().starts_with("fn build_single_column("))
        .expect("build_single_column 을 찾는다");
    let item_loop = lines[start..]
        .iter()
        .position(|line| {
            line.trim_start()
                .starts_with("for (item_ordinal, item) in col_content.items")
        })
        .expect("항목 반복을 찾는다")
        + start;
    // 함수 본문 바로 아래(들여쓰기 8칸)에 선언한 것만 반복까지 살아 있다.
    let declared: BTreeSet<&str> = lines[start..item_loop]
        .iter()
        .filter_map(|line| line.strip_prefix("        let mut "))
        .map(|rest| {
            rest.split(|c: char| !(c.is_alphanumeric() || c == '_'))
                .next()
                .expect("변수 이름")
        })
        .filter(|name| !READ_ONLY_IN_LOOP.contains(name))
        .collect();
    assert!(declared.len() > 20, "선언을 읽지 못했다: {declared:?}");

    let resume = read(&repo().join("src/renderer/layout/column_resume.rs"));
    let body = resume
        .split_once("pub(crate) struct ColumnFlowLocals {")
        .and_then(|(_, rest)| rest.split_once("\n}"))
        .map(|(body, _)| body)
        .expect("ColumnFlowLocals 를 찾는다");
    let fields: BTreeSet<&str> = body
        .lines()
        .filter_map(|line| line.trim_start().strip_prefix("pub(super) "))
        .filter_map(|rest| rest.split_once(':').map(|(name, _)| name))
        .collect();

    assert_eq!(
        declared, fields,
        "항목 반복 전의 가변 지역 변수와 ColumnFlowLocals 의 필드가 같아야 한다"
    );
}

/// `pub struct LayoutEngine` 의 필드 이름. 테스트 빌드에만 있는 필드는 뺀다.
fn engine_fields(layout: &str) -> BTreeSet<&str> {
    let body = layout
        .split_once("pub struct LayoutEngine {")
        .and_then(|(_, rest)| rest.split_once("\n}"))
        .map(|(body, _)| body)
        .expect("LayoutEngine 을 찾는다");
    let mut fields = BTreeSet::new();
    let mut test_only = false;
    for line in body.lines() {
        // 필드 선언은 들여쓰기 4칸이다. 더 깊은 줄은 앞 필드의 타입이 이어진 것이다.
        let Some(rest) = line.strip_prefix("    ") else {
            continue;
        };
        if rest.starts_with(' ') || rest.starts_with("//") {
            continue;
        }
        if rest.starts_with("#[") {
            test_only |= rest.starts_with("#[cfg(test)]");
            continue;
        }
        let rest = match rest.strip_prefix("pub") {
            Some(visible) => visible
                .split_once(' ')
                .map(|(_, rest)| rest)
                .unwrap_or(visible),
            None => rest,
        };
        let Some((name, _)) = rest.split_once(':') else {
            continue;
        };
        if !test_only {
            fields.insert(name);
        }
        test_only = false;
    }
    fields
}

#[test]
fn engine_flow_copy_names_every_engine_field() {
    let layout = read(&repo().join("src/renderer/layout.rs"));
    let fields = engine_fields(&layout);
    assert!(fields.len() > 60, "필드를 읽지 못했다: {fields:?}");

    let resume = read(&repo().join("src/renderer/layout/column_resume.rs"));
    let pattern = resume
        .split_once("let LayoutEngine {")
        .and_then(|(_, rest)| rest.split_once("} = from;"))
        .map(|(pattern, _)| pattern)
        .expect("copy_flow_state_from 의 구조 분해를 찾는다");
    let named: BTreeSet<&str> = pattern
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with("//") && *line != "..")
        .map(|line| line.trim_end_matches(',').trim_end_matches(": _"))
        .collect();

    assert_eq!(
        fields, named,
        "LayoutEngine 의 필드는 모두 copy_flow_state_from 의 구조 분해에 있어야 한다"
    );
}

/// 이어 갈 때 `ColumnResumePoint` 의 필드마다 값을 제자리에 넣는 문장.
/// 필드를 더하면 그 필드를 넣는 문장도 여기에 적는다.
const RESTORE_STATEMENTS: [(&str, &str); 5] = [
    ("item_ordinal", "restored_at"),
    ("engine", "self.copy_flow_state_from(&engine);"),
    ("frame", "*tree = frame;"),
    ("paper_images", "*paper_images = restored_paper_images;"),
    ("locals", "} = locals;"),
];

#[test]
fn column_restore_puts_back_every_field_of_the_resume_point() {
    let resume = read(&repo().join("src/renderer/layout/column_resume.rs"));
    let body = resume
        .split_once("pub(crate) struct ColumnResumePoint {")
        .and_then(|(_, rest)| rest.split_once("\n}"))
        .map(|(body, _)| body)
        .expect("ColumnResumePoint 를 찾는다");
    let fields: BTreeSet<&str> = body
        .lines()
        .map(str::trim_start)
        .filter(|line| line.starts_with("pub("))
        .filter_map(|line| line.split_once(") "))
        .filter_map(|(_, rest)| rest.split_once(':').map(|(name, _)| name))
        .collect();
    let listed: BTreeSet<&str> = RESTORE_STATEMENTS.iter().map(|(field, _)| *field).collect();
    assert_eq!(
        fields, listed,
        "ColumnResumePoint 의 필드마다 되돌리는 문장을 RESTORE_STATEMENTS 에 적어야 한다"
    );

    let layout = read(&repo().join("src/renderer/layout.rs"));
    let arm = layout
        .split_once("} = restore.into_point();")
        .and_then(|(_, rest)| rest.split_once("None => 0,"))
        .map(|(arm, _)| arm)
        .expect("이어 가는 분기를 찾는다");
    let statements: BTreeSet<&str> = arm.lines().map(str::trim).collect();
    for (field, statement) in RESTORE_STATEMENTS {
        assert!(
            statements.contains(statement),
            "이어 갈 때 `{field}` 를 제자리에 넣는 문장이 없다: `{statement}`"
        );
    }
}

fn layout_sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).expect("read_dir") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            layout_sources(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn column_layout_does_not_read_used_height() {
    let mut files = vec![repo().join("src/renderer/layout.rs")];
    layout_sources(&repo().join("src/renderer/layout"), &mut files);
    for file in files {
        let text = read(&file);
        assert!(
            !text.contains(".used_height"),
            "{file:?} 가 used_height 를 읽는다. 이어 하기 판정이 이 값을 비교해야 한다"
        );
    }
}
