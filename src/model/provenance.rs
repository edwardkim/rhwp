//! [#2403 Stage 1] 문서 출처(provenance)와 레이아웃 호환 정책 표면.
//!
//! 소스 포맷·변환 계보 판단은 파싱 시점에 한 번 확정되는 값이다. 이 모듈은
//! 그 판단의 소유권을 typed 값으로 모은다 — 렌더러/레이아웃은 흩어진 boolean
//! 필드 대신 [`LayoutCompatibilityProfile`] 질의를 사용한다 (Stage 1 은 기존
//! 분기의 1:1 기계 대응만, 시멘틱 변경 없음).

/// 파싱된 문서의 원본 컨테이너 포맷.
///
/// `parser::FileFormat` 의 감지 전용 항목(DRM/Empty/Unknown)은 파싱된
/// `Document` 에 도달하지 않으므로 여기 없다.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SourceFormat {
    /// HWP 5.x 바이너리 (CFB)
    #[default]
    Hwp5,
    /// HWPX (OWPML ZIP)
    Hwpx,
    /// HWP 3.x 바이너리
    Hwp3,
    /// Standalone HWPML
    Hml,
    /// PDF frontend에서 컴파일한 공통 IR.
    Pdf,
}

/// Decode a paragraph-text unit using the source document's symbol encoding.
/// The extra body codes are attested in Hancom's 5.0.1.5/5.0.1.6 save pairs.
/// [#10524] A812·A814·A815·A816·A818·A819·A81B (the rest of the A811~A81B line
/// set) are attested by Hancom 2020 SaveAs HWPX of the 5.0.0.4 body in
/// `samples/issue10506/teacher-eval-survey-table-p19.hwp` (every unit became
/// U+F08xx with the same count) and by its Print, whose Haansoft Batang glyphs
/// are HBATANG `uF0812`~`uF081B`.
/// ComposeText has a separate lookup. Other BMP characters remain Unicode.
pub(crate) fn body_symbol(c: char, legacy: bool) -> char {
    if !legacy || !('\u{a000}'..='\u{afff}').contains(&c) {
        return c;
    }
    let unit = c as u16;
    let cp = crate::parser::tags::hancom_symbol_to_plane15(unit).or_else(|| {
        matches!(
            unit,
            0xA805
                | 0xA806
                | 0xA808
                | 0xA809
                | 0xA80C
                | 0xA811
                | 0xA812
                | 0xA813
                | 0xA814
                | 0xA815
                | 0xA816
                | 0xA817
                | 0xA818
                | 0xA819
                | 0xA81B
                | 0xA81C
                | 0xA827
                | 0xA847
                | 0xA848
                | 0xA849
        )
        .then(|| 0xF0000 | u32::from(unit & 0x0FFF))
    });
    cp.and_then(char::from_u32).unwrap_or(c)
}

/// Decode one source scalar at a time without changing paragraph or run indices.
pub(crate) fn body_chars(text: &str, legacy: bool) -> impl Clone + Iterator<Item = char> + '_ {
    text.chars().map(move |ch| body_symbol(ch, legacy))
}

