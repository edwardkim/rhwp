//! 스타일 정보 (Font, Color, Border, Fill, Gradient)

use super::*;

/// HWP 선 굵기 enum: index(0~15) ↔ mm. 한컴 표준 16단계.
///
/// 파서(mm→index 최근접)와 직렬화기(index→mm 문자열)가 이 단일 테이블을 공유해
/// 라운드트립 무손실을 보장한다. 종전엔 파서가 6단계 coarse bucket
/// (mm≤0.3→1, ≤0.5→2, ≤1.0→3)으로, 직렬화기가 16단계로 달라서 0.4mm→0.15mm,
/// 0.6mm→0.2mm 처럼 테두리 굵기가 변질됐다(IR index 는 안정이라 diff=0 이지만
/// 시각적으로 다른 굵기로 출력).
pub const BORDER_WIDTHS: [(f64, &str); 16] = [
    (0.1, "0.1"),
    (0.12, "0.12"),
    (0.15, "0.15"),
    (0.2, "0.2"),
    (0.25, "0.25"),
    (0.3, "0.3"),
    (0.4, "0.4"),
    (0.5, "0.5"),
    (0.6, "0.6"),
    (0.7, "0.7"),
    (1.0, "1.0"),
    (1.5, "1.5"),
    (2.0, "2.0"),
    (3.0, "3.0"),
    (4.0, "4.0"),
    (5.0, "5.0"),
];

/// mm 값에 가장 가까운 [`BORDER_WIDTHS`] 굵기 index(0~15)를 돌려준다(파서용).
pub fn border_width_index(mm: f64) -> u8 {
    BORDER_WIDTHS
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| (mm - a.0).abs().total_cmp(&(mm - b.0).abs()))
        .map(|(i, _)| i as u8)
        .unwrap_or(0)
}

/// 굵기 index(0~15)에 대응하는 mm 문자열을 돌려준다(직렬화기용). 범위를 벗어나면
/// 기본값 "0.1".
pub fn border_width_mm_str(index: u8) -> &'static str {
    BORDER_WIDTHS
        .get(index as usize)
        .map(|(_, s)| *s)
        .unwrap_or("0.1")
}

/// 원본 프로그램이 일반 글리프 폭 외에 지닌 조판 계약.
/// 파서가 확정하며 렌더러는 컨테이너 형식을 다시 판별하지 않는다.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum NativeFontProgram {
    HumanMyeongJo,
    HanyangSinMyeongJo,
}

/// 글꼴 정보 (HWPTAG_FACE_NAME)
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct Font {
    /// 원본 레코드 바이트 (라운드트립 보존용)
    pub raw_data: Option<Vec<u8>>,
    /// 글꼴 이름
    pub name: String,
    /// 글꼴 유형 (0: 알 수 없음, 1: TTF, 2: HFT)
    pub alt_type: u8,
    /// HWPX 부모 `<hh:font>`가 embedded font resource를 가리키는지 여부.
    pub is_embedded: bool,
    /// HWPX 부모 `<hh:font>`의 embedded binary item reference.
    pub bin_item_id_ref: String,
    /// HWPX package manifest에서 해소된 BinData storage ID.
    ///
    /// 원본 `binaryItemIDRef`는 round-trip을 위해 그대로 보존하고, renderer는 이
    /// 필드만 사용해 임베디드 font bytes를 찾는다.
    pub resolved_bin_data_id: Option<u16>,
    /// 대체 글꼴 이름
    pub alt_name: Option<String>,
    /// 글꼴 유형 정보 (HWP5 FACE_NAME type info 10바이트)
    pub type_info: Option<[u8; 10]>,
    /// 기본 글꼴 이름
    pub default_name: Option<String>,
    /// 문서의 명시 대체 글꼴 — 원본 글꼴 부재 시 대체될 글꼴 정보.
    /// HWP5 FACE_NAME의 대체 이름/별도 유형과 HWPX `<hh:substFont>`를
    /// 같은 계약으로 전달한다. HWP3 alt_name의 원 이름 추적과는 구분한다.
    pub subst_font: Option<SubstFont>,
    /// 원본 프로그램의 조판 출처. 문서의 글꼴 선언·자간을 바꾸거나
    /// 다른 저장 포맷의 원본 속성으로 직렬화하지 않는다.
    #[serde(skip)]
    pub native_program: Option<NativeFontProgram>,
}

/// 문서의 명시 대체 글꼴 (HWP5 FACE_NAME / HWPX `<hh:substFont>`)
///
/// 4개 속성을 모두 보존해 라운드트립 무손실을 보장한다. `font_type`/`is_embedded`/
/// `bin_item_id_ref` 는 부모 `<hh:font>` 의 같은 이름 속성과 독립적이다
/// (예: HFT 글꼴이 TTF 대체 글꼴을 가질 수 있음).
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct SubstFont {
    /// 대체 글꼴 이름
    pub face: String,
    /// 대체 글꼴 유형 (0: 알 수 없음, 1: TTF, 2: HFT)
    pub font_type: u8,
    /// 임베드 여부
    pub is_embedded: bool,
    /// 임베드 바이너리 아이템 ID 참조 (비임베드 시 빈 문자열; 항상 존재)
    pub bin_item_id_ref: String,
    /// HWPX package manifest에서 해소된 BinData storage ID.
    pub resolved_bin_data_id: Option<u16>,
}

/// 글자 모양 (HWPTAG_CHAR_SHAPE)
///
/// `Default` 는 [수동 구현](#impl-Default-for-CharShape)이다 — 파생하면 `relative_sizes` 가
/// 스펙 위반값 0 이 된다(#4141).
#[derive(Debug, Clone, serde::Serialize)]
pub struct CharShape {
    /// Explicit glyph paint; independent of font weight and advance metrics.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_paint: Option<super::text_paint::TextPaint>,
    /// 원본 레코드 바이트 (라운드트립 보존용, 있으면 직렬화 시 우선 사용)
    pub raw_data: Option<Vec<u8>>,
    /// 언어별 글꼴 ID 참조값 (한글, 영어, 한자, 일어, 기타, 기호, 사용자)
    pub font_ids: [u16; 7],
    /// 언어별 장평 (50%~200%)
    pub ratios: [u8; 7],
    /// 언어별 자간 (-50%~50%)
    pub spacings: [i8; 7],
    /// 언어별 상대 크기 (10%~250%)
    pub relative_sizes: [u8; 7],
    /// 언어별 글자 위치 (-100%~100%)
    pub char_offsets: [i8; 7],
    /// 기준 크기 (HWPUNIT, 0pt~4096pt)
    pub base_size: i32,
    /// 속성 비트 플래그
    pub attr: u32,
    /// 기울임 여부
    pub italic: bool,
    /// 진하게 여부
    pub bold: bool,
    /// 밑줄 종류
    pub underline_type: UnderlineType,
    /// 외곽선 종류
    pub outline_type: u8,
    /// 그림자 종류
    pub shadow_type: u8,
    /// 그림자 X 방향 오프셋 (-100~100%)
    pub shadow_offset_x: i8,
    /// 그림자 Y 방향 오프셋 (-100~100%)
    pub shadow_offset_y: i8,
    /// 글자 색
    pub text_color: ColorRef,
    /// 밑줄 색
    pub underline_color: ColorRef,
    /// 음영 색
    pub shade_color: ColorRef,
    /// 그림자 색
    pub shadow_color: ColorRef,
    /// 글자 테두리/배경 ID (5.0.2.1 이상)
    pub border_fill_id: u16,
    /// 취소선 색
    pub strike_color: ColorRef,
    /// 취소선 여부
    pub strikethrough: bool,
    /// 위/아래 첨자
    pub subscript: bool,
    pub superscript: bool,
    /// 양각 여부 (bit 13)
    pub emboss: bool,
    /// 음각 여부 (bit 14)
    pub engrave: bool,
    /// 강조점 종류 (bit 21-24, 0=없음, 1=● 2=○ 3=ˇ 4=˜ 5=･ 6=:)
    pub emphasis_dot: u8,
    /// 밑줄 모양 (bit 4-7, 표 27 선 종류: 0=실선, 1=긴점선, ...)
    pub underline_shape: u8,
    /// 취소선 모양 (bit 26-29, 표 27 선 종류)
    pub strike_shape: u8,
    /// 커닝 여부 (bit 30)
    pub kerning: bool,
    /// 글꼴에 어울리는 빈칸 사용 여부 (bit 25)
    pub use_font_space: bool,
}

