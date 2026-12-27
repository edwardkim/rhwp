//! 관계형·고정형: 원본 HWP의 현재 줄 구성과 중첩 표의 물리 프레임·내용 소유를 보호한다.
//! 주석 갱신: 2026-12-27T03:37:30+09:00.
//! 직전 파일 변경: 2026-11-23T16:50:07+09:00, d9dc704e1aa543bb4f3ff3997754ea4b601c0574.
//! 2026-12-27 KST에 한글 2024로 다시 인쇄해 첫 조각과 자식 표가 끝나는 줄을 확인했다.
//! 96 DPI Print, 호환 2024, PDFium, 보정 전 2px 실루엣. 25쪽과 27쪽의 보정 후 Native는 모두 100.00%.
//! 25쪽은 선언 높이, 27쪽은 두 괘선 사이 여백 합과 인쇄 좌표(±2px)를 확인한다.
//! 근거는 mydocs/pr/assets/integration_10879_10902_20261227/regulatory-frame.md와 controls.tsv에 있다.
//! PDF는 pdf/integration_10879_10902_20261227/86712_regulatory_analysis-2024.pdf다.
//!
//! 기존 대조 측정: 2026-11-22 KST, Print·compat2024·96DPI·PDFium·보정 전2px raw.
//! 독립 Print와 같은 전64쪽, 최저 Native98.08% / fresh WASM98.11%.
//! 20·21·26·28·29쪽 양쪽100.00%;25쪽98.08/98.11%,27쪽98.18/98.16%.
//! 근거: mydocs/pr/assets/issues7754_7765/source32/README.md 및 issue7765-hwp의 전쪽 TSV.
//! PDF: pdf/issue7382-regression-review/86712_regulatory_analysis-font-supplied-2024.pdf.
//! 기존 별칭·내용 소유 관계와 독립 Print를 확대 판독한28·29쪽 ±2px 좌표를 유지한다.
//! 원본별 다른 HWPX 분할을 이 HWP 기대값으로 대체하지 않는다.
#![cfg(not(target_arch = "wasm32"))]

use serde_json::Value;
use std::{fs, path::PathBuf, process::Command, sync::OnceLock};

fn pages() -> &'static Vec<Value> {
    static PAGES: OnceLock<Vec<Value>> = OnceLock::new();
    PAGES.get_or_init(|| load_pages(25..=29))
}