/// 문서 출처 서명 — 파서가 확정하며 이후 read-only.
///
/// 기존 `Document.is_hwp3_variant`/`is_hwpx_variant` 는 Stage 1 동안 shim 으로
/// 존치하고 같은 쓰기 지점에서 이 값과 동기된다 (쓰기 지점은 파서 한정).
/// 생성기/재저장 서명 필드는 #2373 판별자 트랙이 채운다.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SourceProvenance {
    /// 원본 컨테이너 포맷.
    pub format: SourceFormat,
    /// 한컴 HWP3→HWP5 변환본 (휴리스틱 식별, Task #1001) — `is_hwp3_variant` 동치.
    pub hwp3_lineage: bool,
    /// rhwp HWPX→HWP 변환본 (`/RhwpHwpxOrigin` 마커, Issue #1770) —
    /// `is_hwpx_variant` 동치.
    pub hwpx_lineage: bool,
    /// [#7051] 저장 줄 사다리가 HFT 한글 전용 face 의 ASCII 반각 조판을 증언한다.
    /// 계보 신호(`hwp3_lineage`)가 없는 저장본 — HWP3 변환 HWP5 를 한컴이 HWPX 로 다시
    /// 저장한 파일 등 — 을 위해 `DocumentCore` 가 로드 시 한 번 판정한다
    /// (`renderer::legacy_ascii_evidence`). 파서는 `false` 로 둔다.
    pub hft_ascii_halfwidth_witnessed: bool,
    /// [#7702] 마지막 저장 제품이 한/글 2020(11.x) 보다 앞선다고 문서 메타데이터가 밝힌다.
    /// 그 저장 줄은 한/글 2020 의 공백 최소값(condense) 낱말 흡수 없이 끊겼을 수 있다.
    /// 저장 버전을 읽을 수 없으면 `false` 다(제품을 추정하지 않는다). `DocumentCore` 가
    /// 로드 시 한 번 판정하고 파서는 `false` 로 둔다.
    pub stored_rows_before_hancom_2020: bool,
    /// 원본 저장 제품의 주 버전. 확인할 수 없는 값은 None으로 둔다.
    pub hancom_save_major: Option<u32>,
}

/// 저장 줄의 출처 원점과 재정렬 요청을 분리해 측정·배치에 전달한다.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StoredGeometryPolicy {
    pub(crate) preserve_hwp3_origins: bool,
    pub(crate) requires_realign: bool,
    /// OWPML 셀의 현재 속성이 계산 가능한 내용 프레임의 폭을 소유한다.
    /// 원 HWP5와 그 marker HWPX의 저장 행 소유권과 구분한다.
    pub(crate) hwpx_cell_geometry: bool,
    /// HWP3 원본만 저장 줄의 들여쓰기 표지를 최소 셀 폭과 함께 사용한다.
    pub(crate) hwp3_native: bool,
    /// 원 HWP5와 그 저장 행을 물려받은 HWPX의 셀 줄 상자 계약.
    pub(crate) hwp5_stored_rows: bool,
    /// [#7702] 저장 줄이 한/글 2020 이전 제품의 줄 나눔이다.
    pub(crate) stored_rows_before_hancom_2020: bool,
}

impl From<bool> for StoredGeometryPolicy {
    fn from(preserve_hwp3_origins: bool) -> Self {
        Self {
            preserve_hwp3_origins,
            requires_realign: false,
            hwpx_cell_geometry: false,
            hwp3_native: false,
            hwp5_stored_rows: false,
            stored_rows_before_hancom_2020: false,
        }
    }
}

/// 레이아웃 호환 정책 질의 표면.
///
/// 질의 이름은 "무엇을 켜는가"를 말하고, 값 계산은
/// [`crate::model::document::Document::layout_profile`] 이 소유한다. 기존 호환
/// boolean은 1:1로 보존하고, 포맷별 저장 계약이 필요할 때는 정확한 출처 질의를
/// 별도로 추가한다.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayoutCompatibilityProfile {
    hwp3_layout: bool,
    hwp3_native_layout: bool,
    hwp3_password_layout: bool,
    hwp3_external_realign: bool,
    hwpx_stored_layout: bool,
    hwpx_container: bool,
    hwp5_origin_hwpx: bool,
    native_hwp5_layout: bool,
    hwp5_container: bool,
    hangul2024_layout: bool,
    stored_rows_before_hancom_2020: bool,
    /// 이 세션에서 편집 명령이 문서를 변조했다(native HWP5 섹션의 raw_stream 소실).
    /// 저장 시점 형상 전용 보정(선언 높이 fit-down 등)은 편집 문서에서 꺼야 한다 —
    /// 한글 편집기도 편집 중에는 측정 기반으로 재조판한다.
    session_edited: bool,
}

