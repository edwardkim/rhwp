//! 관계형: 컨트롤 문자가 사이에 낀 글자를 이어진 낱말로 찾지 않는지 검사한다.
//! 주석 갱신: 2026-12-31T19:18:26+09:00 · 직전 변경 70b193a502ed 2026-12-30T19:23:55+09:00.
//! 본문 검색만 비교하므로 머리말·주석 등 별도 영역을 검색에서 제외한다.
//! 입력·기준: `samples/search_word_split_by_control/`(한/글 2022 에서 「가나나다」의 가운데에 개체를
//! 하나씩 넣어 저장)와 `samples/replace_keeps_inline_objects/*_before.hwpx`. 기대값은 같은 파일을
//! 한/글 2022 의 [모두 바꾸기]로 바꿔 저장한 결과다. 화면 시각 일치율은 측정하지 않는다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::paragraph::Paragraph;
use rhwp::native_host::search::NativeSearchRequest;
use rhwp::native_host::NativeDocumentSession;

fn sample(name: &str) -> Vec<u8> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("samples")
        .join(name);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn load(name: &str) -> DocumentCore {
    DocumentCore::from_bytes(&sample(name)).expect("한/글 저장본 파싱")
}

/// 본문 문단과 표 칸 문단의 글.
fn texts(core: &DocumentCore) -> Vec<String> {
    let mut found = Vec::new();
    for para in &core.document().sections[0].paragraphs {
        found.push(para.text.clone());
        for control in &para.controls {
            if let Control::Table(table) = control {
                let cells = table.cells.iter().flat_map(|cell| &cell.paragraphs);
                found.extend(cells.map(|para| para.text.clone()));
            }
        }
    }
    found.retain(|text| !text.is_empty());
    found
}

fn hit_count(json: &str) -> usize {
    let hits: serde_json::Value = serde_json::from_str(json).expect("JSON");
    hits.as_array().expect("매치 배열").len()
}

/// 그림(글자처럼·어울림·자리 차지·글 뒤로)·각주와 책갈피·감추기·새 번호가 하나씩 낀 낱말.
/// 아무것도 끼지 않은 줄만 찾아야 한다. 뒤의 숫자는 그런 줄의 차례다.
const SPLIT: [(&str, &[usize]); 2] = [
    ("search_word_split_by_control/objects.hwpx", &[0, 5]),
    ("search_word_split_by_control/marks.hwpx", &[0]),
];

/// `lines` 의 차례에 있는 줄만 바꾼 결과.
fn replaced(name: &str, lines: &[usize]) -> Vec<String> {
    let mut expected = texts(&load(name));
    for &line in lines {
        assert_eq!(expected[line], "가나나다", "{name}: 전제");
        expected[line] = "가새글자다".into();
    }
    expected
}