/// `relative_sizes` 만 Rust 파생 기본값(0)이 아니라 **스펙 기본값 100** 이다. 나머지 필드는
/// 파생값과 같다.
///
/// # 왜 파생 Default 로는 안 되는가 (#4141)
///
/// OWPML 은 `relSz` 를 `xs:positiveInteger` minInclusive=10 / maxInclusive=250,
/// `default="100"` 으로 정의한다(`mydocs/manual/OWPML SCHEMA/Header XML schema.xml:716-728`).
/// **0 은 타입 수준에서 이미 불법이다.** 한컴은 실효 크기를 `기준 크기 × 상대크기%` 로
/// 해석하므로 0 이 저장되면 10pt 글자가 0.1pt 로 그려져 문서가 사실상 백지가 된다
/// (`samples/SO-SUEOP.hwp` 변환본 한컴 PDF 실측: 46쪽 10,604 span 전부 0.12pt).
///
/// 이 값을 채우지 않는 생성 경로가 여럿이다 — HWP3 변환(`parser/hwp3/mod.rs:526`, HWP3
/// 레코드에 상대크기 개념 자체가 없다), HWPX `charPr` 의 `relSz` 자식 부재와 id 갭
/// 채움(`parser/hwpx/header.rs:588`, `:848-858`), HML `RELSIZE` 부재
/// (`parser/hml/reader.rs:599-605`), HTML import. 세 라이터(HWP5·HWPX·HML)는 모두 가드 없이
/// IR 값을 그대로 방출한다. 기본값을 스펙에 맞추면 그 전부가 한 곳에서 해소된다.
///
/// HWP5 바이너리 파서는 이미 100 을 폴백한다(`parser/doc_info.rs:542-545`) — 파생 Default 의
/// 0 은 그 폴백과도 불일치였다.
///
/// # 장평 `ratios` (#4161)
///
/// OWPML `ratio` 는 default="100", `xs:positiveInteger` [50,200] 이라 파생값 0 은 타입
/// 수준에서 불법이고, HWP5 파서 폴백(`parser/doc_info.rs:528-532`)도 100 이다. 렌더러
/// 폭 경로는 전부 `ratio > 0.0` 폴백이라 0→100 전환의 자체 렌더 산출은 동일하며,
/// 저장 축(HWP5·HWPX·HML)의 스키마 불법값 방출만 사라진다.
///
/// # 왜 `base_size` 는 그대로 두는가
///
/// OWPML `height` 는 `xs:integer`(제약 없음, default=1000)라 0 이 스키마 합법이고,
/// 실표본에서 기본값 base_size 가 소비되는 사례가 없다(#4161 stage1 §5). 반면 1000 으로
/// 바꾸면 `doclang/adapter/inline.rs` 의 "폰트 정보 없음" sentinel, hidden-text 은닉
/// 판정(0pt→10pt), 무가드 레이아웃 소비(`renderer/style_resolver.rs:341`) 세 축의 계약이
/// 움직인다. "기본값 유래" 프로버넌스 설계가 필요한 별도 이슈로 남긴다.
///
/// # 음영색 sentinel (#4155)
///
/// `shade_color` 의 파생 기본값 0 은 **검정**이고, HWP5 라이터가 그대로 저장하면 한컴이
/// 글자마다 순검정 사각형을 칠해 본문 전체가 검정 막대가 된다(`samples/SO-SUEOP.hwp`
/// 변환본 한컴 PDF 실측: 3쪽에 줄 크기 검정 fill 65개, 원본은 글리프 크기 35개).
/// rhwp 자신은 이 결함을 볼 수 없다 — 렌더러가 검정을 "음영 없음" sentinel 로 읽는다.
///
/// 한컴은 "음영 없음"을 `0xFFFFFFFF` 로 쓴다 — 코퍼스 380건에서 22,189회, 검정은 0회다.
/// HWPX `shadeColor="none"` 과 한/글 HML `4294967295` 도 같은 값으로 수렴한다. 정의는
/// [`crate::model::color::NONE`] 하나이며, 세 라이터(HWP5·HWPX·HML)가 무수정으로 정합한다.
///
/// # 왜 필드를 전부 나열하는가
///
/// `CharShape` 에 필드가 추가되면 이 impl 이 컴파일 에러를 낸다. 새 필드의 기본값을 스펙과
/// 대조하도록 강제하는 장치다 — 조용한 표류를 막는다.
impl Default for CharShape {
    fn default() -> Self {
        Self {
            text_paint: None,
            raw_data: None,
            font_ids: [0; 7],
            // ↓ 파생값 0 은 OWPML 유효범위 50~200 밖 — positiveInteger 라 타입 수준 불법 (#4161)
            ratios: [100; 7],
            spacings: [0; 7],
            // ↓ 이 한 줄만 파생값과 다르다 (파생값 0 은 OWPML 유효범위 10~250 밖)
            relative_sizes: [100; 7],
            char_offsets: [0; 7],
            base_size: 0,
            attr: 0,
            italic: false,
            bold: false,
            underline_type: UnderlineType::None,
            outline_type: 0,
            shadow_type: 0,
            shadow_offset_x: 0,
            shadow_offset_y: 0,
            text_color: 0,
            underline_color: 0,
            // ↓ 파생값 0(검정)은 한컴이 본문을 검정 막대로 덮게 만든다 (#4155)
            shade_color: super::color::NONE,
            shadow_color: 0,
            border_fill_id: 0,
            strike_color: 0,
            strikethrough: false,
            subscript: false,
            superscript: false,
            emboss: false,
            engrave: false,
            emphasis_dot: 0,
            underline_shape: 0,
            strike_shape: 0,
            kerning: false,
            use_font_space: false,
        }
    }
}

/// CharShape 비교: raw_data 필드 제외 (라운드트립용 원본 바이트는 논리적 동일성과 무관)
impl PartialEq for CharShape {
    fn eq(&self, other: &Self) -> bool {
        self.text_paint == other.text_paint
            && self.font_ids == other.font_ids
            && self.ratios == other.ratios
            && self.spacings == other.spacings
            && self.relative_sizes == other.relative_sizes
            && self.char_offsets == other.char_offsets
            && self.base_size == other.base_size
            && self.attr == other.attr
            && self.italic == other.italic
            && self.bold == other.bold
            && self.underline_type == other.underline_type
            && self.outline_type == other.outline_type
            && self.shadow_type == other.shadow_type
            && self.shadow_offset_x == other.shadow_offset_x
            && self.shadow_offset_y == other.shadow_offset_y
            && self.text_color == other.text_color
            && self.underline_color == other.underline_color
            && self.shade_color == other.shade_color
            && self.shadow_color == other.shadow_color
            && self.border_fill_id == other.border_fill_id
            && self.strike_color == other.strike_color
            && self.strikethrough == other.strikethrough
            && self.subscript == other.subscript
            && self.superscript == other.superscript
            && self.emboss == other.emboss
            && self.engrave == other.engrave
            && self.emphasis_dot == other.emphasis_dot
            && self.underline_shape == other.underline_shape
            && self.strike_shape == other.strike_shape
            && self.kerning == other.kerning
            && self.use_font_space == other.use_font_space
    }
}

impl Eq for CharShape {}

impl CharShape {
    /// HWP 5 표 27의 선 종류만 글자 선 모양으로 인정한다.
    /// 한/글은 취소선이 없을 때도 사용 비트에 1, 모양에 15 등을 넣는다.
    pub(crate) fn is_character_line_shape_id(shape: u8) -> bool {
        shape <= 12
    }

