//! 관계형. 한양 PUA와 첫가끝 표기가 다른 낱말의 원문 범위와 치환 결과를 대조한다.
//! 2026-12-22 03:09 KST. 합성 문단의 문자 주소·내용·서식 검사이며 조판 좌표를 사용하지 않는다.
//! 재현 입력과 Studio 대조는 mydocs/report/task_m100_10629_report.md와 이슈 #10629에 기록한다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::DocumentCore;
use serde_json::Value;

const PUA: &str = "\u{f53a}글";
const JAMO: &str = "\u{1112}\u{119e}\u{11ab}글";

fn document(text: &str) -> DocumentCore {
    let mut doc = DocumentCore::new_empty();
    doc.create_blank_document_native().unwrap();
    doc.insert_text_native(0, 0, 0, text).unwrap();
    doc
}

fn text(doc: &DocumentCore) -> &str {
    &doc.document().sections[0].paragraphs[0].text
}

#[test]
fn mixed_and_uniform_spellings_return_original_ranges() {
    for (left, right, ranges) in [
        (PUA, JAMO, [(0, 2), (5, 4)]),
        (PUA, PUA, [(0, 2), (5, 2)]),
        (JAMO, JAMO, [(0, 4), (7, 4)]),
    ] {
        let input = format!("{left} / {right}");
        for query in [PUA, JAMO] {
            for sensitive in [true, false] {
                let mut doc = document(&input);
                let all: Vec<Value> = serde_json::from_str(
                    &doc.search_all_text_native(query, sensitive, true).unwrap(),
                )
                .unwrap();
                let spans: Vec<_> = all
                    .iter()
                    .map(|h| {
                        (
                            h["charOffset"].as_u64().unwrap() as usize,
                            h["length"].as_u64().unwrap() as usize,
                        )
                    })
                    .collect();
                assert_eq!(spans, ranges, "{input:?} {query:?}");
                let grep: Vec<_> = doc
                    .grep(query, sensitive, None)
                    .iter()
                    .map(|h| (h.char_offset, h.length))
                    .collect();
                assert_eq!(grep, ranges);
                assert_eq!(text(&doc), input);
                let result: Value = serde_json::from_str(
                    &doc.replace_all_native(query, "바꿈", sensitive).unwrap(),
                )
                .unwrap();
                assert_eq!(result["count"], 2);
                assert_eq!(text(&doc), "바꿈 / 바꿈");
            }
        }
    }
}

#[test]
fn single_replacements_and_navigation_keep_unmatched_source_codes() {
    let original = format!("😀{PUA}{JAMO}끝");
    for query in [JAMO, PUA] {
        let mut doc = document(&original);
        for (from, forward, offset, length) in [
            (0, true, 1, 2),
            (1, true, 3, 4),
            (3, false, 1, 2),
            (1, false, 3, 4),
        ] {
            let hit: Value = serde_json::from_str(
                &doc.search_text_native(query, 0, 0, from, forward, false, true)
                    .unwrap(),
            )
            .unwrap();
            assert_eq!(hit["totalMatchCount"], 2);
            assert_eq!(hit["charOffset"], offset);
            assert_eq!(hit["length"], length);
        }
        assert_eq!(text(&doc), original);
        doc.replace_one_native(query, "첫", true).unwrap();
        assert_eq!(text(&doc), format!("😀첫{JAMO}끝"));
        let mut doc = document(&original);
        doc.replace_nth_native(query, "두번째", false, 1).unwrap();
        let expected = format!("😀{PUA}두번째끝");
        assert_eq!(text(&doc), expected);
        for bytes in [
            doc.export_hwp_with_adapter().unwrap(),
            doc.export_hwpx_native().unwrap(),
        ] {
            assert_eq!(text(&DocumentCore::from_bytes(&bytes).unwrap()), expected);
        }
    }
}