#[test]
fn every_search_path_skips_a_word_split_by_a_control() {
    for (name, whole) in SPLIT {
        let core = load(name);
        assert!(
            texts(&core)
                .iter()
                .filter(|text| *text == "가나나다")
                .count()
                >= whole.len() + 3,
            "{name}: 전제 — 글만 보면 여러 줄이 같다"
        );
        for case_sensitive in [true, false] {
            let all = core
                .search_all_text_native("나나", case_sensitive, true)
                .unwrap();
            assert_eq!(hit_count(&all), whole.len(), "{name}: 모두 찾기 {all}");
            let next = core
                .search_text_native("나나", 0, 0, 0, true, case_sensitive, true)
                .unwrap();
            let total = format!(r#""totalMatchCount":{}"#, whole.len());
            assert!(next.contains(&total), "{name}: {next}");
            assert_eq!(
                core.grep("나나", case_sensitive, None).len(),
                whole.len(),
                "{name}"
            );
        }
        let request = NativeSearchRequest {
            query: "나나".into(),
            case_sensitive: true,
            include_stories: false,
            max_matches: 100,
            range: None,
        };
        let session = NativeDocumentSession::open_bytes(&sample(name), None).unwrap();
        let native = session.search_text(&request).unwrap();
        assert_eq!(native.matches.len(), whole.len(), "{name}: Native 찾기");
    }
}

#[test]
fn replacement_changes_only_whole_words() {
    for (name, whole) in SPLIT {
        let mut core = load(name);
        let json = core.replace_all_native("나나", "새글자", true).unwrap();
        assert_eq!(json, format!(r#"{{"ok":true,"count":{}}}"#, whole.len()));
        assert_eq!(texts(&core), replaced(name, whole), "{name}: 모두 바꾸기");

        let mut core = load(name);
        core.replace_one_native("나나", "새글자", true).unwrap();
        assert_eq!(
            texts(&core),
            replaced(name, &whole[..1]),
            "{name}: 하나 바꾸기"
        );

        let mut core = load(name);
        let last = whole.len() - 1;
        core.replace_nth_native("나나", "새글자", true, last)
            .unwrap();
        assert_eq!(
            texts(&core),
            replaced(name, &whole[last..]),
            "{name}: 마지막 낱말"
        );
        let mut core = load(name);
        let json = core
            .replace_nth_native("나나", "새글자", true, last + 1)
            .unwrap();
        assert_eq!(
            json, r#"{"ok":true,"count":0}"#,
            "{name}: 그다음 낱말은 없다"
        );
    }
}

/// `가나|나나다`: 가운데 컨트롤을 가로지르는 「나나」를 버려도 그와 겹친 뒤쪽 「나나」는 찾는다.
#[test]
fn a_split_match_does_not_hide_the_next_one() {
    let (name, whole) = SPLIT[0];
    let mut core = load(name);
    let lines: Vec<usize> = core.document().sections[0]
        .paragraphs
        .iter()
        .enumerate()
        .filter(|(_, para)| para.text == "가나나다")
        .map(|(index, _)| index)
        .collect();
    let split = lines[1];
    assert!(!whole.contains(&1), "전제: 두 번째 줄에는 그림이 끼어 있다");
    core.insert_text_native(0, split, 3, "나").unwrap();
    assert_eq!(
        core.document().sections[0].paragraphs[split].text,
        "가나나나다"
    );

    for case_sensitive in [true, false] {
        let found = core
            .search_text_native("나나", 0, split, 0, true, case_sensitive, true)
            .unwrap();
        let here = format!(r#""para":{split},"charOffset":2,"length":2"#);
        assert!(found.contains(&here), "{found}");
    }
    // 찾을 개수를 줄여도 버린 자리는 세지 않는다. 첫 줄 하나와 이 줄 하나다.
    let session = NativeDocumentSession::from_core(core);
    let found = session
        .search_text(&NativeSearchRequest {
            query: "나나".into(),
            case_sensitive: true,
            include_stories: false,
            max_matches: 2,
            range: None,
        })
        .unwrap();
    let starts: Vec<(usize, u32)> = found
        .matches
        .iter()
        .map(|hit| &hit.selection.anchor)
        .map(|at| (at.paragraph as usize, at.scalar_offset))
        .collect();
    assert_eq!(starts, vec![(lines[0], 1), (split, 2)]);
}

/// 탭은 글자 하나가 여덟 자리를 차지할 뿐 낱말을 끊는 컨트롤이 아니다.
#[test]
fn a_tab_does_not_split_a_word() {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, "나\t나").unwrap();
    for case_sensitive in [true, false] {
        let found = core
            .search_all_text_native("나\t나", case_sensitive, true)
            .unwrap();
        assert_eq!(hit_count(&found), 1, "{found}");
    }
}

/// HWP3 문서는 개체 자리를 글 안의 표식(`U+FFFC`)으로 남긴다. 그 표식까지 적은 검색어는
/// 표식 뒤에 다른 컨트롤이 이어져 있어도 찾는다.
#[test]
fn a_query_with_the_object_marker_still_matches() {
    let core = load("hwp3-sample.hwp");
    let title = &core.document().sections[0].paragraphs[0].text;
    assert!(title.starts_with("\u{FFFC}Creating "), "전제: {title}");
    for case_sensitive in [true, false] {
        let found = core
            .search_all_text_native("\u{FFFC}Creating", case_sensitive, true)
            .unwrap();
        assert_eq!(hit_count(&found), 1, "{found}");
    }
}

/// 수식·각주·웹 링크·누름틀의 앞뒤 경계. 한/글이 바꾼 줄 수를 그대로 기대한다.
#[test]
fn replace_all_counts_match_hancom() {
    for (name, query, count) in [
        ("objects_before", "나나", 24),
        ("objects_before", "가나", 6),
        ("objects_before", "나다", 10),
        ("fields_before", "나나", 17),
        ("fields_before", "가나", 4),
        ("fields_before", "나다", 5),
    ] {
        let mut core = load(&format!("replace_keeps_inline_objects/{name}.hwpx"));
        let json = core.replace_all_native(query, "새", true).unwrap();
        assert_eq!(
            json,
            format!(r#"{{"ok":true,"count":{count}}}"#),
            "{name} {query}"
        );
    }
}

/// 머리말 글도 본문과 같은 규칙으로 찾는다.
#[test]
fn header_search_skips_a_word_split_by_a_control() {
    let (name, whole) = SPLIT[0];
    let core = load(name);
    let paragraphs: Vec<Paragraph> = core.document().sections[0]
        .paragraphs
        .iter()
        .filter(|para| para.text == "가나나다")
        .cloned()
        .collect();
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.create_header_footer_native(0, true, 0).unwrap();
    let mut document = core.document().clone();
    let header = document.sections[0]
        .paragraphs
        .iter_mut()
        .flat_map(|para| &mut para.controls)
        .find_map(|control| match control {
            Control::Header(header) => Some(header),
            _ => None,
        })
        .expect("머리말");
    header.paragraphs = paragraphs;
    core.set_document(document);
    let found = core.search_note_header_text_native("나나", true);
    assert_eq!(hit_count(&found), whole.len(), "{found}");
}