fn load_pages(numbers: impl IntoIterator<Item = usize>) -> Vec<Value> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let output = root.join("output").join(format!(
        "issue7765-current-frames-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&output).unwrap();
    let binary =
        std::env::var("CARGO_BIN_EXE_rhwp").unwrap_or_else(|_| env!("CARGO_BIN_EXE_rhwp").into());
    let mut result = Vec::new();
    for page in numbers {
        let folder = output.join(format!("p{page:03}"));
        let exported = Command::new(&binary)
            .arg("export-render-tree")
            .arg(root.join("samples/86712_regulatory_analysis.hwp"))
            .args(["--compat", "2024", "--page", &(page - 1).to_string(), "-o"])
            .arg(&folder)
            .output()
            .unwrap();
        assert!(
            exported.status.success(),
            "{page}쪽 실제 출력: {}",
            String::from_utf8_lossy(&exported.stderr)
        );
        let files: Vec<_> = fs::read_dir(&folder)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
            .collect();
        assert_eq!(files.len(), 1, "요청한 한 쪽의 렌더 트리만 사용한다");
        result.push(serde_json::from_slice(&fs::read(&files[0]).unwrap()).unwrap());
    }
    fs::remove_dir_all(output).unwrap();
    result
}

fn children(node: &Value) -> impl Iterator<Item = &Value> {
    node.get("children")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
}

fn text(node: &Value) -> String {
    let own = if node["type"] == "TextRun" {
        node["text"].as_str().unwrap_or_default()
    } else {
        ""
    };
    let mut result: String = own.chars().filter(|ch| !ch.is_whitespace()).collect();
    for child in children(node) {
        result.push_str(&text(child));
    }
    result
}

fn table(node: &Value, paragraph: u64, rows: u64, columns: u64) -> Option<&Value> {
    if node["type"] == "Table"
        && node["pi"] == paragraph
        && node["ci"] == 0
        && node["rows"] == rows
        && node["cols"] == columns
    {
        return Some(node);
    }
    children(node).find_map(|child| table(child, paragraph, rows, columns))
}

fn bounds(node: &Value) -> [f64; 4] {
    let b = &node["bbox"];
    let number = |name: &str| b[name].as_f64().unwrap();
    let (x, y) = (number("x"), number("y"));
    [x, y, x + number("w"), y + number("h")]
}

fn near(actual: f64, expected: f64, description: &str) {
    assert!(
        (actual - expected).abs() <= 2.0,
        "{description}: 독립 Print {expected:.5}, 실제 {actual:.5}, 허용 ±2CSSpx"
    );
}

#[test]
fn installed_program_alias_preserves_current_source_frames() {
    use rhwp::{renderer::font_environment::FontEnvironment, DocumentCore};
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let bytes = fs::read(root.join("samples/86712_regulatory_analysis.hwp")).unwrap();
    let mut core = DocumentCore::from_bytes(&bytes).unwrap();
    let before: Vec<Value> = [27, 28]
        .into_iter()
        .map(|page| {
            serde_json::from_str(&core.build_page_render_tree(page).unwrap().root.to_json())
                .unwrap()
        })
        .collect();
    // 같은 KoPub Light SFNT의 name 6과 name 16이다. 설치 글꼴 없이도
    // 공개 API의 인증 → 스타일 해소 → 현재 줄 구성 → 최종 프레임을 검사한다.
    let selected = core
        .build_font_environment_from_available_programs(
            r#"[{"query":"KoPubDotumLight","family":"KoPubDotum","programId":"same-light-program","trueType":true}]"#,
        )
        .unwrap();
    core.set_font_environment(Some(FontEnvironment::from_json(&selected).unwrap()))
        .unwrap();
    for (page, prior) in [27, 28].into_iter().zip(before) {
        let after: Value =
            serde_json::from_str(&core.build_page_render_tree(page).unwrap().root.to_json())
                .unwrap();
        for (paragraph, rows, cols) in [(172, 28, 4), (182, 5, 2)] {
            match (
                table(&prior, paragraph, rows, cols),
                table(&after, paragraph, rows, cols),
            ) {
                (Some(a), Some(b)) => {
                    assert_eq!(
                        bounds(a),
                        bounds(b),
                        "같은 프로그램 별칭은 표 프레임을 바꾸지 않는다"
                    );
                    assert_eq!(
                        text(a),
                        text(b),
                        "같은 프로그램 별칭은 내용 소유를 바꾸지 않는다"
                    );
                }
                (None, None) => {}
                _ => panic!("같은 프로그램 별칭이 표의 페이지 소유를 바꿨다"),
            }
        }
    }
}

#[test]
fn continuation_keeps_the_terminal_text_on_its_own_page_once() {
    let phrase = "각주민대표단별로약1년간운영하는것으로가정";
    let owner_counts: Vec<_> = pages()
        .iter()
        .map(|page| text(page).matches(phrase).count())
        .collect();
    // 독립 Print p26의 끝 문장이다. 앞쪽으로 당기거나 이어받기에서 복제하지 않는다.
    assert_eq!(owner_counts, [0, 1, 0, 0, 0]);

    // 같은 컷이어도 다음 줄의 이송 간격까지 칠하면 25쪽 마지막 가로선이 내려간다.
    // 저장 원본에서 닫히는 부모·자식 첫 조각을 실제 그린 선 사이의 높이와 대조한다.
    // 표와 칸의 bbox는 잘린 자식의 정렬 영역까지 포함하므로 괘선의 대용이 아니다.
    use rhwp::{model::control::Control, renderer::hwpunit_to_px};
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("samples/86712_regulatory_analysis.hwp");
    let source = rhwp::parser::parse_hwp(&fs::read(path).unwrap()).unwrap();
    let Control::Table(parent) = &source.sections[0].paragraphs[161].controls[0] else {
        panic!("원본 비용 표");
    };
    let host = parent
        .cells
        .iter()
        .find(|cell| cell.row == 6 && cell.col == 1)
        .unwrap();
    let [Control::ColumnDef(columns), Control::Table(inner)] =
        host.paragraphs[0].controls.as_slice()
    else {
        panic!("단 정의에 이어지는 근거설명 표");
    };
    assert_eq!(columns.column_count, 1);
    let padding = host.effective_vertical_padding_hu(&parent.padding);
    assert_eq!(
        host.height,
        u32::try_from(padding).unwrap(),
        "부모 칸은 여백만 선언한다"
    );
    let opening = table(&pages()[0], 161, 7, 2).expect("25쪽 비용 표의 첫 조각");
    let mut rules: Vec<_> = children(opening)
        .filter(|node| node["type"] == "Line")
        .map(bounds)
        .filter(|[left, top, right, bottom]| right - left > bottom - top)
        .map(|[_, top, _, bottom]| (top + bottom) / 2.0)
        .collect();
    rules.sort_by(f64::total_cmp);
    assert_eq!(rules.len(), usize::from(parent.row_count) + 1);
    let bottom = rules[usize::from(parent.row_count)];
    let outer_hu = i32::try_from(parent.common.height).unwrap();
    let inner_hu = i32::try_from(inner.common.height).unwrap();
    // 96 DPI 렌더 트리의 좌표는 소수 첫째 자리까지만 남는다.
    for (top, height) in [
        (rules[0], outer_hu),
        (rules[usize::from(host.row)], inner_hu + padding),
    ] {
        let expected = hwpunit_to_px(height, 96.0);
        assert!(
            (bottom - top - expected).abs() <= 0.2,
            "25쪽 괘선 간격 {top}..{bottom}과 원본 높이 {height}HU 불일치"
        );
    }
}

#[test]
fn opening_with_a_complete_descendant_preserves_both_padding_edges() {
    let page = &pages()[2];
    let outer = table(page, 172, 28, 4).expect("27쪽의 바깥 표");
    let child = table(outer, 20, 3, 12).expect("27쪽에서 닫힌 공사비지수 표");
    let last_rule = |node: &Value| {
        children(node)
            .filter(|item| item["type"] == "Line")
            .map(bounds)
            .filter(|[x0, y0, x1, y1]| x1 - x0 > y1 - y0)
            .map(|[_, y0, _, y1]| (y0 + y1) / 2.0)
            .max_by(f64::total_cmp)
            .expect("표 아래 가로선")
    };
    // 한컴 2024 Print p27의 가로선 중심. 손자 표 아래 여백(283 HU)과
    // 래퍼 및 부모 아래 안여백(141 + 223 HU)은 한 번씩만 들어간다.
    let inner_y = last_rule(child);
    let outer_y = last_rule(outer);
    near(inner_y, 1031.192, "안쪽 공사비지수 표의 끝");
    near(outer_y, 1039.823, "바깥 근거설명 칸의 끝");
    let expected = rhwp::renderer::hwpunit_to_px(283 + 141 + 223, 96.0);
    assert!(
        (outer_y - inner_y - expected).abs() <= 0.2,
        "27쪽 가로선 간격 {}px, 저장 여백 합 {expected}px",
        outer_y - inner_y
    );
}

#[test]
fn completed_current_object_frame_keeps_the_next_table_print_origin() {
    let page = &pages()[3];
    let prior = bounds(table(page, 172, 28, 4).expect("p28의 첫 표 끝 조각"));
    let next = bounds(table(page, 182, 5, 2).expect("p28의 다음 표 첫 조각"));
    // 공급 글꼴 한컴2024 Print p28의 두 표 괘선(PDF point ×96/72).
    near(prior[0], 77.5146, "이전 표 왼쪽");
    near(prior[2], 712.5333, "이전 표 오른쪽");
    near(
        prior[3],
        384.6986,
        "현재 본체와 빈 종료 줄을 담은 아래 괘선",
    );
    near(
        next[1],
        400.3613,
        "원본 끝 줄간격을 재가산하지 않은 다음 표 위 괘선",
    );
    assert!(prior[3] <= next[1], "두 소유 표가 겹치면 안 된다");
}

#[test]
fn final_fragment_keeps_the_empty_line_box_inside_its_print_border() {
    let page = &pages()[4];
    let frame = bounds(table(page, 182, 5, 2).expect("p29의 마지막 표 조각"));
    // 독립 Print p29의 마지막 괘선이다. 글자가 없는 종료 문단도 줄 상자를 소유한다.
    near(frame[1], 77.5146, "끝 조각 위 괘선");
    near(frame[3], 288.4840, "빈 종료 줄을 보존한 끝 조각 아래 괘선");
    assert!(text(page).contains("안정적인주택공급"));
}

#[test]
fn successive_saved_restarts_with_link_fields_keep_their_page_owners() {
    fn lines<'a>(node: &'a Value, paragraph: u64, result: &mut Vec<&'a Value>) {
        if node["type"] == "TextLine" && node["pi"] == paragraph {
            result.push(node);
            return;
        }
        for child in children(node) {
            lines(child, paragraph, result);
        }
    }

    let selected = load_pages([20, 21]);
    let first = table(&selected[0], 101, 1, 1).expect("Print20쪽의 이어받기 표");
    let second = table(&selected[1], 101, 1, 1).expect("Print21쪽의 종료 표");
    let mut before = Vec::new();
    let mut after = Vec::new();
    lines(first, 69, &mut before);
    lines(second, 69, &mut after);
    // 독립 Print20쪽은 두 줄을 소유하며 21쪽은 마지막 '다'에서 시작한다.
    assert_eq!(
        before.len(),
        2,
        "표식 때문에 앞쪽의 끝 줄을 이월하면 안 된다"
    );
    assert_eq!(after.len(), 1);
    assert_eq!(text(after[0]), "다");

    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let source = rhwp::parser::parse_hwp(
        &fs::read(root.join("samples/86712_regulatory_analysis.hwp")).unwrap(),
    )
    .unwrap();
    let rhwp::model::control::Control::Table(source_table) =
        &source.sections[0].paragraphs[101].controls[0]
    else {
        panic!("원본 표가 필요하다");
    };
    let paragraph = &source_table.cells[0].paragraphs[69];
    assert!(paragraph.controls.iter().any(|control| matches!(
        control,
        rhwp::model::control::Control::Field(_) | rhwp::model::control::Control::Hyperlink(_)
    )));
    let actual: String = before.iter().chain(&after).map(|line| text(line)).collect();
    let expected: String = paragraph
        .text
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    assert_eq!(
        actual, expected,
        "두 조각에서 원문을 순서대로 한 번만 소유한다"
    );

    let mut following = Vec::new();
    lines(&selected[1], 102, &mut following);
    assert_eq!(following.len(), 1);
    assert_eq!(text(following[0]), "3");
    assert!(
        bounds(second)[3] <= bounds(following[0])[1],
        "빈 종료 줄을 포함한 표 상자는 후속 문단보다 먼저 닫혀야 한다"
    );
}
