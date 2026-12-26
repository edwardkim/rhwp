//! 관계형 — 변경 추적이 꺼진 HWP는 과거 이력이 남은 ViewText 대신 현행 BodyText를 연다.
//! 주석 갱신: 2026-12-26T11:10:43+09:00. 직전 변경 2026-12-26T11:00:46+09:00, 3ff511db2a22bf4452471685eaf39b8606a0fd05.
//! 원 기여의 측정일 2026-12-26, `scripts/visual_sweep.py --silhouette-only`의 색상 경계 보정 전 2px 실루엣 일치율, 96 DPI.
//! 시험 입력의 1~4쪽: Native 99.41/99.37/99.45/99.40%, fresh WASM 99.11/99.23/99.24/99.10%.
//! 전체 4쪽(기준 PDF와 같음) 최저 Native 99.37% / fresh WASM 99.10%.
//! 근거: `mydocs/pr/assets/untracked-viewtext-history/README.md`.
//! 저장 이력 보완은 표시 본문과 별개인 CFB 스트림 및 손실 보고 계약을 검사한다.
//! 공개 서식과 직접 인쇄한 근거는 `mydocs/pr/assets/pr10863/README.md`에 기록한다.
//!
//! 입력: `samples/docs1270/17560425.hwp`(법정 서식)의 ViewText만 바꾼 합성 문서. 한컴이 저장한
//! 원본은 재배포할 수 없어, 그 문서의 저장 상태(속성 bit 14 꺼짐, TRACK_CHANGE 없음, ViewText에만
//! 변경 추적 범위)를 옮겼다. 실물의 출처와 수정 전후 수치는 위 근거 문서에 있다.
//! 기준: 한컴 2024 Print PDF `pdf/docs1270/17560425-hwp-2024.pdf`의 개정일 `2023. 12. 26.`.
//! 미등록 글자 모양 참조로 BodyText를 고르는 경로는 `docs1270_viewtext_shape_refs.rs`,
//! 변경 추적 문서의 ViewText 표시는 `issue_5169_prefer_viewtext.rs`가 보호한다.
#![cfg(not(target_arch = "wasm32"))]

use std::io::{Cursor, Read, Seek, SeekFrom, Write};

use flate2::{read::DeflateDecoder, write::DeflateEncoder, Compression};
use rhwp::DocumentCore;

/// 현행 BodyText가 유효한 공개 법정 서식. 저장된 ViewText는 아래에서 합성한 이력으로 바꾼다.
const SAMPLE: &str = "samples/docs1270/17560425.hwp";
const PARA_HEADER: u32 = 0x10 + 50;
const PARA_RANGE_TAG: u32 = 0x10 + 54;
const TRACK_CHANGE: u32 = 0x10 + 80;
/// 삽입, 삭제, 글자 모양, 문단 모양 이력.
const TRACKING_KINDS: [u32; 4] = [0x10, 0x11, 0x12, 0x13];
const HIGHLIGHT: u32 = 2;

type Cfb = cfb::CompoundFile<Cursor<Vec<u8>>>;

fn source() -> Cfb {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SAMPLE);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {SAMPLE}: {e}"));
    cfb::CompoundFile::open(Cursor::new(bytes)).expect("CFB")
}

fn read_stream(file: &mut Cfb, path: &str) -> Vec<u8> {
    let mut data = Vec::new();
    DeflateDecoder::new(file.open_stream(path).expect("stream"))
        .read_to_end(&mut data)
        .expect("inflate");
    data
}

fn write_stream(file: &mut Cfb, path: &str, data: &[u8]) {
    let mut encoder = DeflateEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(data).unwrap();
    file.create_stream(path)
        .unwrap()
        .write_all(&encoder.finish().unwrap())
        .unwrap();
}