    /// 기준 크기 스펙 상한(4096pt, HWPUNIT).
    pub const MAX_BASE_SIZE: i32 = 409_600;

    /// 조판이 쓰는 기준 크기(HWPUNIT).
    ///
    /// 스펙 범위(0pt~4096pt)를 벗어난 값은 0 으로 본다. 한/글 2020 은 `height="2000000000"`
    /// 글자 모양을 쓴 문서에서 그 글자를 그리지 않고, 쪽 수는 원본과 같으며 다른 글줄은
    /// 1pt 안에서만 움직인다(#10093). 범위 밖 값을 그대로 쓰면 글자 하나가 수천 km 높이가
    /// 되어 조판이 끝나지 않거나 WASM32 에서 할당 크기가 넘친다.
    ///
    /// 조판·그리기·은닉 판정은 이 값을 쓰고, 편집·저장·보고는 저장값(`base_size`)을 그대로
    /// 둔다 — 다시 저장해도 원본 값이 바뀌지 않는다.
    pub fn layout_base_size(&self) -> i32 {
        if (0..=Self::MAX_BASE_SIZE).contains(&self.base_size) {
            self.base_size
        } else {
            0
        }
    }
}

/// 밑줄 종류
#[derive(Debug, Clone, Copy, Default, PartialEq, serde::Serialize)]
pub enum UnderlineType {
    #[default]
    None,
    Bottom,
    Top,
    /// HWPX hh:underline의 가운데 선. 독립 취소선과 따로 편집·저장한다.
    Center,
}

/// 문단 머리 모양 종류 (attr1 bit 23~24)
#[derive(Debug, Clone, Copy, Default, PartialEq, serde::Serialize)]
pub enum HeadType {
    /// 없음
    #[default]
    None,
    /// 개요
    Outline,
    /// 번호
    Number,
    /// 글머리표
    Bullet,
}

/// 문단 모양 (HWPTAG_PARA_SHAPE)
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ParaShape {
    /// 원본 레코드 바이트 (라운드트립 보존용)
    pub raw_data: Option<Vec<u8>>,
    /// 속성1 비트 플래그
    pub attr1: u32,
    /// 왼쪽 여백
    pub margin_left: i32,
    /// 오른쪽 여백
    pub margin_right: i32,
    /// 들여쓰기/내어쓰기
    pub indent: i32,
    /// 문단 간격 위
    pub spacing_before: i32,
    /// 문단 간격 아래
    pub spacing_after: i32,
    /// 줄 간격
    pub line_spacing: i32,
    /// HWPX HwpUnitChar 분기에서 줄 간격에 CHAR 단위를 명시했는지 보존한다.
    /// default에서 복원한 간격 수치나 여백의 단위와 독립적인 저장 속성이다.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub hwpx_case_line_spacing_char: bool,
    /// 정렬 방식
    pub alignment: Alignment,
    /// 줄 간격 종류
    pub line_spacing_type: LineSpacingType,
    /// 탭 정의 ID 참조
    pub tab_def_id: u16,
    /// 번호/글머리표 ID 참조
    pub numbering_id: u16,
    /// 테두리/배경 ID 참조
    pub border_fill_id: u16,
    /// 문단 테두리 간격 (좌, 우, 상, 하)
    pub border_spacing: [i16; 4],
    /// 속성2 (5.0.1.7 이상)
    pub attr2: u32,
    /// 속성3 - 줄 간격 종류 확장 (5.0.2.5 이상)
    pub attr3: u32,
    /// 줄 간격 (5.0.2.5 이상, 이전 line_spacing 대체)
    pub line_spacing_v2: u32,
    /// 문단 머리 모양 종류 (attr1 bit 23~24)
    pub head_type: HeadType,
    /// 문단 수준 (0~6 → 1~7수준, attr1 bit 25~27)
    pub para_level: u8,
    /// [#4898] HWPX 원본이 `hp:switch` 없이 여백·줄간격을 평문으로 적었는지 보존한다.
    /// 평문 고정 줄간격은 switch와 다른 저장 계약이므로 원본 표기를 유지한다.
    /// 평문 여백의 패키지 버전별 단위는 아래 출처와 함께 보존한다.
    pub hwpx_plain_para_margin: bool,
    /// 패키지 xmlVersion 1.4 이상에서 평문 여백이 물리 HWPUNIT인지 보존한다.
    /// 이전 버전은 저장값이 이미 공통 IR 단위이므로 직렬화에서도 절반으로 줄이지 않는다.
    pub hwpx_plain_para_margin_physical: bool,
    /// 구판 자체 변환본의 저장 줄을 인증할 때만 쓰는 fallback 원본 값.
    /// 현재 case의 단위를 덮어쓰지 않으며 직렬화·논리적 동등성에는 참여하지 않는다.
    /// 순서는 왼쪽·오른쪽·들여쓰기이며 HWP 저장 단위와 단위 표지를 그대로 보존한다.
    #[serde(skip)]
    pub hwpx_default_horizontal_margins: Option<[i32; 3]>,
    /// [#1986] HWPX breakSetting@breakLatinWord 원문 보존
    /// (BREAK_WORD/KEEP_WORD/HYPHENATION). 파서 미수집 시 None → 직렬화 기본값
    /// KEEP_WORD. 값이 3가지라 attr1 비트 인코딩 대신 원문 보존으로 무손실 방출.
    /// 꼬리말·표셀 등 재계산 경로에서 줄나눔이 달라져 레이아웃이 갈리는 것을 막는다.
    pub break_latin_word: Option<String>,
}

/// [#6875] 문단 줄바꿈 방식("한 줄로 입력") — HWP5 ParaShape `attr2` bits 0-1 ↔
/// OWPML `hh:breakSetting@lineWrap`.
///
/// 값 대응은 셀 줄바꿈(#4898, LIST_HEADER bit 19-20)과 같은 열거 순서다:
/// `0`=BREAK · `1`=SQUEEZE · `2`=KEEP. 한컴 변환본으로 1↔SQUEEZE 를 확인했다.
pub const PARA_ATTR2_LINE_WRAP_MASK: u32 = 0x03;

/// The per-paragraph checked state of a checkable bullet (HWP5 attr2 bit 7).
pub const PARA_ATTR2_CHECKED_BULLET: u32 = 1 << 7;

/// OWPML `lineWrap` 문자열 → `attr2` bits 0-1 값. 모르는 값은 BREAK(0).
pub fn para_line_wrap_bits(value: &str) -> u32 {
    match value {
        "SQUEEZE" => 1,
        "KEEP" => 2,
        _ => 0,
    }
}

/// `attr2` bits 0-1 → OWPML `lineWrap` 문자열. 3(정의되지 않음)은 BREAK.
pub fn para_line_wrap_str(attr2: u32) -> &'static str {
    match attr2 & PARA_ATTR2_LINE_WRAP_MASK {
        1 => "SQUEEZE",
        2 => "KEEP",
        _ => "BREAK",
    }
}

impl ParaShape {
    /// 편집으로 줄 간격이 달라지면 원본 HwpUnitChar 분기의 단위를 새 값에 상속하지 않는다.
    pub(crate) fn set_line_spacing(&mut self, value: i32, kind: LineSpacingType) {
        if self.line_spacing != value || self.line_spacing_type != kind {
            self.hwpx_case_line_spacing_char = false;
            self.line_spacing = value;
            self.line_spacing_type = kind;
        }
    }
}

