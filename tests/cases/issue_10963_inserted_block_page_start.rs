//! 검사 유형: 고정형과 관계형. 본문에 표를 넣거나 붙여 넣은 문서의 쪽수가 저장해 다시 열어도 같은지 본다.
//! 주석 갱신 2026-12-31T23:44:32+09:00. 직전 파일 커밋 2026-12-31T13:48:48+09:00 (d6e44824349d8e4f6cc84bd55f100750a1903a7d).
//! 고정한 쪽수는 저장한 파일을 한글 2024로 인쇄한 값이다.

use rhwp::wasm_api::HwpDocument;

fn open(name: &str) -> HwpDocument {
    let path = format!("{}/samples/{name}", env!("CARGO_MANIFEST_DIR"));
    HwpDocument::from_bytes(&std::fs::read(path).unwrap()).unwrap()
}

/// 웹 편집기는 저장 사본을 따로 만들어 쓴다. HWP로 연 문서는 Native 저장도 쪽수가 같아야 한다.
fn reopened_pages(doc: &HwpDocument) -> u32 {
    let studio = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap()).page_count();
    if doc.get_source_format() == "hwp" {
        let native = reopen(&doc.export_hwp_native().unwrap()).page_count();
        assert_eq!(native, studio, "저장 경로마다 쪽수가 다르다");
    }
    studio
}

fn reopen(bytes: &[u8]) -> HwpDocument {
    HwpDocument::from_bytes(bytes).unwrap()
}

fn insert_two_tables(doc: &mut HwpDocument, para: usize) {
    for rows in [2, 1] {
        doc.create_table_native(0, para, rows, 2, 2).unwrap();
    }
}

#[test]
fn inserted_table_keeps_the_page_count_after_save() {
    for (name, para, expected) in [
        ("hwp-multi-001.hwp", 5, 10),
        ("hwpx/hancom-hwp/hwpx-01.hwp", 6, 10),
        ("hwpx/hancom-hwp/hwpx-01.hwp", 9, 10),
        ("hwpx/hancom-hwp/hwpx-02.hwp", 5, 9),
        ("kps-ai.hwp", 16, 78),
        ("76076_regulatory_analysis.hwp", 7, 83),
    ] {
        let mut doc = open(name);
        doc.create_table_native(0, para, 2, 2, 2).unwrap();
        assert_eq!(doc.page_count(), expected, "{name}: 편집 화면");
        assert_eq!(reopened_pages(&doc), expected, "{name}: 다시 열기");
    }
}

#[test]
fn pasted_blocks_keep_the_page_count_after_save() {
    for (name, para, expected) in [("hwp-multi-001.hwp", 5, 10), ("kps-ai.hwp", 16, 78)] {
        let mut doc = open(name);
        let created: serde_json::Value =
            serde_json::from_str(&doc.create_table_native(0, para, 2, 2, 2).unwrap()).unwrap();
        let index = |key: &str| created[key].as_u64().unwrap() as usize;
        doc.copy_control_native(0, index("paraIdx"), &[], index("controlIdx"))
            .unwrap();
        doc.paste_control_native(0, para, 1).unwrap();
        assert_eq!(reopened_pages(&doc), expected, "{name}: 표 붙여넣기");
    }
}

/// 쪽을 넘긴 표 뒤의 문단은 표의 나머지 아래에 저장된다. 표가 밀리면 그 자리도 함께 밀린다.
#[test]
fn paragraph_below_a_split_table_moves_with_the_table() {
    let name = "issue10129/school_hygiene_checklist.hwp";
    let mut doc = open(name);
    doc.paste_html_native(0, 0, 2, "<p>가나다</p><p>라마바</p><p>사아자</p>")
        .unwrap();
    assert_eq!(doc.page_count(), 4, "{name}: 편집 화면");
    assert_eq!(reopened_pages(&doc), 4, "{name}: 다시 열기");
}

/// 쪽 나눔 앞의 빈 문단이 다음 쪽으로 밀리면 한글처럼 빈 쪽이 하나 생긴다.
#[test]
fn blank_paragraphs_before_a_page_break_keep_their_own_page() {
    let mut doc = open("kps-ai.hwp");
    doc.create_table_native(0, 16, 2, 2, 2).unwrap();
    let blank = doc.dump_page_items(Some(5));
    let items: Vec<_> = blank.lines().filter(|line| line.contains("pi=")).collect();
    assert!(
        !items.is_empty() && items.iter().all(|line| line.contains("(빈)")),
        "{blank}"
    );
    assert!(
        doc.dump_page_items(Some(6)).contains("pi=88 "),
        "쪽 나눔은 다음 쪽에서 시작한다"
    );
}

#[test]
fn opening_and_saving_does_not_move_page_starts() {
    for name in ["hwp-multi-001.hwp", "issue10404/donghae-report-p17-22.hwp"] {
        let doc = open(name);
        assert_eq!(reopened_pages(&doc), doc.page_count(), "{name}");
    }
}

/// 고치지 않은 표는 편집한 뒤에도 열었을 때와 같은 자리에서 나뉜다(#11053).
#[test]
fn editing_elsewhere_keeps_the_blank_tail_of_a_split_table() {
    let mut doc = open("issue5699/37787_regulatory_impact.hwp");
    assert_eq!(doc.page_count(), 49);
    doc.insert_text_native(0, 2, 0, "가").unwrap();
    assert_eq!(doc.page_count(), 49, "편집 화면");
    assert_eq!(reopened_pages(&doc), 49, "다시 열기");
}

/// 밀린 글이 넘어간 쪽에는 옛 쪽 첫 문단이 바로 이어진다(#11061).
#[test]
fn text_pushed_past_the_page_is_followed_by_the_old_page_start() {
    let same_page = |doc: &HwpDocument, page: u32, previous: usize, next: usize| {
        let items = doc.dump_page_items(Some(page));
        for para in [previous, next] {
            assert!(items.contains(&format!("pi={para} ")), "{items}");
        }
    };
    let mut doc = open("issue8652/1740000-201700020_legislation_interim_summary.hwp");
    doc.create_table_native(0, 3, 2, 2, 2).unwrap();
    same_page(&doc, 4, 36, 37);
    let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    same_page(&saved, 4, 36, 37);

    let mut doc = open("docs1284/156563143.hwpx");
    doc.create_table_ex_native(0, 8, 1, 1, 1, true, Some(&[3000]), Some(&[1000]))
        .unwrap();
    assert_eq!(doc.page_count(), 8, "편집 화면");
    assert_eq!(reopened_pages(&doc), 8, "다시 열기");
    same_page(&doc, 2, 17, 18);
}

/// 밀린 쪽에 글자처럼 취급한 표만 있어도 다음 표가 그 아래에 이어진다. 한글 2024도 3쪽이다.
#[test]
fn inline_table_pushed_to_a_new_page_is_followed_by_the_next_table() {
    let name = "issue9817/18287769_food_truck_form.hwp";
    let mut doc = open(name);
    doc.create_table_native(0, 3, 2, 2, 2).unwrap();
    doc.create_table_native(0, 3, 1, 2, 2).unwrap();
    assert_eq!(doc.page_count(), 3, "{name}: 편집 화면");
    assert_eq!(reopened_pages(&doc), 3, "{name}: 다시 열기");
}

/// 밀린 그림 문단 뒤에 도형만 든 문단이 와도 같은 쪽에 이어진다. 한글 2024도 93쪽이다.
#[test]
fn shape_only_paragraph_follows_a_pushed_picture_paragraph() {
    let name = "issue10204/special_education_statistics_guide_2026.hwpx";
    let mut doc = open(name);
    doc.create_table_native(0, 1, 2, 2, 2).unwrap();
    doc.create_table_native(0, 1, 1, 2, 2).unwrap();
    assert_eq!(doc.page_count(), 93, "{name}: 편집 화면");
    // HWPX를 HWP로 바꾸는 저장은 줄 기록이 달라져 한 쪽이 더 생기며 #11107에서 다룬다.
    let saved = reopen(&doc.export_hwp_native().unwrap());
    assert_eq!(saved.page_count(), 93, "{name}: 다시 열기");
}

