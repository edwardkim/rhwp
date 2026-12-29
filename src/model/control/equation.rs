//! 원본 수식 속성과 선언 프레임의 런타임 출처.

use crate::model::shape::CommonObjAttr;

/// 파일 속성과 분리된 선언 프레임의 출처와 현재 소비 세대.
#[derive(Debug, Clone)]
pub struct DeclaredEquationFrameSource {
    pub(crate) signature: [u8; 32],
    pub(crate) legacy_layout: bool,
}

/// 수식 ('eqed' 컨트롤, HWP 스펙 표 105)
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct Equation {
    /// 문서를 열 때 수식 문법에서 파생하는 배치 모드. 파일에는 저장하지 않는다.
    #[doc(hidden)]
    #[serde(skip)]
    pub align_equation_rows_independently: bool,
    /// 개체 공통 속성 (위치, 크기, 배치)
    pub common: CommonObjAttr,
    /// 수식 개체에 속하는 캡션과 문단.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<crate::model::shape::Caption>,
    /// [#2727] HWPTAG_EQEDIT 속성 (HWP5 spec 표 105 attribute, UINT32).
    ///
    /// bit 0 = 수식이 차지하는 범위 (0 = 글자 단위, 1 = 줄 단위) — HWPX
    /// `hp:equation@lineMode` (`CHAR` / `LINE`) 와 대응한다. 나머지 비트는 의미
    /// 미상이므로 UINT32 전체를 원본 그대로 보존해 왕복시킨다. 기본값 0 은
    /// OWPML `lineMode` 기본값 `CHAR` 와 일치한다.
    pub attr: u32,
    /// 수식 스크립트 ("1 over 2" 등)
    pub script: String,
    /// 글자 크기 (HWPUNIT)
    pub font_size: u32,
    /// 글자 색 (0x00BBGGRR)
    pub color: u32,
    /// 기준선 오프셋
    pub baseline: i16,
    /// 미지의 UINT16 필드 (HWP5 spec errata) — hwplib `ForEQEdit.readUInt2()` 정합.
    /// HWP5 spec 표 105 에 누락되어 있으나 한컴 실제 저장본에 baseline 과 version_info
    /// 사이에 UINT16 zero 가 위치. Task #1061 발견.
    pub unknown: u16,
    /// EQEDIT 속성 (UINT32, HWPTAG_EQEDIT 첫 필드).
    /// bit 0: lineMode (0=글자 단위/CHAR, 1=줄 단위/LINE).
    /// 종전엔 파싱 후 버려지고 저장 시 0으로 고정되어 lineMode 유실. Issue #2727.
    pub eqedit: u32,
    /// 버전 정보
    pub version_info: String,
    /// 수식 글꼴명
    pub font_name: String,
    /// HWP5 EQEDIT에서 버전·글꼴 선택 문자열이 아예 생략된 입력 출처.
    /// 명시한 빈 HWPX 속성과 구분하며, HWP 저장 시 같은 생략을 보존한다.
    #[serde(skip)]
    pub implicit_legacy_font: bool,
    /// HWP5 EQEDIT가 빈 버전 문자열을 저장하고 글꼴을 비우거나 생략한 입력 출처.
    /// 같은 값이 비어 있는 HML·새 IR 수식과 구분한다.
    #[serde(skip)]
    pub unnamed_legacy_font: bool,
    /// 라운드트립용 원본 ctrl_data
    pub raw_ctrl_data: Vec<u8>,
    /// [#4495] raw_ctrl_data 출처 봉인 — 봉인 시점 `common` 의 다이제스트.
    /// 계약은 Table::raw_ctrl_seal 과 동일 (`model::raw_provenance` 참조).
    #[serde(skip)]
    pub raw_ctrl_seal: Option<[u8; 32]>,
    /// 미계산 본문에서 가져온 선언 수식 프레임의 런타임 출처.
    /// 파일 속성이 아니며, 관련 수식 값이 바뀌면 렌더러가 재사용하지 않는다.
    #[serde(skip)]
    pub unpositioned_host_frame_seal: Option<DeclaredEquationFrameSource>,
    /// 구형 저장 수식의 선언 프레임 출처와 현재 조판 세대. 새 IR에는 자동으로 부여하지 않는다.
    #[serde(skip)]
    pub legacy_source_frame_seal: Option<DeclaredEquationFrameSource>,
    /// 선택 문자열이 생략된 HWP5 수식의 저장 프레임과 현재 조판 세대.
    #[serde(skip)]
    pub implicit_source_frame: Option<DeclaredEquationFrameSource>,
}

