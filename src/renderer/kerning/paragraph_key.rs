//! 조회 시에는 입력을 빌리고, 캐시에 보관할 때만 문단을 복사한다.
use super::{ExactFontSlot, KerningParagraphScalarStyle};
use std::borrow::Cow;
use std::hash::{Hash, Hasher};

pub(super) struct KerningParagraphCacheKey<'a> {
    text: Cow<'a, str>,
    positions: Cow<'a, [f64]>,
    styles: Cow<'a, [KerningParagraphScalarStyle]>,
    boundaries: Cow<'a, [bool]>,
}

impl<'a> KerningParagraphCacheKey<'a> {
    pub(super) fn borrowed(
        text: &'a str,
        positions: &'a [f64],
        styles: &'a [KerningParagraphScalarStyle],
        boundaries: &'a [bool],
    ) -> Self {
        Self {
            text: Cow::Borrowed(text),
            positions: Cow::Borrowed(positions),
            styles: Cow::Borrowed(styles),
            boundaries: Cow::Borrowed(boundaries),
        }
    }

    pub(super) fn into_owned(self) -> KerningParagraphCacheKey<'static> {
        KerningParagraphCacheKey {
            text: Cow::Owned(self.text.into_owned()),
            positions: Cow::Owned(self.positions.into_owned()),
            styles: Cow::Owned(self.styles.into_owned()),
            boundaries: Cow::Owned(self.boundaries.into_owned()),
        }
    }

    // 부호가 다른 0과 NaN의 비트까지 구분하는 기존 키 계약을 보존한다.
    fn position_bits(&self) -> impl Iterator<Item = u64> + '_ {
        self.positions.iter().map(|p| p.to_bits())
    }

    fn style_bits(&self) -> impl Iterator<Item = (ExactFontSlot, bool, u64, u64)> + '_ {
        self.styles.iter().map(|s| {
            (
                s.slot,
                s.requested,
                s.effective_font_size_px.to_bits(),
                s.width_ratio.to_bits(),
            )
        })
    }
}

impl PartialEq for KerningParagraphCacheKey<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.text == other.text
            && self.boundaries == other.boundaries
            && self.position_bits().eq(other.position_bits())
            && self.style_bits().eq(other.style_bits())
    }
}

impl Eq for KerningParagraphCacheKey<'_> {}