impl LayoutCompatibilityProfile {
    pub(crate) fn new(
        hwp3_layout: bool,
        hwp3_native_layout: bool,
        hwpx_stored_layout: bool,
        hwpx_container: bool,
        hwp5_origin_hwpx: bool,
        native_hwp5_layout: bool,
    ) -> Self {
        Self {
            hwp3_layout,
            hwp3_native_layout,
            hwp3_password_layout: false,
            hwp3_external_realign: false,
            hwpx_stored_layout,
            hwpx_container,
            hwp5_origin_hwpx,
            native_hwp5_layout,
            hwp5_container: native_hwp5_layout,
            hangul2024_layout: false,
            stored_rows_before_hancom_2020: false,
            session_edited: false,
        }
    }

    /// 계보와 별개로 입력이 실제 HWP5 바이너리 컨테이너인지 확인한다.
    /// 옛 작성일이 남은 저장본도 유효한 현재 저장 줄 상자를 가질 수 있다.
    pub fn hwp5_container(&self) -> bool {
        self.hwp5_container
    }

    pub(crate) fn with_hwp5_container(mut self, enabled: bool) -> Self {
        self.hwp5_container = enabled;
        self
    }

    /// 이 세션의 편집 변조를 표시한다. `Document::layout_profile` 만 이 값을
    /// 유도한다(native HWP5 raw_stream 소실 신호).
    pub(crate) fn with_session_edited(mut self, enabled: bool) -> Self {
        self.session_edited = enabled;
        self
    }

    /// 이 세션에서 편집 명령이 문서를 변조했는가.
    pub fn session_edited(&self) -> bool {
        self.session_edited
    }

    /// HWP3 좌표 호환 경로 적용 여부. 실제 HWP5 컨테이너는 자체 저장 계약을 쓴다.
    /// 변환 계보를 보존하는 SourceProvenance::hwp3_lineage와 구분한다.
    pub fn hwp3_layout(&self) -> bool {
        self.hwp3_layout
    }

    /// 원본이 HWP3 파일인지 — 변환본 휴리스틱과 분리된 HWP3 저장 LINE_SEG
    /// 계약 분기. 기존 `is_hwp3_source` 동치.
    pub fn hwp3_native_layout(&self) -> bool {
        self.hwp3_native_layout
    }

    /// [#9291] 저장 줄의 세로 사다리(vpos)가 한/글이 저장한 값인지 여부.
    ///
    /// HWP3 원본(과 rhwp 가 HWP3 에서 만든 HWPX)에는 HWP5 LINE_SEG 가 없어 파서가 한글97
    /// 쪽 y 와 줄 높이·줄간격을 누적해 vpos 를 만든다. 그 사다리는 구성상 항상 닫히므로
    /// 한/글이 어떤 줄의 전진을 계상했는지 알리는 저장 증거가 아니다. HWP3 를 한/글이 HWP5
    /// 로 저장한 변환본의 vpos 는 한/글 저장값이다.
    pub fn saved_vertical_ladder(&self) -> bool {
        !self.hwp3_native_layout
    }

    /// Stored LineSeg horizontal origins whose legacy HWP3 provenance is not
    /// reproducible from the common ParaShape alone. This covers native HWP3
    /// and HWP3-lineage conversion layouts, while keeping the decision out of
    /// the DocInfo-derived style aggregate.
    pub fn legacy_hwp3_stored_geometry(&self) -> bool {
        (self.hwp3_native_layout || self.hwp3_layout) && !self.hwp3_external_realign
    }

    pub fn stored_geometry_policy(&self) -> StoredGeometryPolicy {
        StoredGeometryPolicy {
            preserve_hwp3_origins: self.legacy_hwp3_stored_geometry(),
            requires_realign: self.hwp3_external_realign,
            hwpx_cell_geometry: self.hwpx_stored_layout,
            hwp3_native: self.hwp3_native_layout(),
            hwp5_stored_rows: self.hwp5_stored_pagination_layout(),
            stored_rows_before_hancom_2020: self.stored_rows_before_hancom_2020,
        }
    }

