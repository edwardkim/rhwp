//! 실제 paint 공급자가 준비한 SFNT에서만 원 PUA 표시와 전진폭을 선택한다.
//! 폰트 bytes와 윤곽은 보관하지 않으며, 문서 IR의 family와 문자도 변경하지 않는다.

mod metric_sfnt;

use std::{
    collections::{BTreeMap, HashSet},
    sync::Arc,
};

use sha2::{Digest, Sha256};

pub const BOOK_BRACKETS: [char; 2] = ['\u{F0854}', '\u{F0855}'];
pub fn is_book_bracket(character: char) -> bool {
    BOOK_BRACKETS.contains(&super::composer::hancom_symbol_display_key(character))
}
/// 실제 공급한 같은 SFNT의 원 PUA 표시와 전진을 보존할 기호다.
/// 이 기호는 Unicode 대체와 폭·윤곽이 달라 실제 공급한 원 glyph가 필요하다.
const EXISTING_SUPPORTED_SYMBOLS: [char; 11] = [
    '\u{F0854}',
    '\u{F0855}',
    '\u{F02FC}',
    '\u{F02EF}',
    '\u{F031C}',
    '\u{F03C5}',
    '\u{F03A7}',
    '\u{F03A8}',
    '\u{F0848}',
    '\u{F080F}',
    // 기존 기호의 공급자 탐색 순서를 보존하고 새 기호를 마지막에 조회한다.
    // 독립 한컴 Print의 작은 삼각형은 공급된 Haansoft Batang의 원 PUA다.
    // 원 프로그램이 없으면 기존 U+25B8 표시 대체를 그대로 사용한다.
    '\u{F02FB}',
];

/// 원본 글꼴이 공급된 HWP3 괘선도 같은 측정·paint 경로에서 원 glyph를 쓴다.
/// 앞선 11개 기호의 공급 순서는 유지하고, 독립 한컴 저장값 77개 중 기존 2개를
/// 제외한 75개만 추가한다. 방향·굵기·점선의 Unicode 추정으로 IR을 바꾸지 않는다.
pub const SUPPORTED_SYMBOLS: [char; 88] = with_hwp3_line_symbols();

const fn with_hwp3_line_symbols() -> [char; 88] {
    let mut symbols = ['\0'; 88];
    let mut count = 0;
    while count < EXISTING_SUPPORTED_SYMBOLS.len() {
        symbols[count] = EXISTING_SUPPORTED_SYMBOLS[count];
        count += 1;
    }
    let rows = crate::parser::hwp3::johab_map::HWP3_LINE_CHARS;
    let mut row = 0;
    while row < rows.len() {
        let mut column = 0;
        while column < rows[row].len() {
            let character = rows[row][column];
            let mut index = 0;
            let mut present = false;
            while index < count {
                if symbols[index] == character {
                    present = true;
                }
                index += 1;
            }
            if !present {
                symbols[count] = character;
                count += 1;
            }
            column += 1;
        }
        row += 1;
    }
    // 기존 86개 공급자 탐색 순서는 유지한다. Enter 키의 원 프로그램이
    // 실제 공급된 경우에만 같은 glyph와 전진폭을 쓰고, 없으면 의미 대체한다.
    symbols[count] = '\u{F03A0}';
    count += 1;
    // 구미시 공공근로 신청서의 빈 네모는 HCR Dotum의 U+F02EA다.
    // 원본 글꼴이 있을 때만 해당 프로그램의 hmtx를 쓰고 일반 □와 구별한다.
    symbols[count] = '\u{F02EA}';
    count += 1;
    assert!(count == symbols.len());
    symbols
}

pub fn is_supported_symbol(character: char) -> bool {
    SUPPORTED_SYMBOLS.contains(&super::composer::hancom_symbol_display_key(character))
}

const MAX_PROGRAMS: usize = 256;
const MAX_FONT_BYTES: usize = 32 * 1024 * 1024;
const MAX_OTF_BYTES: usize = 64 * 1024 * 1024;

/// TTC/OTC는 컨테이너 표식이므로 선택한 face의 실제 윤곽 형식을 확인한다.
pub(crate) fn is_cff_program(bytes: &[u8], face_index: u32) -> bool {
    ttf_parser::Face::parse(bytes, face_index)
        .is_ok_and(|face| face.tables().cff.is_some() || face.tables().cff2.is_some())
}

#[derive(Debug, Clone, PartialEq)]
pub struct NativePuaMetrics {
    digest: [u8; 32],
    face_index: u32,
    advances: [Option<f64>; SUPPORTED_SYMBOLS.len()],
}

