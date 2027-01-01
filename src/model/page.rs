//! 페이지 레이아웃 (PageDef, Margin, PageBorderFill, Column)

use super::*;

/// 용지 설정 (HWPTAG_PAGE_DEF)
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct PageDef {
    /// 용지 가로 크기
    pub width: HwpUnit,
    /// 용지 세로 크기
    pub height: HwpUnit,
    /// 왼쪽 여백
    pub margin_left: HwpUnit,
    /// 오른쪽 여백
    pub margin_right: HwpUnit,
    /// 위 여백
    pub margin_top: HwpUnit,
    /// 아래 여백
    pub margin_bottom: HwpUnit,
    /// 머리말 여백
    pub margin_header: HwpUnit,
    /// 꼬리말 여백
    pub margin_footer: HwpUnit,
    /// 제본 여백
    pub margin_gutter: HwpUnit,
    /// 페이지네이션 하단 허용치 (HWPUNIT). margin_bottom 을 변조하지 않고
    /// paginator 에게만 추가 공간을 허용할 때 사용. 기본 0.
    pub pagination_bottom_tolerance: HwpUnit,
    /// 속성 비트 플래그
    pub attr: u32,
    /// 용지 방향 (0: 좁게/세로, 1: 넓게/가로)
    pub landscape: bool,
    /// 제책 방법
    pub binding: BindingMethod,
}

crate::storage::clone_copy!(BindingMethod);
crate::storage::clone_fields!(PageDef, {width, height, margin_left, margin_right, margin_top, margin_bottom, margin_header, margin_footer, margin_gutter, pagination_bottom_tolerance, attr, landscape, binding});

impl PageDef {
    /// 한컴 새 문서 기본 용지: A4 세로(210×297mm = 59528×84188 HWPUNIT),
    /// 여백 좌우 30mm / 위 20mm / 아래 15mm / 머리말·꼬리말 15mm / 제본 0.
    pub fn a4_default() -> Self {
        PageDef {
            width: 59528,
            height: 84188,
            margin_left: 8504,
            margin_right: 8504,
            margin_top: 5669,
            margin_bottom: 4252,
            margin_header: 4252,
            margin_footer: 4252,
            margin_gutter: 0,
            ..Default::default()
        }
    }

    /// 조판에 쓰는 용지 크기 `(가로, 세로)`. 가로 방향이면 두 변을 바꾼다.
    ///
    /// 한 변이라도 0 이거나 2^31 이상이면 손상된 값으로 보고 A4 로 대신한다. 용지 크기는
    /// 부호 없는 32비트로 저장하지만 조판 좌표는 부호 있는 32비트라, 2^31 이상을 그대로 옮기면
    /// 음수가 되어 본문 영역과 쪽 크기가 뒤집힌다. 렌더링측 방어이며 IR 은 바꾸지 않는다.
    pub fn layout_paper_size(&self) -> (HwpUnit, HwpUnit) {
        let (width, height) = if self.landscape {
            (self.height, self.width)
        } else {
            (self.width, self.height)
        };
        let usable = |side: HwpUnit| side != 0 && i32::try_from(side).is_ok();
        if usable(width) && usable(height) {
            (width, height)
        } else {
            (59528, 84188) // A4 210×297mm
        }
    }

    /// `layout_paper_size` 를 저장된 방향 `(width, height)` 으로 되돌린 값.
    ///
    /// 쓸 수 있는 크기면 저장값 그대로다. 가로 방향으로 바꾸기 전의 폭·높이로 계산하는
    /// 조판 코드도 같은 대체 규칙을 따르게 한다.
    pub fn layout_stored_size(&self) -> (HwpUnit, HwpUnit) {
        let (width, height) = self.layout_paper_size();
        if self.landscape {
            (height, width)
        } else {
            (width, height)
        }
    }

    /// 저장 줄 좌표계에서 좌우 여백을 뺀 글 영역 폭.
    pub(crate) fn layout_stored_body_width(&self) -> i32 {
        self.layout_stored_size()
            .0
            .saturating_sub(self.margin_left)
            .saturating_sub(self.margin_right) as i32
    }
}

/// 제책 방법
#[derive(Debug, Clone, Copy, Default, PartialEq, serde::Serialize)]
pub enum BindingMethod {
    #[default]
    /// 한쪽 편집
    SingleSided,
    /// 맞쪽 편집
    DuplexSided,
    /// 위로 넘기기
    TopFlip,
}