impl Equation {
    pub(crate) fn uses_implicit_legacy_font(&self) -> bool {
        self.implicit_legacy_font && self.font_name.is_empty() && self.version_info.is_empty()
    }

    /// Version 60은 글꼴 선택을 생략하면 기본 수식 글꼴을 사용한다.
    /// 저장 문자열은 왕복을 위해 보존하고 해석할 때만 기본값을 해소한다.
    pub(crate) fn uses_hyhwpeq_font(&self) -> bool {
        self.uses_legacy_display()
            || self.font_name.eq_ignore_ascii_case("HYhwpEQ")
            || (self.font_name.is_empty()
                && self
                    .version_info
                    .eq_ignore_ascii_case("Equation Version 60"))
    }

    /// 색·호스트 이동과 분리된 수식 내용 및 선언 프레임의 서명.
    pub(crate) fn declared_frame_signature(&self) -> [u8; 32] {
        crate::model::raw_provenance::record_digest(&(
            &self.script,
            &self.font_name,
            &self.version_info,
            self.implicit_legacy_font,
            self.unnamed_legacy_font,
            self.font_size,
            self.attr,
            self.eqedit,
            self.common.width,
            self.common.height,
            self.baseline,
            self.common.size_protect,
            self.common.treat_as_char,
        ))
    }

    /// 파서가 읽기를 마친 구형 개체만 선언 프레임의 소유자로 봉인한다.
    pub(crate) fn retain_legacy_source_frame(&mut self) {
        let valid = self.common.treat_as_char
            && self.attr & super::EQUATION_LINE_MODE_BIT == 0
            && self.eqedit & super::EQUATION_LINE_MODE_BIT == 0
            && self.font_size > 0
            && self.common.width > 0
            && self.common.width <= i32::MAX as u32
            && self.common.height <= i32::MAX as u32
            && (1..=100).contains(&self.baseline)
            && !self.script.trim().is_empty();
        const PIXEL_HU: u64 = 75;
        let height = u64::from(self.common.height);
        let font_size = u64::from(self.font_size);
        self.legacy_source_frame_seal = (valid
            && height >= font_size
            && self.uses_legacy_display())
        .then(|| DeclaredEquationFrameSource {
            signature: self.declared_frame_signature(),
            legacy_layout: true,
        });
        // 수식 편집기는 글줄 높이를 75HU(96DPI 한 픽셀) 격자로 저장하므로 글자 크기보다
        // 한 칸까지 작을 수 있다(7pt 675, 10pt 975, 16pt 1575HU). 한글 2020 은 그 상자를 그대로
        // 줄에 놓는다(문서 #861 83쪽: 10pt `x` 600×975HU, 줄 높이 1000HU).
        self.implicit_source_frame = (valid
            && height + PIXEL_HU > font_size
            && self.uses_implicit_legacy_font())
        .then(|| DeclaredEquationFrameSource {
            signature: self.declared_frame_signature(),
            legacy_layout: true,
        });
    }

    /// 내용·크기·범위가 편집된 개체에는 이전 저장 상자를 적용하지 않는다.
    pub(crate) fn retains_legacy_source_frame(&self) -> bool {
        self.legacy_source_frame_seal
            .as_ref()
            .is_some_and(|source| source.signature == self.declared_frame_signature())
    }

    /// 저장 상자의 폭에 표시까지 맞추는 것은 한글 2020 세대뿐이다. 한글 2024 는 같은 상자를
    /// 줄에 놓고 표시는 자연 폭으로 그린다(`hwp3-sample16-hwp5-2024.hwp` 6쪽 2024 Print).
    pub(crate) fn fills_legacy_source_frame(&self) -> bool {
        self.legacy_source_frame_seal
            .as_ref()
            .is_some_and(|source| source.legacy_layout)
            && self.retains_legacy_source_frame()
    }

    /// 표시 세대는 파일 속성이다. 내용·크기 편집이나 JSON 왕복으로 사라지는
    /// 런타임 캐시 출처를 조건으로 사용하지 않는다. 새 편집 수식은 Version 60이다.
    ///
    /// 빈 버전만 저장하고 글꼴을 비우거나 생략한 HWP5 수식도 기본 수식 글꼴의 옛 표시다.
    /// 버전·글꼴 필드가 모두 없는 수식(`uses_implicit_legacy_font`)과는 다른 저장 형식이며,
    /// 값만 비어 있는 HML 수식은 파서가 출처를 표시하지 않으므로 해당하지 않는다.
    pub(crate) fn uses_legacy_display(&self) -> bool {
        self.version_info.is_empty()
            && (self.font_name.eq_ignore_ascii_case("HYhwpEQ")
                || (self.font_name.is_empty() && self.unnamed_legacy_font))
    }
}