/// ParaShape 비교: raw_data 필드 제외 (라운드트립용 원본 바이트는 논리적 동일성과 무관)
impl PartialEq for ParaShape {
    fn eq(&self, other: &Self) -> bool {
        self.attr1 == other.attr1
            && self.margin_left == other.margin_left
            && self.margin_right == other.margin_right
            && self.indent == other.indent
            && self.spacing_before == other.spacing_before
            && self.spacing_after == other.spacing_after
            && self.line_spacing == other.line_spacing
            && self.hwpx_case_line_spacing_char == other.hwpx_case_line_spacing_char
            && self.alignment == other.alignment
            && self.line_spacing_type == other.line_spacing_type
            && self.tab_def_id == other.tab_def_id
            && self.numbering_id == other.numbering_id
            && self.border_fill_id == other.border_fill_id
            && self.border_spacing == other.border_spacing
            && self.attr2 == other.attr2
            && self.attr3 == other.attr3
            && self.line_spacing_v2 == other.line_spacing_v2
            && self.head_type == other.head_type
            && self.para_level == other.para_level
            && self.break_latin_word == other.break_latin_word
    }
}

impl Eq for ParaShape {}

/// 문단 번호·개요 수준 수. 한/글은 1~10수준을 쓴다(HWP 5.1 번호 레코드의 8~10수준 확장,
/// HWPX `hh:paraHead` level 1~10).
pub const NUMBERING_LEVELS: usize = 10;

/// 문단 번호 정의 (HWPTAG_NUMBERING)
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct Numbering {
    /// 원본 레코드 바이트 (라운드트립 보존용)
    pub raw_data: Option<Vec<u8>>,
    /// 수준별(1~10) 문단 머리 정보
    pub heads: [NumberingHead; NUMBERING_LEVELS],
    /// 수준별 번호 형식 문자열
    pub level_formats: [String; NUMBERING_LEVELS],
    /// 시작 번호
    pub start_number: u16,
    /// 수준별 시작 번호
    pub level_start_numbers: [u32; NUMBERING_LEVELS],
    /// HWPX `<hh:numbering>` 의 자식 `<hh:paraHead>` 영역 원본 XML
    /// (여는/닫는 태그 사이 그대로). HWPX 는 수준 값 외에 checkable 등 모델에 없는
    /// 속성도 가지므로, 무손실 라운드트립을 위해 원본 구간을 그대로 보존해 splice 한다.
    /// HWP5 바이너리 경로 등 원본 XML 이 없으면 `None` → 모델 값으로 쓴다.
    pub raw_para_heads: Option<String>,
}

/// 문단 머리 정보 (표 41)
#[derive(Debug, Clone, Copy, Default, serde::Serialize)]
pub struct NumberingHead {
    /// 속성 (정렬, 너비 따름, 자동 내어쓰기 등)
    pub attr: u32,
    /// 너비 보정값
    pub width_adjust: i16,
    /// 본문과의 거리
    pub text_distance: i16,
    /// 글자 모양 아이디 참조
    pub char_shape_id: u32,
    /// 번호 형식 코드 (표 43, attr bit 5~8에서 추출)
    pub number_format: u8,
}

/// 글머리표 정의 (HWPTAG_BULLET, 표 44, 24바이트)
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct Bullet {
    /// 원본 레코드 바이트 (라운드트립 보존용)
    pub raw_data: Option<Vec<u8>>,
    /// 속성 (정렬, 너비 따름, 자동 내어쓰기 등)
    pub attr: u32,
    /// 너비 보정값
    pub width_adjust: i16,
    /// 본문과의 거리
    pub text_distance: i16,
    /// 글자 모양 아이디 참조 (문단 머리 정보 12바이트의 마지막 4바이트)
    pub char_shape_id: u32,
    /// 글머리표 문자 (●, ■, ▶ 등)
    pub bullet_char: char,
    /// HWP의 그림 사용 여부 또는 HWPX의 정규화한 그림 ID. 실제 참조는 `image_reference()`로 읽는다.
    pub image_bullet: i32,
    /// HWPX에서 그림 사용을 표시했지만 실제 그림 참조가 없는 원본 속성이다.
    #[serde(skip_serializing)]
    pub hwpx_image_without_ref: bool,
    /// 이미지 글머리 데이터 (대비, 밝기, 효과, ID)
    pub image_data: [u8; 4],
    /// 체크 글머리표 문자
    pub check_bullet_char: char,
    /// HWPX `<hh:bullet>` 자식 `<hh:paraHead>`(+`<hh:img>`) 원본 구간 (무손실 splice 용).
    /// align/useInstWidth/autoIndent/textOffsetType/checkable 등 7수준 필드로 표현
    /// 못하는 HWPX 전용 속성 보존. [#2790]
    pub raw_para_head: Option<String>,
}

impl Bullet {
    /// HWP의 그림 사용 값과 그림 데이터에 저장된 BinData 순번은 서로 다르다.
    /// HWPX에서 읽은 `image_bullet`은 매니페스트를 정규화한 BinData 순번이다.
    pub fn image_reference(&self) -> Option<u16> {
        if self.image_bullet <= 0 {
            return None;
        }
        if self.raw_para_head.is_none() {
            return (self.image_data[3] != 0).then_some(u16::from(self.image_data[3]));
        }
        u16::try_from(self.image_bullet).ok().filter(|id| *id > 0)
    }
}

/// 텍스트 정렬 방식
#[derive(Debug, Clone, Copy, Default, PartialEq, serde::Serialize)]
pub enum Alignment {
    #[default]
    Justify,
    Left,
    Right,
    Center,
    Distribute,
    Split,
}

/// 줄 간격 종류
#[derive(Debug, Clone, Copy, Default, PartialEq, serde::Serialize)]
pub enum LineSpacingType {
    #[default]
    Percent,
    Fixed,
    SpaceOnly,
    Minimum,
}

/// 탭 정의 (HWPTAG_TAB_DEF)
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct TabDef {
    /// 원본 레코드 바이트 (라운드트립 보존용)
    pub raw_data: Option<Vec<u8>>,
    /// 속성 비트 플래그
    pub attr: u32,
    /// 탭 항목 리스트
    pub tabs: Vec<TabItem>,
    /// 왼쪽 끝 자동 탭 유무
    pub auto_tab_left: bool,
    /// 오른쪽 끝 자동 탭 유무
    pub auto_tab_right: bool,
}

/// 탭 항목
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct TabItem {
    /// 탭 위치
    pub position: HwpUnit,
    /// HwpUnitChar 분기의 이 탭 위치에 CHAR가 명시된 경우에만 보존한다.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub hwpx_case_position_char: bool,
    /// 탭 종류 (0: 왼쪽, 1: 오른쪽, 2: 가운데, 3: 소수점)
    pub tab_type: u8,
    /// 채움 종류
    pub fill_type: u8,
}

impl PartialEq for TabItem {
    fn eq(&self, other: &Self) -> bool {
        self.position == other.position
            && self.hwpx_case_position_char == other.hwpx_case_position_char
            && self.tab_type == other.tab_type
            && self.fill_type == other.fill_type
    }
}
impl Eq for TabItem {}

impl PartialEq for TabDef {
    fn eq(&self, other: &Self) -> bool {
        self.auto_tab_left == other.auto_tab_left
            && self.auto_tab_right == other.auto_tab_right
            && self.tabs == other.tabs
    }
}
impl Eq for TabDef {}

/// 스타일 (HWPTAG_STYLE)
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct Style {
    /// 원본 레코드 바이트 (라운드트립 보존용)
    pub raw_data: Option<Vec<u8>>,
    /// 한글 스타일 이름
    pub local_name: String,
    /// 영문 스타일 이름
    pub english_name: String,
    /// 스타일 종류 (0: 문단, 1: 글자) — 표 47/48
    pub style_type: u8,
    /// 다음 스타일 ID
    pub next_style_id: u8,
    /// [Task #1058 후속] 언어 아이디 (INT16, default 1042=한국어).
    /// 한컴 spec 표 47 의 next_style_id 다음 필드. 누락 시 ps_id/cs_id 가
    /// 2 byte 앞당겨져 한컴이 잘못된 ParaShape 적용. footnote-01 의 정답지
    /// 비교로 입증 — rhwp 의 style record size=28 vs 정답지 size=32 (4 byte 누락).
    pub lang_id: i16,
    /// 문단 모양 ID 참조
    pub para_shape_id: u16,
    /// 글자 모양 ID 참조
    pub char_shape_id: u16,
    /// [Task #2839] 양식(폼) 필드 잠금 여부 (HWPX `lockForm`).
    /// 파서가 값을 읽지 않고 시리얼라이저가 "0" 을 하드코딩해 원본이 항상
    /// 잠금 해제 상태로 바뀌던 결함 수정.
    pub lock_form: bool,
}