/// 쪽 테두리/배경 (HWPTAG_PAGE_BORDER_FILL)
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct PageBorderFill {
    /// 속성 비트 플래그
    pub attr: u32,
    /// 왼쪽 간격
    pub spacing_left: HwpUnit16,
    /// 오른쪽 간격
    pub spacing_right: HwpUnit16,
    /// 위쪽 간격
    pub spacing_top: HwpUnit16,
    /// 아래쪽 간격
    pub spacing_bottom: HwpUnit16,
    /// 테두리/배경 ID 참조
    pub border_fill_id: u16,
    /// [Task #1006, #1129 Stage 22/24] 쪽 테두리 렌더 기준 (포맷별 분리).
    /// HWP3 parser → `BodyBased` (HWP3 원본에는 종이 기준 선택이 없으므로 쪽 기준).
    /// HWP5/HWPX parser → 저장된 UI 기준에 따라 `PaperBased`/`BodyBased`
    /// 분리 (Task #1129 Stage 28 초기 로드 기준 정합).
    /// renderer 가 attr bit 0 단일 해석 대신 본 필드를 직접 사용 — 포맷/출처별
    /// 계약 분리로 #987(HWP3) ↔ #956(HWP5/HWPX) ↔ #1006(변환본 logo) 동시 충족.
    pub basis: PageBorderBasis,
    /// 한컴오피스 쪽 테두리/배경 대화상자에 표시되는 위치 기준.
    /// HWP5/HWPX raw 값 기준:
    ///   - attr bit0=0 / textBorder=CONTENT → 종이 기준
    ///   - attr bit0=1 / textBorder=PAPER → 쪽 기준
    ///
    /// 렌더러의 외곽선 배치 계약인 `basis`와 분리한다.
    pub ui_basis: PageBorderUiBasis,
}

/// 쪽 테두리 렌더 위치 기준
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize)]
pub enum PageBorderBasis {
    /// 본문 영역 기준 (body_area edge 에서 spacing)
    #[default]
    BodyBased,
    /// 종이 기준 (HWP5/HWPX default — paper edge 에서 spacing)
    PaperBased,
}

/// 쪽 테두리/배경 대화상자 위치 기준
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize)]
pub enum PageBorderUiBasis {
    /// 한컴 UI의 종이 기준
    #[default]
    Paper,
    /// 한컴 UI의 쪽 기준
    Page,
}

/// 단 정의 ('cold' 컨트롤)
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct ColumnDef {
    /// 단 종류
    pub column_type: ColumnType,
    /// 단 수
    pub column_count: u16,
    /// 단 방향
    pub direction: ColumnDirection,
    /// 단 너비 동일하게
    pub same_width: bool,
    /// 단 간격
    pub spacing: HwpUnit16,
    /// 단별 너비 목록 (same_width가 false일 때)
    /// 한컴 HWP 5.0·HWPX 저장본의 비례값(합계=32768)
    pub widths: Vec<HwpUnit16>,
    /// 단별 간격 목록 (same_width가 false일 때, 각 단 뒤의 간격)
    pub gaps: Vec<HwpUnit16>,
    /// widths/gaps가 비례값(true)인지 절대 HWPUNIT(false)인지
    pub proportional_widths: bool,
    /// 구분선 종류
    pub separator_type: u8,
    /// 구분선 굵기
    pub separator_width: u8,
    /// 구분선 색상
    pub separator_color: ColorRef,
    /// 원본 attr u16 전체 (라운드트립 보존용, 0이면 재구성)
    pub raw_attr: u16,
}

/// 단 종류
#[derive(Debug, Clone, Copy, Default, PartialEq, serde::Serialize)]
pub enum ColumnType {
    #[default]
    Normal,
    /// 배분 (단 너비를 균등 배분)
    Distribute,
    /// 평행 (왼쪽부터 순서대로)
    Parallel,
}

/// 단 방향
#[derive(Debug, Clone, Copy, Default, PartialEq, serde::Serialize)]
pub enum ColumnDirection {
    #[default]
    LeftToRight,
    RightToLeft,
    /// 홀수 쪽은 왼쪽부터, 짝수 쪽은 오른쪽부터 채우는 맞쪽 방향(HWP 사양 표 139).
    Mirror,
}
crate::storage::clone_copy!(ColumnDirection);

/// 페이지 렌더링에 필요한 계산된 영역 정보
#[derive(Debug, Clone, Default)]
pub struct PageAreas {
    /// 머리말 영역
    pub header_area: Rect,
    /// 본문 영역
    pub body_area: Rect,
    /// 단별 본문 영역
    pub column_areas: Vec<Rect>,
    /// 각주 영역
    pub footnote_area: Rect,
    /// 꼬리말 영역
    pub footer_area: Rect,
}

