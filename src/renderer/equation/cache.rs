//! 같은 수식의 흐름 프레임과 paint 조각을 한 번만 구성한다.
//!
//! 미주 fit 판정은 같은 단을 여러 번 실제 배치 경로로 재생하므로 같은 수식의
//! 흐름 프레임 질의와 paint 조각 생성이 문서당 수십만 번 반복된다. 두 결과는 아래
//! 키의 값(과 paint의 dpi)만으로 정해지므로, 측정과 실제 paint가 같은 값을 계속
//! 소비한다. 결과를 만드는 경로가 수식의 새 값을 읽게 되면 키에도 넣는다.

use super::PaintParts;
use crate::model::control::Equation;
use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hash, Hasher};

/// 한 스레드가 보관하는 최대 수식 수. 넘으면 비우고 다시 채운다.
const FLOW_CAPACITY: usize = 16 * 1024;
/// paint 조각은 SVG 문자열을 가지므로 더 작게 보관한다.
const PAINT_CAPACITY: usize = 4 * 1024;

/// 결과를 정하는 수식 값 가운데 문자열이 아닌 것.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct EquationFields {
    implicit_legacy_font: bool,
    unnamed_legacy_font: bool,
    align_equation_rows_independently: bool,
    font_size: u32,
    attr: u32,
    eqedit: u32,
    color: u32,
    baseline: i16,
    width: u32,
    height: u32,
    size_protect: bool,
    treat_as_char: bool,
    width_criterion: std::mem::Discriminant<crate::model::shape::SizeCriterion>,
    host_frame_seal: Option<([u8; 32], bool)>,
    implicit_source_frame: Option<([u8; 32], bool)>,
    legacy_source_frame_seal: Option<([u8; 32], bool)>,
}

/// 결과를 정하는 수식 값을 수식에서 빌린 키. 조회는 이 키로 해시하고 비교하므로
/// 이미 보관한 수식을 찾을 때 문자열을 복제하지 않는다.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct EquationKey<'a> {
    script: &'a str,
    font_name: &'a str,
    version_info: &'a str,
    fields: EquationFields,
}

impl<'a> EquationKey<'a> {
    fn new(equation: &'a Equation) -> Self {
        Self {
            script: &equation.script,
            font_name: &equation.font_name,
            version_info: &equation.version_info,
            fields: EquationFields {
                legacy_source_frame_seal: equation
                    .legacy_source_frame_seal
                    .as_ref()
                    .map(|seal| (seal.signature, seal.legacy_layout)),
                implicit_legacy_font: equation.implicit_legacy_font,
                unnamed_legacy_font: equation.unnamed_legacy_font,
                align_equation_rows_independently: equation.align_equation_rows_independently,
                font_size: equation.font_size,
                attr: equation.attr,
                eqedit: equation.eqedit,
                color: equation.color,
                baseline: equation.baseline,
                width: equation.common.width,
                height: equation.common.height,
                size_protect: equation.common.size_protect,
                treat_as_char: equation.common.treat_as_char,
                width_criterion: std::mem::discriminant(&equation.common.width_criterion),
                implicit_source_frame: equation
                    .implicit_source_frame
                    .as_ref()
                    .map(|seal| (seal.signature, seal.legacy_layout)),
                host_frame_seal: equation
                    .unpositioned_host_frame_seal
                    .as_ref()
                    .map(|seal| (seal.signature, seal.legacy_layout)),
            },
        }
    }
}

/// 보관하는 키. 빌린 키의 문자열을 복제해 소유한다.
struct StoredKey {
    script: String,
    font_name: String,
    version_info: String,
    fields: EquationFields,
}

impl StoredKey {
    fn new(key: &EquationKey<'_>) -> Self {
        crate::diagnostics::perf_counters::record_equation_key_copy();
        Self {
            script: key.script.to_owned(),
            font_name: key.font_name.to_owned(),
            version_info: key.version_info.to_owned(),
            fields: key.fields,
        }
    }

    fn key(&self) -> EquationKey<'_> {
        EquationKey {
            script: &self.script,
            font_name: &self.font_name,
            version_info: &self.version_info,
            fields: self.fields,
        }
    }
}

/// 자리를 정하는 해시. 조회마다 수식 키 전체를 읽으므로 한 번에 8바이트씩 섞는다.
///
/// [#10177] 미주 단 재생은 같은 수식을 문서당 수십만 번 묻는다. 표준 `DefaultHasher` 로는 그
/// 해시가 조판 시간의 큰 몫이었다. 같은 자리에 다른 키가 오면 조회가 빗나가고 넣을 때
/// 덮어쓸 뿐이라([`Cache`]), 해시는 결과가 아니라 적중률에만 든다.
#[derive(Default)]
struct SlotHasher(u64);

impl SlotHasher {
    #[inline]
    fn mix(&mut self, word: u64) {
        self.0 = (self.0.rotate_left(5) ^ word).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
}

impl Hasher for SlotHasher {
    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        let mut words = bytes.chunks_exact(8);
        for word in &mut words {
            self.mix(u64::from_le_bytes([
                word[0], word[1], word[2], word[3], word[4], word[5], word[6], word[7],
            ]));
        }
        let rest = words.remainder();
        if !rest.is_empty() {
            let mut word = [0u8; 8];
            word[..rest.len()].copy_from_slice(rest);
            self.mix(u64::from_le_bytes(word));
        }
        // 남은 바이트를 0으로 채웠으므로 길이도 섞는다.
        self.mix(bytes.len() as u64);
    }

    #[inline]
    fn write_u8(&mut self, value: u8) {
        self.mix(u64::from(value));
    }