/// 실제 paint 후보 순서에 따른 CFF 전진과 앞선 TTF의 선택 경계다.
type NativeOtfAdvance = (f64, bool, bool, usize);

#[derive(Debug, Clone, Copy)]
struct NativeTrueTypeAdvance {
    em: f64,
    fixed_fullwidth: bool,
}

#[derive(Debug)]
pub struct NativeOtfMetrics {
    programs: Vec<NativeOtfProgram>,
    original_truetype: bool,
    advances: std::sync::Mutex<BTreeMap<char, Option<NativeOtfAdvance>>>,
    ttf_advances: std::sync::Mutex<BTreeMap<char, Option<NativeTrueTypeAdvance>>>,
    coverage: std::sync::Mutex<BTreeMap<char, bool>>,
}

#[derive(Debug, Clone)]
struct NativeOtfProgram {
    bytes: Arc<[u8]>,
    face_index: u32,
    digest: [u8; 32],
    source_digest: [u8; 32],
    source_face_index: u32,
    selection_digest: [u8; 32],
    faux_bold: bool,
    cff: bool,
    static_truetype: bool,
    fixed_fullwidth: bool,
    visible_notdef_advance: Option<f64>,
    verified_legacy_font_bold_tracking: bool,
    visible_old_hangul_advances: Arc<BTreeMap<char, f64>>,
    supplemental_ascii_punctuation: Vec<char>,
}

impl NativeOtfProgram {
    /// cmap에 없는 글자는 다음 실제 공급 후보를 조사한다. 변환기가 채운 구두점은
    /// 현재 프로그램에서 그릴 수 있지만 원본 언어 슬롯의 소유 증거는 아니다.
    fn original_punctuation_presence(&self, character: char) -> Option<bool> {
        let face = ttf_parser::Face::parse(&self.bytes, self.face_index).ok()?;
        face.glyph_index(character).filter(|glyph| glyph.0 != 0)?;
        Some(!self.supplemental_ascii_punctuation.contains(&character))
    }
}

impl PartialEq for NativeOtfMetrics {
    fn eq(&self, other: &Self) -> bool {
        self.original_truetype == other.original_truetype
            && self.programs.len() == other.programs.len()
            && self.programs.iter().zip(&other.programs).all(|(a, b)| {
                a.selection_digest == b.selection_digest && a.faux_bold == b.faux_bold
            })
    }
}

impl NativeOtfMetrics {
    /// 분할 프로그램을 실제 공급 순서로 읽되 앞 프로그램의 자모를 건너뛰지 않는다.
    /// 원 자모를 지원하는 face는 기존 shaping이 소유한다. 그 전의 동일 family
    /// 프로그램이 호환 음절을 공급할 때만 그 프로그램의 hmtx를 함께 반환한다.
    pub(crate) fn compatibility_cluster_advance(&self, cluster: &str, glyph: char) -> Option<f64> {
        for program in &self.programs {
            let face = ttf_parser::Face::parse(&program.bytes, program.face_index).ok()?;
            if cluster
                .chars()
                .any(|ch| face.glyph_index(ch).is_some_and(|id| id.0 != 0))
            {
                return None;
            }
            if face.glyph_index(glyph).is_some_and(|id| id.0 != 0) {
                // compact SFNT에는 윤곽이 없다. 등록 전 원 프로그램에서 확인한
                // 가시 glyph의 전진만 소비하고, 빈 cmap 소유자를 건너뛰지 않는다.
                return program.visible_old_hangul_advances.get(&glyph).copied();
            }
        }
        None
    }

    /// 선택한 주 프로그램 자체의 공백 전진. 뒤 fallback의 공백은 사용하지 않는다.
    /// useFontSpace의 원본 선언을 확인한 호출자만 사용한다.
    /// 전진이 0이면 유효한 공백 폭이 없으므로 호출자가 기본 폭을 사용한다.
    pub(crate) fn selected_program_space_advance_em(
        &self,
        identity: &super::font_environment::FontProgramIdentity,
    ) -> Option<f64> {
        let program = self.selected_program(identity)?;
        let face = ttf_parser::Face::parse(&program.bytes, program.face_index).ok()?;
        let glyph = face.glyph_index(' ').filter(|glyph| glyph.0 != 0)?;
        let advance = face
            .glyph_hor_advance(glyph)
            .filter(|&advance| advance > 0)?;
        let em = face.units_per_em();
        (em > 0).then(|| f64::from(advance) / f64::from(em))
    }

