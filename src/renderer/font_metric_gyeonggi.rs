//! 경기도 공개 TTF의 cmap과 hmtx에서 읽은 원본 전진 폭(1000 units/em).
//! https://www.gg.go.kr/uploads/CONTENTS/site/gg/Gyeonggi_font_OTF_TTF_0602.zip
//! 한글은 초·중·종성별로 나머지 두 축의 폭이 모두 같은 경우만 묶었다.
//! 한컴의 반각 공백 처리는 기존 조판 경로에 맡긴다.

use super::{FontMetric, HangulMetric, LatinRange};

// GyeonggiBatangR TTF SHA-256 bb6c078983dc2f4e1db2c3e3c307f3408805fda1347903e1ba20c7e99968c3b3
static BATANG_HANGUL: HangulMetric = HangulMetric {
    cho_groups: 5,
    jung_groups: 8,
    jong_groups: 4,
    cho_map: &[0, 1, 0, 0, 2, 0, 0, 0, 3, 0, 4, 0, 0, 1, 0, 0, 0, 0, 0],
    jung_map: &[
        0, 1, 0, 0, 2, 0, 2, 0, 3, 4, 0, 5, 3, 3, 0, 0, 0, 6, 7, 0, 2,
    ],
    jong_map: &[
        0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 3, 1, 1, 1, 1, 1, 1,
    ],
    widths: &[
        910, 910, 910, 910, 910, 910, 910, 910, 870, 870, 870, 870, 910, 910, 910, 910, 930, 910,
        910, 910, 910, 910, 910, 910, 910, 910, 910, 910, 910, 910, 910, 910, 950, 950, 950, 950,
        950, 950, 950, 950, 950, 950, 950, 950, 910, 910, 910, 910, 950, 950, 950, 950, 950, 950,
        950, 950, 910, 910, 910, 910, 910, 910, 910, 910, 950, 950, 950, 950, 970, 950, 950, 950,
        950, 950, 950, 950, 910, 910, 910, 910, 950, 950, 950, 950, 950, 950, 950, 950, 910, 910,
        910, 910, 910, 910, 910, 910, 950, 950, 950, 950, 950, 950, 950, 950, 950, 950, 950, 950,
        910, 910, 910, 910, 950, 950, 950, 950, 910, 950, 950, 950, 910, 910, 910, 910, 910, 910,
        907, 910, 950, 950, 950, 950, 950, 950, 950, 950, 950, 950, 950, 950, 910, 910, 910, 910,
        950, 950, 950, 950, 950, 950, 950, 950, 910, 910, 910, 950, 910, 910, 910, 910,
    ],
};

static BATANG_RANGES: [LatinRange; 3] = [
    LatinRange {
        start: 0x20,
        end: 0x7e,
        widths: &[
            300, 333, 408, 548, 500, 798, 727, 248, 333, 333, 500, 564, 250, 524, 250, 278, 500,
            500, 500, 500, 500, 500, 500, 500, 500, 500, 296, 296, 564, 527, 564, 468, 921, 695,
            600, 616, 630, 570, 530, 658, 660, 310, 337, 610, 540, 832, 676, 658, 555, 670, 580,
            511, 596, 693, 674, 883, 681, 646, 574, 333, 860, 333, 469, 500, 333, 493, 535, 481,
            520, 496, 361, 533, 543, 283, 287, 524, 283, 786, 533, 527, 529, 530, 392, 422, 320,
            543, 500, 690, 482, 500, 450, 398, 200, 398, 541,
        ],
    },
    LatinRange {
        start: 0xb7,
        end: 0xb7,
        widths: &[300],
    },
    LatinRange {
        start: 0x203b,
        end: 0x203b,
        widths: &[960],
    },
];