    #[inline]
    fn write_u16(&mut self, value: u16) {
        self.mix(u64::from(value));
    }

    #[inline]
    fn write_u32(&mut self, value: u32) {
        self.mix(u64::from(value));
    }

    #[inline]
    fn write_u64(&mut self, value: u64) {
        self.mix(value);
    }

    #[inline]
    fn write_usize(&mut self, value: usize) {
        self.mix(value as u64);
    }

    /// 표는 이 값의 위아래 비트로 자리를 고른다. 마지막에 전체 비트를 한 번 더 섞는다.
    #[inline]
    fn finish(&self) -> u64 {
        let mut hash = self.0;
        hash ^= hash >> 33;
        hash = hash.wrapping_mul(0xff51_afd7_ed55_8ccd);
        hash ^= hash >> 33;
        hash = hash.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
        hash ^ (hash >> 33)
    }
}

/// 이미 계산한 자리 해시를 그대로 쓰는 표의 해시.
#[derive(Default)]
struct SlotIdentity(u64);

impl Hasher for SlotIdentity {
    fn write(&mut self, bytes: &[u8]) {
        // 표의 키는 `u64` 뿐이다. 다른 값이 오면 그 바이트를 섞어 쓴다.
        let mut hasher = SlotHasher(self.0);
        hasher.write(bytes);
        self.0 = hasher.finish();
    }

    #[inline]
    fn write_u64(&mut self, value: u64) {
        self.0 = value;
    }

    #[inline]
    fn finish(&self) -> u64 {
        self.0
    }
}

/// 수식 키와 덧붙인 판별값(`extra`)별 결과.
///
/// 키와 판별값의 해시로 자리를 찾고, 보관한 키와 값으로 비교한 뒤에만 결과를 돌려준다.
/// 키는 새 결과를 넣을 때만 복제한다. 해시가 같은 다른 키는 조회에서 빗나가고 넣을 때
/// 그 자리를 덮어쓴다.
struct Cache<E, V> {
    entries: HashMap<u64, (StoredKey, E, V), BuildHasherDefault<SlotIdentity>>,
}

impl<E, V> Default for Cache<E, V> {
    fn default() -> Self {
        Self {
            entries: HashMap::default(),
        }
    }
}

impl<E: Copy + Eq + Hash, V> Cache<E, V> {
    fn slot(key: &EquationKey<'_>, extra: E) -> u64 {
        let mut hasher = SlotHasher::default();
        key.hash(&mut hasher);
        extra.hash(&mut hasher);
        hasher.finish()
    }

    fn get(&self, key: &EquationKey<'_>, extra: E) -> Option<&V> {
        let (stored, stored_extra, value) = self.entries.get(&Self::slot(key, extra))?;
        (*stored_extra == extra && stored.key() == *key).then_some(value)
    }

    /// `capacity` 개를 넘으면 비우고 다시 채운다.
    fn insert(&mut self, capacity: usize, key: &EquationKey<'_>, extra: E, value: V) {
        if self.entries.len() >= capacity {
            self.entries.clear();
        }
        self.entries
            .insert(Self::slot(key, extra), (StoredKey::new(key), extra, value));
    }
}

thread_local! {
    static FLOW_METRICS: RefCell<Cache<(), (u32, u32, i32)>> = RefCell::default();
    static FRAME_METRICS: RefCell<Cache<bool, Option<(u32, u32, i32)>>> = RefCell::default();
    static PAINT_PARTS: RefCell<Cache<u64, PaintParts>> = RefCell::default();
}

pub(super) fn flow_metrics(
    equation: &Equation,
    compute: impl Fn(&Equation) -> (u32, u32, i32),
) -> (u32, u32, i32) {
    let key = EquationKey::new(equation);
    if let Some(metrics) = FLOW_METRICS.with(|cache| cache.borrow().get(&key, ()).copied()) {
        return metrics;
    }
    let metrics = compute(equation);
    FLOW_METRICS.with(|cache| {
        cache.borrow_mut().insert(FLOW_CAPACITY, &key, (), metrics);
    });
    metrics
}

/// 단순 수식 논리 프레임 질의. 줄바꿈·저장 캐시 판정이 문단마다 같은 수식을
/// 반복해서 묻기 때문에, 파싱과 수식 배치를 키당 한 번만 수행한다.
pub(super) fn frame_metrics(
    equation: &Equation,
    include_current: bool,
    compute: impl Fn(&Equation, bool) -> Option<(u32, u32, i32)>,
) -> Option<(u32, u32, i32)> {
    let key = EquationKey::new(equation);
    if let Some(metrics) =
        FRAME_METRICS.with(|cache| cache.borrow().get(&key, include_current).copied())
    {
        return metrics;
    }
    let metrics = compute(equation, include_current);
    FRAME_METRICS.with(|cache| {
        cache
            .borrow_mut()
            .insert(FLOW_CAPACITY, &key, include_current, metrics);
    });
    metrics
}

pub(super) fn paint_parts(
    equation: &Equation,
    dpi: f64,
    compute: impl Fn(&Equation, f64) -> PaintParts,
) -> PaintParts {
    let key = EquationKey::new(equation);
    let dpi_bits = dpi.to_bits();
    if let Some(parts) = PAINT_PARTS.with(|cache| cache.borrow().get(&key, dpi_bits).cloned()) {
        return parts;
    }
    let parts = compute(equation, dpi);
    PAINT_PARTS.with(|cache| {
        cache
            .borrow_mut()
            .insert(PAINT_CAPACITY, &key, dpi_bits, parts.clone());
    });
    parts
}