    /// 명시적으로 선택한 프로그램, 또는 실제 첫 공급 후보의 원본 구두점을 확인한다.
    pub(crate) fn has_original_punctuation(
        &self,
        identity: Option<&super::font_environment::FontProgramIdentity>,
        character: char,
    ) -> bool {
        if let Some(program) = identity.and_then(|identity| self.selected_program(identity)) {
            return program.original_punctuation_presence(character) == Some(true);
        }
        self.programs
            .iter()
            .find_map(|program| program.original_punctuation_presence(character))
            == Some(true)
    }

    fn selected_program(
        &self,
        identity: &super::font_environment::FontProgramIdentity,
    ) -> Option<&NativeOtfProgram> {
        self.programs.iter().find(|program| {
            identity.matches(
                &program.source_digest,
                &program.selection_digest,
                program.source_face_index,
            )
        })
    }

    /// 뒤 대체 후보가 아닌 실제 주 프로그램의 cmap을 확인한다.
    /// 같은 family의 기준 파일 결측보다 현재 공급한 프로그램의 hit가 우선한다.
    pub(crate) fn primary_has_glyph(&self, character: char) -> Option<bool> {
        let program = self.programs.first()?;
        let face = ttf_parser::Face::parse(&program.bytes, program.face_index).ok()?;
        Some(
            face.glyph_index(character)
                .is_some_and(|glyph| glyph.0 != 0),
        )
    }

    /// SVG에 공급한 주 TrueType의 hmtx에서 전진폭·왼쪽 베어링을 em으로 읽는다.
    pub(crate) fn primary_truetype_horizontal_metrics(
        &self,
        character: char,
    ) -> Option<(f64, f64)> {
        let program = self.programs.first().filter(|p| p.static_truetype)?;
        let face = ttf_parser::Face::parse(&program.bytes, program.face_index).ok()?;
        let glyph = face.glyph_index(character).filter(|id| id.0 != 0)?;
        let units = f64::from(face.units_per_em());
        Some((
            f64::from(face.glyph_hor_advance(glyph)?) / units,
            f64::from(face.glyph_hor_side_bearing(glyph)?) / units,
        ))
    }

    /// 실제 공급자의 윤곽 형식은 cmap/hmtx 축약 전에 확인한다.
    /// 원본 유형·폭 표의 신뢰나 뒤 후보의 형식으로 주 프로그램을 추정하지 않는다.
    pub(crate) fn has_static_truetype_paint_programs(&self) -> bool {
        !self.programs.is_empty() && self.programs.iter().all(|program| program.static_truetype)
    }

    /// 원 HFT 주 프로그램의 coverage다. 뒤의 표시용 TTF가 결측 글자를
    /// 가졌다고 원문의 별도 영문 슬롯까지 그 TTF가 소유하지 않는다.
    pub(crate) fn primary_cff_has_glyph(&self, character: char) -> Option<bool> {
        let program = self.programs.first().filter(|program| program.cff)?;
        let face = ttf_parser::Face::parse(&program.bytes, program.face_index).ok()?;
        Some(
            face.glyph_index(character)
                .is_some_and(|glyph| glyph.0 != 0),
        )
    }

    /// 실제 공급을 마친 동일 family TrueType 요청의 전진만 허용한다.
    pub fn uses_original_truetype(&self) -> bool {
        self.original_truetype
    }
    /// 실제 첫 TrueType 프로그램의 결측 여부다. 뒤 표시 후보의 coverage와 구분한다.
    /// 유형 미상 문서에서도 공급된 프로그램을 확인할 뿐 원본 유형을 추정하지 않는다.
    pub(crate) fn primary_truetype_lacks_glyph(&self, character: char) -> bool {
        self.programs.first().is_some_and(|program| {
            !program.cff
                && ttf_parser::Face::parse(&program.bytes, program.face_index)
                    .is_ok_and(|face| face.glyph_index(character).is_none_or(|glyph| glyph.0 == 0))
        })
    }
    /// 첫 글리프 공급자가 TrueType일 때 그 프로그램의 hmtx 전진을 읽는다.
    pub fn source_ttf_advance_em(&self, character: char) -> Option<f64> {
        self.source_ttf_advance(character).map(|advance| advance.em)
    }

    /// 고정폭·전각 최대 전진을 선언하는 글꼴의 한글 음절은 전각 격자에 놓인다.
    /// 한컴 2020 Print의 문체부 돋음체에서 hmtx가 0.8em인 음절도 전각으로 전진했다.
    pub(crate) fn selected_ttf_hangul_advance_em(&self, character: char) -> Option<f64> {
        self.source_ttf_advance(character).map(|advance| {
            if advance.fixed_fullwidth {
                1.0
            } else {
                advance.em
            }
        })
    }