/// 테두리/배경 (HWPTAG_BORDER_FILL)
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct BorderFill {
    /// 원본 레코드 바이트 (라운드트립 보존용)
    pub raw_data: Option<Vec<u8>>,
    /// 속성 비트 플래그
    pub attr: u16,
    /// 4방향 테두리선 (좌, 우, 상, 하)
    pub borders: [BorderLine; 4],
    /// 대각선
    pub diagonal: DiagonalLine,
    /// 중심선 방향
    pub center_line: CenterLine,
    /// 채우기 정보
    pub fill: Fill,
    /// 3차원 효과 (HWPX borderFill@threeD)
    pub three_d: bool,
    /// 표 참조 문맥의 자동 분할 경계선 별도 설정(HWPX breakCellSeparateLine).
    /// 선 종류·굵기·색은 diagonal을 사용하며 네 변·중심선과 구분한다.
    pub break_cell_separate_line: bool,
}

/// 중심선 방향 (HWPX borderFill@centerLine)
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize)]
pub enum CenterLine {
    /// 없음
    #[default]
    None,
    /// HWPX `VERTICAL` 값. 한컴 2024 기준으로는 셀 중앙 가로선으로 표시된다.
    Vertical,
    /// HWPX `HORIZONTAL` 값. 한컴 2024 기준으로는 셀 중앙 세로선으로 표시된다.
    Horizontal,
    /// 가로+세로 중심선
    Cross,
}

impl CenterLine {
    pub fn from_hwp_attr(attr: u16) -> Self {
        if attr & (1 << 13) == 0 {
            return Self::None;
        }
        let slash_crooked = attr & (1 << 8) != 0;
        let backslash_crooked = attr & (1 << 10) != 0;
        match (slash_crooked, backslash_crooked) {
            (true, false) => Self::Vertical,
            (false, true) => Self::Horizontal,
            _ => Self::Cross,
        }
    }

    pub fn from_hwpx(value: &str) -> Self {
        match value {
            "VERTICAL" => Self::Vertical,
            "HORIZONTAL" => Self::Horizontal,
            "CROSS" => Self::Cross,
            _ => Self::None,
        }
    }

    pub fn hwp_attr_bits(self) -> u16 {
        match self {
            Self::None => 0,
            Self::Vertical => (1 << 13) | (0x03 << 8),
            Self::Horizontal => (1 << 13) | (1 << 10),
            Self::Cross => (1 << 13) | (0x03 << 8) | (1 << 10),
        }
    }

    pub fn hwp_binary_attr_bits(self) -> u16 {
        match self {
            Self::None => 0,
            Self::Vertical => (1 << 13) | (0x03 << 8),
            Self::Horizontal => (1 << 13) | (1 << 10),
            Self::Cross => (1 << 13) | (0x03 << 8) | (1 << 10),
        }
    }

    pub fn as_hwpx(self) -> &'static str {
        match self {
            Self::None => "NONE",
            Self::Vertical => "VERTICAL",
            Self::Horizontal => "HORIZONTAL",
            Self::Cross => "CROSS",
        }
    }
}

/// 테두리선 정보
#[derive(Debug, Clone, Copy, Default, PartialEq, serde::Serialize)]
pub struct BorderLine {
    /// 선 종류
    pub line_type: BorderLineType,
    /// 선 굵기 인덱스
    pub width: u8,
    /// 선 색상
    pub color: ColorRef,
}

/// 테두리선 종류 (HWP 스펙 표 27)
/// 0=선없음, 1=실선, 2=파선, 3=점선, ...
#[derive(Debug, Clone, Copy, Default, PartialEq, serde::Serialize)]
pub enum BorderLineType {
    /// 선 없음 (0)
    None,
    /// 실선 (1)
    #[default]
    Solid,
    /// 파선 (2)
    Dash,
    /// 점선 (3)
    Dot,
    /// 일점 쇄선 (4)
    DashDot,
    /// 이점 쇄선 (5)
    DashDotDot,
    /// 긴 파선 (6)
    LongDash,
    /// 원형 파선 (7)
    Circle,
    /// 이중선 (8)
    Double,
    /// 가는선-굵은선 이중선 (9)
    ThinThickDouble,
    /// 굵은선-가는선 이중선 (10)
    ThickThinDouble,
    /// 가는선-굵은선-가는선 삼중선 (11)
    ThinThickThinTriple,
    /// 물결선 (12)
    Wave,
    /// 이중 물결선 (13)
    DoubleWave,
    /// 3D (14)
    Thick3D,
    /// 3D 반전 (15)
    Thick3DReverse,
    /// 3D 가는선 (16)
    Thin3D,
    /// 3D 가는선 반전 (17)
    Thin3DReverse,
}

/// Native cell dot-border metrics, in PDF points. Hancom 2020 Print quantizes
/// the repeat on its 600dpi device grid. Keep independently measured widths
/// explicit: unqualified widths must not authenticate a PDF paint conversion.
pub(crate) fn cell_dot_metrics_pt(width: u8) -> Option<([f64; 2], f64)> {
    let ticks = match width {
        3 => [7., 10., 5.],    // 0.2mm
        5 => [10., 15., 7.],   // 0.3mm
        7 => [17., 25., 12.],  // 0.5mm
        11 => [52., 78., 35.], // 1.5mm
        _ => return None,
    };
    let [ink, gap, stroke] = ticks.map(|v| v * 72. / 600.);
    Some(([ink, gap], stroke))
}

/// 대각선 정보
#[derive(Debug, Clone, Copy, Default, PartialEq, serde::Serialize)]
pub struct DiagonalLine {
    /// 대각선 선 종류 코드. BorderLineType의 HWP/HWPX 코드와 같은 값을 사용한다.
    pub diagonal_type: u8,
    /// 대각선 굵기
    pub width: u8,
    /// 대각선 색상
    pub color: ColorRef,
}

/// 채우기 정보
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct Fill {
    /// 채우기 종류
    pub fill_type: FillType,
    /// 단색 채우기
    pub solid: Option<SolidFill>,
    /// 그러데이션 채우기
    pub gradient: Option<GradientFill>,
    /// 이미지 채우기
    pub image: Option<ImageFill>,
    /// 채우기 불투명도 (0=완전투명/미설정, 255=불투명)
    pub alpha: u8,
}

/// 채우기 종류
#[derive(Debug, Clone, Copy, Default, PartialEq, serde::Serialize)]
pub enum FillType {
    #[default]
    None,
    Solid,
    Image,
    Gradient,
}

/// 단색 채우기
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize)]
pub struct SolidFill {
    /// 배경색
    pub background_color: ColorRef,
    /// 무늬색
    pub pattern_color: ColorRef,
    /// 무늬 종류. HWP 저장값 그대로이며 0~5가 무늬, -1과 그 밖의 값은 무늬 없음이다
    /// ([`HatchStyle`]).
    pub pattern_type: i32,
}

impl Default for SolidFill {
    fn default() -> Self {
        Self {
            background_color: 0,
            pattern_color: 0,
            pattern_type: HatchStyle::NONE,
        }
    }
}

impl SolidFill {
    /// 그릴 무늬. 무늬 없음이면 `None`.
    pub fn hatch(&self) -> Option<HatchStyle> {
        HatchStyle::from_pattern_type(self.pattern_type)
    }
}

