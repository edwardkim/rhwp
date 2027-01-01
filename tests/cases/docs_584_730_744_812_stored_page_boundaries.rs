//! 고정형·관계형. 문서 #812·#744·#730·#584에서 쪽 경계의 표와 기준 줄이 한글 인쇄본과 같은 쪽, 같은 기준선에 놓이는지 검사한다. 전체 쪽수와 글줄의 기준선은 인쇄본 PDF에서 읽은 고정형(±2px)이고, 줄 수·채움선·포함 관계는 관계형이다.
//! 주석 갱신 2027-01-02 01:43 KST (새 파일).
//! 측정 2027-01-02, 96 DPI, silhouette_raw_match_percent(색상 경계 보정 전 2px 내용 실루엣 일치율), 기준은 한글 2020 인쇄본.
//! 문서 #812 `finance-ministry-issue-calendar.hwp` 62쪽: 전쪽 최저 Native 98.15%(24쪽)·fresh WASM 98.11%(24쪽); 4쪽 99.99·100.00, 7쪽 99.96·99.98, 8쪽 99.99·99.99, 9쪽 99.99·99.99, 12쪽 99.90·99.92, 13쪽 99.99·99.99, 24쪽 98.15·98.11, 25쪽 100.00·99.99, 36쪽 99.98·100.00.
//! 문서 #730 `community-service-order-study.hwp` 291쪽: 전쪽 최저 Native 99.13%(257쪽)·fresh WASM 99.14%(257쪽); 11쪽 100.00·99.96, 20쪽 99.99·99.98, 21쪽 100.00·99.99, 22쪽 100.00·100.00, 59쪽 99.99·100.00.
//! 문서 #744 `welfare-consultation-system-study.hwp` 132쪽: 전쪽 최저 Native 97.25%(16쪽)·fresh WASM 97.16%(16쪽); 5쪽 100.00·100.00, 79쪽 99.98·99.98, 84쪽 100.00·100.00, 85쪽 100.00·100.00, 94쪽 100.00·100.00, 95쪽 100.00·100.00, 96쪽 100.00·100.00, 97쪽 100.00·100.00, 102쪽 100.00·100.00, 113쪽 100.00·100.00, 114쪽 100.00·100.00, 115쪽 100.00·100.00.
//! 문서 #584 `eu-competition-consumer-law-report.hwp` 201쪽: 전쪽 최저 Native 98.76%(39쪽)·fresh WASM 98.80%(39쪽); 2쪽 99.96·99.96, 30쪽 99.99·99.99, 40쪽 99.31·99.37, 53쪽 99.82·99.85.
//! 증거: mydocs/pr/assets/issue_641_drawing_replay/
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType, TextRunNode};

const CALENDAR: &str = "samples/docs812/finance-ministry-issue-calendar.hwp";
const WELFARE: &str = "samples/docs744/welfare-consultation-system-study.hwp";
const SERVICE: &str = "samples/docs730/community-service-order-study.hwp";
const COMPETITION: &str = "samples/docs584/eu-competition-consumer-law-report.hwp";

fn open(name: &str, pages: u32) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let core = DocumentCore::from_bytes(&bytes).expect("open");
    assert_eq!(core.page_count(), pages);
    core
}

fn runs(core: &DocumentCore, number: u32) -> Vec<(TextRunNode, BoundingBox)> {
    fn collect(node: &RenderNode, found: &mut Vec<(TextRunNode, BoundingBox)>) {
        if let RenderNodeType::TextRun(run) = &node.node_type {
            found.push((run.clone(), node.bbox));
        }
        for child in &node.children {
            collect(child, found);
        }
    }
    let tree = core.build_page_render_tree(number - 1).expect("tree");
    let mut found = Vec::new();
    collect(&tree.root, &mut found);
    found
}

/// 쪽에서 `needle`(빈칸 없는 글)이 시작하는 줄들의 기준선.
fn baselines(core: &DocumentCore, number: u32, needle: &str) -> Vec<f64> {
    let mut text = String::new();
    let mut owners = Vec::new();
    for (run, bbox) in runs(core, number) {
        for ch in run.text.chars().filter(|ch| !ch.is_whitespace()) {
            text.push(ch);
            owners.extend(std::iter::repeat_n(bbox.y + run.baseline, ch.len_utf8()));
        }
    }
    text.match_indices(needle)
        .map(|(at, _)| owners[at])
        .collect()
}

