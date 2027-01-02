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