/// 채우기 무늬 종류.
///
/// HWP 5.0 표 29는 1~6으로 적지만 한컴은 0~5로 저장하고 그린다(한컴 2024 Print,
/// `hwp_spec_errata.md` 참조). 변형 이름은 그리는 모양을 따른다. OWPML `hatchStyle`의
/// `SLASH`·`BACK_SLASH`는 이름과 반대 방향으로 그려지므로 [`HatchStyle::owpml_name`]으로만
/// 대응시킨다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HatchStyle {
    /// 0 ─ 가로줄
    Horizontal,
    /// 1 │ 세로줄
    Vertical,
    /// 2 ＼ 왼쪽 위에서 오른쪽 아래로 내려가는 빗금
    Falling,
    /// 3 ／ 왼쪽 아래에서 오른쪽 위로 올라가는 빗금
    Rising,
    /// 4 ＋ 가로·세로 격자
    Cross,
    /// 5 × 빗금 격자
    DiagonalCross,
}

impl HatchStyle {
    /// 무늬 없음 저장값.
    pub const NONE: i32 = -1;

    pub fn from_pattern_type(value: i32) -> Option<Self> {
        Some(match value {
            0 => Self::Horizontal,
            1 => Self::Vertical,
            2 => Self::Falling,
            3 => Self::Rising,
            4 => Self::Cross,
            5 => Self::DiagonalCross,
            _ => return None,
        })
    }

    pub fn pattern_type(self) -> i32 {
        self as i32
    }

    /// 한컴이 HWP를 HWPX로 저장할 때 쓰는 `hatchStyle` 값.
    pub fn owpml_name(self) -> &'static str {
        match self {
            Self::Horizontal => "HORIZONTAL",
            Self::Vertical => "VERTICAL",
            Self::Falling => "SLASH",
            Self::Rising => "BACK_SLASH",
            Self::Cross => "CROSS",
            Self::DiagonalCross => "CROSS_DIAGONAL",
        }
    }

    pub fn from_owpml_name(name: &str) -> Option<Self> {
        Some(match name {
            "HORIZONTAL" => Self::Horizontal,
            "VERTICAL" => Self::Vertical,
            "SLASH" => Self::Falling,
            "BACK_SLASH" => Self::Rising,
            "CROSS" => Self::Cross,
            "CROSS_DIAGONAL" => Self::DiagonalCross,
            _ => return None,
        })
    }
}

/// 그러데이션 채우기
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct GradientFill {
    /// 유형 (1: 줄무늬, 2: 원형, 3: 원뿔형, 4: 사각형)
    pub gradient_type: i16,
    /// 기울임 (시작 각)
    pub angle: i16,
    /// 가로 중심
    pub center_x: i16,
    /// 세로 중심
    pub center_y: i16,
    /// 번짐 정도 (0~100)
    pub blur: i16,
    /// 번짐 중심 (0~100)
    pub step_center: u8,
    /// 색상 목록
    pub colors: Vec<ColorRef>,
    /// 색상 위치 목록
    pub positions: Vec<i32>,
}

/// 이미지 채우기
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct ImageFill {
    /// 채우기 유형
    pub fill_mode: ImageFillMode,
    /// HWP5 이진 `FILL_INFO` 의 **첫 바이트** — 화면 `contrast` 다. [`Self::display_brightness_contrast`] 참조.
    pub brightness: i8,
    /// HWP5 이진 `FILL_INFO` 의 **둘째 바이트** — 화면 `bright` 다. [`Self::display_brightness_contrast`] 참조.
    pub contrast: i8,
    /// 그림 효과
    pub effect: u8,
    /// BinData ID 참조
    pub bin_data_id: u16,
}

impl ImageFill {
    /// 화면·HWPX 속성 순서의 `(bright, contrast)`.
    ///
    /// `ImageFill` 의 두 필드는 **HWP5 이진 `FILL_INFO` 의 저장 순서**를 그대로 담는다.
    /// 그 순서는 HWPX 속성 이름과 반대다 — 이진 1번 바이트가 HWPX `contrast`, 2번
    /// 바이트가 HWPX `bright` 다. `#6895` 에서 한/글 오라클로 확인했다:
    ///
    /// ```text
    ///   원본 HWPX               bright="50"  contrast="-15"
    ///   한/글이 HWP5 로 저장     이진 1번 = -15 · 2번 = 50
    ///   한/글이 다시 HWPX 로     bright="50"  contrast="-15"   (보존)
    /// ```
    ///
    /// 그래서 **화면·HWPX 로 나갈 때는 반드시 이 함수를 거친다.** 필드를 곧바로
    /// 쓰면 두 값이 뒤바뀐다(저장마다 뒤집히고, 칸 배경 그림은 색조가 반대로 그려졌다).
    /// [`crate::renderer::render_tree::PageBackgroundImage::display_brightness_contrast`]
    /// 와 같은 계약이다.
    pub const fn display_brightness_contrast(&self) -> (i8, i8) {
        (self.contrast, self.brightness)
    }
}

/// 이미지 채우기 유형
#[derive(Debug, Clone, Copy, Default, PartialEq, serde::Serialize)]
pub enum ImageFillMode {
    #[default]
    TileAll,
    TileHorzTop,
    TileHorzBottom,
    TileVertLeft,
    TileVertRight,
    FitToSize,
    /// HWPX `imgBrush mode="ZOOM"` — 영역에 맞춰 종횡비를 지키며 축소(#6310).
    Zoom,
    Total,
    Center,
    CenterTop,
    CenterBottom,
    LeftCenter,
    LeftTop,
    LeftBottom,
    RightCenter,
    RightTop,
    RightBottom,
    None,
}

/// 테두리 선 정보 (그리기 개체용)
#[derive(Debug, Clone, Copy, Default, serde::Serialize)]
pub struct ShapeBorderLine {
    /// 선 색상
    pub color: ColorRef,
    /// 선 굵기 (HWPUNIT, INT32)
    pub width: i32,
    /// 속성 비트 플래그
    pub attr: u32,
    /// 아웃라인 스타일 (0: normal, 1: outer, 2: inner)
    pub outline_style: u8,
    /// 선 투명도 (0=불투명 ~ 255=투명). HWP는 SHAPE_COMPONENT의 인스턴스 ID 다음 바이트,
    /// HWPX는 `lineShape@alpha` 정수다(한컴 12.30의 개체 속성 > 투명도 설정).
    pub alpha: u8,
}

/// 글자 모양 수정 사항 (None이면 해당 속성 변경 안 함)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CharShapeMods {
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub underline: Option<bool>,
    pub strikethrough: Option<bool>,
    pub font_id: Option<u16>,
    pub base_size: Option<i32>,
    pub text_color: Option<super::ColorRef>,
    pub shade_color: Option<super::ColorRef>,
    /// 밑줄 종류 (underline bool보다 우선)
    pub underline_type: Option<UnderlineType>,
    pub underline_color: Option<super::ColorRef>,
    pub outline_type: Option<u8>,
    pub shadow_type: Option<u8>,
    pub shadow_color: Option<super::ColorRef>,
    pub shadow_offset_x: Option<i8>,
    pub shadow_offset_y: Option<i8>,
    pub strike_color: Option<super::ColorRef>,
    /// 아래첨자 (superscript와 상호 배타)
    pub subscript: Option<bool>,
    /// 위첨자 (subscript와 상호 배타)
    pub superscript: Option<bool>,
    /// 언어별 장평 (50~200%)
    pub ratios: Option<[u8; 7]>,
    /// 언어별 자간 (-50~50%)
    pub spacings: Option<[i8; 7]>,
    /// 언어별 상대 크기 (10~250%)
    pub relative_sizes: Option<[u8; 7]>,
    /// 언어별 글자 위치 (-100~100%)
    pub char_offsets: Option<[i8; 7]>,
    /// 양각
    pub emboss: Option<bool>,
    /// 음각
    pub engrave: Option<bool>,
    /// 언어별 개별 글꼴 ID (7개: 한글/영문/한자/일어/기타/기호/사용자)
    pub font_ids: Option<[u16; 7]>,
    /// 변경하려는 언어 슬롯만 지정한다. None인 슬롯은 각 글자 모양의 기존 값을 유지한다.
    pub font_slot_ids: Option<[Option<u16>; 7]>,
    /// 글꼴 이름 (`fontName`). 모양에 직접 적용하지 않고, `DocumentCore::resolve_font_name_mods` 가
    /// 적용 전에 문서 글꼴 목록에서 찾거나 등록해 `font_ids` 로 바꾼다.
    pub font_name: Option<String>,
    /// 글자 테두리/배경 ID (1-based, 0=없음)
    pub border_fill_id: Option<u16>,
    /// 강조점 종류 (0~6)
    pub emphasis_dot: Option<u8>,
    /// 밑줄 모양 (0~10, 표 27 선 종류)
    pub underline_shape: Option<u8>,
    /// 취소선 모양 (0~10, 표 27 선 종류)
    pub strike_shape: Option<u8>,
    /// 커닝 여부
    pub kerning: Option<bool>,
}