/// 인쇄본의 (쪽, 글, 기준선 px)과 견준다.
fn assert_printed(core: &DocumentCore, printed: &[(u32, &str, f64)]) {
    let mut wrong = Vec::new();
    for &(page, needle, expected) in printed {
        let found = baselines(core, page, needle);
        if !found.iter().any(|y| (y - expected).abs() <= 2.0) {
            wrong.push(format!("{page}쪽 {needle}: {found:?} ≠ {expected}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// 한 칸 표는 저장된 개체 높이까지 첫 쪽을 채우고, 칸 안 글은 저장 줄이 되감긴 자리에서 나뉜다.
#[test]
fn docs_812_one_cell_tables_break_where_their_stored_lines_restart() {
    let core = open(CALENDAR, 62);
    assert_printed(
        &core,
        &[
            (4, "이슈캘린더1월", 111.7),
            (8, "느슨한통화", 96.3),
            (8, "조기2만원", 1027.5),
            (9, "경제수장3인", 1013.3),
            (12, "국가채무증가의", 989.6),
            (12, "국가채무가늘어난", 1032.2),
            (13, "일반회계적자를", 96.3),
            (13, "강만수기획", 1052.2),
        ],
    );
}

/// 칸 안 자리차지 표의 병합 칸 글이 새 쪽 원점에서 시작하면 안쪽 표도 그 자리에서 나뉜다.
#[test]
fn docs_812_nested_table_continues_at_the_stored_page_origin() {
    let core = open(CALENDAR, 62);
    assert_printed(
        &core,
        &[
            (24, "종부세부과기준일", 241.1),
            (24, "종부세정책방향", 900.6),
            (25, "개정종부세정책", 118.2),
            (25, "고수익을추구하는", 961.8),
        ],
    );
}

/// 표와 기준 줄이 함께 새 쪽을 열거나, 첫 조각이 쪽 바닥까지 채우거나, 쪽 맨 위 표의 기준 줄이
/// 자리를 차지하는 쪽들. 모두 저장 쪽 원점에서 이어진다.
#[test]
fn docs_744_tables_and_host_lines_open_the_same_pages() {
    let core = open(WELFARE, 132);
    assert_printed(
        &core,
        &[
            (5, "목차", 142.8),
            (5, "참고문헌", 822.4),
            (79, "연도별기관유형간", 165.3),
            (79, "은비율을차지", 883.0),
            (84, "연도별신설및변경여부", 165.3),
            (84, "지자체도중앙부처와", 873.6),
            (85, "순으로높게나타남", 875.5),
            (94, "시도의연도별", 810.6),
            (95, "기초자치단체의협의결과", 852.8),
            (96, "시군구의연도별", 167.2),
            (96, "제도시행초기인", 828.5),
            (97, "사업목적별협의결과", 166.9),
            (113, "메뉴별기능개요", 503.5),
            (113, "사회보장제도에관한", 873.3),
            (114, "온라인신청프로세스", 544.3),
        ],
    );
}

/// 빈칸을 줄여도 저장 줄이 글상자 폭을 넘으면 다시 나누고, 아래 정렬이면 늘어난 줄만큼 위로 올라간다.
/// 저장 두 줄이 인쇄본처럼 세 줄이 된다.
#[test]
fn docs_744_overflowing_chapter_title_is_refolded_from_the_bottom() {
    let core = open(WELFARE, 132);
    assert_printed(
        &core,
        &[(102, "정보화기술을활용한", 314.2), (102, "개선방안", 396.3)],
    );
}

/// 줄 간격 틈에 놓인 기준 문단의 표와 그 뒤 글이 인쇄본과 같은 쪽에서 이어진다.
#[test]
fn docs_730_table_in_the_line_gap_keeps_the_following_pages() {
    let core = open(SERVICE, 291);
    assert_printed(
        &core,
        &[
            (20, "명시적동의", 234.8),
            (20, "년표준안수정", 860.5),
            (20, "사회봉사명령이도입되기전", 915.6),
            (21, "자유박탈대신", 211.1),
            (22, "으로는범죄에", 182.4),
            (59, "응답자일반현황", 823.9),
        ],
    );
}

/// 쪽 번호가 다음 줄로 넘어간 오른쪽 탭은 폭이 0으로 저장된다. 채움선이 없고, 앞 글은 줄 폭에
/// 맞춰 배분한다. 쪽 번호가 같은 줄에 남은 앞 줄의 탭은 채움선을 지킨다.
#[test]
fn docs_730_wrapped_right_tab_has_no_leader_and_the_line_is_justified() {
    let core = open(SERVICE, 291);
    let found = runs(&core, 11);
    let line = |title: &str| {
        let y = baselines(&core, 11, title)[0];
        found
            .iter()
            .filter(|(run, bbox)| (bbox.y + run.baseline - y).abs() < 1.0)
            .collect::<Vec<_>>()
    };
    let wrapped = line("땀흘려일하는");
    let kept = line("중요성을실감한다고");
    assert!(wrapped
        .iter()
        .all(|(run, _)| run.style.tab_leaders.is_empty()));
    assert!(!wrapped.iter().any(|(run, _)| run.text.contains("199")));
    assert!(kept
        .iter()
        .any(|(run, _)| !run.style.tab_leaders.is_empty()));
    assert!(wrapped
        .iter()
        .any(|(run, _)| run.style.extra_word_spacing > 0.0));
}

/// 구역·단 정의만 가진 첫 문단은 개체를 가진 문단이 아니다. 그 줄이 표지 다음 쪽을 더 만들지 않는다.
#[test]
fn docs_584_section_definitions_do_not_count_as_objects_of_the_host_line() {
    let core = open(COMPETITION, 201);
    assert_printed(
        &core,
        &[
            (2, "사건처리절차연구", 455.4),
            (30, "초과하지않는범위", 948.3),
        ],
    );
}