    /// [#7702] 저장 줄이 한/글 2020 이전 제품의 줄 나눔임을 표시한다.
    /// `Document::layout_profile` 만 [`SourceProvenance`] 에서 이 값을 유도한다.
    pub(crate) fn with_stored_rows_before_hancom_2020(mut self, enabled: bool) -> Self {
        self.stored_rows_before_hancom_2020 = enabled;
        self
    }

    /// 원본 헤더가 외부 생성 문서의 재정렬을 요청했다. 저장 폭·배치 캐시의
    /// 수용과 출처 포맷을 구분하며, 원본 글자·서식·점끌기는 보존한다.
    pub fn hwp3_external_realign(&self) -> bool {
        self.hwp3_external_realign
    }

    pub(crate) fn with_hwp3_external_realign(mut self, enabled: bool) -> Self {
        self.hwp3_external_realign = enabled;
        self
    }

    /// 원본 HWP3가 비밀번호로 복호화된 문서인지 여부.
    ///
    /// 일부 HWP3 암호 문서는 일반 HWP3와 다른 저장 line-segment 계약을 쓴다.
    /// 그 보정은 원본 암호 상태가 확인된 문서에만 적용해야 일반 HWP3의 흐름을
    /// 바꾸지 않는다.
    pub fn hwp3_password_layout(&self) -> bool {
        self.hwp3_password_layout
    }

    /// 원본 암호 HWP3 전용 레이아웃 계약을 표시한다.
    ///
    /// `Document::layout_profile`만 이 값을 유도한다. 별도 렌더러 단위 테스트는
    /// 기존 기본값(false)을 유지한다.
    pub(crate) fn with_hwp3_password_layout(mut self, enabled: bool) -> Self {
        self.hwp3_password_layout = enabled;
        self
    }

    /// 한글 2024 계열 조판 규칙을 에뮬레이션할지 여부 (opt-in, 기본 false =
    /// 현행 2022 계열).
    ///
    /// 한글 2024(13.x)는 2018~2022(및 2022 구패치)와 조판 규칙이 다르며, 실측으로
    /// 확정된 첫 델타는 "자리차지(TAC) 표 앵커 문단의 선행 앵커 줄 세그먼트 계상
    /// 제거"다(2022 재저장본은 앵커 문단 lineseg 2개, 2024 재저장본은 1개 —
    /// `output/poc/hangul_version_compat_phase0_20260818/REPORT.md` Phase 1).
    /// 출처(provenance)가 아니라 사용자가 고른 목표 조판 세대이므로 파서가 아닌
    /// 세션 설정이 켠다. 자동 감지 금지 — HWPX `appVersion` 추정은 과거 오탐
    /// 회귀로 제거된 이력이 있다(`parser/hwpx/mod.rs`).
    pub fn hangul2024_layout(&self) -> bool {
        self.hangul2024_layout
    }

    /// 한글 2024 계열 조판 에뮬레이션을 표시한다. 세션 설정(CLI `--compat 2024`
    /// 등)만 이 값을 켠다.
    pub(crate) fn with_hangul2024_layout(mut self, enabled: bool) -> Self {
        self.hangul2024_layout = enabled;
        self
    }

    /// 저장 lineseg 를 HWPX 시멘틱으로 해석할지 여부(RowBreak 분할 tolerance
    /// 등) — 기존 `is_hwpx_source` 분기 동치: HWPX 컨테이너이면서 rhwp
    /// HWP5→HWPX 산출물이 아니거나, rhwp HWPX→HWP 변환본인 경우.
    pub fn hwpx_stored_layout(&self) -> bool {
        self.hwpx_stored_layout
    }