impl CharShapeMods {
    /// 기존 CharShape에 수정사항을 적용한 새 CharShape를 반환한다.
    pub fn apply_to(&self, base: &CharShape) -> CharShape {
        let mut cs = base.clone();
        // 수정된 CharShape는 원본 바이트와 달라지므로 raw_data 무효화
        cs.raw_data = None;
        if let Some(v) = self.bold {
            cs.bold = v;
        }
        if let Some(v) = self.italic {
            cs.italic = v;
        }
        if let Some(v) = self.underline {
            cs.underline_type = if v {
                UnderlineType::Bottom
            } else {
                UnderlineType::None
            };
        }
        if let Some(id) = self.font_id {
            // 모든 언어에 동일한 글꼴 ID 적용
            for fid in &mut cs.font_ids {
                *fid = id;
            }
        }
        if let Some(v) = self.base_size {
            cs.base_size = v;
        }
        if let Some(v) = self.text_color {
            cs.text_color = v;
        }
        if let Some(v) = self.shade_color {
            cs.shade_color = v;
        }
        // underline_type이 있으면 underline bool보다 우선
        if let Some(v) = self.underline_type {
            cs.underline_type = v;
        }
        if let Some(v) = self.underline_color {
            cs.underline_color = v;
        }
        if let Some(v) = self.outline_type {
            cs.outline_type = v;
        }
        if let Some(v) = self.shadow_type {
            cs.shadow_type = v;
        }
        if let Some(v) = self.shadow_color {
            cs.shadow_color = v;
        }
        if let Some(v) = self.shadow_offset_x {
            cs.shadow_offset_x = v;
        }
        if let Some(v) = self.shadow_offset_y {
            cs.shadow_offset_y = v;
        }
        if let Some(v) = self.strike_color {
            cs.strike_color = v;
        }
        // subscript/superscript: 상호 배타
        if let Some(v) = self.superscript {
            cs.superscript = v;
            if v {
                cs.subscript = false;
            }
        }
        if let Some(v) = self.subscript {
            cs.subscript = v;
            if v {
                cs.superscript = false;
            }
        }
        if let Some(v) = self.ratios {
            cs.ratios = v;
        }
        if let Some(v) = self.spacings {
            cs.spacings = v;
        }
        if let Some(v) = self.relative_sizes {
            cs.relative_sizes = v;
        }
        if let Some(v) = self.char_offsets {
            cs.char_offsets = v;
        }
        // emboss/engrave: 상호 배타
        if let Some(v) = self.emboss {
            cs.emboss = v;
            if v {
                cs.engrave = false;
            }
        }
        if let Some(v) = self.engrave {
            cs.engrave = v;
            if v {
                cs.emboss = false;
            }
        }
        if let Some(ids) = self.font_ids {
            cs.font_ids = ids;
        }
        if let Some(ids) = self.font_slot_ids {
            for (target, value) in cs.font_ids.iter_mut().zip(ids) {
                if let Some(id) = value {
                    *target = id;
                }
            }
        }
        if let Some(v) = self.border_fill_id {
            cs.border_fill_id = v;
        }
        if let Some(v) = self.emphasis_dot {
            cs.emphasis_dot = v;
        }
        if let Some(v) = self.underline_shape {
            cs.underline_shape = v;
        }
        if let Some(v) = self.strike_shape {
            cs.strike_shape = v;
        }
        if let Some(enabled) = self.strikethrough {
            cs.strikethrough = enabled;
            // 명시한 모양까지 적용한 뒤, 켠 취소선에 유효한 선이 없을 때만 실선으로 저장한다.
            if enabled && !CharShape::is_character_line_shape_id(cs.strike_shape) {
                cs.strike_shape = 0;
            }
        }
        if let Some(v) = self.kerning {
            cs.kerning = v;
        }
        cs
    }
}

/// 문단 모양 수정 사항 (None이면 해당 속성 변경 안 함)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ParaShapeMods {
    pub alignment: Option<Alignment>,
    pub line_spacing: Option<i32>,
    pub line_spacing_type: Option<LineSpacingType>,
    pub indent: Option<i32>,
    pub margin_left: Option<i32>,
    pub margin_right: Option<i32>,
    pub spacing_before: Option<i32>,
    pub spacing_after: Option<i32>,
    // 확장 탭 속성
    pub head_type: Option<HeadType>,
    pub para_level: Option<u8>,
    pub widow_orphan: Option<bool>,
    pub keep_with_next: Option<bool>,
    pub keep_lines: Option<bool>,
    pub page_break_before: Option<bool>,
    pub font_line_height: Option<bool>,
    pub single_line: Option<bool>,
    pub auto_space_kr_en: Option<bool>,
    pub auto_space_kr_num: Option<bool>,
    pub vertical_align: Option<u8>,
    // 줄바꿈 모드
    pub english_break_unit: Option<u8>, // 0=단어, 1=하이픈, 2=글자
    pub korean_break_unit: Option<u8>,  // 0=어절, 1=글자
    // 탭 설정 탭 속성
    pub tab_def_id: Option<u16>,
    // 번호/글머리표 ID
    pub numbering_id: Option<u16>,
    // 테두리/배경 탭 속성
    pub border_fill_id: Option<u16>,
    pub border_spacing: Option<[i16; 4]>,
    pub border_connect: Option<bool>,
    pub border_ignore_margin: Option<bool>,
}

/// HWPX `breakLatinWord`의 라틴 줄나눔 단위를 HWP5 속성 비트 값으로 바꾼다.
pub(crate) fn latin_break_unit_from_hwpx(value: &str) -> u32 {
    match value {
        "HYPHENATION" => 1,
        "BREAK_WORD" => 2,
        _ => 0,
    }
}

