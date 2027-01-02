//! 관계형·고정형(전체 쪽수, 98% 이상 쪽의 ±2px 좌표). 공공 문서 여덟 건의 줄·표·글상자 자리를 검사한다 (#11262).
//! 주석 갱신: 2027-01-01 00:41 KST (새 파일)
//! 측정: 2027-01-01, 한/글 2020 Print PDF와 96 DPI `silhouette_raw_match_percent`(색상 경계
//! 보정 전 2px 실루엣)로 비교했다. `Native / fresh WASM` 순서다.
//! - `corruption-report-guideline.hwp`(전체 63쪽) 전쪽 최저 99.16(48쪽) / 99.09(48쪽), 수정 전 Native 9.07(27쪽)
//! - `inspector-id-card.hwp`(전체 1쪽) 전쪽 최저 98.21(1쪽) / 98.11(1쪽), 수정 전 Native 87.86(1쪽)
//! - `council-flag-model.hwp`(전체 1쪽) 전쪽 최저 99.81(1쪽) / 99.94(1쪽), 수정 전 Native 95.32(1쪽)
//! - `market-closure-form.hwp`(전체 1쪽) 전쪽 최저 99.29(1쪽) / 99.27(1쪽), 수정 전 Native 89.36(1쪽)
//! - `council-badge-form.hwp`(전체 1쪽) 전쪽 최저 99.93(1쪽) / 99.94(1쪽), 수정 전 Native 83.25(1쪽)
//! - `town-logo.hwp`(전체 1쪽) 전쪽 최저 99.48(1쪽) / 99.30(1쪽), 수정 전 Native 75.55(1쪽)
//! - `ghsa-press-release.hwpx`(전체 10쪽) 전쪽 최저 99.72(5쪽) / 99.54(10쪽), 수정 전 Native 95.65(8쪽)
//! - `policy-research-plan.hwp`(전체 8쪽) 전쪽 최저 99.47(3쪽) / 99.19(3쪽), 수정 전 Native 95.31(8쪽)
//!
//! 증거: `mydocs/pr/assets/issue_11262/`
//!
//! 원본은 자치법규 별지·별표, 예규, 보도참고자료, 정책용역 계획서다. 기준 PDF는
//! `pdf/issue11262/`의 한/글 2020(11.0.0.9172) Print이고, 아래 좌표는 그 PDF에서 읽었다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::renderer::render_tree::{BoundingBox, RenderNode, RenderNodeType};
use rhwp::DocumentCore;

fn open(name: &str, pages: u32) -> DocumentCore {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples/issue11262")
        .join(name);
    let core = DocumentCore::from_bytes(&std::fs::read(path).expect("원본 읽기")).expect("파싱");
    assert_eq!(core.page_count(), pages, "{name}: 한/글 2020 Print 쪽수");
    core
}

const TABLE: &str = "\u{FFFC}";

/// 한 쪽의 글 조각과 표를 그리는 순서로 모은다. 표는 `TABLE`로 적는다.
fn page(core: &DocumentCore, number: u32) -> Vec<(String, BoundingBox)> {
    fn collect(node: &RenderNode, out: &mut Vec<(String, BoundingBox)>) {
        match &node.node_type {
            RenderNodeType::TextRun(run) => out.push((run.text.clone(), node.bbox)),
            RenderNodeType::Table(_) => out.push((TABLE.to_owned(), node.bbox)),
            _ => {}
        }
        for child in &node.children {
            collect(child, out);
        }
    }
    let mut out = Vec::new();
    collect(
        &core.build_page_render_tree(number - 1).expect("조판").root,
        &mut out,
    );
    out
}

fn find(items: &[(String, BoundingBox)], text: &str) -> BoundingBox {
    items
        .iter()
        .find(|(item, _)| item.contains(text))
        .unwrap_or_else(|| panic!("`{text}`이 없다"))
        .1
}

fn near(actual: f64, printed: f64, what: &str) {
    assert!(
        (actual - printed).abs() <= 2.0,
        "{what}: {actual:.1} (인쇄본 {printed:.1})"
    );
}

fn text(items: &[(String, BoundingBox)]) -> String {
    items.iter().map(|(text, _)| text.as_str()).collect()
}