/// 앞 표가 자라 다음 쪽으로 밀려도 그 뒤 글과 나뉜 표는 쪽 안에 그려진다(#11061). 고정한 자리는
/// 한글 2024가 그린 글줄(869px)과 표 윗변(976px)이다.
#[test]
fn text_after_a_table_pushed_to_the_next_page_stays_on_the_page() {
    fn table_tops(node: &rhwp::renderer::render_tree::RenderNode, tops: &mut Vec<f64>) {
        if matches!(
            node.node_type,
            rhwp::renderer::render_tree::RenderNodeType::Table { .. }
        ) {
            tops.push(node.bbox.y);
        }
        node.children
            .iter()
            .for_each(|child| table_tops(child, tops));
    }
    let check = |doc: &HwpDocument, step: &str| {
        assert_eq!(doc.page_count(), 3, "{step}");
        let layout: serde_json::Value =
            serde_json::from_str(&doc.get_page_text_layout_native(1).unwrap()).unwrap();
        let line = layout["runs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|run| run["paraIdx"] == 2 && run["text"].as_str().unwrap().contains("렵뢾륇말"))
            .unwrap();
        let top = line["y"].as_f64().unwrap();
        assert!((top - 869.0).abs() < 8.0, "{step}: 글줄 {top}");
        let mut tops = Vec::new();
        table_tops(&doc.build_page_render_tree(1).unwrap().root, &mut tops);
        assert!(
            tops.iter().any(|top| (top - 976.0).abs() < 8.0),
            "{step}: 표 {tops:?}"
        );
    };
    let mut doc = open("issue6882/synth_cell_enter_table_growth.hwp");
    let (para, offset) = {
        let rhwp::model::control::Control::Table(table) =
            &doc.document().sections[0].paragraphs[1].controls[0]
        else {
            panic!("표가 없음")
        };
        let paragraphs = &table.cells[31].paragraphs;
        (
            paragraphs.len() - 1,
            paragraphs.last().unwrap().char_offsets.len(),
        )
    };
    for step in 0..8 {
        let at = if step == 0 { offset } else { 0 };
        doc.split_paragraph_in_cell_native(0, 1, 0, 31, para + step, at, None)
            .unwrap();
    }
    check(&doc, "편집 화면");
    let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    check(&saved, "다시 열기");
}

/// 용지에 고정한 자리 차지 그림은 글이 밀려도 제자리에 있다. 그림이 벌린 간격까지 옮기면 쪽이 늘어난다.
#[test]
fn page_fixed_picture_gap_does_not_move_with_the_text() {
    let mut doc = open("pic2.hwpx");
    doc.create_table_native(0, 0, 2, 2, 2).unwrap();
    doc.create_table_native(0, 0, 1, 2, 2).unwrap();
    assert_eq!(doc.page_count(), 2, "편집 화면");
    assert_eq!(reopened_pages(&doc), 2, "다시 열기");
}

/// 옛 쪽 첫머리가 문단 중간 줄에 있어도 밀린 뒤에는 쪽을 끊지 않는다. 한글 2024도 6쪽이다.
#[test]
fn old_page_start_inside_a_paragraph_does_not_break_the_page() {
    let name = "issue7418/condense_letter_spacing_p10-hancom-2024.hwpx";
    let mut doc = open(name);
    for (offset, step) in [(2, "한 번"), (1, "두 번")] {
        doc.create_table_native(0, 1, offset, 2, 2).unwrap();
        assert_eq!(doc.page_count(), 6, "{step}: 편집 화면");
        assert_eq!(reopened_pages(&doc), 6, "{step}: 다시 열기");
    }
}

/// 밀린 문단이 연 쪽에서도 빈 문단의 표는 그 쪽 첫 줄에서 잰 자리에 놓인다. 쪽수는 한글 2024와 같다.
#[test]
fn table_after_a_pushed_page_start_follows_the_first_line() {
    let mut doc = open("issue5699/37787_regulatory_impact.hwp");
    doc.create_table_native(0, 27, 0, 1, 2).unwrap();
    assert_eq!(doc.page_count(), 51, "편집 화면");
    assert_eq!(reopened_pages(&doc), 51, "다시 열기");

    let mut doc = open("issue5699/37787_regulatory_impact.hwp");
    doc.split_table_native(0, 30, 0, 1).unwrap();
    let page = doc.dump_page_items(Some(2));
    for para in [33, 34, 38] {
        assert!(page.contains(&format!("pi={para} ")), "{page}");
    }
}

/// 한 쪽에서 띄어쓰기를 뺀 글에 `word`가 있는 줄의 자리.
fn line_top(doc: &HwpDocument, page: u32, word: &str) -> f64 {
    let layout: serde_json::Value =
        serde_json::from_str(&doc.get_page_text_layout_native(page).unwrap()).unwrap();
    let mut lines: Vec<(f64, String)> = Vec::new();
    for run in layout["runs"].as_array().unwrap() {
        let top = run["y"].as_f64().unwrap();
        let text: String = run["text"].as_str().unwrap().split_whitespace().collect();
        match lines.iter_mut().find(|line| (line.0 - top).abs() < 1.0) {
            Some(line) => line.1.push_str(&text),
            None => lines.push((top, text)),
        }
    }
    lines
        .iter()
        .find(|line| line.1.contains(word))
        .unwrap_or_else(|| panic!("{page}쪽에 {word:?} 줄이 없음: {lines:?}"))
        .0
}

/// 넣은 표에 밀린 글과 표가 편집 화면과 다시 연 문서에서 같은 자리에 놓인다. 적은 자리는 한글
/// 2024가 그 저장본을 인쇄한 줄의 위쪽이다. 문단 위 간격이 두 번 들어가면 13~20px 어긋난다.
#[test]
fn text_below_the_inserted_table_stays_where_hancom_prints_it() {
    for (name, para, page, word, expected) in [
        ("docs1284/156563143.hwpx", 8, 1, "국내참가자모집", 646.0),
        ("docs1284/156563143.hwpx", 8, 2, "수여할예정이다", 95.0),
        (
            "hwpx/156160455-social-pig-farm-income.hwpx",
            9,
            2,
            "이보도자료와관련",
            934.0,
        ),
        (
            "issue9858/실험12 OP-Amp Oscillator.hwp",
            0,
            2,
            "전압A를초기",
            132.0,
        ),
        (
            "hwpx/korean-public-institutions/mois-public-impact-awards-2026.hwpx",
            3,
            2,
            "담당부서",
            591.0,
        ),
    ] {
        let mut doc = open(name);
        let at = doc.document().sections[0].paragraphs[para]
            .text
            .chars()
            .count()
            .min(1);
        doc.create_table_ex_native(0, para, at, 1, 1, true, Some(&[3000]), Some(&[1000]))
            .unwrap();
        let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
        for (step, doc) in [("편집 화면", &doc), ("다시 열기", &saved)] {
            let top = line_top(doc, page, word);
            assert!((top - expected).abs() < 4.0, "{name} {step}: {word} {top}");
        }
    }
}

/// 열기만 한 문서에서, 단의 첫 줄이 문단 위 간격(200)이나 납작한 윗줄(120)만큼 내려와 저장돼 있어도 그
/// 값은 앞 쪽에서 이어진 자리가 아니다. 이어진 자리로 보면 뒤 글이 그만큼 위로 올라간다. 적은 자리는
/// 저장소의 한글 인쇄본에서 잰 글줄의 위쪽이다.
#[test]
fn small_offset_of_the_first_line_is_not_a_carried_position() {
    for (name, page, word, expected) in [
        (
            "issue11019/text-between-picture-bands.hwp",
            4,
            "<가가0-00>",
            469.1,
        ),
        (
            "issue2020/(250813) (보도자료) 2025년 7월중 가계대출 동향.hwpx",
            0,
            "주택담보대출은",
            828.9,
        ),
    ] {
        let top = line_top(&open(name), page, word);
        assert!((top - expected).abs() < 1.0, "{name}: 자리 {top}");
    }
}

/// 첫 조각이 이미 쪽 바닥을 넘긴 표는 밀려도 다음 쪽의 나머지가 늘지 않는다.
#[test]
fn split_table_already_past_the_page_bottom_keeps_the_next_page() {
    let name = "issue1880_takeplace_host_before.hwpx";
    let before = line_top(&open(name), 8, "자에게인증심사등의");
    let mut doc = open(name);
    doc.create_table_ex_native(0, 0, 1, 1, 1, true, Some(&[3000]), Some(&[1000]))
        .unwrap();
    let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    for (step, doc) in [("편집 화면", &doc), ("다시 열기", &saved)] {
        let top = line_top(doc, 8, "자에게인증심사등의");
        assert!((top - before).abs() < 1.0, "{step}: {before} → {top}");
    }
}

/// 표를 두 번 넣어도 나뉜 표 뒤의 문단은 두 번 다 표를 따라 움직인다. 한글 2024도 3쪽이다.
#[test]
fn second_insertion_still_moves_the_paragraph_below_a_split_table() {
    let name = "issue8493/table_tail.hwp";
    let mut doc = open(name);
    for (at, step) in [(2, "한 번"), (1, "두 번")] {
        doc.create_table_native(0, 0, at, 2, 2).unwrap();
        assert_eq!(doc.page_count(), 3, "{step}: 편집 화면");
        assert_eq!(reopened_pages(&doc), 3, "{step}: 다시 열기");
    }
}

/// 표 뒤 빈 줄이 남은 자리에 들어가지 않으면 다시 열어도 다음 쪽에서 시작한다. 한글 2024도 12쪽이다.
#[test]
fn blank_line_that_does_not_fit_below_a_table_opens_the_next_page() {
    let name = "issue6035/2804253_cosmetics_gmp_checklist.hwpx";
    let mut doc = open(name);
    let created: serde_json::Value =
        serde_json::from_str(&doc.create_table_native(0, 0, 2, 2, 2).unwrap()).unwrap();
    let index = |key: &str| created[key].as_u64().unwrap() as usize;
    doc.copy_control_native(0, index("paraIdx"), &[], index("controlIdx"))
        .unwrap();
    doc.paste_control_native(0, 0, 1).unwrap();
    assert_eq!(doc.page_count(), 12, "편집 화면");
    assert_eq!(reopened_pages(&doc), 12, "다시 열기");
}

/// 글자를 넣어 옛 쪽 첫 문단을 앞 쪽에 이어도 문단 위 간격은 한 번만 들어간다. 한글 2024도 5쪽이고
/// 막대는 556px에 있다.
#[test]
fn joined_page_start_counts_the_space_above_once() {
    let mut doc = open("task1750/split_guard_spacing_before.hwpx");
    doc.insert_text_native(0, 0, 1, "가").unwrap();
    let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    for (step, doc) in [("편집 화면", &doc), ("다시 열기", &saved)] {
        assert_eq!(doc.page_count(), 5, "{step}");
        let top = line_top(doc, 3, "P(bar)");
        assert!((top - 556.0).abs() < 4.0, "{step}: {top}");
    }
}

/// 그림에 밀려 다음 쪽으로 간 표와 그 뒤 글이 겹치지 않는다. 한글 2024는 표 뒤 글을 760px에 그린다.
#[test]
fn table_pushed_by_a_picture_does_not_cover_the_text_below() {
    let mut doc = open("issue6882/synth_cell_enter_table_growth.hwp");
    doc.insert_picture_native(
        0,
        1,
        0,
        &[],
        include_bytes!("../../assets/logo/logo-16.png"),
        3000,
        1500,
        16,
        16,
        "png",
        "",
        Some(9000),
        Some(40000),
    )
    .unwrap();
    let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    for (step, doc) in [("편집 화면", &doc), ("다시 열기", &saved)] {
        let text = line_top(doc, 1, "렵뢾륇말");
        let last_cell_line = line_top(doc, 1, "힊걯곸궁");
        assert!((text - 760.0).abs() < 20.0, "{step}: {text}");
        assert!(last_cell_line < text, "{step}: {last_cell_line} ≥ {text}");
    }
}

/// 수식만 있는 문단이 밀려 쪽을 넘기면 다음 문단이 바로 이어진다. 한글 2024 인쇄는 5쪽이다.
/// 다음 문단이 옛 쪽 첫머리에 남으면 수식 한 줄만 있는 쪽이 생겨 6쪽이 된다.
#[test]
fn equation_only_paragraph_pushed_past_the_page_is_followed_by_the_next_paragraph() {
    for name in [
        "task1750/split_guard_spacing_before.hwp",
        "task1750/split_guard_spacing_before.hwpx",
    ] {
        let mut doc = open(name);
        doc.create_table_ex(
            r#"{"sectionIdx":0,"paraIdx":0,"charOffset":1,"rowCount":1,"colCount":1,"treatAsChar":true,"colWidths":[3000],"rowHeights":[1000]}"#,
        )
        .unwrap();
        assert_eq!(doc.page_count(), 5, "{name}: 편집 화면");
        assert_eq!(reopened_pages(&doc), 5, "{name}: 다시 열기");
    }
}

/// 문단의 줄은 쪽 끝에 남고 표만 다음 쪽으로 넘어가면, 옛 쪽 첫 문단은 그 표 아래에 이어진다. 한글 2024도
/// 7쪽이다. 옛 쪽 첫머리로 저장하면 다시 열 때 표 하나만 있는 쪽이 생긴다.
#[test]
fn old_page_start_follows_a_table_carried_to_the_next_page() {
    let mut doc = open("docs1283/156736164.hwpx");
    doc.create_table_native(0, 6, 2, 2, 2).unwrap();
    doc.create_table_native(0, 6, 1, 1, 2).unwrap();
    assert_eq!(doc.page_count(), 7, "편집 화면");
    assert_eq!(reopened_pages(&doc), 7, "다시 열기");
}

/// 표를 두 번 넣어 글이 밀린 공개 문서의 쪽수는 저장본을 한글 2024로 인쇄한 쪽수와 같다.
#[test]
fn documents_with_two_inserted_tables_have_the_page_count_hancom_prints() {
    let mut wrong = Vec::new();
    for (name, para, expected) in [
        // 문단 뒤 간격이 쪽을 넘어와 옛 쪽 첫 줄의 저장 위치에 더해져 있다.
        ("task2093/saved_single_line_spacing_after.hwpx", 0, 1),
        // 글자처럼 취급한 표가 밀린 쪽의 마지막에 있다.
        ("hwpx/hancom-hwp/activity_report.hwp", 0, 2),
        // 옛 쪽 첫 문단의 쪽 경계는 파일에 없고 불러올 때 넣은 것이다.
        ("hwp3-sample19.hwp", 2, 2),
        ("issue8554/2913671-appendix1-family-register.hwp", 0, 2),
        // 넣은 표 바로 뒤에 사용자가 넣은 쪽 나눔이 있다.
        ("issue4599/1790387_tac_successor_after_split.hwpx", 0, 4),
        // 새 쪽을 연 문단이 중간에서 다시 쪽을 넘긴다.
        ("issue8620/summary_tail_trimmed.hwpx", 1, 4),
        // 옮긴 저장 위치를 한글이 쪽을 넘긴 기록으로 읽으면 제목 앞에서 쪽이 끊긴다.
        ("issue2470/36341511_masked.hwpx", 8, 8),
        ("issue7857/hancom-origin-mixed-lines.hwpx", 0, 6),
        // 자리 차지 표 뒤에 옛 쪽 첫 문단이 온다.
        ("hwpx/hancom-hwp/hwpx-h-03.hwp", 5, 9),
        // 나뉘어야 할 자리 차지 표가 옛 저장 자리에서 재면 통째로 넘어간다.
        ("issue7344/original/36414761_seoul_approval.hwpx", 2, 3),
        ("docs1283/156736164.hwpx", 6, 7),
        ("hwpx/hwpx-h-03.hwpx", 5, 9),
        // 쪽 나눔 앞의 빈 문단이 넘쳐 빈 쪽이 생긴다. HWPX로 연 문서도 같다.
        ("issue8441/156715172-tac-table-picture.hwpx", 5, 5),
        // 글 없는 문단의 그림만 다음 쪽으로 넘어가 그 쪽을 연다.
        ("hwpx/hancom-hwp/hang_job_01.hwp", 0, 24),
        // 밀려서 나뉘는 자리가 달라진 표의 칸에 옛 쪽 경계가 남아 있다.
        (
            "issue9673/156365417_moj_foreign_entertainer_rights.hwp",
            0,
            9,
        ),
        ("task1716/table_scattered_header_rowbreak.hwpx", 0, 53),
        // 옮긴 문단의 파일 위치와 화면 위치가 다른 HWPX 문서다.
        ("issue10239/press_release_rewound_float_table.hwpx", 0, 5),
        // 함께 옮긴 두 문단이 쪽 바닥 가까이에서 이어진다.
        ("issue10242/ulsan_edu_service_charter.hwp", 36, 40),
        // 밀린 표의 칸에 각주가 있다. 각주 높이를 적게 잡으면 뒤 글이 앞 쪽에 더 들어가 6쪽이 된다.
        ("2010-01-06.hwp", 1, 7),
    ] {
        let mut doc = open(name);
        insert_two_tables(&mut doc, para);
        let pages = (doc.page_count(), reopened_pages(&doc));
        if pages != (expected, expected) {
            wrong.push(format!("{name}: 편집·다시 열기 {pages:?}, 한글 {expected}"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// 한컴은 나뉜 표의 높이에 첫 쪽 조각만 적는다. 표가 밀려 조각의 길이가 달라지면 표 뒤 줄의 위치와
/// 함께 고쳐야 다시 열 때도 같은 줄에서 나뉜다.
#[test]
fn split_table_pushed_down_is_split_at_the_same_line_after_save() {
    let mut doc = open("issue7198/156403546_negative_spacing_host_after_table.hwp");
    insert_two_tables(&mut doc, 1);
    let first_piece = |doc: &HwpDocument| {
        doc.dump_page_items(Some(0))
            .lines()
            .find(|line| line.contains("PartialTable"))
            .and_then(|line| line.split_once("end_cut="))
            .map(|(_, cut)| cut.to_string())
    };
    let edited = first_piece(&doc);
    assert!(edited.is_some(), "표가 첫 쪽에서 나뉜다");
    let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    assert_eq!(first_piece(&saved), edited);
    // 글 없는 문단의 자리 차지 표 뒤에 온 옛 쪽 첫 문단은 그 표 아래에 적힌다.
    let line =
        |para: usize| saved.document().sections[0].paragraphs[para].line_segs[0].vertical_pos;
    assert!(line(95) > line(94), "{} > {}", line(95), line(94));
}

/// 글줄은 앞 쪽에 남고 띄운 도형만 넘어온 쪽도 저장할 때 새 쪽 자리로 적는다. 그대로 두면 다시 열 때
/// 그 쪽의 첫 표가 나뉘어 한 쪽이 더 생긴다.
#[test]
fn page_opened_by_a_floating_shape_is_saved_as_a_page_start() {
    let mut doc = open("issue10185/haccp_facility_consulting_report.hwp");
    insert_two_tables(&mut doc, 0);
    assert_eq!(reopened_pages(&doc), doc.page_count());
}

/// HWPX로 연 문단은 화면 위치와 파일 위치를 따로 가진다. 화면에서 옮긴 만큼을 파일 위치에 그대로
/// 더하면 쪽 위를 벗어난 음수가 된다.
#[test]
fn moved_paragraphs_keep_their_file_positions_inside_the_page() {
    for (name, para) in [
        ("issue2470/36341511_masked.hwpx", 8),
        ("issue10239/press_release_rewound_float_table.hwpx", 5),
        ("docs1283/156736164.hwpx", 6),
        ("issue4599/1790387_tac_successor_after_split.hwpx", 0),
    ] {
        let mut doc = open(name);
        insert_two_tables(&mut doc, para);
        let saved = doc.export_hwpx_native().unwrap();
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(saved)).unwrap();
        let mut xml = String::new();
        std::io::Read::read_to_string(
            &mut archive.by_name("Contents/section0.xml").unwrap(),
            &mut xml,
        )
        .unwrap();
        assert!(!xml.contains("vertpos=\"-"), "{name}: 음수 줄 위치");
    }
}

/// 앞 쪽 문단의 그림이 넘어와 쪽 위를 차지하면 쪽의 첫 글은 그림 아래 자리에 적힌다. 옛 쪽 첫 글은
/// 앞 글에 이어진다. 한글 2024도 2쪽이다.
#[test]
fn page_start_below_carried_pictures_is_saved_below_them() {
    let mut doc = open("issue10692/deferred-pictures-two.hwpx");
    doc.create_table_native(0, 0, 0, 2, 2).unwrap();
    doc.create_table_native(0, 2, 0, 2, 2).unwrap();
    let hwpx = reopen(&doc.export_hwpx_native().unwrap());
    assert_eq!((doc.page_count(), hwpx.page_count()), (2, 2));
    assert_eq!(reopened_pages(&doc), 2);
    let starts: Vec<i32> = hwpx.document().sections[0].paragraphs[39..=46]
        .iter()
        .map(|para| para.line_segs[0].vertical_pos)
        .collect();
    assert!(starts[0] > 30_000, "그림 아래에서 시작한다: {starts:?}");
    assert!(
        starts.windows(2).all(|pair| pair[0] < pair[1]),
        "{starts:?}"
    );
    let edited = line_top(&doc, 1, "Tail4");
    assert!((line_top(&hwpx, 1, "Tail4") - edited).abs() < 1.0);
}

/// 글마다 쪽과 화면 위치. 표나 글상자 안의 글도 함께 본다.
fn text_positions(doc: &HwpDocument) -> Vec<(u32, String, f64)> {
    (0..doc.page_count())
        .flat_map(|page| {
            let layout = doc.get_page_text_layout_native(page).unwrap();
            let layout: serde_json::Value = serde_json::from_str(&layout).unwrap();
            let runs = layout["runs"].as_array().unwrap().clone();
            runs.into_iter().map(move |run| {
                (
                    page,
                    run["text"].as_str().unwrap().to_string(),
                    run["y"].as_f64().unwrap(),
                )
            })
        })
        .collect()
}

/// 작은 표 하나로 글이 조금 밀린 문서는 다시 열어도 모든 글이 편집 화면과 같은 자리에 있다. 저장 줄
/// 위치만 맞고 화면이 다르면 쪽수로는 드러나지 않는다.
#[test]
fn text_keeps_its_position_after_a_small_insertion_is_saved() {
    let mut wrong = Vec::new();
    for (name, para) in [
        // 글자처럼 취급한 개체 뒤 문단은 앞 문단의 줄 간격을 한 번만 센다.
        ("issue9858/실험12 OP-Amp Oscillator.hwp", 0),
        // 파일에 줄이 없던 문단이 밀린 쪽을 연다.
        ("issue8931/36341965-cell-square-picture-tac-title.hwpx", 15),
        ("issue1880_takeplace_host_before.hwpx", 0),
        // 표가 저장된 쪽 시작에서 그대로 나뉜다.
        ("docs1279/3085409.hwpx", 0),
        ("task3236/issue3236_split_table.hwpx", 0),
        ("issue5880/rowbreak_fragment_overfill.hwpx", 0),
        (
            "issue9272/trade-remedy-decree-table-tail-empty-lines.hwpx",
            29,
        ),
        // 옛 쪽 첫 글이 넘어온 그림 아래에 저장돼 있다.
        ("issue10692/deferred-pictures-first-allows-overlap.hwpx", 0),
        ("issue9387/repro33.hwp", 0),
        ("issue9387/repro30.hwp", 0),
        // 밀린 문단이 줄 사이에서 나뉜다. 파일의 앞 줄 위치가 쪽 안쪽에 남으면 이어진 줄로 읽는다.
        (
            "hwpx/korean-public-institutions/moe-digital-safety-2026.hwpx",
            9,
        ),
        // 새 쪽으로 밀린 문단의 글줄이 자기 표 아래에 있고 다음 문단은 또 새 쪽을 연다.
        ("task1706/empty_para_between_tac_tables.hwp", 0),
        // 파일이 처음부터 두 빈 문단을 같은 자리에 적었다.
        ("issue6882/synth_cell_enter_table_growth.hwp", 1),
        // 마지막 조각이 표가 달린 줄보다 길어 뒤 문단의 위치가 되돌아가지 않는다.
        ("task2097/rowbreak_midpage_declared_fits.hwpx", 0),
        ("issue2097/rowbreak-midpage-resaved-2020.hwpx", 0),
    ] {
        let mut doc = open(name);
        doc.create_table_ex_native(0, para, 1, 1, 1, true, Some(&[3000]), Some(&[1000]))
            .unwrap();
        wrong.extend(moved_after_reopening(name, &doc));
    }
    // 첫 조각의 높이는 파일의 높이와 1HU도 다르지 않아야 같은 행에서 나뉜다.
    let name = "docs1270/17302463.hwp";
    let mut doc = open(name);
    doc.insert_equation_native(0, 0, 1, "a+b", 1000, 0).unwrap();
    wrong.extend(moved_after_reopening(name, &doc));
    // 단을 여는 문단이 앞 단에 이어 저장돼 있고, 편집한 문단이 그 앞 문단이다. 그림 옆 글은 한글 2024 인쇄본의
    // 자리(459px)에 있어야 한다. 이어진 위치를 놓치면 단 맨 위까지의 거리만큼 85px 내려간다.
    let name = "issue7282/wide_paper_table_two_columns.hwp";
    let mut doc = open(name);
    doc.insert_equation_native(0, 4, 0, "a+b", 1000, 0).unwrap();
    let beside_picture = |doc: &HwpDocument| {
        let texts = text_positions(doc);
        texts
            .iter()
            .find(|(_, text, _)| text.starts_with("Dolore aute"))
            .unwrap()
            .2
    };
    for view in [
        &doc,
        &reopen(&doc.export_hwp_with_adapter_snapshot().unwrap()),
        // HWPX는 편집으로 다시 만든 줄을 적지 않아 단을 여는 문단에 줄 기록이 없다.
        &reopen(&doc.export_hwpx_native().unwrap()),
    ] {
        assert!(
            (beside_picture(view) - 459.4).abs() < 1.0,
            "{name}: {}",
            beside_picture(view)
        );
    }
    wrong.extend(moved_after_reopening(name, &doc));
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// 저장해 다시 연 문서에서 자리가 달라진 글이 있으면 그 수를 적는다.
fn moved_after_reopening(name: &str, doc: &HwpDocument) -> Option<String> {
    let written = |doc: &HwpDocument| {
        let mut texts = text_positions(doc);
        texts.retain(|(_, text, _)| !text.is_empty());
        texts
    };
    let edited = written(doc);
    let saved = written(&reopen(&doc.export_hwp_with_adapter_snapshot().unwrap()));
    let moved = edited
        .iter()
        .zip(&saved)
        .filter(|(edited, saved)| {
            (edited.0, &edited.1) != (saved.0, &saved.1) || (edited.2 - saved.2).abs() > 0.5
        })
        .count();
    (edited.len() != saved.len() || moved > 0).then(|| {
        format!(
            "{name}: 글 {}개 → {}개, 자리가 다른 글 {moved}개",
            edited.len(),
            saved.len()
        )
    })
}

/// 앞 쪽에서 이어진 표가 쪽을 열면 그 뒤 문단의 저장 위치는 쪽 기준이 아니다. 빈 줄 뒤 제목이 줄 간격만큼
/// 더 내려가지 않는다. 한글 2024의 제목은 462.4px이고 글꼴 상자 차이 4px는 다음 줄도 같다.
#[test]
fn heading_below_a_continued_table_follows_the_blank_line() {
    let mut doc = open("docs1269/99274.hwpx");
    doc.create_table_ex_native(0, 2, 1, 1, 1, true, Some(&[3000]), Some(&[1000]))
        .unwrap();
    let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    for (step, doc) in [("편집 화면", &doc), ("다시 열기", &saved)] {
        let heading = line_top(doc, 2, "대출금리");
        assert!((heading - 466.4).abs() < 1.0, "{step}: {heading}");
    }
}

/// 줄어든 표 뒤로 옮긴 큰 그림이 본문 아래로 넘으면 다음 쪽에 남는다. 한글도 14쪽에 그린다.
#[test]
fn picture_moved_up_past_the_page_bottom_stays_on_the_next_page() {
    let mut doc = open("2025년 기부·답례품 실적 지자체 보고서_양식.hwpx");
    for row in (3..=14).rev() {
        doc.delete_table_row_native(0, 117, 0, row).unwrap();
    }
    let opens = |doc: &HwpDocument| {
        let items = doc.dump_page_items(Some(13));
        items
            .lines()
            .find(|line| line.contains("pi="))
            .is_some_and(|line| line.contains("pi=119 "))
    };
    let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    for (step, doc) in [("편집 화면", &doc), ("다시 열기", &saved)] {
        assert_eq!(doc.page_count(), 30, "{step}");
        assert!(opens(doc), "{step}: 그림이 14쪽을 열지 않는다");
    }
}

/// 밀린 줄의 아래끝이 본문 끝과 꼭 같으면 한글은 그 줄을 다음 쪽에 둔다.
#[test]
fn moved_line_touching_the_body_bottom_opens_the_next_page() {
    let name = "hwpx/korean-public-institutions/moe-research-promotion-decree-2026.hwpx";
    let mut doc = open(name);
    doc.create_table_ex_native(0, 5, 1, 1, 1, true, Some(&[3000]), Some(&[1000]))
        .unwrap();
    assert_eq!(doc.page_count(), 7, "편집 화면");
    assert_eq!(reopened_pages(&doc), 7, "다시 열기");
}

/// HWP3 파일의 쪽 경계 앞쪽만 조금 밀리면 그 경계는 남는다. 한글도 마지막 빈 문단을 2쪽에 둔다.
#[test]
fn hwp3_page_boundary_stays_when_the_page_head_did_not_move() {
    let mut doc = open("issue8554/2913671-appendix1-family-register.hwp");
    doc.create_table_ex_native(0, 0, 1, 1, 1, true, Some(&[3000]), Some(&[1000]))
        .unwrap();
    assert_eq!(doc.page_count(), 2, "편집 화면");
    assert_eq!(reopened_pages(&doc), 2, "다시 열기");
}

/// 저장 위치와 흐름 위치가 같은 표는 앞 쪽에서 나뉘어 이어진다. 두 값은 소수점 아래 끝자리만 다르다.
/// 표를 통째로 넘기면 2쪽이 거의 빈다. 한글은 이어진 줄을 2쪽 121.2px에 그린다.
#[test]
fn table_starting_exactly_at_the_flow_position_is_split_on_its_page() {
    let mut doc = open("pr-1674.hwp");
    insert_two_tables(&mut doc, 0);
    let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    for (step, doc) in [("편집 화면", &doc), ("다시 열기", &saved)] {
        let line = line_top(doc, 1, "SNS채널");
        assert!((line - 121.2).abs() < 3.0, "{step}: {line}");
    }
}

/// 구역 끝의 빈 문단은 쪽 아래로 밀려도 한글이 새 쪽을 열지 않는다.
#[test]
fn blank_tail_of_the_section_does_not_open_a_page() {
    let mut doc = open("issue10170/behind_text_logo_host.hwp");
    doc.create_table_ex_native(0, 0, 1, 1, 1, true, Some(&[3000]), Some(&[1000]))
        .unwrap();
    assert_eq!(doc.page_count(), 1, "편집 화면");
    assert_eq!(reopened_pages(&doc), 1, "다시 열기");
}

/// 자리차지 표를 가진 문단의 글줄은 표 아래에 저장된다. 앞에 문단을 끼우거나 앞 문단을 지워도 앞 문단
/// 끝에서 글줄까지의 거리는 그 표 높이 그대로다. 높이를 잃으면 뒤 표가 이미 지난 자리로 읽혀 다음 쪽으로 간다.
#[test]
fn next_paragraph_keeps_the_height_of_its_own_table_after_any_block_edit() {
    const HOST: usize = 10;
    let name = "hwpx/hancom-hwp/hwpx-01.hwp";
    let lead = |doc: &HwpDocument, host: usize| {
        let paragraphs = &doc.document().sections[0].paragraphs;
        let line = |index: usize| paragraphs[index].line_segs.last().unwrap();
        let end = |index: usize| {
            line(index).vertical_pos + line(index).line_height + line(index).line_spacing
        };
        paragraphs[host].line_segs[0].vertical_pos - end(host - 1)
    };
    let stored = lead(&open(name), HOST);
    assert_eq!(stored, 5691, "저장된 표 높이");
    let count = |doc: &HwpDocument| doc.document().sections[0].paragraphs.len();
    let last = open(name).document().sections[0].paragraphs[HOST - 1]
        .text
        .chars()
        .count();
    type Edit = (&'static str, Box<dyn Fn(&mut HwpDocument)>);
    let edits: Vec<Edit> = vec![
        (
            "표 넣기",
            Box::new(move |doc| {
                doc.create_table_native(0, HOST - 1, last, 2, 2).unwrap();
            }),
        ),
        (
            "글 가운데 표 넣기",
            Box::new(|doc| {
                doc.create_table_native(0, HOST - 1, 2, 2, 2).unwrap();
            }),
        ),
        (
            "문단 넣기",
            Box::new(|doc| {
                doc.insert_paragraph_native(0, HOST).unwrap();
            }),
        ),
        (
            "엔터",
            Box::new(move |doc| {
                doc.split_paragraph_native(0, HOST - 1, last, None).unwrap();
            }),
        ),
        (
            "쪽 나누기",
            Box::new(move |doc| {
                doc.insert_page_break_native(0, HOST - 1, last).unwrap();
            }),
        ),
        (
            "단 나누기",
            Box::new(move |doc| {
                doc.insert_column_break_native(0, HOST - 1, last).unwrap();
            }),
        ),
        (
            "글 붙여넣기",
            Box::new(move |doc| {
                doc.copy_selection_native(0, HOST - 2, 0, HOST - 1, last)
                    .unwrap();
                doc.paste_internal_native(0, HOST - 1, last).unwrap();
            }),
        ),
        (
            "표 붙여넣기",
            Box::new(move |doc| {
                doc.copy_control_native(0, HOST, &[], 0).unwrap();
                doc.paste_control_native(0, HOST - 1, last).unwrap();
            }),
        ),
        (
            "HTML 글",
            Box::new(move |doc| {
                doc.paste_html_native(0, HOST - 1, last, "<p>가</p><p>나</p>")
                    .unwrap();
            }),
        ),
        (
            "HTML 표",
            Box::new(move |doc| {
                let table = "<table><tr><td>가</td></tr></table>";
                doc.paste_html_native(0, HOST - 1, last, table).unwrap();
            }),
        ),
        (
            "문단 지우기",
            Box::new(|doc| {
                doc.delete_paragraph_native(0, HOST - 1).unwrap();
            }),
        ),
        (
            "문단 합치기",
            Box::new(|doc| {
                doc.merge_paragraph_native(0, HOST - 1).unwrap();
            }),
        ),
    ];
    for (edit, apply) in edits {
        let mut doc = open(name);
        let before = count(&doc);
        apply(&mut doc);
        let host = HOST + count(&doc) - before;
        assert_eq!(lead(&doc, host), stored, "{edit}");
    }
}

/// 쪽 끝에서 나뉜 표도 옛 쪽 원점에 저장돼 있었으면 앞 문단에 잇는다. 앞에서 나뉜 표는 행이 같아도 나뉜
/// 줄이 달라졌으면 뒤 문단의 자리도 옮긴다. 한글은 두 표를 모두 7쪽에 둔다.
#[test]
fn split_tables_on_one_page_stay_there_after_save() {
    let mut doc = open("issue8652/1740000-201700020_legislation_interim_summary.hwp");
    doc.create_table_native(0, 3, 2, 2, 2).unwrap();
    let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    assert_eq!(saved.page_count(), doc.page_count(), "다시 연 쪽수");
    for (step, doc) in [("편집 화면", &doc), ("다시 열기", &saved)] {
        for word in ["예방조치를", "입법과정"] {
            let line = line_top(doc, 6, word);
            assert!(line > 132.0 && line < 1009.0, "{step} {word}: {line}");
        }
    }
}

/// 앞에서 엔터를 쳐 표 문단의 글줄이 쪽 아래로 넘치면 한글은 표도 함께 다음 쪽에 둔다. 표만 앞 쪽에 남기면
/// 한 쪽이 줄어든다.
#[test]
fn table_moves_with_its_own_line_when_the_line_does_not_fit() {
    let mut doc = open("hwpx/hancom-hwp/hwpx-01.hwp");
    let end = doc.document().sections[0].paragraphs[9]
        .text
        .chars()
        .count();
    doc.split_paragraph_native(0, 9, end, None).unwrap();
    let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    for (step, doc) in [("편집 화면", &doc), ("다시 열기", &saved)] {
        assert_eq!(doc.page_count(), 10, "{step}");
        let row = line_top(doc, 1, "증감률(%)");
        assert!((row - 149.4).abs() < 4.5, "{step}: 표가 2쪽 {row}");
    }
}

/// 쪽을 연 표 문단의 글줄은 표 아래에 있고 뒤 글은 그 줄 다음에 온다. 한글 2024는 뒤 글을 2쪽 206.9px에
/// 인쇄한다. 글줄을 쪽 맨 위에 두면 12px 위로 올라간다.
#[test]
fn text_follows_the_line_below_a_table_that_opened_the_page() {
    let mut doc = open("hwpx/hancom-hwp/hwpx-01.hwp");
    doc.apply_para_format_native(0, 9, "{\"spacingAfter\":41800}")
        .unwrap();
    let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    for (step, doc) in [("편집 화면", &doc), ("다시 열기", &saved)] {
        let line = line_top(doc, 1, "북미");
        assert!((line - 206.9).abs() < 1.5, "{step}: {line}");
    }
}

/// 앞 문단 아래 간격은 흐름 위치에 한 번만 들어간다. 두 번 더하면 자리가 넉넉한 표까지 다음 쪽으로 넘어간다.
/// 한글 2024는 이 표의 마지막 행을 1쪽 793.3px에 인쇄한다.
#[test]
fn table_below_a_wide_paragraph_gap_stays_on_its_page() {
    let mut doc = open("hwpx/hancom-hwp/hwpx-01.hwp");
    doc.apply_para_format_native(0, 9, "{\"spacingAfter\":43000}")
        .unwrap();
    let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    for (step, doc) in [("편집 화면", &doc), ("다시 열기", &saved)] {
        let row = line_top(doc, 0, "증감률");
        assert!((row - 793.3).abs() < 1.5, "{step}: {row}");
    }
}

/// 간격을 넓히면 뒤 글은 넓힌 만큼 내려가고 표 아래 글줄도 표 아래에 남는다. 편집 전 거리를 새 간격으로 세면
/// 넓힌 만큼 덜 내려가 한 쪽이 줄고, 더 넓히면 글줄이 표 위로 올라가 다시 열 때 한 쪽이 는다.
#[test]
fn wider_paragraph_gap_moves_the_table_and_the_line_below_it() {
    // (아래 간격, 한글 2024 쪽수)
    for (gap, pages) in [(600, 9), (800, 10), (2000, 10), (30000, 10)] {
        let mut doc = open("hwpx/hancom-hwp/hwpx-01.hwp");
        doc.apply_para_format_native(0, 9, &format!("{{\"spacingAfter\":{gap}}}"))
            .unwrap();
        let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
        assert_eq!(doc.page_count(), pages, "{gap} 편집 화면");
        assert_eq!(saved.page_count(), pages, "{gap} 다시 열기");
        let row = |doc: &HwpDocument| line_top(doc, 0, "증감률");
        assert!((row(&doc) - row(&saved)).abs() < 1.0, "{gap} 표의 자리");
    }
}

/// 앞에서 한 줄을 더하면 쪽의 마지막 줄은 1.6px 모자라 다음 쪽으로 넘어간다. 저장 당시 그 줄이 쪽 끝에
/// 들었다는 기록으로 넘친 줄을 받으면 다시 열 때 그 줄만 있는 쪽이 생긴다. 한글 2024는 12쪽이다.
#[test]
fn last_line_moves_on_when_an_edit_pushes_it_past_the_page() {
    let mut doc = open("issue6140/156462405_smart_expo.hwp");
    let end = doc.document().sections[0].paragraphs[4]
        .text
        .chars()
        .count();
    doc.split_paragraph_native(0, 4, end, None).unwrap();
    let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    for (step, doc) in [("편집 화면", &doc), ("다시 열기", &saved)] {
        assert_eq!(doc.page_count(), 12, "{step}");
        let line = line_top(doc, 2, "누리집뿐아니라");
        assert!((line - 75.6).abs() < 1.0, "{step}: {line}");
    }
}

/// 나뉜 표 아래에 넣은 빈 줄도 자리를 차지한다. 한글 2024는 빈 줄이 넘친 4쪽을 비워 두어 7쪽을 인쇄한다.
/// 옛 좌표의 빈 줄로 보고 감추면 그 쪽이 사라진다.
#[test]
fn blank_lines_added_below_a_split_table_fill_their_page() {
    let mut doc = open("issue2063_continuation_reserve_boundary.hwpx");
    for _ in 0..16 {
        doc.split_paragraph_native(0, 3, 0, None).unwrap();
    }
    let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    for (step, doc) in [("편집 화면", &doc), ("다시 열기", &saved)] {
        assert_eq!(doc.page_count(), 7, "{step}");
        let blank = doc.get_page_text_layout_native(3).unwrap();
        assert!(!blank.contains("전결"), "{step}: 4쪽은 빈 쪽");
    }
}

/// 엔터로 나뉜 뒤쪽 문단이 개체를 가져가 쪽 아래로 넘치면 다음 쪽으로 간다. 한글 2024는 3쪽이다.
#[test]
fn object_taken_by_the_new_paragraph_moves_on_when_it_does_not_fit() {
    let mut doc = open("issue10102/bottom_fixed_band_below.hwp");
    doc.split_paragraph_native(0, 8, 0, None).unwrap();
    let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    for (step, doc) in [("편집 화면", &doc), ("다시 열기", &saved)] {
        assert_eq!(doc.page_count(), 3, "{step}");
    }
}

/// 줄 위치를 모두 0으로 적은 파일에서 0은 쪽 원점이 아니다. 표 앞에 빈 줄을 넣어도 표 뒤 제목에서 쪽이
/// 바뀌지 않는다. 한글 2024도 3쪽이다.
#[test]
fn file_without_line_positions_keeps_its_pages_after_an_edit() {
    let mut doc = open("pr4093/outline_navigation_panel_demo.hwpx");
    let end = doc.document().sections[0].paragraphs[33]
        .text
        .chars()
        .count();
    doc.split_paragraph_native(0, 33, end, None).unwrap();
    let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    let file = reopen(&doc.export_hwpx_native().unwrap());
    for (step, doc) in [("편집 화면", &doc), ("HWP", &saved), ("HWPX", &file)] {
        assert_eq!(doc.page_count(), 3, "{step}");
    }
}

/// 쪽을 넘긴 한 칸 표의 끝 조각은 내용만큼만 차지한다. 편집으로 밀린 뒤 문단의 자리까지 늘리면 뒤 글이
/// 다음 쪽으로 넘어간다. 한글 2024도 3쪽이다.
#[test]
fn last_piece_of_a_split_table_is_not_stretched_to_a_moved_paragraph() {
    let mut doc = open("task3236/issue3236_split_table.hwpx");
    for _ in 0..16 {
        let end = doc.document().sections[0].paragraphs[16]
            .text
            .chars()
            .count();
        doc.split_paragraph_native(0, 16, end, None).unwrap();
    }
    let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    let file = reopen(&doc.export_hwpx_native().unwrap());
    for (step, doc) in [("편집 화면", &doc), ("HWP", &saved), ("HWPX", &file)] {
        assert_eq!(doc.page_count(), 3, "{step}");
    }
}

/// 앞 문단의 표 바로 아래 놓인 표 문단은 앞 표의 높이를 자기 몫으로 세지 않는다. 두 표가 한 쪽에 들어가면
/// 뒤 표를 다음 쪽으로 넘기지 않는다. 한글 2024도 3쪽이다.
#[test]
fn table_below_another_table_does_not_count_the_upper_one_twice() {
    let mut doc = open("task1706/empty_para_between_tac_tables.hwp");
    for _ in 0..8 {
        doc.split_paragraph_native(0, 3, 0, None).unwrap();
    }
    let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    let file = reopen(&doc.export_hwpx_native().unwrap());
    for (step, doc) in [("편집 화면", &doc), ("HWP", &saved), ("HWPX", &file)] {
        assert_eq!(doc.page_count(), 3, "{step}");
    }
}

/// 빈 줄에 밀려 다음 쪽으로 간 표 뒤에 옛 쪽 첫 문단이 이어지면 그 뒤 표도 흐름을 따라간다. 옛 쪽 위 자리에
/// 그리면 앞 표와 겹친다. 한글 2024도 9쪽이고 다음 표는 앞 표 아래에서 시작한다.
#[test]
fn table_after_a_pushed_table_is_not_drawn_over_it() {
    let mut doc = open("issue9009/1430000-column-break-after-table-continuation.hwp");
    for _ in 0..16 {
        let end = doc.document().sections[0].paragraphs[8]
            .text
            .chars()
            .count();
        doc.split_paragraph_native(0, 8, end, None).unwrap();
    }
    let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    let file = reopen(&doc.export_hwpx_native().unwrap());
    for (step, doc) in [("편집 화면", &doc), ("HWP", &saved), ("HWPX", &file)] {
        assert_eq!(doc.page_count(), 9, "{step}");
    }
}

/// 밀려서 쪽을 넘게 된 한 칸 표는 저장본에서도 같은 줄에서 나뉜다. 나뉜 자리를 적지 않으면 다시 열 때
/// 표를 통째로 다음 쪽에 넘겨 앞 쪽 절반이 빈다. 한글 2024도 11쪽이다.
#[test]
fn table_split_inside_a_cell_after_a_push_splits_there_when_reopened() {
    let mut doc = open("docs1286/70888.hwp");
    for _ in 0..8 {
        let end = doc.document().sections[0].paragraphs[64]
            .text
            .chars()
            .count();
        doc.split_paragraph_native(0, 64, end, None).unwrap();
    }
    let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    let file = reopen(&doc.export_hwpx_native().unwrap());
    for (step, doc) in [("편집 화면", &doc), ("HWP", &saved), ("HWPX", &file)] {
        assert_eq!(doc.page_count(), 11, "{step}");
    }
}

/// 앞 쪽에 첫 조각만 있던 표가 밀려 한 쪽에 모이면 그 뒤 빈 줄 세 개와 다음 표도 표 끝에 이어진다. 파일의
/// 표 높이는 첫 조각의 높이라 그대로 쓰면 다음 표가 빈 줄 자리에 놓인다. 한글 2024의 3쪽도 이 줄로 시작한다.
#[test]
fn table_gathered_on_one_page_keeps_the_blank_lines_below_it() {
    let mut doc = open("issue6028/2307287_construction_machinery_spec.hwp");
    doc.apply_para_format_native(0, 2, r#"{"spacingAfter":30000}"#)
        .unwrap();
    let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    let file = reopen(&doc.export_hwpx_native().unwrap());
    for (step, doc) in [("편집 화면", &doc), ("HWP", &saved), ("HWPX", &file)] {
        let line = line_top(doc, 2, "규격은종류에따라");
        assert!(line < 100.0, "{step}: {line}");
    }
}

/// 나뉜 표가 끝난 바로 아래 글줄은 편집 뒤에도 두 문단의 간격만큼 더 내려가지 않는다. 내려가면 2쪽 끝줄이
/// 3쪽으로 밀리고 끝에 한 쪽이 더 생긴다. 한글 2024도 5쪽이고 2쪽이 같은 줄에서 끝난다.
#[test]
fn text_below_a_split_table_stays_attached_after_an_edit() {
    let mut doc = open("docs1269/97642.hwpx");
    let end = doc.document().sections[0].paragraphs[5]
        .text
        .chars()
        .count();
    doc.split_paragraph_native(0, 5, end, None).unwrap();
    let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    let file = reopen(&doc.export_hwpx_native().unwrap());
    for (step, doc) in [("편집 화면", &doc), ("HWP", &saved), ("HWPX", &file)] {
        assert_eq!(doc.page_count(), 5, "{step}");
        line_top(doc, 1, "하여대출원리금잔여분");
    }
}

/// 편집한 자리보다 앞쪽은 그대로다. 5쪽 끝의 두 줄이 쪽 번호 아래까지 들어오면 저장한 파일에서 6쪽이 두 번
/// 열린다. 한글 2024도 6쪽을 「비용의 지원을 신청할 수 있다」로 시작하고 12쪽을 인쇄한다.
#[test]
fn page_above_the_edit_keeps_its_last_line() {
    let mut doc = open("issue6718/27469-child-allowance-retroactive-support.hwp");
    let end = doc.document().sections[0].paragraphs[42]
        .text
        .chars()
        .count();
    doc.split_paragraph_native(0, 42, end, None).unwrap();
    let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    let file = reopen(&doc.export_hwpx_native().unwrap());
    for (step, doc) in [("편집 화면", &doc), ("HWP", &saved), ("HWPX", &file)] {
        assert_eq!(doc.page_count(), 12, "{step}");
        let first = line_top(doc, 5, "비용의지원을신청할수있다");
        assert!((first - 113.4).abs() < 1.0, "{step}: {first}");
    }
}

/// 글줄 아래에 표를 둔 문단 뒤에서 Enter를 누르면 새 줄은 표 아래에 놓인다. 뒤 문단이 표 높이를 한 번 더
/// 받으면 2쪽의 셋째 표가 다른 행에서 나뉘고 저장본이 5쪽이 된다. 한글 2024도 4쪽이고 2쪽이 같은 행에서
/// 끝난다.
#[test]
fn lines_added_after_a_table_host_start_below_its_table() {
    let mut doc = open("docs1273/3121597.hwpx");
    for _ in 0..8 {
        let end = doc.document().sections[0].paragraphs[13]
            .text
            .chars()
            .count();
        doc.split_paragraph_native(0, 13, end, None).unwrap();
    }
    let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    let file = reopen(&doc.export_hwpx_native().unwrap());
    for (step, doc) in [("편집 화면", &doc), ("HWP", &saved), ("HWPX", &file)] {
        assert_eq!(doc.page_count(), 4, "{step}");
        let last = line_top(doc, 1, "마.보조원");
        assert!((last - 869.0).abs() < 3.0, "{step}: {last}");
    }
}

/// 편집으로 밀려 행과 행 사이에서 나뉜 표는 첫 조각의 높이를 저장한다. 밀리기 전 높이가 남으면 다시 열 때
/// 첫 조각을 그 높이에서 끊어 쪽이 하나 늘어난다. 한글 2024는 11쪽이다.
#[test]
fn table_split_between_rows_keeps_its_first_piece_after_saving() {
    let mut doc = open("issue6132/156482639_startup_ir_contest.hwp");
    for _ in 0..16 {
        let end = doc.document().sections[0].paragraphs[93]
            .text
            .chars()
            .count();
        doc.split_paragraph_native(0, 93, end, None).unwrap();
    }
    let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    let file = reopen(&doc.export_hwpx_native().unwrap());
    for (step, doc) in [("편집 화면", &doc), ("HWP", &saved), ("HWPX", &file)] {
        assert_eq!(doc.page_count(), 11, "{step}");
    }
}

/// 글자를 넣었다 바로 지우면 문서는 그대로다. 쪽수는 한글 2020 인쇄본과 같다.
///
/// - 빈 줄 감추기를 켠 구역은 쪽 첫머리의 빈 줄 두 개를 감추므로 빈 쪽이 생기지 않는다.
/// - 본문 끝에 걸쳐 다음 쪽으로 넘어간 줄 뒤에서는 옛 쪽 경계가 쪽을 한 번 더 열지 않는다.
/// - 나뉜 표의 끝 조각 뒤 문단은 표 바로 아래에 붙는다.
#[test]
fn typing_and_deleting_a_letter_keeps_the_pages() {
    for (name, para, pages) in [
        ("task2430/1382000_domestic_violence_survey.hwp", 12, 39),
        ("issue8993/31675-rowbreak-overflowing-frame.hwp", 0, 19),
        ("issue10224/industrial_safety_education_guide.hwp", 12, 14),
    ] {
        let mut doc = open(name);
        assert_eq!(doc.page_count(), pages, "{name}: 열기");
        doc.insert_text_native(0, para, 0, "가").unwrap();
        doc.delete_text_native(0, para, 0, 1).unwrap();
        assert_eq!(doc.page_count(), pages, "{name}: 편집 화면");
        assert_eq!(reopened_pages(&doc), pages, "{name}: 다시 열기");
    }
}

/// 앞 간격이 커져 글과 표가 함께 다음 쪽으로 가면 글도 그 쪽에 그려진다. 한글 2024도 6쪽이고 5쪽이 이
/// 문단의 글로 시작한다.
#[test]
fn host_text_moves_to_the_next_page_with_its_table() {
    let mut doc = open("task1749/saved_bounds_cumulative_page_break.hwp");
    doc.apply_para_format_native(0, 51, r#"{"spacingAfter":60000}"#)
        .unwrap();
    let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    for (step, doc) in [("편집 화면", &doc), ("다시 열기", &saved)] {
        assert_eq!(doc.page_count(), 6, "{step}");
        let host = line_top(doc, 4, "(사회기여)");
        assert!((host - 96.0).abs() < 1.0, "{step}: {host}");
        let below = line_top(doc, 4, "팀을결정하여");
        assert!((below - 879.6).abs() < 1.0, "{step}: {below}");
    }
}

/// 표만 있는 문단 뒤에서 Enter를 누르면 새 줄은 표 아래에 놓인다. 표 위에 놓인 것으로 적히면 자기 표 아래에
/// 글줄을 둔 다음 문단이 표 높이만큼 밀려 빈 쪽이 하나 생긴다. 한글 2024도 3쪽이고 그 글줄이 337px에 있다.
#[test]
fn lines_added_after_a_textless_table_start_below_the_table() {
    let mut doc = open("task1706/empty_para_between_tac_tables.hwp");
    for _ in 0..8 {
        doc.split_paragraph_native(0, 4, 0, None).unwrap();
    }
    let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    for (step, doc) in [("편집 화면", &doc), ("다시 열기", &saved)] {
        assert_eq!(doc.page_count(), 3, "{step}");
        let last = line_top(doc, 2, "용지규격");
        assert!((last - 338.0).abs() < 1.0, "{step}: {last}");
    }
}

/// 한 쪽에 있던 표가 밀려 두 쪽으로 나뉘면 옛 쪽 첫 문단부터는 표의 마지막 조각 아래에 이어진다. 옛 쪽
/// 위치가 남으면 넘치는 줄까지 그 쪽에 담아 용지 밖에 그린다. 한글 2024도 5쪽이고 3쪽이 같은 줄에서 끝난다.
#[test]
fn text_after_a_newly_split_table_breaks_at_the_page_bottom() {
    let mut doc = open("issue2020/(250813) (보도자료) 2025년 7월중 가계대출 동향.hwp");
    doc.apply_para_format_native(0, 23, r#"{"spacingAfter":30000}"#)
        .unwrap();
    let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    for (step, doc) in [("편집 화면", &doc), ("다시 열기", &saved)] {
        assert_eq!(doc.page_count(), 5, "{step}");
        let heading = line_top(doc, 2, "회의개요");
        assert!((heading - 386.5).abs() < 1.0, "{step}: {heading}");
        let last = line_top(doc, 2, "최저수준");
        assert!((last - 1003.9).abs() < 1.0, "{step}: {last}");
        let next = line_top(doc, 3, "라고언급하며");
        assert!(next < 96.0, "{step}: {next}");
    }
}

/// 앞 문단의 글줄 아래에 글상자가 있어도 뒤 표 문단은 자기 표가 차지하는 만큼만 자리를 잰다. 글상자 높이까지
/// 세면 남은 자리가 있는데 표를 다음 쪽으로 넘긴다. 한글 2024도 1쪽이다.
#[test]
fn table_below_a_text_box_stays_when_it_fits() {
    let mut doc = open("issue6974/synth_textbox_vgrow.hwp");
    doc.split_paragraph_native(0, 14, 0, None).unwrap();
    let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    for (step, doc) in [("편집 화면", &doc), ("다시 열기", &saved)] {
        assert_eq!(doc.page_count(), 1, "{step}");
    }
}

/// 쪽 안의 뒤 글만 밀렸으면 그 쪽의 첫 문단은 저장 위치를 고치지 않는다. 쪽 위로 고쳐 적으면 다시 열 때 앞
/// 쪽 끝에 놓여 쪽이 하나 줄어든다. 한글 2024도 10쪽이고 2쪽이 이 문단으로 시작한다.
#[test]
fn unmoved_page_start_keeps_its_position_when_later_text_moves() {
    let mut doc = open("issue2439/issue2439_repeat_table_overlap.hwp");
    doc.apply_para_format_native(0, 3, r#"{"spacingAfter":30000}"#)
        .unwrap();
    let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    for (step, doc) in [("편집 화면", &doc), ("다시 열기", &saved)] {
        assert_eq!(doc.page_count(), 10, "{step}");
        let first = line_top(doc, 1, "의료장비안전관리팀장");
        assert!(first < 40.0, "{step}: {first}");
    }
}

/// 편집으로 앞 쪽에 이어 적힌 표 문단은 줄 위치가 한 쪽 높이보다 커진다. 그 값을 문서 전체의 누적 위치로
/// 읽으면 표 앞에 빈 줄을 하나 더 두어, 쪽 위의 표가 20px 위로 붙는다. 한글 2020 인쇄의 표는 열었을 때와 같은 자리다.
#[test]
fn table_opening_a_page_stays_below_its_offset_after_an_edit() {
    let mut doc = open("issue8969/36400485-owned-tac-lines.hwpx");
    let opened = line_top(&doc, 4, "분야");
    doc.insert_text_native(0, 6, 0, "가").unwrap();
    doc.delete_text_native(0, 6, 0, 1).unwrap();
    let edited = line_top(&doc, 4, "분야");
    assert!((edited - opened).abs() < 0.5, "{opened} -> {edited}");
}

/// 고친 데가 없는 쪽의 글은 표 칸 안까지 연 화면과 같은 자리에 있다. 한글에서 고쳐 저장한 파일과 같은 값이다.
///
/// - 여러 행에 걸친 칸이 쪽을 넘는 표는 걸친 행 어디에서 나뉘어도 파일의 쪽 시작을 지킨다.
/// - 줄 위치를 고친 적이 없는 표는 연 화면과 같은 줄에서 나뉜다.
/// - 쪽 끝에 다 들어가지 않아 다음 쪽에서 시작한 표는 앞 쪽의 글이 조금 올라가도 다음 쪽에 남는다.
/// - 옮기지 않은 쪽의 옛 쪽 경계는 연 화면과 똑같이 읽는다.
/// - 쪽 끝 문단도 앞 문단들과 같은 거리만큼 내려 그린다. 거부하면 앞 문단의 마지막 줄과 겹친다.
#[test]
fn typing_and_deleting_a_letter_keeps_the_text_of_other_pages() {
    let mut wrong = Vec::new();
    for (name, pages) in [
        (
            "issue6854/22037757-chuncheon-personnel-rule-annex13.hwpx",
            &[3, 7][..],
        ),
        ("issue8532/gangseo_exempt_certificates.hwp", &[2, 3]),
        ("docs1269/3203509-han.hwp", &[14, 15]),
        ("pr-1674.hwp", &[12, 13]),
        ("pr10736/3068005-han.hwp", &[48, 49, 50, 98, 103]),
        ("issue10537/food_drug_crisis_training_rfp.hwp", &[6]),
    ] {
        let mut doc = open(name);
        let on_pages = |doc: &HwpDocument| {
            let mut texts = text_positions(doc);
            texts.retain(|(page, ..)| pages.contains(page));
            texts
        };
        let opened = on_pages(&doc);
        doc.insert_text_native(0, 0, 0, "가").unwrap();
        doc.delete_text_native(0, 0, 0, 1).unwrap();
        let edited = on_pages(&doc);
        assert!(!opened.is_empty(), "{name}");
        let moved = opened.iter().zip(&edited).find(|(opened, edited)| {
            (opened.0, &opened.1) != (edited.0, &edited.1) || (opened.2 - edited.2).abs() > 0.5
        });
        if opened.len() != edited.len() || moved.is_some() {
            wrong.push(format!(
                "{name}: 글 {}개 → {}개, 처음 다른 글 {moved:?}",
                opened.len(),
                edited.len()
            ));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// 앞 쪽에서 넘어온 그림 아래에서 표가 쪽을 열고, 표 뒤 빈 문단 가운데 들어가는 것은 그 쪽에 남는다.
/// 빈 문단이 먼저 넘어가면 다음 쪽의 「의회입법」이 한글 2024 인쇄(위에서 373.0px)보다 내려가고 한 쪽이 는다.
#[test]
fn blank_lines_below_a_table_under_a_carried_picture_stay_on_its_page() {
    let mut doc = open("issue8652/1740000-201700020_legislation_interim_summary.hwp");
    for _ in 0..8 {
        let end = doc.get_paragraph_length_native(0, 7).unwrap();
        doc.split_paragraph_native(0, 7, end, None).unwrap();
    }
    let hwp = reopen(&doc.export_hwp_native().unwrap());
    assert_eq!((doc.page_count(), hwp.page_count()), (11, 11));
    for view in [&doc, &hwp] {
        let top = line_top(view, 8, "의회입법");
        assert!((top - 373.0).abs() < 6.0, "{top}");
    }
}

/// 나뉜 표가 넘어간 쪽에 앞 문단의 그림도 넘어오면, 한글은 표의 나머지를 그림 아래로 내리지 않고 쪽 맨
/// 위부터 놓는다. 표 뒤의 글은 표와 그림 가운데 더 아래에서 끝나는 쪽에 이어진다.
#[test]
fn split_table_continues_at_the_page_top_beside_a_carried_picture() {
    let mut doc = open("issue8652/1740000-201700020_legislation_interim_summary.hwp");
    doc.create_table_native(0, 3, 2, 2, 2).unwrap();
    // 표의 뒷줄을 지우면 그림이 표보다 아래까지 내려간다. 표 뒤의 글은 8쪽에 남는다.
    for rows in [13, 5] {
        for row in (rows..13).rev() {
            doc.delete_table_row_native(0, 69, 0, row).unwrap();
        }
        let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
        for (screen, doc) in [("편집 화면", &doc), ("다시 열기", &saved)] {
            assert_eq!(doc.page_count(), 10, "{rows}행: {screen}");
            line_top(doc, 7, "의회입법");
        }
    }
}

/// 쪽마다 놓인 문단 번호.
fn paragraphs_by_page(doc: &HwpDocument) -> Vec<Vec<usize>> {
    (0..doc.page_count())
        .map(|page| {
            let items = doc.dump_page_items(Some(page));
            let mut paras: Vec<usize> = items
                .lines()
                .filter_map(|line| {
                    line.split("pi=")
                        .nth(1)?
                        .split_whitespace()
                        .next()?
                        .parse()
                        .ok()
                })
                .collect();
            paras.dedup();
            paras
        })
        .collect()
}

/// 문단 기준 자리차지 그림이 쪽 끝에 들어가지 않으면 한글은 그림만 다음 쪽 맨 위로 넘기고 뒤 글은 앞 쪽에
/// 이어 놓는다. 뒤 글이 그림을 따라 넘어가면 앞 쪽이 비고, 저장해 다시 열면 뒤 글만 앞 쪽으로 돌아간다.
/// 넣은 줄을 지우면 그림과 글이 처음 자리로 돌아온다.
#[test]
fn text_after_a_carried_picture_stays_on_the_page() {
    let mut doc = open("issue8652/1740000-201700020_legislation_interim_summary.hwp");
    let opened = paragraphs_by_page(&doc);
    assert_eq!(doc.page_count(), 10);
    // 빈 줄 열두 개를 넣으면 문단 92(처음 80)의 그림이 10쪽으로 넘어간다.
    for _ in 0..12 {
        doc.split_paragraph_native(0, 79, 0, None).unwrap();
    }
    let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    for (screen, doc) in [("편집 화면", &doc), ("다시 열기", &saved)] {
        assert_eq!(doc.page_count(), 10, "{screen}");
        let ninth = doc.dump_page_items(Some(8));
        for para in 92..=102 {
            assert!(ninth.contains(&format!("pi={para} ")), "{screen}: {ninth}");
        }
        assert!(
            doc.dump_page_items(Some(9))
                .lines()
                .any(|line| line.contains("Shape") && line.contains("pi=92 ")),
            "{screen}: 그림은 다음 쪽에 있다"
        );
    }
    for _ in 0..12 {
        doc.merge_paragraph_native(0, 80).unwrap();
    }
    assert_eq!(paragraphs_by_page(&doc), opened, "줄을 지운 편집 화면");
    assert_eq!(reopened_pages(&doc), 10, "줄을 지우고 다시 열기");
}

/// 쪽 끝에서 나뉜 표의 저장 높이는 첫 조각의 높이다. 첫 조각이 쪽 끝에 꼭 맞으면 다시 열 때도 그 자리에서
/// 나뉘어야 한다. 계산의 끝자리 차이로 들어가지 않는다고 보면 표가 통째로 다음 쪽에 간다.
#[test]
fn first_piece_ending_at_the_page_bottom_is_split_there_when_reopened() {
    let blank_lines = |name: &str, para: usize, count: usize| {
        let mut doc = open(name);
        for _ in 0..count {
            let end = doc.document().sections[0].paragraphs[para]
                .text
                .chars()
                .count();
            doc.split_paragraph_native(0, para, end, None).unwrap();
        }
        (doc.page_count(), reopened_pages(&doc))
    };
    let press = "issue2020/(250813) (보도자료) 2025년 7월중 가계대출 동향.hwp";
    assert_eq!(blank_lines(press, 23, 8), (5, 5));
    // 첫 조각의 높이가 쪽 끝의 여유 안에 있는 표도 마찬가지다.
    assert_eq!(
        blank_lines("issue6132/156482639_startup_ir_contest.hwp", 90, 16),
        (11, 11)
    );
}

/// 그림마다 아래에 설명 글이 있는 문서에서 글이 밀리면 한글은 그림만 다음 쪽 맨 위로 넘기고, 설명 글은 그림
/// 바로 아래에 문단 위 간격 없이 놓는다. 넘어온 그림 아래에 다음 그림이 들어가지 않으면 그 그림도 다시
/// 다음 쪽으로 넘긴다. 쪽과 위치는 저장한 파일을 한글 2024로 인쇄한 값이다.
#[test]
fn captions_follow_the_pictures_carried_to_the_next_pages() {
    let mut doc = open("issue10404/donghae-report-p17-22.hwp");
    doc.create_table_native(0, 5, 2, 2, 2).unwrap();
    let hwp = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    let native = reopen(&doc.export_hwp_native().unwrap());
    for (screen, doc) in [
        ("편집 화면", &doc),
        ("HWP 다시 열기", &hwp),
        ("Native HWP 다시 열기", &native),
    ] {
        assert_eq!(doc.page_count(), 8, "{screen}");
        for (page, word, top) in [
            (3, "1-2", 758.0),
            (3, "1-3", 953.0),
            (4, "1-4", 954.0),
            (5, "1-5", 897.0),
            (6, "1-6", 907.0),
        ] {
            let found = line_top(doc, page, word);
            assert!((found - top).abs() < 2.0, "{screen} 그림 {word}: {found}");
        }
        let last = doc.dump_page_items(Some(7));
        assert!(
            last.contains("Shape") && !last.contains("Paragraph"),
            "{screen}: 마지막 그림만 있다\n{last}"
        );
    }
}

/// 그림만 든 빈 문단이 아래로 밀려 그림 위에 제 글줄이 들어가지 않으면 한글은 글줄을 그림 아래로 내리고, 설명
/// 글을 그 줄 바로 아래에 놓는다. 쪽과 위치는 저장한 파일을 한글 2024로 인쇄한 값이다(808, 871, 914, 916px).
#[test]
fn host_line_moves_below_its_picture_when_it_does_not_fit_above() {
    let mut doc = open("issue10404/donghae-report-p17-22.hwp");
    doc.split_paragraph_native(0, 4, 0, None).unwrap();
    let hwp = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    let native = reopen(&doc.export_hwp_native().unwrap());
    for (screen, doc) in [
        ("편집 화면", &doc),
        ("HWP 다시 열기", &hwp),
        ("Native HWP 다시 열기", &native),
    ] {
        assert_eq!(doc.page_count(), 7, "{screen}");
        for (page, word, top) in [(4, "1-4", 871.0), (5, "1-5", 914.0), (6, "1-6", 916.0)] {
            let found = line_top(doc, page, word);
            assert!((found - top).abs() < 2.0, "{screen} 그림 {word}: {found}");
        }
    }
    let edited = line_top(&doc, 3, "1-3");
    assert!((edited - 808.0).abs() < 2.0, "편집 화면 그림 1-3: {edited}");
}

/// 그림이 많은 문서의 어느 문단에서 글자를 넣거나 줄을 나누거나 표를 넣어도, 저장한 파일을 다시 열면 편집 화면과
/// 쪽수와 글 자리가 같고 글이 용지 밖으로 나가지 않는다. 한글은 글자를 넣거나 줄을 나누거나 표를 뒤쪽에 넣은
/// 문서를 7쪽으로 인쇄한다.
#[test]
fn edits_at_every_paragraph_of_a_picture_document_keep_the_pages_after_save() {
    const NAME: &str = "issue10404/donghae-report-p17-22.hwp";
    let paragraphs = open(NAME).document().sections[0].paragraphs.len();
    for para in 0..paragraphs {
        for edit in ["글자 넣기", "줄 나누기", "표 넣기"] {
            let mut doc = open(NAME);
            match edit {
                "글자 넣기" => doc.insert_text_native(0, para, 0, "가").map(|_| ()),
                "줄 나누기" => doc.split_paragraph_native(0, para, 0, None).map(|_| ()),
                _ => doc.create_table_native(0, para, 0, 2, 2).map(|_| ()),
            }
            .unwrap();
            let label = format!("문단 {para} {edit}");
            let reopened = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
            assert_eq!(doc.page_count(), reopened.page_count(), "{label}");
            if edit != "표 넣기" || para > 10 {
                assert_eq!(doc.page_count(), 7, "{label}");
            }
            let visible = |doc: &HwpDocument| {
                let mut runs = text_positions(doc);
                runs.retain(|(_, text, _)| !text.trim().is_empty());
                runs
            };
            let edited = visible(&doc);
            let saved = visible(&reopened);
            assert_eq!(edited.len(), saved.len(), "{label}");
            for (before, after) in edited.iter().zip(&saved) {
                assert!(
                    before.0 == after.0 && before.1 == after.1 && (before.2 - after.2).abs() < 1.0,
                    "{label}: 편집 화면 {before:?}, 다시 열기 {after:?}"
                );
                assert!(before.2 < 1122.5, "{label}: 용지 밖의 글 {before:?}");
            }
        }
    }
}

/// 다음 쪽으로 넘어간 그림의 바로 아래 첫 줄은 문단 위 간격 없이 시작하고, 그 그림이 빠진 쪽의 첫 줄은 쪽 맨
/// 위에서 시작한다. 쪽과 위치는 저장한 파일을 한글 2024로 인쇄한 값이다.
#[test]
fn captions_below_carried_pictures_stay_where_hancom_prints_them() {
    let edits: [(&str, usize, &[(u32, &str, f64)]); 3] = [
        (
            "표 넣기",
            28,
            &[
                (2, "1-2", 807.5),
                (3, "1-3", 767.4),
                (4, "1-4", 830.3),
                (6, "1-6", 982.6),
            ],
        ),
        (
            "글자 넣기",
            22,
            &[
                (2, "1-2", 807.5),
                (3, "1-3", 767.4),
                (4, "1-4", 830.3),
                (4, "1-5", 984.6),
                (5, "1-6", 973.3),
            ],
        ),
        ("표 넣기", 10, &[(2, "1-2", 807.5)]),
    ];
    for (edit, para, captions) in edits {
        let mut doc = open("issue10404/donghae-report-p17-22.hwp");
        if edit == "글자 넣기" {
            doc.insert_text_native(0, para, 0, "가").unwrap();
        } else {
            doc.create_table_native(0, para, 0, 2, 2).unwrap();
        }
        let reopened = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
        for (screen, doc) in [("편집 화면", &doc), ("다시 열기", &reopened)] {
            for &(page, word, top) in captions {
                let found = line_top(doc, page, word);
                assert!(
                    (found - top).abs() < 2.0,
                    "문단 {para} {edit} {screen} 그림 {word}: 한글 {top}, 화면 {found}"
                );
            }
        }
    }
}

/// 한 쪽에 있던 표가 밀려 칸 안에서 나뉘면 뒤 글은 다음 쪽에 놓인 나머지 조각 아래로 간다. 뒤 글을 표 문단의
/// 줄 바로 뒤에 이으면 표만 다음 쪽으로 넘어간 문서로 읽어, 표가 통째로 넘어가고 뒤 표가 용지 밖에 그려진다.
/// 한글 2024도 11쪽이다.
#[test]
fn table_split_inside_its_only_cell_keeps_the_text_below_its_last_piece() {
    let mut doc = open("issue7196/156760012_page_top_spacing_trim.hwpx");
    doc.apply_para_format_native(0, 74, r#"{"spacingAfter":30000}"#)
        .unwrap();
    let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    for (screen, doc) in [("편집 화면", &doc), ("다시 열기", &saved)] {
        assert_eq!(doc.page_count(), 11, "{screen}");
        for page in 0..doc.page_count() {
            let layout: serde_json::Value =
                serde_json::from_str(&doc.get_page_text_layout_native(page).unwrap()).unwrap();
            let lowest = layout["runs"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(|run| run["y"].as_f64())
                .fold(0.0, f64::max);
            assert!(lowest < 1123.0, "{screen} {page}: {lowest}");
        }
    }
}

/// 나뉘어 있던 표가 한 쪽보다 멀리 밀려 다음 쪽에 통째로 놓이면 뒤 글은 표 바로 아래에 온다. 옛 나머지 조각에
/// 밀린 거리를 더한 자리로 저장하면 다시 열 때 표 아래가 165px 빈다. 한글 2024도 12쪽이고 줄이 698px에서 시작한다.
#[test]
fn text_below_a_table_gathered_on_the_next_page_follows_the_table() {
    let mut doc = open("issue6140/156462405_smart_expo.hwp");
    doc.apply_para_format_native(0, 4, r#"{"spacingAfter":60000}"#)
        .unwrap();
    let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    for (screen, doc) in [("편집 화면", &doc), ("다시 열기", &saved)] {
        assert_eq!(doc.page_count(), 12, "{screen}");
        let heading = line_top(doc, 1, "국토교통부");
        assert!((heading - 697.9).abs() < 1.0, "{screen}: {heading}");
    }
}

/// 밀린 표가 새 쪽을 열고 자리가 남으면 옛 쪽 첫 문단은 그 표 아래에 이어진다. 옛 쪽 시작이 남으면 빈 문단만
/// 있는 쪽이 하나 더 생긴다. 한글 2024도 4쪽이다.
#[test]
fn old_page_start_joins_the_table_that_opened_the_new_page() {
    let mut doc = open("issue10129/school_hygiene_checklist.hwp");
    doc.apply_para_format_native(0, 9, r#"{"spacingAfter":30000}"#)
        .unwrap();
    let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    for (screen, doc) in [("편집 화면", &doc), ("다시 열기", &saved)] {
        assert_eq!(doc.page_count(), 4, "{screen}");
    }
}

/// 쪽마다 놓인 글자 수(빈칸 제외). 한글 인쇄본에서 추출한 글과 견준다.
fn letters_by_page(doc: &HwpDocument) -> Vec<usize> {
    let mut pages = vec![0; doc.page_count() as usize];
    for (page, text, _) in text_positions(doc) {
        pages[page as usize] += text
            .chars()
            .filter(|c| !c.is_whitespace() && *c != '\u{FFFC}')
            .count();
    }
    pages
}

/// 표나 그림이 쪽 끝에 닿은 문서를 밀어 넣은 뒤, 편집 화면과 다시 연 화면의 쪽마다 놓인 글자가 한글 2024 인쇄와
/// 같은지 본다. 쪽수만 같고 글이 옮겨 가거나 개체가 쪽 밖에 놓이는 결함을 가른다. 세 번째 값은 글꼴에 없는
/// 글자와 점선처럼 추출 글자 수가 원래 다른 쪽을 감안한 허용 차이다.
#[test]
fn letters_on_each_page_match_hancom_after_blocks_are_pushed() {
    enum Edit {
        Tables(usize),
        Lines(usize),
        Gap,
    }
    use Edit::{Gap, Lines, Tables};
    let offset_table = "issue8859/36379333-stored-text-above-offset-float.hwpx";
    let safety: &[usize] = &[
        20, 3, 186, 518, 455, 484, 564, 303, 300, 608, 579, 670, 582, 806, 24,
    ];
    let railway: &[usize] = &[
        407, 427, 370, 426, 866, 726, 621, 313, 451, 669, 476, 627, 635, 458,
    ];
    let mut wrong = Vec::new();
    for (name, para, edit, allowed, printed) in [
        // 그림 두 장이 한 쪽에 함께 들어가지 않는다.
        (
            "issue10692/deferred-pictures-sum-over-page.hwpx",
            0,
            Gap,
            0,
            &[357, 67, 0][..],
        ),
        // 넘어온 그림 아래의 글과 표.
        (
            "issue10404/donghae-report-p17-22.hwp",
            10,
            Tables(2),
            0,
            &[887, 830, 38, 132, 0],
        ),
        // 표가 달린 줄과 그 뒤 글이 표의 세로 간격 안에 놓인다.
        (offset_table, 10, Tables(2), 0, &[446, 874, 247]),
        (offset_table, 10, Lines(8), 0, &[354, 845, 368]),
        // 여러 줄 글이 자기 표의 위쪽 빈자리에 놓인다. 한글은 쪽 아래로 넘친 67자를 인쇄하지 않아(756자)
        // 그만큼 더해 적는다.
        (
            "issue6267/kdt_result_para_float_table.hwpx",
            4,
            Lines(3),
            1,
            &[823, 19],
        ),
        // 자기 표를 비켜 간 글의 셋째 줄이 다음 쪽을 연다. 첫 쪽의 두 표 가운데 하나는 위와 같이 넘친다.
        (
            "issue6267/kdt_result_para_float_table.hwpx",
            8,
            Lines(3),
            1,
            &[794, 48],
        ),
        // 글자처럼 놓인 표의 문단 아래 간격.
        (
            "issue8441/156578788-tac-logo-line.hwp",
            0,
            Gap,
            2,
            &[575, 156, 320],
        ),
        // 저장된 쪽 시작이 표 줄에 있고 그 줄이 움직인다.
        (
            "issue6123/3112461_railway_emc_criteria.hwpx",
            105,
            Tables(1),
            5,
            railway,
        ),
        // 쪽을 채운 그림 줄 다음의 표 줄은 새 쪽을 연다. 3쪽은 차례의 점선이라 글자 수를 세지 않는다.
        (
            "issue10224/industrial_safety_education_guide.hwp",
            0,
            Tables(1),
            12,
            safety,
        ),
    ] {
        let mut doc = open(name);
        match edit {
            Tables(count) => (0..count).for_each(|_| {
                doc.create_table_native(0, para, 0, 2, 2).unwrap();
            }),
            Lines(count) => (0..count).for_each(|_| {
                doc.split_paragraph_native(0, para, 0, None).unwrap();
            }),
            Gap => {
                doc.apply_para_format_native(0, para, r#"{"spacingAfter":30000}"#)
                    .unwrap();
            }
        }
        let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
        for (screen, doc) in [("편집 화면", &doc), ("다시 열기", &saved)] {
            let pages = letters_by_page(doc);
            if pages.len() != printed.len()
                || pages
                    .iter()
                    .zip(printed)
                    .any(|(ours, hancom)| ours.abs_diff(*hancom) > allowed)
            {
                wrong.push(format!("{name} {screen}: {pages:?} / 한글 {printed:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// 문단의 첫 줄을 이룬 그림이 쪽을 채우면 다음 줄의 표는 새 쪽을 연다. 그 아래 제목 표는 문단 위 간격만큼
/// 내려가며, 편집 화면과 다시 연 화면의 자리가 같다. 한글 2024 인쇄에서 제목 글은 4쪽 199.8px에 있다.
#[test]
fn table_line_below_a_page_filling_picture_opens_the_next_page() {
    let mut doc = open("issue10224/industrial_safety_education_guide.hwp");
    doc.create_table_native(0, 0, 0, 2, 2).unwrap();
    let saved = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
    let heading = |doc: &HwpDocument| {
        text_positions(doc)
            .into_iter()
            .find(|(page, text, _)| *page == 3 && text.contains("추진배경"))
            .map(|(_, _, top)| top)
            .unwrap()
    };
    let (edited, reopened) = (heading(&doc), heading(&saved));
    assert!((edited - reopened).abs() < 1.0, "{edited} {reopened}");
    assert!((edited - 199.8).abs() < 5.0, "{edited}");
}

/// 글 없는 문단의 아래 간격은 표 아래가 아니라 그 문단의 빈 줄에서 잰다. 표가 간격보다 길면 다음 표는 움직이지
/// 않으므로 쪽수와 쪽마다 놓인 글이 그대로다. 한글 2024도 첫 문서를 8쪽으로 인쇄한다.
#[test]
fn spacing_after_an_empty_table_host_hides_beside_the_taller_table() {
    for (sample, para, pages) in [
        (
            "issue9673/156365417_moj_foreign_entertainer_rights.hwp",
            0,
            8,
        ),
        ("issue8478/span_page_bottom-2020.hwp", 3, 12),
    ] {
        let before = letters_by_page(&open(sample));
        let mut doc = open(sample);
        doc.apply_para_format_native(0, para, r#"{"spacingAfter":30000}"#)
            .unwrap();
        let hwp = reopen(&doc.export_hwp_with_adapter_snapshot().unwrap());
        let hwpx = reopen(&doc.export_hwpx_native().unwrap());
        for (path, view) in [("편집", &doc), ("HWP", &hwp), ("HWPX", &hwpx)] {
            assert_eq!(view.page_count(), pages, "{sample} {path}");
            assert_eq!(letters_by_page(view), before, "{sample} {path}");
            // #8478의 마지막 행과 뒤 문단이 서로 다른 쪽에 남아야 한다.
            // 글자 수만 같고 글자가 바뀌거나 같은 칸이 두 번 그려지는 경우도 잡는다.
            if sample == "issue8478/span_page_bottom-2020.hwp" {
                let mut text = vec![String::new(); pages as usize];
                for (page, run, _) in text_positions(view) {
                    text[page as usize].extend(
                        run.chars()
                            .filter(|c| !c.is_whitespace() && *c != '\u{FFFC}'),
                    );
                }
                for (index, label) in ["P", "Q", "R", "S", "U", "V"].iter().enumerate() {
                    let last = format!("{label}5가");
                    let following = format!("{label}뒤");
                    assert_eq!(text[2 * index].matches(&last).count(), 1, "{path} {last}");
                    assert_eq!(text[2 * index + 1], following, "{path} {label} 뒤 문단");
                }
            }
        }
    }
}
