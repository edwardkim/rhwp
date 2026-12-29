//! 관계형·고정형 회귀. HWP 바깥 CFB의 할당표 순서와 숨은 설명의 원본 LIST_HEADER를 검사한다.
//! 주석 갱신 2026-12-30 03:51 KST.
//! 550번 목록 머리 16바이트 및 4~6쪽 제목을 확인한다. 합성 추가 스트림은 CFB 크기 경계용이다.
//! 2026-12-30 한글 2020 Hancom PDF 인쇄본과 96dpi Visual Sweep raw 실루엣(2px 이웃).
//! 입력별 전체 쪽을 순서대로 기록했다. 수치는 Native / fresh WASM이며 단위는 %다.
//! public-report 1~6쪽 각 쪽 100.00 / 100.00 (최저 100.00 / 100.00).
//! 근거 mydocs/pr/assets/oldest_20261230/10889/<입력명>/{native,wasm}/silhouette.tsv.
//! 분석 mydocs/tech/investigations/oldest_20261230/10889.md.
#![cfg(not(target_arch = "wasm32"))]

use std::io::{Cursor, Read};

use cfb::CompoundFile;
use flate2::read::DeflateDecoder;
use rhwp::parser::{record::Record, tags};
use rhwp::renderer::render_tree::{RenderNode, RenderNodeType};
use rhwp::wasm_api::HwpDocument;
use rhwp::DocumentCore;

fn word(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap())
}

fn strict_hwp(bytes: &[u8]) -> CompoundFile<Cursor<&[u8]>> {
    let cfb = CompoundFile::open_strict(Cursor::new(bytes)).unwrap();
    let (fats, directory, mini, mini_count) = (
        word(bytes, 44),
        word(bytes, 48),
        word(bytes, 60),
        word(bytes, 64),
    );
    assert_eq!(word(bytes, 76), 0, "바깥 HWP의 첫 섹터는 FAT");
    assert!(fats > 0 && mini_count > 0);
    assert_eq!(mini, fats);
    assert_eq!(directory, mini + mini_count);
    cfb
}

fn hidden_comment_list(cfb: &mut CompoundFile<Cursor<&[u8]>>) -> Vec<u8> {
    let mut body = Vec::new();
    DeflateDecoder::new(cfb.open_stream("/BodyText/Section0").unwrap())
        .read_to_end(&mut body)
        .unwrap();
    let records = Record::read_all(&body).unwrap();
    let mut comments = records.windows(3).filter(|r| {
        r[0].tag_id == tags::HWPTAG_CTRL_HEADER
            && r[0]
                .data
                .starts_with(&tags::CTRL_HIDDEN_COMMENT.to_le_bytes())
    });
    let rec = comments.next().expect("tcmt와 뒤따르는 목록·문단");
    assert!(comments.next().is_none());
    assert_eq!(rec[1].tag_id, tags::HWPTAG_LIST_HEADER);
    assert_eq!(rec[1].level, rec[0].level + 1);
    assert_eq!(rec[2].tag_id, tags::HWPTAG_PARA_HEADER);
    assert_eq!(rec[2].level, rec[1].level);
    rec[1].data.clone()
}

fn heading_count(node: &RenderNode, heading: &str) -> usize {
    usize::from(
        matches!(&node.node_type, RenderNodeType::TextRun(run) if run.text.trim() == heading),
    ) + node
        .children
        .iter()
        .map(|n| heading_count(n, heading))
        .sum::<usize>()
}

