//! 관계형 — [#10093] HWPX 표의 선언 행 수(`rowCnt`)가 실제 행보다 크면 실제 행 수로 읽는다.
//! 주석 갱신: 2026-12-10 KST (새 파일)
//!
//! 입력: `samples/issue10093/rowcnt_declared_60000.hwpx` — 공개 샘플
//! `samples/issue1853_caption_precedes_body_split.hwpx` 의 `Contents/section0.xml` 에서 모든
//! `<hp:tbl rowCnt>`(중첩 표 포함 35개)만 `60000` 으로 바꾼 파일이다. `<hp:tr>`·셀은 그대로다.
//! 한/글 2020 자동화는 이 변형을 열지 못하고 거절하므로 기준 PDF 가 없다. 대신 선언값을 뺀 나머지가
//! 원본과 같으므로 원본과 같은 표·쪽이 되어야 한다(기준: 원본의 한/글 2020 Print
//! `pdf/issue1853_caption_precedes_body_split-hwpx-2020.pdf`).
//! 수정 전 devel a1a37d0ad7 은 선언값 60000 을 행 수로 써 `rhwp info` 가 0.06s → 5.75s 걸렸고
//! (release-test) 표를 `60000행` 으로 보고했다. WASM 0.9.2 는 45s 안에 끝나지 않았다.
//!
//! - 관계형: 변형의 모든 표(중첩 포함, 문서 순서)의 행 수 = 원본의 행 수.
//! - 관계형: 변형의 쪽 수 = 원본의 쪽 수.
#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;

use rhwp::document_core::DocumentCore;
use rhwp::model::control::Control;
use rhwp::model::paragraph::Paragraph;

const ORIGINAL: &str = "samples/issue1853_caption_precedes_body_split.hwpx";
const DECLARED: &str = "samples/issue10093/rowcnt_declared_60000.hwpx";

fn open(rel: &str) -> DocumentCore {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(rel);
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("read {rel}: {e}"));
    DocumentCore::from_bytes(&bytes).unwrap_or_else(|e| panic!("open {rel}: {e:?}"))
}

fn collect_row_counts(paragraphs: &[Paragraph], out: &mut Vec<u16>) {
    for paragraph in paragraphs {
        for control in &paragraph.controls {
            if let Control::Table(table) = control {
                out.push(table.row_count);
                for cell in &table.cells {
                    collect_row_counts(&cell.paragraphs, out);
                }
            }
        }
    }
}

fn row_counts(core: &DocumentCore) -> Vec<u16> {
    let mut out = Vec::new();
    for section in &core.document().sections {
        collect_row_counts(&section.paragraphs, &mut out);
    }
    out
}

#[test]
fn declared_row_count_beyond_rows_reads_as_actual_rows() {
    let original = open(ORIGINAL);
    let declared = open(DECLARED);

    let expected = row_counts(&original);
    assert_eq!(expected.len(), 35, "{ORIGINAL}: 표(중첩 포함)는 35개다");
    assert_eq!(
        row_counts(&declared),
        expected,
        "선언 행 수 60000 이 아니라 원본과 같은 실제 행 수여야 한다"
    );
    assert_eq!(
        declared.page_count(),
        original.page_count(),
        "쪽 수는 원본과 같아야 한다"
    );
}