// GyeonggiTitleB TTF SHA-256 f490194d9bf161f70076d01c9fb0a24d0019a324102de46c5fef579188ee96e6
static TITLE_HANGUL: HangulMetric = HangulMetric {
    cho_groups: 2,
    jung_groups: 4,
    jong_groups: 2,
    cho_map: &[0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
    jung_map: &[
        0, 0, 0, 0, 1, 0, 1, 0, 1, 0, 0, 2, 1, 1, 2, 0, 2, 1, 1, 2, 3,
    ],
    jong_map: &[
        0, 0, 1, 1, 0, 1, 1, 1, 0, 1, 0, 1, 1, 1, 1, 1, 0, 0, 1, 0, 1, 0, 1, 1, 1, 1, 0, 1,
    ],
    widths: &[
        890, 890, 850, 850, 860, 860, 850, 850, 890, 890, 850, 850, 860, 860, 840, 850,
    ],
};

static TITLE_RANGES: [LatinRange; 3] = [
    LatinRange {
        start: 0x20,
        end: 0x7e,
        widths: &[
            270, 376, 466, 770, 650, 957, 759, 253, 448, 448, 652, 654, 278, 517, 285, 628, 590,
            590, 590, 590, 590, 590, 590, 590, 590, 590, 318, 338, 615, 544, 613, 537, 1043, 689,
            666, 695, 706, 623, 568, 723, 712, 329, 477, 677, 556, 860, 745, 752, 645, 745, 667,
            652, 617, 699, 648, 898, 670, 687, 650, 464, 960, 464, 622, 575, 368, 615, 597, 542,
            597, 581, 490, 595, 587, 373, 327, 574, 327, 845, 586, 601, 595, 595, 416, 553, 441,
            602, 550, 779, 613, 593, 565, 500, 418, 500, 663,
        ],
    },
    LatinRange {
        start: 0xb7,
        end: 0xb7,
        widths: &[400],
    },
    LatinRange {
        start: 0x203b,
        end: 0x203b,
        widths: &[890],
    },
];

pub(super) static METRICS: [FontMetric; 2] = [
    FontMetric {
        name: "경기천년바탕 Regular",
        bold: false,
        italic: false,
        em_size: 1000,
        latin_ranges: &BATANG_RANGES,
        hangul: Some(&BATANG_HANGUL),
    },
    FontMetric {
        name: "경기천년제목 Bold",
        bold: false,
        italic: false,
        em_size: 1000,
        latin_ranges: &TITLE_RANGES,
        hangul: Some(&TITLE_HANGUL),
    },
];

#[cfg(test)]
mod tests {
    use crate::renderer::font_metrics_data::find_metric;
    use sha2::{Digest, Sha256};

    #[test]
    fn gyeonggi_title_keeps_original_hangul_and_half_space_with_display_substitution() {
        use crate::renderer::{layout::compute_char_positions, TextStyle};

        let style = TextStyle {
            font_family: "GyeonggiTitleM".into(),
            metric_font_family: Some("경기천년제목 Bold".into()),
            source_font_is_ttf: true,
            font_size: 32.0,
            ..Default::default()
        };
        let positions = compute_char_positions("개 인", &style);
        assert_eq!(positions.len(), 4);
        for (actual, expected) in positions.iter().zip([0.0, 28.48, 44.48, 71.68]) {
            assert!((actual - expected).abs() < 0.01);
        }
    }

    #[test]
    fn gyeonggi_advances_match_uncompressed_source_hmtx() {
        // 원본 TTF에서 코드 순으로 직접 읽은 u16 LE 폭의 SHA-256.
        for (family, expected) in [
            (
                "경기천년바탕 Regular",
                [
                    206, 97, 40, 90, 39, 33, 92, 235, 7, 12, 136, 89, 251, 129, 87, 242, 122, 197,
                    128, 107, 101, 138, 169, 239, 195, 240, 229, 141, 126, 152, 239, 22,
                ],
            ),
            (
                "경기천년제목 Bold",
                [
                    61, 1, 203, 142, 227, 39, 111, 233, 218, 35, 219, 3, 41, 39, 230, 1, 219, 35,
                    69, 142, 80, 52, 125, 118, 224, 7, 207, 13, 227, 13, 10, 181,
                ],
            ),
        ] {
            let metric = find_metric(family, false, false).unwrap().metric;
            assert_eq!(metric.em_size, 1000);
            let mut hash = Sha256::new();
            for ch in ('가'..='힣').chain(' '..='~').chain(['·', '※']) {
                hash.update(metric.get_width(ch).unwrap().to_le_bytes());
            }
            assert_eq!(<[u8; 32]>::from(hash.finalize()), expected);
        }
    }
}