    fn source_ttf_advance(&self, character: char) -> Option<NativeTrueTypeAdvance> {
        let mut cache = self.ttf_advances.lock().ok()?;
        if let Some(advance) = cache.get(&character) {
            return *advance;
        }
        let mut value = None;
        for program in &self.programs {
            let Ok(face) = ttf_parser::Face::parse(&program.bytes, program.face_index) else {
                continue;
            };
            let Some(glyph) = face.glyph_index(character).filter(|id| id.0 != 0) else {
                continue;
            };
            if !program.cff {
                value = face
                    .glyph_hor_advance(glyph)
                    .map(|width| NativeTrueTypeAdvance {
                        em: f64::from(width) / f64::from(face.units_per_em()),
                        fixed_fullwidth: program.fixed_fullwidth,
                    });
            }
            break;
        }
        cache.insert(character, value);
        value
    }

    /// 글리프 공급 여부는 CFF 전진 사용 여부와 다르다. TTF도 표시할 수 있다.
    pub fn has_glyph(&self, character: char) -> bool {
        let Ok(mut cache) = self.coverage.lock() else {
            return false;
        };
        if let Some(found) = cache.get(&character) {
            return *found;
        }
        let found = self.programs.iter().any(|program| {
            ttf_parser::Face::parse(&program.bytes, program.face_index)
                .ok()
                .and_then(|face| face.glyph_index(character))
                .is_some_and(|glyph| glyph.0 != 0)
        });
        cache.insert(character, found);
        found
    }

    /// First outlined glyph zero in paint order, after character coverage is exhausted.
    pub(crate) fn visible_notdef_advance_em(&self) -> Option<f64> {
        self.programs.iter().find_map(|p| p.visible_notdef_advance)
    }

    pub fn needs_faux_bold(&self, character: char) -> bool {
        self.glyph_metric(character)
            .is_some_and(|(_, faux, _, _)| faux)
    }

    /// 원본 전진을 유지하는 한양중고딕의 검증된 표시용 TrueType이다.
    pub(crate) fn uses_h2gtrm_faux_bold(&self) -> bool {
        const H2GTRM_SOURCE_SHA256: [u8; 32] = [
            0x0b, 0x18, 0xf8, 0x1f, 0x9d, 0x46, 0x3f, 0x6c, 0x49, 0x88, 0x53, 0xaf, 0x3b, 0xda,
            0xd5, 0x77, 0xe9, 0xc8, 0x81, 0xa5, 0xb5, 0x9d, 0xc7, 0xef, 0x4c, 0x43, 0x28, 0x75,
            0x88, 0xd6, 0x96, 0xd5,
        ];
        // 브라우저용 SFNT는 format 4의 끝 .notdef 항목과 head 체크섬을
        // 보정한다. 원본과 실제 문자 매핑, 윤곽, hmtx는 같다.
        const H2GTRM_BROWSER_SHA256: [u8; 32] = [
            0xfe, 0xbb, 0x15, 0xc4, 0xb7, 0x9d, 0xff, 0xd4, 0x8f, 0x74, 0x24, 0xd6, 0x56, 0xfa,
            0x84, 0x56, 0x58, 0x65, 0x75, 0x21, 0x6f, 0x00, 0x7a, 0x40, 0xd9, 0x62, 0x80, 0x1d,
            0x0a, 0x52, 0x80, 0xfd,
        ];
        self.programs.first().is_some_and(|program| {
            program.static_truetype
                && program.faux_bold
                && matches!(
                    program.source_digest,
                    H2GTRM_SOURCE_SHA256 | H2GTRM_BROWSER_SHA256
                )
        })
    }

    pub fn advance_em(&self, character: char) -> Option<f64> {
        self.glyph_metric(character)
            .map(|(advance, _, _, _)| advance)
    }
    /// 실제 글리프 공급 프로그램이 독립 Print로 확인된 HFT 계약을 소유하는가.
    pub fn has_verified_hft_bold_tracking(&self, character: char) -> bool {
        self.glyph_metric(character)
            .is_some_and(|(_, _, verified, _)| verified)
    }
    /// 요청한 주 프로그램이 실제로 이 글리프의 CFF 전진을 공급했는지 확인한다.
    pub(crate) fn glyph_program_matches(
        &self,
        character: char,
        identity: &super::font_environment::FontProgramIdentity,
    ) -> bool {
        self.glyph_metric(character)
            .and_then(|(_, _, _, index)| self.programs.get(index))
            .is_some_and(|program| {
                identity.matches(
                    &program.source_digest,
                    &program.selection_digest,
                    program.source_face_index,
                )
            })
    }
    fn glyph_metric(&self, character: char) -> Option<NativeOtfAdvance> {
        let mut cache = self.advances.lock().ok()?;
        if let Some(advance) = cache.get(&character) {
            return *advance;
        }
        let mut value = None;
        for (program_index, program) in self.programs.iter().enumerate() {
            let Ok(face) = ttf_parser::Face::parse(&program.bytes, program.face_index) else {
                continue;
            };
            let Some(glyph) = face.glyph_index(character).filter(|id| id.0 != 0) else {
                continue;
            };
            // 앞선 실제 TTF가 glyph를 그리면 뒤의 CFF 폭으로 대체하지 않는다.
            // 원본 HFT 폭 계약을 유지하도록 None을 반환한다.
            if program.cff {
                value = face.glyph_hor_advance(glyph).map(|width| {
                    (
                        f64::from(width) / f64::from(face.units_per_em()),
                        program.faux_bold,
                        program.verified_legacy_font_bold_tracking,
                        program_index,
                    )
                });
            }
            break;
        }
        cache.insert(character, value);
        value
    }
}

