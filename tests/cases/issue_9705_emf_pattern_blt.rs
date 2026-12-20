//! 고정형: 실제 원본 및 독립 기대값 검증.
//! 주석 갱신: 2026-12-20 21:57 KST (+0900). 이전 변경: 새 파일.
//! 측정일 2026-12-20, 96 DPI Visual Sweep raw 실루엣: 9705, Native 1쪽 최저 100.00%, fresh WASM 1쪽 최저 100.00%.
//! Native 쪽별 점수: 100.00%.
//! WASM 쪽별 점수: 100.00%.
//! Native 근거: mydocs/pr/assets/issues-oldest-batch11-20261220/9705/native/silhouette.tsv.
//! WASM 근거: mydocs/pr/assets/issues-oldest-batch11-20261220/9705/wasm/silhouette.tsv.
//!
//! #9705: source-independent BitBlt records paint the selected brush.
use rhwp::emf::{convert_to_svg, parse_emf, Record};

const EMF: &[u8] = include_bytes!("../../samples/issue9705/fake_table.emf");

#[test]
fn saved_pattern_transfers_restore_backgrounds_and_borders() {
    let records = parse_emf(EMF).unwrap();
    let blts: Vec<_> = records
        .iter()
        .filter_map(|r| match r {
            Record::PatternBlt(blt) => Some((blt.x, blt.y, blt.width, blt.height)),
            _ => None,
        })
        .collect();
    assert_eq!(
        blts,
        [
            (10, 10, 440, 36),
            (10, 46, 110, 72),
            (7, 7, 446, 3),
            (7, 118, 446, 3),
            (7, 10, 3, 108),
            (450, 10, 3, 108)
        ]
    );
    let svg = convert_to_svg(EMF, (0.0, 0.0, 480.0, 150.0)).unwrap();
    let svg = svg.to_ascii_lowercase();
    assert!(svg.contains(
        "<rect x=\"10\" y=\"10\" width=\"440\" height=\"36\" fill=\"rgb(200,225,245)\"/>"
    ));
    assert!(svg.contains(
        "<rect x=\"10\" y=\"46\" width=\"110\" height=\"72\" fill=\"rgb(235,235,235)\"/>"
    ));
    assert_eq!(svg.matches("fill=\"rgb(0,0,0)\"/>").count(), 4);
}

#[test]
fn source_bitmap_and_destination_dependent_rops_are_not_pattern_fills() {
    for (offset, value) in [(168 + 88, 4u32), (168 + 40, 0x00550009)] {
        let mut modified = EMF.to_vec();
        modified[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        let records = parse_emf(&modified).unwrap();
        assert_eq!(
            records
                .iter()
                .filter(|r| matches!(r, Record::PatternBlt(_)))
                .count(),
            5
        );
    }
}