impl ParaShapeMods {
    /// 기존 ParaShape에 수정사항을 적용한 새 ParaShape를 반환한다.
    pub fn apply_to(&self, base: &ParaShape) -> ParaShape {
        let mut ps = base.clone();
        // 수정된 ParaShape는 원본 바이트와 달라지므로 raw_data 무효화
        ps.raw_data = None;
        ps.hwpx_default_horizontal_margins = None;
        if let Some(v) = self.alignment {
            ps.alignment = v;
        }
        ps.set_line_spacing(
            self.line_spacing.unwrap_or(base.line_spacing),
            self.line_spacing_type.unwrap_or(base.line_spacing_type),
        );
        if let Some(v) = self.indent {
            ps.indent = v;
        }
        if let Some(v) = self.margin_left {
            ps.margin_left = v;
        }
        if let Some(v) = self.margin_right {
            ps.margin_right = v;
        }
        if let Some(v) = self.spacing_before {
            ps.spacing_before = v;
        }
        if let Some(v) = self.spacing_after {
            ps.spacing_after = v;
        }
        // 확장 탭: 구조체 필드 + attr1/attr2 비트 동기화
        fn set_bit(val: &mut u32, bit: u32, on: bool) {
            if on {
                *val |= 1 << bit;
            } else {
                *val &= !(1 << bit);
            }
        }
        if let Some(v) = self.head_type {
            ps.head_type = v;
            ps.attr1 = (ps.attr1 & !(0x03 << 23)) | ((v as u32 & 0x03) << 23);
        }
        if let Some(v) = self.para_level {
            ps.para_level = v;
            ps.attr1 = (ps.attr1 & !(0x07 << 25)) | ((v as u32 & 0x07) << 25);
        }
        if let Some(v) = self.widow_orphan {
            set_bit(&mut ps.attr1, 16, v);
        }
        if let Some(v) = self.keep_with_next {
            set_bit(&mut ps.attr1, 17, v);
        }
        if let Some(v) = self.keep_lines {
            set_bit(&mut ps.attr1, 18, v);
        }
        if let Some(v) = self.page_break_before {
            set_bit(&mut ps.attr1, 19, v);
        }
        if let Some(v) = self.font_line_height {
            set_bit(&mut ps.attr1, 22, v);
        }
        if let Some(v) = self.single_line {
            ps.attr2 = (ps.attr2 & !0x03) | if v { 1 } else { 0 };
        }
        if let Some(v) = self.auto_space_kr_en {
            set_bit(&mut ps.attr2, 4, v);
        }
        if let Some(v) = self.auto_space_kr_num {
            set_bit(&mut ps.attr2, 5, v);
        }
        if let Some(v) = self.vertical_align {
            ps.attr1 = (ps.attr1 & !(0x03 << 20)) | ((v as u32 & 0x03) << 20);
        }
        if let Some(v) = self.english_break_unit {
            ps.attr1 = (ps.attr1 & !(0x03 << 5)) | ((v as u32 & 0x03) << 5);
            // HWPX 원문 `breakLatinWord`는 두 저장기가 attr1보다 앞세운다. 편집한 값으로 맞춘다.
            if let Some(text) = ps.break_latin_word.as_mut() {
                *text = match v & 0x03 {
                    1 => "HYPHENATION",
                    2 => "BREAK_WORD",
                    _ => "KEEP_WORD",
                }
                .to_string();
            }
        }
        if let Some(v) = self.korean_break_unit {
            ps.attr1 = (ps.attr1 & !(0x01 << 7)) | ((v as u32 & 0x01) << 7);
        }
        if let Some(v) = self.tab_def_id {
            ps.tab_def_id = v;
        }
        if let Some(v) = self.numbering_id {
            ps.numbering_id = v;
        }
        if let Some(v) = self.border_fill_id {
            ps.border_fill_id = v;
        }
        if let Some(v) = self.border_spacing {
            ps.border_spacing = v;
        }
        if let Some(v) = self.border_connect {
            set_bit(&mut ps.attr1, 28, v);
        }
        if let Some(v) = self.border_ignore_margin {
            set_bit(&mut ps.attr1, 29, v);
        }
        ps
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn border_width_table_is_a_lossless_bijection() {
        // 모든 enum index 가 mm 문자열로 나갔다가 최근접 매핑으로 같은 index 로 돌아와야 한다.
        for (i, (mm, s)) in BORDER_WIDTHS.iter().enumerate() {
            assert_eq!(border_width_mm_str(i as u8), *s, "index {i} → 문자열");
            let reparsed: f64 = s.parse().unwrap();
            assert_eq!(
                border_width_index(reparsed),
                i as u8,
                "{mm}mm 가 index {i} 로 최근접 복원되어야 함"
            );
        }
    }

    #[test]
    fn border_width_index_fixes_coarse_bucket_regression() {
        // 종전 coarse bucket 이 변질시키던 실제 값들이 정확히 보존되는지 확인.
        assert_eq!(border_width_index(0.4), 6); // 종전 2(→"0.15")로 변질
        assert_eq!(border_width_mm_str(6), "0.4");
        assert_eq!(border_width_index(0.6), 8); // 종전 3(→"0.2")로 변질
        assert_eq!(border_width_mm_str(8), "0.6");
        assert_eq!(border_width_index(0.1), 0);
        assert_eq!(border_width_mm_str(0), "0.1");
        // 범위 밖 index 는 기본값.
        assert_eq!(border_width_mm_str(99), "0.1");
    }

    #[test]
    fn test_char_shape_default() {
        let cs = CharShape::default();
        assert!(!cs.bold);
        assert!(!cs.italic);
        assert_eq!(cs.underline_type, UnderlineType::None);
    }

    /// `Default` 수동 구현이 파생값과 어긋나는 필드는 `relative_sizes`(#4141),
    /// `shade_color`(#4155), `ratios`(#4161) **셋뿐**임을 고정한다.
    ///
    /// 이 비대칭은 의도된 것이다. 세 필드는 파생값이 각각 스펙 위반(relSz·ratio 유효범위
    /// 밖)과 실제 색(검정)이라 저장 바이트에서 소비자를 깨뜨렸다. 반면 `base_size` 는
    /// 파생값 0 이 스키마 합법(`height` 는 xs:integer)이고 손실 보고·은닉 판정·레이아웃
    /// 계약이 그 값에 걸려 있어 남겼다 — 이 테스트가 그 경계를 읽히게 한다.
    #[test]
    fn char_shape_default_matches_spec_except_base_size() {
        let cs = CharShape::default();

        // #4141 — OWPML relSz default="100", 유효범위 10~250
        // (mydocs/manual/OWPML SCHEMA/Header XML schema.xml:716-728)
        assert_eq!(
            cs.relative_sizes, [100; 7],
            "상대크기 기본값은 OWPML 기본값 100 이어야 한다. 0 이면 한컴이 \
             `크기 × 상대크기%` 로 해석해 전 본문을 0.1pt 로 그린다 (#4141)"
        );

        // #4161 — OWPML ratio default="100", positiveInteger 유효범위 50~200
        // (mydocs/manual/OWPML SCHEMA/Header XML schema.xml:590-611)
        assert_eq!(
            cs.ratios, [100; 7],
            "장평 기본값은 OWPML 기본값 100 이어야 한다. 0 은 positiveInteger [50,200] \
             밖의 스키마 불법값이고, 이 값을 신뢰하는 소비자는 장평 0 = 글자 폭 0 을 \
             받는다 (#4161)"
        );

        // 의도적으로 고치지 않은 것 — 0 이 스키마 합법(xs:integer)이고, 1000 으로 바꾸면
        // doclang 손실 보고 sentinel(`doclang/adapter/inline.rs`)·hidden-text 은닉
        // 판정(0pt→10pt)·무가드 레이아웃 소비 세 축의 계약이 움직인다 (#4161 stage1 §5).
        assert_eq!(
            cs.base_size, 0,
            "기준 크기 기본값을 바꾸려면 '기본값 유래' 프로버넌스 설계가 먼저다 — \
             #4161 범위 밖이며 별도 이슈로 다룬다. 무심코 바꾸지 마라"
        );

        // 0 이 스펙상 유효값이라 손대지 않는 것
        // (OWPML offset default=0 범위 [-100,100], spacing default=0 범위 [-50,50])
        assert_eq!(cs.char_offsets, [0; 7]);
        assert_eq!(cs.spacings, [0; 7]);

        // 이번에 고친 것 — "음영 없음"은 색이 아니라 sentinel 이다. 파생값 0(검정)을
        // HWP5 로 저장하면 한컴이 글자마다 순검정 사각형을 칠한다 (#4155).
        assert_eq!(
            cs.shade_color,
            crate::model::color::NONE,
            "음영 없음 sentinel 은 한컴 HWP5·HWPX \"none\"·한/글 HML 4294967295 와 같은 \
             0xFFFFFFFF 다 (#4155). 0 으로 되돌리면 HWP3 변환본이 검정 막대가 된다"
        );

        // 0 이 그대로 유효한 나머지 색상값
        assert_eq!(cs.shadow_color, 0);
        assert_eq!(cs.underline_color, 0);
        assert_eq!(cs.text_color, 0);
    }

    #[test]
    fn test_alignment_variants() {
        assert_eq!(Alignment::default(), Alignment::Justify);
    }

    #[test]
    fn test_fill_type() {
        let fill = Fill::default();
        assert_eq!(fill.fill_type, FillType::None);
    }
}

crate::storage::clone_fields!(DiagonalLine, {diagonal_type, width, color});