impl NativePuaMetrics {
    pub fn advance_em(&self, character: char) -> Option<f64> {
        self.advances[SUPPORTED_SYMBOLS.iter().position(|ch| *ch == character)?]
    }
}

#[derive(Debug, Clone, PartialEq)]
struct LiteralSpaceMetric {
    digest: [u8; 32],
    face_index: u32,
    advance_em: f64,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct NativePuaFonts {
    programs: BTreeMap<String, BTreeMap<(bool, bool, Option<bool>), Arc<NativePuaMetrics>>>,
    literal_spaces: BTreeMap<String, BTreeMap<(bool, bool, Option<bool>), LiteralSpaceMetric>>,
    otf_programs: BTreeMap<String, BTreeMap<(bool, bool, bool), Arc<NativeOtfMetrics>>>,
}

impl NativePuaFonts {
    pub fn clear_otf(&mut self) {
        self.otf_programs.clear();
    }
    pub fn register_otf(
        &mut self,
        family: &str,
        bold: bool,
        italic: bool,
        bytes: &[u8],
        face_index: u32,
    ) -> Result<(), &'static str> {
        self.register_otf_for_source(family, bold, italic, false, bytes, face_index)
    }

    pub fn register_otf_for_source(
        &mut self,
        family: &str,
        bold: bool,
        italic: bool,
        source_ttf: bool,
        bytes: &[u8],
        face_index: u32,
    ) -> Result<(), &'static str> {
        if family.is_empty()
            || family.len() > 4096
            || bytes.len() > MAX_FONT_BYTES
            || !matches!(
                bytes.get(..4),
                Some(b"OTTO" | b"\0\x01\0\0" | b"true" | b"ttcf")
            )
        {
            return Err("invalid native font program");
        }
        let face =
            ttf_parser::Face::parse(bytes, face_index).map_err(|_| "invalid native font face")?;
        let cff = is_cff_program(bytes, face_index);
        // compact_metrics가 윤곽 표를 제거해도 실제 paint 프로그램의 형식 증거는 보존한다.
        let static_truetype = face.tables().glyf.is_some()
            && !cff
            && !face.is_variable()
            && face.tables().colr.is_none()
            && face.tables().svg.is_none();
        // hhea의 advanceWidthMax는 10번째 바이트에서 시작한다.
        // compact SFNT가 post 표를 제거하기 전에 고정폭 선언을 확인한다.
        let fixed_fullwidth = static_truetype
            && face.is_monospaced()
            && face
                .raw_face()
                .table(ttf_parser::Tag::from_bytes(b"hhea"))
                .and_then(|table| table.get(10..12))
                == Some(face.units_per_em().to_be_bytes().as_slice());
        // The compact measurement face below has no outlines. An empty glyph
        // zero can still have an hmtx entry, so store its advance only if visible.
        let notdef = ttf_parser::GlyphId(0);
        let visible_notdef_advance = face
            .glyph_bounding_box(notdef)
            .filter(|bounds| bounds.x_min < bounds.x_max && bounds.y_min < bounds.y_max)
            .and_then(|_| face.glyph_hor_advance(notdef))
            .map(|advance| f64::from(advance) / f64::from(face.units_per_em()));
        let visible_old_hangul_advances = (0xe000..=0xf8ff)
            .filter_map(char::from_u32)
            .filter_map(|character| {
                super::pua_oldhangul::map_pua_old_hangul(character)?;
                let glyph = face.glyph_index(character).filter(|id| id.0 != 0)?;
                face.glyph_bounding_box(glyph)?;
                let width = face.glyph_hor_advance(glyph)?;
                (width > 0).then(|| (character, f64::from(width) / f64::from(face.units_per_em())))
            })
            .collect();
        let source_digest: [u8; 32] = Sha256::digest(bytes).into();
        let source_face_index = face_index;
        // FontEnvironment의 Native 신원 생성과 같은 입력·collection face를 소비한다.
        let mut selection_digest = Sha256::new();
        selection_digest.update(bytes);
        selection_digest.update(face_index.to_be_bytes());
        let selection_digest: [u8; 32] = selection_digest.finalize().into();
        let faux_bold = bold && !face.is_bold();
        let verified_legacy_font_bold_tracking =
            super::legacy_font_advances::tracking::has_verified_program_family(face.names());
        // HFT 변환의 ASCII 보충기는 없던 문자에 fallback_ascii_uXXXX 이름을
        // 붙인다. CFF 글리프 이름은 측정용 SFNT가 윤곽 표를 버리기 전에 읽는다.
        let supplemental_ascii_punctuation = if cff {
            ('!'..='~')
                .filter(char::is_ascii_punctuation)
                .filter(|&character| {
                    let name = face
                        .glyph_index(character)
                        .and_then(|glyph| face.glyph_name(glyph));
                    name.and_then(|name| name.strip_prefix("fallback_ascii_u"))
                        .and_then(|code| u32::from_str_radix(code, 16).ok())
                        == Some(u32::from(character))
                })
                .collect()
        } else {
            Vec::new()
        };
        // CFF도 cmap/hmtx만 측정에 사용한다. 원본 신원·형식은 위에서 보존하고
        // 윤곽은 별도 paint 저장소가 소유하므로 측정 세션에 중복 보관하지 않는다.
        let compact = metric_sfnt::compact_metrics(bytes, face_index);
        let (bytes, face_index) = match compact.as_deref() {
            Some(metrics) => (metrics, 0),
            None => (bytes, face_index),
        };
        let digest: [u8; 32] = Sha256::digest(bytes).into();
        let old = self
            .otf_programs
            .get(family)
            .and_then(|v| v.get(&(bold, italic, source_ttf)));
        if old.is_some_and(|font| {
            font.programs
                .iter()
                .any(|p| p.selection_digest == selection_digest)
        }) {
            return Ok(());
        }
        let count = self
            .otf_programs
            .values()
            .flat_map(BTreeMap::values)
            .map(|font| font.programs.len())
            .sum::<usize>();
        if count >= MAX_PROGRAMS {
            return Err("native OpenType program limit exceeded");
        }
        let mut seen = HashSet::new();
        let mut shared = None;
        let mut total = 0usize;
        for program in self
            .otf_programs
            .values()
            .flat_map(BTreeMap::values)
            .flat_map(|font| &font.programs)
        {
            if seen.insert(program.digest) {
                total = total.saturating_add(program.bytes.len());
            }
            if program.digest == digest {
                shared = Some(Arc::clone(&program.bytes));
            }
        }
        if shared.is_none() && total.saturating_add(bytes.len()) > MAX_OTF_BYTES {
            return Err("native OpenType byte limit exceeded");
        }
        let mut programs = old.map_or_else(Vec::new, |font| font.programs.clone());
        programs.push(NativeOtfProgram {
            bytes: shared.unwrap_or_else(|| Arc::from(bytes)),
            face_index,
            digest,
            source_digest,
            source_face_index,
            selection_digest,
            faux_bold,
            cff,
            static_truetype,
            fixed_fullwidth,
            visible_notdef_advance,
            verified_legacy_font_bold_tracking,
            visible_old_hangul_advances: Arc::new(visible_old_hangul_advances),
            supplemental_ascii_punctuation,
        });
        self.otf_programs
            .entry(family.to_owned())
            .or_default()
            .insert(
                (bold, italic, source_ttf),
                Arc::new(NativeOtfMetrics {
                    programs,
                    original_truetype: source_ttf && !cff,
                    advances: Default::default(),
                    ttf_advances: Default::default(),
                    coverage: Default::default(),
                }),
            );
        Ok(())
    }

    pub fn get_otf(&self, family: &str, bold: bool, italic: bool) -> Option<Arc<NativeOtfMetrics>> {
        self.get_otf_for_source(family, bold, italic, false)
    }

    pub fn get_otf_for_source(
        &self,
        family: &str,
        bold: bool,
        italic: bool,
        source_ttf: bool,
    ) -> Option<Arc<NativeOtfMetrics>> {
        self.otf_programs
            .get(family)?
            .get(&(bold, italic, source_ttf))
            .cloned()
    }

    /// 실제 표시 face의 선택은 공급자의 책임이다. 이름만으로 호출하지 않는다.
    /// 동일 프로그램은 멱등이며 글꼴 세대 교체의 다른 프로그램은 새 snapshot이 된다.
    pub fn register(
        &mut self,
        family: &str,
        bold: bool,
        italic: bool,
        bytes: &[u8],
        face_index: u32,
    ) -> Result<bool, &'static str> {
        self.register_with_source(family, bold, italic, None, bytes, face_index)
    }

    /// 같은 family의 TTF와 HFT 슬롯은 서로 다른 실제 프로그램을 소유할 수 있다.
    pub fn register_for_source(
        &mut self,
        family: &str,
        bold: bool,
        italic: bool,
        source_ttf: bool,
        bytes: &[u8],
        face_index: u32,
    ) -> Result<bool, &'static str> {
        self.register_with_source(family, bold, italic, Some(source_ttf), bytes, face_index)
    }

    fn register_with_source(
        &mut self,
        family: &str,
        bold: bool,
        italic: bool,
        source_ttf: Option<bool>,
        bytes: &[u8],
        face_index: u32,
    ) -> Result<bool, &'static str> {
        if family.is_empty() || family.len() > 4096 || family.chars().any(char::is_control) {
            return Err("invalid native PUA font family");
        }
        if bytes.is_empty() || bytes.len() > MAX_FONT_BYTES {
            return Err("native PUA font exceeds 32 MiB");
        }
        let face = ttf_parser::Face::parse(bytes, face_index)
            .map_err(|_| "invalid native PUA SFNT face")?;
        let advances = SUPPORTED_SYMBOLS.map(|character| {
            let glyph = face.glyph_index(character).filter(|glyph| glyph.0 != 0)?;
            let width = face.glyph_hor_advance(glyph)?;
            (width > 0).then(|| f64::from(width) / f64::from(face.units_per_em()))
        });
        if advances.iter().all(Option::is_none) {
            let removed = self
                .programs
                .get_mut(family)
                .is_some_and(|programs| programs.remove(&(bold, italic, source_ttf)).is_some());
            if self.programs.get(family).is_some_and(BTreeMap::is_empty) {
                self.programs.remove(family);
            }
            return Ok(removed);
        }
        let metric = NativePuaMetrics {
            digest: Sha256::digest(bytes).into(),
            face_index,
            advances,
        };
        let existing = self
            .programs
            .get(family)
            .and_then(|entries| entries.get(&(bold, italic, source_ttf)));
        if existing.is_some_and(|old| **old == metric) {
            return Ok(false);
        }
        if existing.is_none()
            && self.programs.values().map(BTreeMap::len).sum::<usize>() >= MAX_PROGRAMS
        {
            return Err("native PUA font program limit exceeded");
        }
        self.programs
            .entry(family.to_owned())
            .or_default()
            .insert((bold, italic, source_ttf), Arc::new(metric));
        Ok(true)
    }

    /// 기호 fallback 프로그램과 공백 프로그램은 서로 덮어쓰지 않는다.
    pub fn register_literal_space(
        &mut self,
        family: &str,
        bold: bool,
        italic: bool,
        bytes: &[u8],
        face_index: u32,
    ) -> Result<bool, &'static str> {
        self.register_literal_space_with_source(family, bold, italic, None, bytes, face_index)
    }

    pub fn register_literal_space_for_source(
        &mut self,
        family: &str,
        bold: bool,
        italic: bool,
        source_ttf: bool,
        bytes: &[u8],
        face_index: u32,
    ) -> Result<bool, &'static str> {
        self.register_literal_space_with_source(
            family,
            bold,
            italic,
            Some(source_ttf),
            bytes,
            face_index,
        )
    }

    fn register_literal_space_with_source(
        &mut self,
        family: &str,
        bold: bool,
        italic: bool,
        source_ttf: Option<bool>,
        bytes: &[u8],
        face_index: u32,
    ) -> Result<bool, &'static str> {
        if family.is_empty() || family.len() > 4096 || family.chars().any(char::is_control) {
            return Err("invalid literal space font family");
        }
        if bytes.is_empty() || bytes.len() > MAX_FONT_BYTES {
            return Err("literal space font exceeds 32 MiB");
        }
        let face = ttf_parser::Face::parse(bytes, face_index)
            .map_err(|_| "invalid literal space SFNT face")?;
        let glyph = face
            .glyph_index('\u{2007}')
            .or_else(|| face.glyph_index('0'))
            .filter(|glyph| glyph.0 != 0);
        let Some(advance) = glyph
            .and_then(|glyph| face.glyph_hor_advance(glyph))
            .filter(|width| *width > 0)
        else {
            let removed = self
                .literal_spaces
                .get_mut(family)
                .is_some_and(|entries| entries.remove(&(bold, italic, source_ttf)).is_some());
            if self
                .literal_spaces
                .get(family)
                .is_some_and(BTreeMap::is_empty)
            {
                self.literal_spaces.remove(family);
            }
            return Ok(removed);
        };
        let metric = LiteralSpaceMetric {
            digest: Sha256::digest(bytes).into(),
            face_index,
            advance_em: f64::from(advance) / f64::from(face.units_per_em()),
        };
        let existing = self
            .literal_spaces
            .get(family)
            .and_then(|entries| entries.get(&(bold, italic, source_ttf)));
        if existing == Some(&metric) {
            return Ok(false);
        }
        if existing.is_none()
            && self
                .literal_spaces
                .values()
                .map(BTreeMap::len)
                .sum::<usize>()
                >= MAX_PROGRAMS
        {
            return Err("literal space font program limit exceeded");
        }
        self.literal_spaces
            .entry(family.to_owned())
            .or_default()
            .insert((bold, italic, source_ttf), metric);
        Ok(true)
    }

    pub fn literal_space_em(&self, family: &str, bold: bool, italic: bool) -> Option<f64> {
        Some(
            self.literal_spaces
                .get(family)?
                .get(&(bold, italic, None))?
                .advance_em,
        )
    }

    pub fn literal_space_em_for_source(
        &self,
        family: &str,
        bold: bool,
        italic: bool,
        source_ttf: bool,
    ) -> Option<f64> {
        Some(
            self.literal_spaces
                .get(family)?
                .get(&(bold, italic, Some(source_ttf)))
                .or_else(|| self.literal_spaces.get(family)?.get(&(bold, italic, None)))?
                .advance_em,
        )
    }

    pub fn has_literal_space_for_source(
        &self,
        family: &str,
        bold: bool,
        italic: bool,
        source_ttf: bool,
    ) -> bool {
        self.literal_spaces
            .get(family)
            .is_some_and(|programs| programs.contains_key(&(bold, italic, Some(source_ttf))))
    }

    pub fn get(&self, family: &str, bold: bool, italic: bool) -> Option<Arc<NativePuaMetrics>> {
        self.programs
            .get(family)?
            .get(&(bold, italic, None))
            .cloned()
    }

    pub fn get_for_source(
        &self,
        family: &str,
        bold: bool,
        italic: bool,
        source_ttf: bool,
    ) -> Option<Arc<NativePuaMetrics>> {
        self.programs
            .get(family)?
            .get(&(bold, italic, Some(source_ttf)))
            .or_else(|| self.programs.get(family)?.get(&(bold, italic, None)))
            .cloned()
    }

    pub fn has_program_for_source(
        &self,
        family: &str,
        bold: bool,
        italic: bool,
        source_ttf: bool,
    ) -> bool {
        self.programs
            .get(family)
            .is_some_and(|programs| programs.contains_key(&(bold, italic, Some(source_ttf))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::renderer::{layout::char_width_decision, TextStyle};

    #[test]
    fn source_box_requests_a_program_without_reclassifying_unicode_square() {
        for (text, requested) in [("\u{F02EA}", true), ("□", false)] {
            let mut core = crate::DocumentCore::new_empty();
            core.create_blank_document_native().unwrap();
            core.insert_text_native(0, 0, 0, text).unwrap();
            assert_eq!(!core.native_pua_font_requests().is_empty(), requested);
        }
    }

    #[test]
    fn source_box_uses_supplied_advance_with_and_without_tracking() {
        const SYMBOL: char = '\u{F02EA}';
        // HCR Dotum의 원 글리프 전진 970/1000em, 9pt, 자간 0%와 −4%.
        // 다른 공급자와 미공급 대조도 같은 경로에서 검사한다.
        for (em, spacing, units) in [
            (Some(0.97), 0.0, 218.0),
            (Some(0.97), -0.04, 209.0),
            (Some(0.8), 0.0, 180.0),
            (None, 0.0, 113.0),
        ] {
            let style = TextStyle {
                font_family: "Pretendard-Regular".into(),
                metric_font_family: Some("맑은 고딕".into()),
                source_font_is_ttf: true,
                font_size: 12.0,
                letter_spacing: 12.0 * spacing,
                native_pua_metrics: Some(Arc::new(NativePuaMetrics {
                    digest: [0; 32],
                    face_index: 0,
                    advances: SUPPORTED_SYMBOLS.map(|ch| if ch == SYMBOL { em } else { None }),
                })),
                ..Default::default()
            };
            let width = char_width_decision(&[SYMBOL], &[1], 0, &style, true);
            assert_eq!(width.width_source == "verifiedSourcePua", em.is_some());
            assert!((width.final_width_px - units * 4.0 / 75.0).abs() < 0.001);
        }
    }
}