/// 앞 저장 쪽의 줄로 시작하는 쪽은 저장된 아래 끝까지 다 담지 못한다.
#[test]
fn issue_11262_lines_left_from_the_previous_page_push_the_last_line_on() {
    let core = open("corruption-report-guideline.hwp", 63);
    let tail = "할 수 있다.";
    let (seventh, eighth) = (page(&core, 7), page(&core, 8));
    assert_ne!(
        seventh.last().map(|(text, _)| text.as_str()),
        Some(tail),
        "7쪽의 마지막 줄은 다음 쪽으로 넘어간다"
    );
    assert_eq!(eighth[0].0, tail, "8쪽은 넘어온 줄로 시작한다");
    assert!(
        eighth[0].1.y < eighth[1].1.y,
        "넘어온 줄 아래에서 다음 항이 시작한다"
    );
    // 쪽 경계의 글은 이어지는 쪽에서 한 번만 나온다.
    let joined: String = (7..=11).map(|number| text(&page(&core, number))).collect();
    for once in [
        "실을 통보받은 심사기획과장은 신고접수처리부",
        "의 심사의견을 아울러 제시하여야 한다. ",
    ] {
        assert_eq!(joined.matches(once).count(), 1, "`{once}`의 누락·중복");
    }
}

/// 넘친 빈 줄 두 개(15pt)는 다음 쪽 맨 위에서 자리를 차지한다.
#[test]
fn issue_11262_blank_lines_carried_over_keep_their_height() {
    let core = open("corruption-report-guideline.hwp", 63);
    let items = page(&core, 28);
    let form = find(&items, "별지 제");
    let title = find(&items, "신  고  서");
    near(form.y + form.height / 2.0, 160.8, "28쪽 서식 번호");
    assert!(form.y + form.height < title.y, "서식 번호 아래에 제목");
}

#[test]
fn issue_11262_seal_symbol_takes_one_full_em() {
    let core = open("corruption-report-guideline.hwp", 63);
    let seals: Vec<_> = page(&core, 58)
        .into_iter()
        .filter(|(text, _)| text.contains('\u{F0099}'))
        .collect();
    assert_eq!(seals.len(), 4, "날인 자리의 누락·중복");
    for (text, area) in seals {
        // 14pt 글줄: 공백은 반각, 한글과 날인 기호는 전각이다.
        let half = area.height / 2.0;
        if text.trim_matches(' ') == "\u{F0099}" {
            let blanks = text.chars().filter(|c| *c == ' ').count() as f64;
            near(area.width, (blanks + 2.0) * half, "날인 기호 폭");
        }
    }
}

/// 한양궁서의 굵은 글자는 1.05em씩 나아간다. 같은 쪽의 보통 글자는 1em이다.
#[test]
fn issue_11262_bold_gungseo_advances_wider_than_its_em() {
    let items = page(&open("inspector-id-card.hwp", 1), 1);
    let title = find(&items, "서울특별시 강남구 지진피해 시설물");
    near(title.x, 166.6, "단원증 이름 왼쪽");
    near(title.x + title.width, 625.1, "단원증 이름 오른쪽");
    let role = find(&items, "위험도 평가단원증");
    near(role.x, 254.3, "직위 왼쪽");
    near(role.x + role.width, 537.3, "직위 오른쪽");
}

/// 늘인 글상자도 선언한 8pt 글자를 쓰고, 한 줄 입력 글상자는 줄을 바꾸지 않는다.
#[test]
fn issue_11262_stretched_textbox_keeps_the_declared_text() {
    let items = page(&open("council-flag-model.hwp", 1), 1);
    let names: Vec<_> = items
        .iter()
        .filter(|(text, _)| text.contains("강 북 구 의 회"))
        .collect();
    assert_eq!(names.len(), 2, "의회 이름은 두 글상자에 한 줄씩");
    for ((_, area), left) in names.iter().zip([235.2, 469.6]) {
        near(area.x, left, "의회 이름 왼쪽");
    }
    for (note, middle) in [
        ("글자크기", 320.3),
        ("글자체:서울한강체", 332.0),
        ("장체(실내용)", 343.6),
    ] {
        let area = find(&items, note);
        assert!((area.height - 8.0 / 0.75).abs() < 0.1, "`{note}`: 8pt");
        near(area.y + area.height / 2.0, middle, note);
    }
}