/// 첫 문단에 범위 표식 하나를 더한다. 표식 수는 문단 머리의 14바이트 위치에도 적는다.
fn with_range(section: &[u8], kind: u32, id: u32) -> Vec<u8> {
    let word = |at: usize| u32::from_le_bytes(section[at..at + 4].try_into().unwrap());
    assert_eq!(
        word(0) & 0x3ff,
        PARA_HEADER,
        "section starts with a paragraph"
    );
    let header_end = 4 + (word(0) >> 20) as usize;
    // 문단에 바로 딸린 레코드 다음, 곧 첫 컨트롤이나 다음 문단 앞에 넣는다.
    let mut at = header_end;
    while at < section.len() && (word(at) & 0x3ff) < PARA_RANGE_TAG {
        if word(at) & 0x3ff == PARA_HEADER {
            break;
        }
        at += 4 + (word(at) >> 20) as usize;
    }
    let mut out = section[..at].to_vec();
    out[4 + 14] += 1;
    out.extend((PARA_RANGE_TAG | 1 << 10 | 12 << 20).to_le_bytes());
    for value in [0, 1, kind << 24 | id] {
        out.extend(value.to_le_bytes());
    }
    out.extend_from_slice(&section[at..]);
    out
}

/// 본문을 구별할 수 있게 같은 길이의 개정일만 옛 값으로 바꾼 이력.
fn old_revision(section: &[u8]) -> Vec<u8> {
    let utf16 = |text: &str| {
        text.encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect::<Vec<u8>>()
    };
    let (new, old) = (utf16("2023. 12. 26."), utf16("2022. 11. 25."));
    let at = section
        .windows(new.len())
        .position(|window| window == new)
        .expect("current revision date");
    let mut out = section.to_vec();
    out[at..at + new.len()].copy_from_slice(&old);
    out
}

struct Input {
    /// ViewText에 더할 범위 표식의 종류.
    view_range: Option<u32>,
    /// BodyText에 더할 범위 표식의 종류.
    body_range: Option<u32>,
    tracking_flag: bool,
    track_change_record: bool,
}

fn document(input: Input) -> Vec<u8> {
    let mut file = source();
    let body = read_stream(&mut file, "/BodyText/Section0");
    let mut view = old_revision(&body);
    if let Some(kind) = input.view_range {
        view = with_range(&view, kind, 416);
    }
    write_stream(&mut file, "/ViewText/Section0", &view);
    if let Some(kind) = input.body_range {
        write_stream(&mut file, "/BodyText/Section0", &with_range(&body, kind, 1));
    }
    if input.track_change_record {
        let mut info = read_stream(&mut file, "/DocInfo");
        info.extend((TRACK_CHANGE | 1 << 10 | 26 << 20).to_le_bytes());
        info.extend(0x10u32.to_le_bytes());
        info.extend([0; 22]);
        write_stream(&mut file, "/DocInfo", &info);
    }
    if input.tracking_flag {
        // HWP 5.0 FileHeader 속성(36바이트 위치)의 bit 14.
        let mut header = file.open_stream("/FileHeader").unwrap();
        let mut byte = [0];
        header.seek(SeekFrom::Start(37)).unwrap();
        header.read_exact(&mut byte).unwrap();
        header.seek(SeekFrom::Start(37)).unwrap();
        header.write_all(&[byte[0] | 0x40]).unwrap();
    }
    file.into_inner().into_inner()
}

fn text(doc: &DocumentCore) -> String {
    let bytes = doc.export_hwpx_native().unwrap();
    let mut xml = String::new();
    zip::ZipArchive::new(Cursor::new(bytes))
        .unwrap()
        .by_name("Contents/section0.xml")
        .unwrap()
        .read_to_string(&mut xml)
        .unwrap();
    roxmltree::Document::parse(&xml)
        .unwrap()
        .descendants()
        .filter(|node| node.has_tag_name("t"))
        .filter_map(|node| node.text())
        .collect()
}

/// 열린 본문이 현행(BodyText)이면 true, 과거(ViewText)이면 false.
fn shows_current(doc: &DocumentCore) -> bool {
    let text = text(doc);
    let (current, old) = (
        text.contains("2023. 12. 26."),
        text.contains("2022. 11. 25."),
    );
    assert_ne!(current, old, "exactly one revision is visible");
    current
}

fn open(input: Input) -> DocumentCore {
    DocumentCore::from_bytes(&document(input)).expect("open")
}

const LEFTOVER: Input = Input {
    view_range: Some(0x10),
    body_range: None,
    tracking_flag: false,
    track_change_record: false,
};