impl PageAreas {
    /// PageDef로부터 페이지 영역을 계산한다.
    ///
    /// HWP의 여백 구조 (한컴 도움말 기준):
    /// - margin_header: 용지 상단에서 머리말 시작까지 거리
    /// - margin_top: 머리말 영역의 높이
    /// - 본문 시작 = margin_header + margin_top
    /// - margin_bottom: 꼬리말 영역의 높이
    /// - margin_footer: 용지 하단에서 꼬리말 끝까지 거리
    /// - 본문 끝 = height - margin_footer - margin_bottom
    ///
    /// landscape=true이면 width와 height를 교환하여 가로 방향으로 렌더링
    pub fn from_page_def(page_def: &PageDef) -> Self {
        Self::from_page_def_for_page(page_def, 1)
    }

    /// PageDef와 최종 쪽번호로부터 페이지 영역을 계산한다.
    ///
    /// `BindingMethod::DuplexSided`에서는 홀수쪽은 기존 좌우 여백 방향을 유지하고,
    /// 짝수쪽은 좌우 여백을 교대한다. `page_number=0`은 아직 최종 쪽번호가
    /// 확정되지 않은 상태로 보고 기존 방향을 유지한다.
    pub fn from_page_def_for_page(page_def: &PageDef, page_number: u32) -> Self {
        // [Task #1583] 손상/미설정 PageDef 방어 — 용지 크기가 0(구역정의 누락 등)이면
        // A4 로 폴백. 렌더링측 방어이며 IR 은 불변(라운드트립 보존). 방치 시 본문높이
        // 0 → 전 블록 LAYOUT_OVERFLOW(bottom=0.0) + "SVG has an invalid size" PDF 실패.
        // [#10093] 2^31 이상도 같은 규칙이다(`PageDef::layout_paper_size`).
        let (page_width, page_height) = page_def.layout_paper_size();

        let is_even_page = page_number != 0 && page_number.is_multiple_of(2);
        let (effective_left, effective_right) =
            if page_def.binding == BindingMethod::DuplexSided && is_even_page {
                (
                    page_def.margin_right,
                    page_def.margin_left.saturating_add(page_def.margin_gutter),
                )
            } else {
                (
                    page_def.margin_left.saturating_add(page_def.margin_gutter),
                    page_def.margin_right,
                )
            };

        let mut content_left = effective_left;
        let mut content_right = page_width.saturating_sub(effective_right);
        // HWP 본문 시작 = margin_header + margin_top (한컴 도움말 기준)
        let mut content_top = page_def.margin_header.saturating_add(page_def.margin_top);
        // HWP 본문 끝 = height - margin_footer - margin_bottom
        let mut content_bottom = page_height
            .saturating_sub(page_def.margin_footer)
            .saturating_sub(page_def.margin_bottom);
        // [Task #1583] 여백 과대(합 ≥ 용지)로 본문이 소멸하면 용지의 5% 기본 여백으로
        // 폴백 — 본문 영역이 항상 양수가 되도록 보장.
        if content_bottom <= content_top {
            content_top = page_height / 20;
            content_bottom = page_height - page_height / 20;
        }
        if content_right <= content_left {
            content_left = page_width / 20;
            content_right = page_width - page_width / 20;
        }

        let header_area = Rect {
            left: content_left as i32,
            top: page_def.margin_top as i32,
            right: content_right as i32,
            bottom: content_top as i32,
        };

        let body_area = Rect {
            left: content_left as i32,
            top: content_top as i32,
            right: content_right as i32,
            bottom: content_bottom as i32,
        };

        let footer_area = Rect {
            left: content_left as i32,
            top: content_bottom as i32,
            right: content_right as i32,
            bottom: page_height.saturating_sub(page_def.margin_footer) as i32,
        };

        PageAreas {
            header_area,
            body_area,
            column_areas: vec![body_area],
            footnote_area: Rect::default(),
            footer_area,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// [Task #1583] 손상/미설정 PageDef(전부 0) — 본문 영역이 항상 양수로 폴백.
    #[test]
    fn test_page_areas_zero_page_def_falls_back() {
        let areas = PageAreas::from_page_def_for_page(&PageDef::default(), 1);
        let body = &areas.body_area;
        assert!(
            body.bottom > body.top && body.right > body.left,
            "PageDef 0 이어도 본문 영역은 양수여야 한다: {body:?}"
        );
    }

    /// [Task #1583] 여백 합이 용지를 초과해도 본문 영역이 양수로 폴백.
    #[test]
    fn test_page_areas_oversized_margins_fall_back() {
        let page = PageDef {
            width: 59528,
            height: 84188,
            margin_top: 50000,
            margin_bottom: 50000,
            margin_header: 10000,
            margin_footer: 10000,
            margin_left: 40000,
            margin_right: 40000,
            ..Default::default()
        };
        let areas = PageAreas::from_page_def_for_page(&page, 1);
        let body = &areas.body_area;
        assert!(
            body.bottom > body.top && body.right > body.left,
            "여백 과대여도 본문 영역은 양수여야 한다: {body:?}"
        );
    }

    #[test]
    fn test_page_def_a4() {
        // A4 기본 설정 (210mm x 297mm)
        // 1mm = 283.46 HWPUNIT (7200/25.4)
        let page = PageDef {
            width: 59528,      // ~210mm
            height: 84188,     // ~297mm
            margin_left: 8504, // ~30mm
            margin_right: 8504,
            margin_top: 5669,    // ~20mm
            margin_bottom: 4252, // ~15mm
            margin_header: 4252,
            margin_footer: 4252,
            margin_gutter: 0,
            ..Default::default()
        };
        assert!(page.width > 0);
        assert!(page.height > page.width); // 세로 방향
    }

    #[test]
    fn test_page_areas_calculation() {
        let page_def = PageDef {
            width: 59528,
            height: 84188,
            margin_left: 8504,
            margin_right: 8504,
            margin_top: 5669,
            margin_bottom: 4252,
            margin_header: 4252,
            margin_footer: 4252,
            margin_gutter: 0,
            ..Default::default()
        };
        let areas = PageAreas::from_page_def(&page_def);
        assert!(areas.body_area.width() > 0);
        assert!(areas.body_area.height() > 0);
        assert!(areas.header_area.height() >= 0);
    }

    #[test]
    fn page_areas_single_sided_keeps_horizontal_margins_on_even_pages() {
        let page_def = PageDef {
            width: 1000,
            height: 1400,
            margin_left: 100,
            margin_right: 200,
            margin_gutter: 30,
            margin_top: 10,
            margin_header: 20,
            margin_bottom: 40,
            margin_footer: 50,
            binding: BindingMethod::SingleSided,
            ..Default::default()
        };

        let odd = PageAreas::from_page_def_for_page(&page_def, 1);
        let even = PageAreas::from_page_def_for_page(&page_def, 2);

        assert_eq!(odd.body_area.left, 130);
        assert_eq!(odd.body_area.right, 800);
        assert_eq!(even.body_area.left, odd.body_area.left);
        assert_eq!(even.body_area.right, odd.body_area.right);
        assert_eq!(even.body_area.width(), odd.body_area.width());
    }

    #[test]
    fn page_areas_duplex_sided_swaps_horizontal_margins_on_even_pages() {
        let page_def = PageDef {
            width: 1000,
            height: 1400,
            margin_left: 100,
            margin_right: 200,
            margin_gutter: 30,
            margin_top: 10,
            margin_header: 20,
            margin_bottom: 40,
            margin_footer: 50,
            binding: BindingMethod::DuplexSided,
            ..Default::default()
        };

        let odd = PageAreas::from_page_def_for_page(&page_def, 1);
        let even = PageAreas::from_page_def_for_page(&page_def, 2);

        assert_eq!(odd.body_area.left, 130);
        assert_eq!(odd.body_area.right, 800);
        assert_eq!(even.body_area.left, 200);
        assert_eq!(even.body_area.right, 870);
        assert_eq!(even.body_area.width(), odd.body_area.width());
        assert_eq!(even.header_area.left, even.body_area.left);
        assert_eq!(even.footer_area.left, even.body_area.left);
    }

    #[test]
    fn page_areas_top_flip_keeps_left_right_margins_for_now() {
        let page_def = PageDef {
            width: 1000,
            height: 1400,
            margin_left: 100,
            margin_right: 200,
            margin_gutter: 30,
            binding: BindingMethod::TopFlip,
            ..Default::default()
        };

        let odd = PageAreas::from_page_def_for_page(&page_def, 1);
        let even = PageAreas::from_page_def_for_page(&page_def, 2);

        assert_eq!(even.body_area.left, odd.body_area.left);
        assert_eq!(even.body_area.right, odd.body_area.right);
    }

    #[test]
    fn test_column_def_default() {
        let col = ColumnDef::default();
        assert_eq!(col.column_count, 0);
        assert!(!col.same_width);
    }
}