#[test]
fn replacing_the_other_spelling_preserves_bold_boundaries() {
    for (first, second) in [(PUA, JAMO), (JAMO, PUA)] {
        let mut doc = document(&format!("{first}{second}끝"));
        let start = first.chars().count();
        let end = start + second.chars().count();
        doc.apply_char_format_native(0, 0, start, end, r#"{"bold":true}"#)
            .unwrap();
        doc.replace_one_native(second, "가", false).unwrap();
        assert_eq!(text(&doc), format!("가{second}끝"));
        let model = doc.document();
        let para = &model.sections[0].paragraphs[0];
        for (i, _) in para.text.chars().enumerate() {
            let shape = para.char_shape_id_at(i).unwrap();
            assert_eq!(
                model.doc_info.char_shapes[shape as usize].bold,
                (1..=second.chars().count()).contains(&i)
            );
        }
    }
}

#[test]
fn partial_expansions_do_not_claim_a_whole_pua_scalar() {
    for sensitive in [true, false] {
        for query in [
            "\u{1112}",
            "\u{119e}",
            "\u{11ab}글",
            "\u{1112}\u{119e}",
            "\u{f537}",
        ] {
            let mut doc = document(PUA);
            assert!(doc.grep(query, sensitive, None).is_empty());
            doc.replace_all_native(query, "X", sensitive).unwrap();
            assert_eq!(text(&doc), PUA);
        }
        // U+E231 has six jamo. Matching only its first three would erase the second group.
        let triple = "\u{1102}\u{117a}\u{11a8}";
        let six = format!("{triple}\u{1102}\u{117c}\u{11a8}");
        let mut doc = document(&format!("\u{e231}{six}"));
        let hits = doc.grep(triple, sensitive, None);
        assert_eq!(hits.len(), 1);
        assert_eq!((hits[0].char_offset, hits[0].length), (1, 3));
        doc.replace_all_native(&six, "X", sensitive).unwrap();
        assert_eq!(text(&doc), "XX");
        let mut doc = document("\u{f53a} \u{119e} \u{f785} \u{1100}");
        doc.replace_all_native("\u{119e}", "A", sensitive).unwrap();
        doc.replace_all_native("\u{f785}", "B", sensitive).unwrap();
        assert_eq!(text(&doc), "\u{f53a} A B B");
    }
}

#[test]
fn old_hangul_matching_preserves_case_rules_and_unrelated_symbols() {
    let controls = "한글 ㅎㆍㄴ글 \u{e000}글 \u{f06c}글 \u{f081c}글";
    let mut doc = document(&format!("{controls} İ{PUA}X i\u{307}{JAMO}Y"));
    let q = format!("i\u{307}{JAMO}");
    assert_eq!(doc.grep(&q, true, None).len(), 1);
    let hits = doc.grep(&q, false, None);
    assert_eq!(hits.iter().map(|h| h.length).collect::<Vec<_>>(), [3, 6]);
    doc.replace_all_native(&q, "Z", false).unwrap();
    assert_eq!(text(&doc), format!("{controls} ZX ZY"));
    for spelling in [PUA, JAMO] {
        assert!(doc.grep(spelling, false, None).is_empty());
    }
}

#[test]
fn native_match_limit_counts_source_ranges_across_pages_of_results() {
    use rhwp::native_host::search::NativeSearchRequest;
    use rhwp::native_host::NativeDocumentSession;
    let session = NativeDocumentSession::from_core(document(&format!("{PUA}{JAMO}")));
    let request = NativeSearchRequest {
        query: JAMO.into(),
        case_sensitive: false,
        include_stories: false,
        max_matches: 1,
        range: None,
    };
    for (skip, start, end, truncated) in [(0, 0, 2, true), (1, 2, 6, false)] {
        let page = session.search_text_page(&request, skip).unwrap();
        assert_eq!(page.truncated, truncated);
        assert_eq!(page.matches.len(), 1);
        let selection = &page.matches[0].selection;
        assert_eq!(selection.anchor.scalar_offset, start);
        assert_eq!(selection.focus.scalar_offset, end);
    }
}