#[test]
fn untracked_document_ignores_leftover_review_history() {
    for kind in TRACKING_KINDS {
        let doc = open(Input {
            view_range: Some(kind),
            ..LEFTOVER
        });
        assert!(shows_current(&doc), "range kind {kind:#x}");
    }
    // 본문의 형광펜 표시는 변경 이력이 아니므로 본문 선택을 막지 않는다.
    assert!(shows_current(&open(Input {
        body_range: Some(HIGHLIGHT),
        ..LEFTOVER
    })));
}

#[test]
fn current_text_survives_edit_and_repeated_save() {
    for hwp in [true, false] {
        let mut doc = open(LEFTOVER);
        let before = text(&doc);
        assert!(before.contains("2023. 12. 26."), "opens the current text");
        doc.insert_text_native(0, 0, 0, "확인").unwrap();
        for _ in 0..2 {
            let bytes = if hwp {
                doc.export_hwp_native().unwrap()
            } else {
                doc.export_hwpx_native().unwrap()
            };
            doc = DocumentCore::from_bytes(&bytes).unwrap();
            assert_eq!(text(&doc), format!("확인{before}"));
        }
    }
}

#[test]
fn viewtext_is_kept_where_its_history_can_be_resolved_or_does_not_exist() {
    // 변경 추적 문서이면 표시 투영을 그대로 쓴다.
    assert!(!shows_current(&open(Input {
        tracking_flag: true,
        ..LEFTOVER
    })));
    // 속성 비트가 없어도 DocInfo에 변경 기록이 있으면 그 기록을 따른다.
    assert!(!shows_current(&open(Input {
        track_change_record: true,
        ..LEFTOVER
    })));
    // 변경 이력이 없는 유효한 ViewText의 기존 우선순위는 바꾸지 않는다.
    for view_range in [None, Some(HIGHLIGHT)] {
        assert!(!shows_current(&open(Input {
            view_range,
            ..LEFTOVER
        })));
    }
    // BodyText에도 해석할 수 없는 이력이 있으면 대신할 본문이 아니다.
    assert!(!shows_current(&open(Input {
        body_range: Some(0x11),
        ..LEFTOVER
    })));
}

fn assert_history_loss(saved: &rhwp::serializer::SerializedDocument, expected: &[&str]) {
    use rhwp::serializer::{ContentLossCode, ContentLossSubject};

    let paths: Vec<_> = saved
        .content_loss()
        .losses()
        .iter()
        .filter(|loss| loss.subject == ContentLossSubject::ReviewHistory)
        .map(|loss| {
            assert_eq!(loss.code, ContentLossCode::MetadataReduced);
            loss.path.as_str()
        })
        .collect();
    assert_eq!(paths, expected);
}

#[test]
fn current_body_reports_discarded_history_only_until_reopened() {
    let input = include_bytes!("../../samples/pr10863/untracked-viewtext-form.hwp");
    const VIEW: &str = "/ViewText/Section0";
    assert!(cfb::CompoundFile::open(Cursor::new(input))
        .unwrap()
        .is_stream(VIEW));
    for edit in [false, true] {
        let mut doc = DocumentCore::from_bytes(input).unwrap();
        assert!(shows_current(&doc));
        let mut expected = text(&doc);
        if edit {
            doc.insert_text_native(0, 0, 0, "확인").unwrap();
            expected.insert_str(0, "확인");
        }
        let first = doc.export_hwp_with_adapter_snapshot_with_report().unwrap();
        assert_history_loss(&first, &[VIEW]);
        assert!(!cfb::CompoundFile::open(Cursor::new(first.bytes()))
            .unwrap()
            .exists(VIEW));
        let reopened = DocumentCore::from_bytes(first.bytes()).unwrap();
        assert_eq!(text(&reopened), expected);
        let second = reopened
            .export_hwp_with_adapter_snapshot_with_report()
            .unwrap();
        assert_history_loss(&second, &[]);
        assert_eq!(
            text(&DocumentCore::from_bytes(second.bytes()).unwrap()),
            expected
        );
    }
}