#[test]
fn issue_10889_resave_and_cover_edit_preserve_comment_and_body_pages() {
    let source = std::fs::read("samples/issue10889/public-report.hwp").unwrap();
    let expected =
        hidden_comment_list(&mut CompoundFile::open(Cursor::new(source.as_slice())).unwrap());
    assert_eq!(expected.len(), 16);
    for prefix in ["", "확인"] {
        let mut doc = HwpDocument::from_bytes(&source).unwrap();
        if !prefix.is_empty() {
            doc.insert_text_native(0, 0, 0, prefix).unwrap();
        }
        let saved = doc.export_hwp_with_report().unwrap().take_bytes().unwrap();
        assert_eq!(hidden_comment_list(&mut strict_hwp(&saved)), expected);
        let reopened = HwpDocument::from_bytes(&saved).unwrap();
        let paragraphs = &reopened.document().sections[0].paragraphs;
        assert_eq!(paragraphs[0].text, format!("{prefix}리포트의 제목"));
        assert_eq!(
            paragraphs.len(),
            doc.document().sections[0].paragraphs.len()
        );
        assert_eq!(reopened.page_count(), 6);
        for (page, heading) in [(3, "서론"), (4, "본론"), (5, "결론")] {
            let tree = reopened.build_page_render_tree(page).unwrap();
            assert_eq!(heading_count(&tree.root, heading), 1, "{heading}");
        }
    }
}

#[test]
fn issue_10889_outer_hwp_reads_small_and_difat_streams_strictly() {
    let mut core = DocumentCore::new_empty();
    core.create_blank_document_native().unwrap();
    core.insert_text_native(0, 0, 0, "미니 스트림").unwrap();
    let mut doc = core.document().clone();
    // CFB v3 헤더는 FAT 109개를 직접 가리킨다. FAT 한 개가 512바이트 섹터 128개를 맡는다.
    for (size, difat) in [(11, false), (109 * 128 * 512 + 1, true)] {
        let mut payload = vec![0x35; size];
        payload[size - 1] = 0x5a;
        doc.extra_streams.push(("/Probe".into(), payload));
        let saved = rhwp::serializer::serialize_document(&doc).unwrap();
        let (_, expected) = doc.extra_streams.pop().unwrap();
        assert_eq!(word(&saved, 44) > 109, difat);
        assert_eq!(word(&saved, 72) > 0, difat);
        let mut cfb = strict_hwp(&saved);
        let mut actual = Vec::new();
        cfb.open_stream("/Probe")
            .unwrap()
            .read_to_end(&mut actual)
            .unwrap();
        assert!(actual == expected, "합성 스트림 {size}바이트 보존");
        let reopened = DocumentCore::from_bytes(&saved).unwrap();
        assert_eq!(
            reopened.document().sections[0].paragraphs[0].text,
            "미니 스트림"
        );
    }
}

#[test]
fn issue_10889_comment_metadata_alone_invalidates_the_sealed_section() {
    use rhwp::model::control::Control;

    let source = std::fs::read("samples/issue10889/public-report.hwp").unwrap();
    for offset in [4, 8] {
        let mut doc = rhwp::parser::parse_document(&source).unwrap();
        let section = &mut doc.sections[0];
        assert!(section.raw_provenance_permits_reuse());
        let comment = section
            .paragraphs
            .iter_mut()
            .flat_map(|p| &mut p.controls)
            .filter_map(|c| match c {
                Control::Table(t) => Some(t),
                _ => None,
            })
            .flat_map(|t| &mut t.cells)
            .flat_map(|c| &mut c.paragraphs)
            .flat_map(|p| &mut p.controls)
            .find_map(|c| match c {
                Control::HiddenComment(comment) => Some(comment),
                _ => None,
            })
            .expect("제보 파일 표 안의 tcmt");
        let public = serde_json::to_value(&*comment).unwrap();
        if offset == 4 {
            comment.list_attr ^= 1;
        } else {
            comment.list_header_extension.as_mut().unwrap()[0] ^= 1;
        }
        assert_eq!(serde_json::to_value(&*comment).unwrap(), public);
        assert!(!section.raw_provenance_permits_reuse(), "offset {offset}");
        let mut expected =
            hidden_comment_list(&mut CompoundFile::open(Cursor::new(source.as_slice())).unwrap());
        expected[offset] ^= 1;
        let saved = rhwp::serializer::serialize_document(&doc).unwrap();
        assert_eq!(hidden_comment_list(&mut strict_hwp(&saved)), expected);
    }
}