    /// 입력 원본이 실제 HWPX(OWPML ZIP) 컨테이너인지 여부.
    ///
    /// `hwpx_stored_layout()`과 달리 rhwp HWPX→HWP 변환 계보는 포함하지 않는다.
    /// 컨테이너에만 존재하는 물리 조각 결함 보정은 이 질의를 사용해야 변환 HWP의
    /// 정상 HWP5 뷰포트를 바꾸지 않는다.
    pub fn hwpx_container(&self) -> bool {
        self.hwpx_container
    }

    /// rhwp 가 HWP5 원본에서 내보낸 HWPX 인지 — HWPX 컨테이너라도 HWP5 원본의
    /// 저장 행 높이·pagination marker 를 보존한다. 기존 `is_hwp5_origin_hwpx` 동치.
    pub fn hwp5_origin_hwpx(&self) -> bool {
        self.hwp5_origin_hwpx
    }

    /// HWP3→HWP5 변환본의 본문 흐름 `spacing_before` 복원(*2) 여부. 렌더 셋업과
    /// 조판 중 scratch 렌더가 같은 값을 쓰도록 한 곳에서 정한다.
    ///
    /// HWP3→HWP5 변환본은 parser 가 ParaShape spacing 을 절반으로 정규화하므로
    /// 본문 흐름에서만 원래 spacing_before 를 복원한다. 원본 HWP3 는 parser 가 만든
    /// 값을 그대로 쓰고 재확대하지 않는다. 그 HWPX export 도 IR 이 같은 스케일이다.
    /// 마커만으로 hwp3_layout 을 켜면 *2 가 한 번 더 들어가 sample16은 64→65,
    /// sample11은 151→152로 갈라진다(#3518, #3737). HWP5 변환본의 HWPX는 hwp5-origin
    /// 마커가 있어 절반 정규화가 있었던 경우만 *2를 유지한다.
    pub fn hwp3_origin_flow_spacing_before(&self) -> bool {
        self.hwp3_layout
            && !self.hwp3_native_layout
            && (!self.hwpx_container || self.hwp5_origin_hwpx)
    }

    /// 변환 계보가 없는 원본 HWP 5.x 바이너리인지 여부. HML 및 HWP3/HWPX
    /// 변환본과 저장 LineSeg 계약을 정확히 분리해야 하는 좁은 호환 분기에 쓴다.
    pub fn native_hwp5_layout(&self) -> bool {
        self.native_hwp5_layout
    }

    /// 원 HWP5와 rhwp가 HWP5에서 내보낸 marker HWPX가 공유하는 저장 pagination
    /// 계약인지 여부.
    ///
    /// marker HWPX는 컨테이너는 XML이지만 원 HWP5의 저장 LINE_SEG·RowBreak
    /// source-owner를 보존한다. 순수 HWPX는 이 계약에 포함하지 않는다.
    pub fn hwp5_stored_pagination_layout(&self) -> bool {
        self.native_hwp5_layout || self.hwp5_origin_hwpx
    }
}

impl Default for LayoutCompatibilityProfile {
    fn default() -> Self {
        // 렌더러 단위 테스트와 생성기 경로가 역사적으로 all-false 프로필을
        // HWP5 기본값으로 사용했다. 새 출처 신호도 같은 기본 의미를 보존한다.
        Self::new(false, false, false, false, false, true)
    }
}

#[cfg(test)]
mod tests {
    use super::LayoutCompatibilityProfile;

    #[test]
    fn hwp5_stored_pagination_excludes_original_hwpx() {
        let native_hwp5 = LayoutCompatibilityProfile::new(false, false, false, false, false, true);
        let hwp5_origin_hwpx =
            LayoutCompatibilityProfile::new(false, false, false, true, true, false);
        let original_hwpx = LayoutCompatibilityProfile::new(false, false, true, true, false, false);

        assert!(native_hwp5.hwp5_stored_pagination_layout());
        assert!(hwp5_origin_hwpx.hwp5_stored_pagination_layout());
        assert!(
            !original_hwpx.hwp5_stored_pagination_layout(),
            "원본 HWPX의 별도 저장 line-seg 계약까지 HWP5 pagination으로 넓히면 안 된다"
        );
    }
}