impl Hash for KerningParagraphCacheKey<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.text.hash(state);
        self.boundaries.hash(state);
        self.positions.len().hash(state);
        // 256바이트 단위로 스택에 모아 해시 함수 호출을 줄인다.
        // 위치는 부호가 다른 0과 NaN도 구분하도록 비트 그대로 처리한다.
        let (positions, remaining) = self.positions.as_chunks::<32>();
        for block in positions {
            u64::hash_slice(&block.map(f64::to_bits), state);
        }
        for value in remaining {
            value.to_bits().hash(state);
        }
        self.styles.len().hash(state);
        let mut iter = self.style_bits();
        let Some(first) = iter.next() else { return };
        let uniform = iter.all(|bits| bits == first);
        uniform.hash(state);
        // 단일 서식은 한 번만 기록한다. 적중 여부는 항상 전체 입력으로 판정한다.
        let styles = if uniform {
            &self.styles[..1]
        } else {
            &self.styles[..]
        };
        // 구조체 패딩을 읽지 않고 서식 8개를 256바이트로 묶는다.
        // u32 서식 ID와 요청 비트를 한 단어에 담아도 정보 손실이 없다.
        let encode = |s: KerningParagraphScalarStyle| {
            [
                (u64::from(s.slot.char_shape_id) << 1) | u64::from(s.requested),
                s.slot.language_index as u64,
                s.effective_font_size_px.to_bits(),
                s.width_ratio.to_bits(),
            ]
        };
        let (chunks, tail) = styles.as_chunks::<8>();
        for chunk in chunks {
            u64::hash_slice(chunk.map(encode).as_flattened(), state);
        }
        for style in tail {
            u64::hash_slice(&encode(*style), state);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{ExactFontSourceRegistry, KerningMeasurementContext};
    use super::*;
    use std::sync::Arc;

    #[test]
    fn borrowed_lookup_reuses_only_identical_measurements() {
        let context = KerningMeasurementContext::new(ExactFontSourceRegistry::default());
        let style = KerningParagraphScalarStyle {
            slot: ExactFontSlot::new(0, 0),
            requested: false,
            effective_font_size_px: 12.0,
            width_ratio: 1.0,
        };
        let query = |text: &str, start, s, boundary| {
            context.paragraph_measurement(
                text,
                Cow::Borrowed(&[start, 8.0]),
                &[s],
                &[true, boundary],
            )
        };
        let original = query("가", 0.0, style, true);
        let again =
            context.paragraph_measurement("가", vec![0.0, 8.0].into(), &[style], &[true, true]);
        assert!(Arc::ptr_eq(&original, &again));
        assert!(!Arc::ptr_eq(&original, &query("나", 0.0, style, true)));
        assert!(!Arc::ptr_eq(&original, &query("가", -0.0, style, true)));
        assert!(!Arc::ptr_eq(&original, &query("가", 0.0, style, false)));
        for different in [
            KerningParagraphScalarStyle {
                requested: true,
                ..style
            },
            KerningParagraphScalarStyle {
                slot: ExactFontSlot::new(1, 0),
                ..style
            },
            KerningParagraphScalarStyle {
                width_ratio: 0.8,
                ..style
            },
            KerningParagraphScalarStyle {
                effective_font_size_px: 16.0,
                ..style
            },
        ] {
            assert!(!Arc::ptr_eq(&original, &query("가", 0.0, different, true)));
        }
    }

    #[test]
    fn mixed_styles_and_nan_payloads_keep_their_identity() {
        let a = KerningParagraphScalarStyle {
            slot: ExactFontSlot::new(7, 0),
            requested: true,
            effective_font_size_px: 12.0,
            width_ratio: 0.9,
        };
        let b = KerningParagraphScalarStyle {
            slot: ExactFontSlot::new(7, 1),
            ..a
        };
        let make = |styles: [KerningParagraphScalarStyle; 3], bits| {
            KerningParagraphCacheKey::borrowed(
                "가A나",
                &[0.0, 7.0, f64::from_bits(bits), 22.0],
                &styles,
                &[true, false, false, true],
            )
            .into_owned()
        };
        let nan = f64::NAN.to_bits();
        let map =
            std::collections::HashMap::from([(make([a, b, a], nan), 1), (make([a, a, a], nan), 2)]);
        assert_eq!(map.get(&make([a, b, a], nan)), Some(&1));
        assert_eq!(map.get(&make([a, a, a], nan)), Some(&2));
        assert_eq!(map.get(&make([a, a, b], nan)), None);
        assert_eq!(map.get(&make([a, b, a], nan + 1)), None);
    }

    #[test]
    fn borrowed_lookup_handles_full_blocks_and_tails() {
        let style = KerningParagraphScalarStyle {
            slot: ExactFontSlot::new(0, 0),
            requested: true,
            effective_font_size_px: 12.0,
            width_ratio: 1.0,
        };
        for n in [0, 1, 7, 8, 9, 15, 16, 30, 31, 32, 33, 4095, 4096] {
            let text = "가".repeat(n);
            let boundaries = vec![false; n + 1];
            for alternating in [false, true] {
                let mut positions = vec![0.0; n + 1];
                let mut styles = vec![style; n];
                if alternating {
                    for item in styles.iter_mut().skip(1).step_by(2) {
                        item.slot = ExactFontSlot::new(1, 1);
                    }
                }
                let key =
                    KerningParagraphCacheKey::borrowed(&text, &positions, &styles, &boundaries);
                let map = std::collections::HashMap::from([(key.into_owned(), 1)]);
                let lookup = |p: &[f64], s: &[KerningParagraphScalarStyle]| {
                    map.get(&KerningParagraphCacheKey::borrowed(
                        &text,
                        p,
                        s,
                        &boundaries,
                    ))
                    .copied()
                };
                assert_eq!(lookup(&positions, &styles), Some(1));
                positions[n] = -0.0;
                assert_eq!(lookup(&positions, &styles), None);
                positions[n] = 0.0;
                if let Some(last) = styles.last_mut() {
                    last.requested = false;
                    assert_eq!(lookup(&positions, &styles), None);
                }
            }
        }
    }
}
