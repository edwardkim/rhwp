//! 고정형·관계형: 실제 원본 및 독립 기대값 검증.
//! 주석 갱신: 2026-12-20 21:57 KST (+0900). 이전 변경: 새 파일.
//! 측정일 2026-12-20, 96 DPI Visual Sweep raw 실루엣: 9656, Native 1쪽 최저 100.00%, fresh WASM 1쪽 최저 100.00%.
//! Native 쪽별 점수: 100.00%.
//! WASM 쪽별 점수: 100.00%.
//! Native 근거: mydocs/pr/assets/issues-oldest-batch11-20261220/9656/native/silhouette.tsv.
//! WASM 근거: mydocs/pr/assets/issues-oldest-batch11-20261220/9656/wasm/silhouette.tsv.
//!
//! #9656: checkbox state is a paragraph property, not a change to the bullet definition.
use rhwp::{model::style::PARA_ATTR2_CHECKED_BULLET, DocumentCore};

fn check(doc: &DocumentCore) {
    let section = &doc.document().sections[0];
    let shapes = &doc.document().doc_info.para_shapes;
    assert_ne!(
        shapes[section.paragraphs[0].para_shape_id as usize].attr2 & PARA_ATTR2_CHECKED_BULLET,
        0
    );
    assert_eq!(
        shapes[section.paragraphs[1].para_shape_id as usize].attr2 & PARA_ATTR2_CHECKED_BULLET,
        0
    );
    assert_eq!(doc.document().doc_info.bullets[0].check_bullet_char, '☑');
    assert_eq!(
        doc.extract_page_text_native(0).unwrap().trim(),
        "☑CHECKED_ITEM\n☐UNCHECKED_ITEM"
    );
}

#[test]
fn checked_and_unchecked_bullets_keep_their_state_across_repeated_saves() {
    let original = DocumentCore::from_bytes(include_bytes!(
        "../../samples/issue9656/checked-bullet-repro.hwpx"
    ))
    .unwrap();
    check(&original);
    for hwp in [true, false] {
        let mut bytes = if hwp {
            original.export_hwp_native()
        } else {
            original.export_hwpx_native()
        }
        .unwrap();
        for _ in 0..2 {
            let doc = DocumentCore::from_bytes(&bytes).unwrap();
            check(&doc);
            if hwp {
                let raw = doc.document().doc_info.bullets[0]
                    .raw_data
                    .as_ref()
                    .unwrap();
                assert_eq!(raw.len(), 25);
                assert_eq!(&raw[23..25], &[0x11, 0x26]);
            }
            bytes = if hwp {
                doc.export_hwp_native()
            } else {
                doc.export_hwpx_native()
            }
            .unwrap();
        }
    }
}