// 정상 ViewText와 기록이 없는 이력을 한 문서에 둔다.
fn mixed_history(unresolved: usize) -> Vec<u8> {
    let mut file = cfb::CompoundFile::open(Cursor::new(document(Input {
        view_range: None,
        ..LEFTOVER
    })))
    .unwrap();
    let body = read_stream(&mut file, "/BodyText/Section0");
    let view = read_stream(&mut file, "/ViewText/Section0");
    write_stream(&mut file, "/BodyText/Section1", &body);
    write_stream(&mut file, "/ViewText/Section1", &view);
    write_stream(
        &mut file,
        &format!("/ViewText/Section{unresolved}"),
        &with_range(&view, 0x11, 416),
    );
    let mut info = read_stream(&mut file, "/DocInfo");
    // 첫 DOCUMENT_PROPERTIES 레코드의 첫 필드는 구역 수다.
    assert_eq!(
        u32::from_le_bytes(info[..4].try_into().unwrap()) & 0x3ff,
        0x10
    );
    info[4..6].copy_from_slice(&2u16.to_le_bytes());
    write_stream(&mut file, "/DocInfo", &info);
    file.into_inner().into_inner()
}

#[test]
fn strict_and_lenient_report_only_the_section_with_unresolved_tracking() {
    use rhwp::parser::cfb_reader::CfbReader;

    let mut bytes = mixed_history(1);
    let mut original = cfb::CompoundFile::open(Cursor::new(bytes.clone())).unwrap();
    let view = read_stream(&mut original, "/ViewText/Section0");
    let body = read_stream(&mut original, "/BodyText/Section1");
    for lenient in [false, true] {
        if lenient {
            // 기존 #7674 검사처럼 CFB 바이트 순서 표지만 바꿔 복구 읽기를 강제한다.
            bytes[28..30].fill(0);
        }
        assert_eq!(CfbReader::open(&bytes).is_err(), lenient);
        let doc = DocumentCore::from_bytes(&bytes).unwrap();
        assert_eq!(doc.document().sections.len(), 2);
        let saved = doc.export_hwp_with_adapter_snapshot_with_report().unwrap();
        assert_history_loss(&saved, &["/ViewText/Section1"]);
        let mut result = cfb::CompoundFile::open(Cursor::new(saved.bytes().to_vec())).unwrap();
        assert_eq!(read_stream(&mut result, "/ViewText/Section0"), view);
        assert!(!result.exists("/ViewText/Section1"));
        assert_eq!(read_stream(&mut result, "/BodyText/Section1"), body);
    }
}

#[test]
fn history_loss_paths_follow_original_sections_through_split_and_merge() {
    const BOTH: &[&str] = &["/ViewText/Section0", "/ViewText/Section1"];
    for stale in [0, 1] {
        let bytes = mixed_history(stale);
        // 두 구역을 합치면 어느 순서로 읽었든 두 검토 스트림을 모두 잃는다.
        let mut doc = DocumentCore::from_bytes(&bytes).unwrap();
        doc.merge_section_native(1).unwrap();
        let merged = doc.export_hwp_with_adapter_snapshot_with_report().unwrap();
        assert_history_loss(&merged, BOTH);

        // 정상 이력을 분할해도 원본 경로를 한 번씩만 보고한다.
        let mut doc = DocumentCore::from_bytes(&bytes).unwrap();
        doc.split_section_native(1 - stale, 0, 0).unwrap();
        let split = doc.export_hwp_with_adapter_snapshot_with_report().unwrap();
        assert_history_loss(&split, BOTH);

        // 폐기 대상만 나누면 정상 이력은 출력 번호가 바뀌어도 그대로 남는다.
        let mut doc = DocumentCore::from_bytes(&bytes).unwrap();
        doc.split_section_native(stale, 0, 0).unwrap();
        let split = doc.export_hwp_with_adapter_snapshot_with_report().unwrap();
        assert_history_loss(&split, &[BOTH[stale]]);
        let mut original = cfb::CompoundFile::open(Cursor::new(bytes)).unwrap();
        let mut saved = cfb::CompoundFile::open(Cursor::new(split.bytes().to_vec())).unwrap();
        let path = if stale == 0 {
            "/ViewText/Section2"
        } else {
            BOTH[0]
        };
        assert_eq!(
            read_stream(&mut saved, path),
            read_stream(&mut original, BOTH[1 - stale])
        );
    }
}