/// 굵은 한양신명조의 글꼴 공백은 0.39em이다.
#[test]
fn issue_11262_bold_font_space_keeps_the_title_centred() {
    let items = page(&open("market-closure-form.hwp", 1), 1);
    let title = find(&items, "폐 업  신 고 서");
    near(title.x, 237.0, "제목 왼쪽");
    let end = find(&items, "조 관련)");
    near(find(&items, "(").x, 441.5, "근거 조항의 여는 괄호");
    assert!(title.x + title.width <= end.x, "제목 다음에 근거 조항");
}

/// 내어쓰기 빈 문단은 자리차지 표 아래에 자기 줄을 둔다. 용지 기준 이름표는 흐름을 밀지 않는다.
#[test]
fn issue_11262_paper_table_and_hanging_blank_line() {
    let items = page(&open("council-badge-form.hwp", 1), 1);
    let name = find(&items, " 군 의 회");
    near(name.y + name.height / 2.0, 458.2, "깃발 이름");
    let flag = items
        .iter()
        .find(|(text, area)| text == TABLE && area.width > 200.0)
        .expect("깃발 표")
        .1;
    assert!(flag.y < name.y && name.y + name.height < flag.y + flag.height);
    let next = items
        .iter()
        .rfind(|(text, _)| text == "별표 ")
        .expect("별표 2")
        .1;
    near(next.y + next.height / 2.0, 534.5, "다음 별표");
    assert!(
        next.y - (flag.y + flag.height) > 2.0 * next.height,
        "표와 다음 별표 사이에 호스트의 줄과 빈 문단이 남는다"
    );
}

/// 폭이 0인 저장 줄은 칸 폭의 증거가 아니다.
#[test]
fn issue_11262_zero_width_line_does_not_shrink_the_table() {
    let items = page(&open("town-logo.hwp", 1), 1);
    let table = items
        .iter()
        .find(|(text, _)| text == TABLE)
        .expect("로고 표")
        .1;
    assert!(
        (table.width - 50458.0 / 75.0).abs() < 0.1,
        "선언 폭 50458 HWPUNIT 그대로: {}",
        table.width
    );
}

/// 글자처럼 취급한 표의 글자 음영은 표보다 먼저, 바깥여백까지 칠한다.
#[test]
fn issue_11262_inline_table_is_painted_over_its_character_shade() {
    fn shaded(node: &RenderNode, out: &mut Vec<(BoundingBox, BoundingBox)>) {
        for pair in node.children.windows(2) {
            if let (RenderNodeType::Rectangle(rect), RenderNodeType::Table(_)) =
                (&pair[0].node_type, &pair[1].node_type)
            {
                assert!(rect.style.fill_color.is_some() && rect.style.stroke_color.is_none());
                out.push((pair[0].bbox, pair[1].bbox));
            }
        }
        for child in &node.children {
            shaded(child, out);
        }
    }
    let core = open("ghsa-press-release.hwpx", 10);
    let mut found = Vec::new();
    for number in 0..10 {
        let before = found.len();
        shaded(
            &core.build_page_render_tree(number).expect("조판").root,
            &mut found,
        );
        assert_eq!(
            found.len() - before,
            usize::from(number == 7),
            "음영은 8쪽 표 하나에만 있다"
        );
    }
    let (shade, table) = found[0];
    assert!(shade.x < table.x && shade.y < table.y);
    assert!(shade.x + shade.width > table.x + table.width);
    assert!(shade.y + shade.height > table.y + table.height);
}

#[test]
fn issue_11262_ring_bullet_takes_the_full_em() {
    let core = open("policy-research-plan.hwp", 8);
    let items = page(&core, 8);
    let rings: Vec<_> = items
        .windows(2)
        .filter(|pair| pair[0].0 == "∘")
        .map(|pair| (pair[0].1, pair[1].1))
        .collect();
    assert!(rings.len() >= 2, "글머리의 누락");
    for (ring, after) in rings {
        near(ring.width, 14.23, "글머리 폭");
        assert!((ring.x + ring.width - after.x).abs() < 0.1, "바로 뒤에 글");
    }
}
