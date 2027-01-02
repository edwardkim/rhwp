//! OOXML 차트 (DrawingML) 파싱 및 SVG 렌더링
//!
//! HWP 파일 내 OLE 개체의 `OOXMLChartContents` 스트림 또는 HWPX `Chart/chartN.xml`은
//! Microsoft OOXML DrawingML 차트 XML로 저장된다. 이 모듈은 해당 XML을 파싱하여
//! 데이터 모델로 변환한 뒤, 네이티브 SVG 차트로 렌더링한다.
//!
//! ## 지원 범위
//! - `c:barChart` (세로/가로 막대)
//! - `c:lineChart` (꺾은선) — 누적/백프로 누적(`c:grouping`) + 표식(plot 레벨
//!   `c:marker`) 포함 (C1d #2129)
//! - `c:pieChart` (원형)
//! - `c:bar3DChart` — **시어 투영 3D 렌더** (C2b #2278 v2): `c:view3D` 카메라
//!   파싱 + 압출 3면(top/side/front) + 방(뒷벽·바닥·격자). 두께는 gapWidth 규칙.
//! - `c:pie3DChart` — **타원+측벽 3D 렌더** (C2b #2278 Stage 2): 타원비
//!   `sin(rotX)·cos(perspective/2°)`(정답지 실측 캘리브레이션) + 하반부 측벽.
//! - `c:ofPieChart` — **보조플롯 렌더** (C2b #2278 Stage 3): 주 원(결합 슬라이스
//!   포함) + 보조 원(pie)/누적 막대(bar) + `c:serLines` 연결선.
//! - `c:scatterChart` (분산형) — `c:xVal`/`c:yVal` (x,y) 쌍, 2개 수치축,
//!   `c:scatterStyle`로 표식/직선/곡선 구분 (C1b #1660).
//! - `c:stockChart` (주식형) — `c:hiLowLines` 고저선 + `c:upDownBars` 캔들,
//!   계열 역할은 XML 순서 규약(3계열=고/저/종, 4계열=시/고/저/종) (C2a #2277).
//! - **콤보 차트** (barChart + lineChart 혼합) — 시리즈별 타입 보존
//! - **이중 Y축** (primary + secondary) — 시리즈별 축 그룹 매핑
//!
//! ## 범위 외
//! - 영역형, 추세선, 애니메이션, 세밀 스타일

/// [#4100] 값의 바이트 구간 스캐너 — 편집용. `parser` 는 손실 파서라 재방출에 쓸 수 없다.
pub mod data;
mod drawing_style;
mod legend_layout;
pub mod parser;
/// [#4100] 값 구간의 최소 diff 치환.
pub mod patch;
pub mod renderer;

/// `c:plotArea/c:layout/c:manualLayout` — 차트 상자에 대한 비율로 저장한 그림 영역 상자.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PlotLayout {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// OOXML 차트 데이터 모델
#[derive(Debug, Clone, Default)]
pub struct OoxmlChart {
    /// 한컴 확장 `hncChartStyle/@colorIndex`; -1은 문서 쪽 색상표를 사용한다.
    pub color_index: Option<i32>,
    /// 주 차트 타입 (콤보인 경우 첫 번째 plotType이 들어감; 렌더러는 시리즈별 타입 우선)
    pub chart_type: OoxmlChartType,
    /// 명시 제목 텍스트 (`c:title > … > a:t`). 자동 제목 판단은 아래 플래그로 별도
    /// 수행 — 이 필드는 명시 텍스트 전용을 유지해 파서의 빈 차트 조기 반환 가드
    /// (`series.is_empty() && title.is_none()`)에 영향을 주지 않는다. (C1c #1882 갭①)
    pub title: Option<String>,
    /// `c:title` 요소 존재 여부. 한컴은 제목 텍스트가 없어도 이 요소가 있고
    /// `autoTitleDeleted=0`이면 자동 제목 "차트 제목"을 렌더한다. (C1c #1882 갭①)
    pub has_title_elem: bool,
    /// `c:autoTitleDeleted val="1"` — 자동 제목 억제 플래그. (C1c #1882 갭①)
    pub auto_title_deleted: bool,
    /// [#6624] `c:chartSpace > c:txPr > a:p > a:pPr > a:defRPr sz` — 차트 전체 기본 글꼴
    /// 크기(pt). 축 라벨·범례·격자 여백 산정이 쓴다. 한컴 코퍼스 28종은 전건 `sz="1000"`.
    /// 없으면 렌더러가 10pt 를 쓴다.
    pub text_size_pt: Option<f64>,
    /// [#6624] `c:title` 안의 `a:defRPr sz`/`a:rPr sz` — 제목 글꼴 크기(pt). 축 제목
    /// (`c:plotArea` 안 `c:title`)은 제외. 코퍼스는 전건 미지정이라 한컴이 14pt 로 그린다.
    /// 없으면 렌더러가 14pt 를 쓴다.
    pub title_size_pt: Option<f64>,
    /// 차트 기본 글꼴과 제목·범례의 명시적 글꼴. 없으면 기본 글꼴을 상속한다.
    pub text_font_family: Option<String>,
    pub title_font_family: Option<String>,
    pub legend_font_family: Option<String>,
    /// Explicit DrawingML text fills, inherited when absent.
    pub text_color: Option<u32>,
    pub title_color: Option<u32>,
    /// Explicit rich title run weight, or the implicit chart title style.
    pub title_bold: Option<bool>,
    pub legend_color: Option<u32>,
    /// A font theme token needs resolution in the owning document.
    pub uses_theme_fonts: bool,
    /// DrawingML chart without an explicit chart-style declaration.
    pub implicit_style: bool,
    /// 범례 자체의 글자 크기(pt). 생략하면 차트 기본 글자 크기를 상속한다.
    pub legend_size_pt: Option<f64>,
    pub series: Vec<OoxmlSeries>,
    pub categories: Vec<String>,
    /// 시리즈 중 하나라도 보조축을 쓰면 true
    pub has_secondary_axis: bool,
    /// [#6624] `c:plotArea` 의 축 선언(`c:catAx`/`c:valAx`/`c:dateAx`/`c:serAx`) — 문서 순서.
    /// 격자선(`c:majorGridlines`)·눈금(`c:majorTickMark`)·숨김(`c:delete`)을 렌더러가 읽는다.
    /// 코퍼스: 값축(l)만 격자, 눈금은 전부 `out`, 주식형은 격자 없음. 선언이 없으면(축 없는
    /// 원형, 축 요소를 안 쓴 문서) 렌더러가 코퍼스 기본(값축 격자·눈금 out)을 쓴다.
    pub axes: Vec<OoxmlAxis>,
    /// 저장된 그림 영역 상자. 가장자리 기준(`xMode`·`yMode`=`edge`)이고 네 값이 모두 있을 때만 둔다.
    pub plot_layout: Option<PlotLayout>,
    /// [#6624] `c:plotArea > c:spPr > a:ln` — 플롯 영역 테두리. 코퍼스는 전건 `a:noFill`.
    pub plot_area_line: LineSpec,
    /// [#6624] `c:chartSpace > c:spPr > a:ln` — 차트 바깥 테두리. 코퍼스는 전건 미지정이라
    /// 한/글 기본(#8c8c8c 0.75px)으로 그린다.
    pub chart_line: LineSpec,
    /// 막대(bar/bar3D) plot의 `c:grouping` (clustered/stacked/percentStacked).
    /// 막대 렌더러만 사용. line/pie 무관. (C1a #1453 막대 누적 보정)
    pub grouping: BarGrouping,
    /// 라인(lineChart) plot의 `c:grouping` (standard/stacked/percentStacked).
    /// 순수 라인 렌더러(render_line) 전용 — 콤보의 line 시리즈에는 미적용(코퍼스 무해당).
    /// 막대 grouping과 별도 필드인 이유: 콤보(bar+line 공존)에서 단일 필드 공유 시
    /// XML 문서 순서에 따라 상호 오염. (C1d #2129)
    pub line_grouping: BarGrouping,
    /// 라인 plot 레벨 `<c:marker val="1"/>` — 표식(마커) 표시 여부. 계열 내부
    /// `<c:marker>`(val 없음, symbol/size 래퍼)와 구분됨. (C1d #2129)
    pub line_markers: bool,
    /// 분산형 `c:scatterStyle` (표식/직선/곡선). scatter 렌더러만 사용. (C1b #1660)
    pub scatter_style: ScatterStyle,
    /// 범례 위치 (`c:legendPos`). 한컴 코퍼스는 전 샘플 `val="r"`. (C1c #1882 갭③)
    pub legend_pos: LegendPos,
    /// 파싱한 `c:chartSpace` 에 `c:legend` 요소가 없었다. 한컴은 이때 범례를 그리지 않는다
    /// (`samples/` 의 OOXML 차트 211개 중 `c:legend` 가 없는 것은 관세청 AEO 보도자료의 두
    /// 차트뿐이고, 한컴 PDF 는 둘 다 범례가 없다). 모델을 직접 구성하는 경로는 기본값
    /// `false` 로 종전 범례를 유지한다.
    pub legend_absent: bool,
    /// 3D plot(`bar3DChart`/`pie3DChart`/`line3DChart`) 여부. 축 정책(묶은 0~5
    /// 무헤드룸/누적세로 +1 step — C1c #1882) + 막대 투영 렌더 분기(C2b #2278 v2)에
    /// 사용. 카메라 파라미터는 `view3d` 필드.
    pub is_3d: bool,
    /// stock plot의 `<c:hiLowLines/>` 존재 — 고저선. HLC/OHLC 공통. (C2a #2277)
    pub has_hi_low_lines: bool,
    /// stock plot의 `<c:upDownBars>` 존재 — 시가↔종가 캔들. OHLC만. (C2a #2277)
    pub has_up_down_bars: bool,
    /// `<c:upDownBars><c:gapWidth val>` — 캔들 폭 = cat_span/(1+gap/100).
    /// 미지정 시 렌더러가 150(정답지 실측) 폴백. (C2a #2277)
    pub up_down_gap_width: Option<f64>,
    /// `c:view3D` 3D 카메라. 3D plot(`bar3DChart`/`pie3DChart`/`line3DChart`)에서
    /// Some — view3D 요소가 plotArea보다 앞에 오므로 view3D arm에서 초기화하고
    /// plot arm은 get_or_insert 폴백만 수행. (C2b #2278 v2)
    pub view3d: Option<View3D>,
    /// bar/bar3D plot의 `c:gapWidth` — 3D 두께 규칙 slot/(n_eff+gap/100)용.
    /// stock의 `up_down_gap_width`(upDownBars 내부 동명 요소)와 별도 필드로
    /// 상호 오염 방지. 미지정 시 렌더러가 150 폴백. (C2b #2278 v2)
    pub bar_gap_width: Option<f64>,
    /// 누적 막대 plot의 `c:serLines` — 이웃 막대의 같은 계열 끝을 잇는 선. 요소가 없으면 None.
    pub bar_series_lines: Option<LineSpec>,
    /// bar3D plot의 `c:gapDepth` — 방(씬) 깊이 = 막대 깊이×(1+gap/100).
    /// 미지정 시 렌더러가 150 폴백. (C2b #2278 v2)
    pub gap_depth: Option<f64>,
    /// ofPie(원형대원형/원형대가로막대형) 보조플롯 정보. chart_type은 Pie를 유지하고
    /// (#1453 라우팅 앵커) 이 필드 유무로 render_of_pie를 분기. (C2b #2278)
    pub of_pie: Option<OfPieInfo>,
}

/// `c:ofPieChart` 보조플롯 파라미터 (C2b #2278)
#[derive(Debug, Clone, PartialEq)]
pub struct OfPieInfo {
    /// `c:ofPieType val` — pie=원형대원형(보조 원), bar=원형대가로막대형(누적 막대)
    pub of_pie_type: OfPieType,
    /// `c:splitType val` — splitPos 해석 방식. 현재 count 해석은 pos(및 미지정
    /// auto: 종전 코퍼스 정책 보존)만 적용하고, val/percent/cust 는 splitPos 를
    /// 무시해 기본 정책(마지막 2개)으로 안전 폴백한다. (PR #2500 후속)
    pub split_type: OfPieSplitType,
    /// `c:splitPos val` — 보조 플롯으로 보낼 마지막 카테고리 수. 코퍼스 부재 →
    /// None → 기본 2. (스키마상 double — f64 파싱, 사용 시 반올림·클램프)
    pub split_pos: Option<f64>,
    /// `c:secondPieSize val` (% — 스키마 기본 75) — 보조 플롯 크기 / 주 원 대비
    pub second_pie_size: f64,
    /// `c:serLines` 존재 — 결합 슬라이스→보조 플롯 연결선 2줄
    pub has_ser_lines: bool,
}

impl Default for OfPieInfo {
    fn default() -> Self {
        Self {
            of_pie_type: OfPieType::Pie,
            split_type: OfPieSplitType::Auto,
            split_pos: None,
            second_pie_size: 75.0,
            has_ser_lines: false,
        }
    }
}

/// `c:splitType` — ofPie 보조 플롯 항목 선택 방식 (PR #2500 후속)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OfPieSplitType {
    /// 미지정(스키마 기본 auto) — 앱 재량. splitPos 가 오면 종전 count 정책 유지.
    #[default]
    Auto,
    /// splitPos = 마지막 N개 카테고리 수 (현재 구현 대상)
    Pos,
    /// splitPos = 값 임계 — 미구현, splitPos 무시 폴백
    Val,
    /// splitPos = 백분율 임계 — 미구현, splitPos 무시 폴백
    Percent,
    /// custPlt 점별 지정 — 미구현, splitPos 무시 폴백
    Cust,
}

/// ofPie 보조 플롯 종류 (C2b #2278)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OfPieType {
    #[default]
    Pie,
    Bar,
}

/// `c:view3D` 3D 카메라 파라미터 (C2b #2278 v2).
///
/// 투영 알고리즘 자체는 ECMA-376 비정의(구현 재량) — 본 렌더러는 rAngAx=1을
/// 시어(2.5차원: 앞면 직립, 깊이만 사선 — 한컴 차트 스펙 rev1.2 표 100
/// ProjectionType=1과 동계), rAngAx=0을 회전+원근으로 해석한다.
/// 기본값 15/20/30/true는 XSD 기본이 아니라 Office(MS-OE376) 관례 — 코퍼스
/// 막대 4종 실측값과 일치.
#[derive(Debug, Clone, PartialEq)]
pub struct View3D {
    /// `c:rotX` — 상승(elevation) 각도, 도 단위 (-90..90). 기본 15
    pub rot_x: f64,
    /// `c:rotY` — 회전(rotation) 각도, 도 단위 (0..360). 기본 20
    pub rot_y: f64,
    /// `c:perspective` (0..240). 기본 30 — rAngAx=1(시어)에서는 미적용
    pub perspective: f64,
    /// `c:rAngAx` — 직각 축(right-angle axes). 기본 true
    pub r_ang_ax: bool,
    /// `c:hPercent` — 높이 비율. 기본 100 (현 단계 기록만, 미적용)
    pub h_percent: f64,
    /// `c:depthPercent` — 막대 깊이/폭 비율(%). 기본 100.
    /// 주의: ECMA 정의("차트 폭 대비 %")와 다른 **의도적 편차** — 막대 스케일
    /// 비례 유지 목적의 캘리브레이션 결정. (C2b #2278 v2)
    pub depth_percent: f64,
}

impl Default for View3D {
    fn default() -> Self {
        Self {
            rot_x: 15.0,
            rot_y: 20.0,
            perspective: 30.0,
            r_ang_ax: true,
            h_percent: 100.0,
            depth_percent: 100.0,
        }
    }
}

/// 계열 내부 `<c:marker>` 상태 — 주식형 종가와 꺾은선의 표식 판정에 사용한다. plot 레벨
/// `<c:marker val>`(`line_markers`)과 별개. (C2a #2277)
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum SeriesMarker {
    /// `<c:marker>` 요소 없음
    #[default]
    NotSpecified,
    /// `<c:symbol val="none"/>` — 표식 억제 (stock 시/고/저 실측)
    None,
    /// `<c:marker>` 래퍼 존재·symbol 부재 — 자동 표식 (stock 종가 실측)
    Auto,
    /// 명시 심볼 (diamond/square/triangle/x 등 — 코퍼스 밖, 사이클 폴백과 병행)
    Named(String),
}

/// 점별 데이터 레이블 `c:dLbl`. 지정하지 않은 항목은 계열(`c:dLbls`) 설정을 따른다.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DataLabelPoint {
    /// `c:idx` — 계열 안 점 색인.
    pub index: usize,
    /// `c:delete val="1"` — 이 점의 레이블을 그리지 않는다.
    pub deleted: bool,
    pub show_value: Option<bool>,
    pub show_series_name: Option<bool>,
    /// `c:numFmt@formatCode` (`sourceLinked="0"`).
    pub format_code: Option<String>,
    pub separator: Option<String>,
}

/// 선 선언 (`c:spPr > a:ln`) — 플롯 영역·차트 테두리용. [#6624]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LineSpec {
    /// `a:ln` 이 없다 — 렌더러가 기본 서식을 정한다.
    #[default]
    Unspecified,
    /// `a:ln > a:noFill` — 선 없음.
    None,
    /// `a:ln > a:solidFill` — 색과 굵기(EMU, 없으면 None).
    Solid { rgb: u32, width_emu: Option<u32> },
}

/// 축 종류 (`c:catAx`/`c:valAx`/`c:dateAx`/`c:serAx`). [#6624]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AxisKind {
    #[default]
    Category,
    Value,
    Date,
    Series,
}

/// 축 위치 (`c:axPos`). [#6624]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AxisPos {
    Left,
    Right,
    Top,
    #[default]
    Bottom,
}

/// 주 눈금 표시 (`c:majorTickMark`). 없으면 OOXML 기본 `cross` 가 아니라 코퍼스 기본 `out`
/// 을 쓴다 — 한/글 문서는 전건 명시한다. [#6624]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TickMark {
    #[default]
    Out,
    In,
    Cross,
    None,
}

/// 축 선언 하나. [#6624]
#[derive(Debug, Clone, PartialEq, Default)]
pub struct OoxmlAxis {
    pub kind: AxisKind,
    pub pos: AxisPos,
    /// `c:majorGridlines` 요소 존재 — 이 축의 눈금 위치에 격자선.
    pub major_gridlines: bool,
    /// 축선과 주 격자선은 서로 다른 spPr 선언을 소비한다.
    pub line: LineSpec,
    pub grid_line: LineSpec,
    pub major_tick_mark: TickMark,
    /// `c:delete val="1"` — 축선·눈금·라벨을 그리지 않는다 (격자선은 유지).
    pub deleted: bool,
    /// 명시한 값축 범위. 자동 눈금 계산보다 우선한다.
    pub minimum: Option<f64>,
    pub maximum: Option<f64>,
    /// 값축의 숫자 서식 (`0%` 등). 계열의 데이터 서식과 독립적이다.
    pub format_code: Option<String>,
    /// 표시 단위 (`c:dispUnits` 의 `c:builtInUnit`/`c:custUnit`). 예: `hundredMillions` → 1e8.
    /// 한컴은 이 축에 묶인 값(눈금·데이터 레이블)을 이 수로 나눈 값으로 그린다.
    pub display_unit: Option<f64>,
    /// 값축의 주 눈금 간격(`c:majorUnit`). 표시 단위로 나누기 전의 값이다.
    pub major_unit: Option<f64>,
    /// 범주 축 라벨에 직접 지정한 글자 크기와 동아시아 세로쓰기(`c:catAx/c:txPr`).
    pub label_size_pt: Option<f64>,
    pub label_color: Option<u32>,
    pub east_asian_vertical: bool,
}

/// 범례 위치 (`c:legendPos`). C1c #1882 갭③.
///
/// 기본값 Bottom — `c:legend`/`legendPos` 미존재 시 현행 하단 배치를 유지한다
/// (모델을 직접 구성하는 기존 테스트·XML 보호). Right만 우측 세로 스택으로
/// 렌더하며 Left/Top은 하단 폴백(코퍼스 전 샘플이 r — 확장은 후속).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LegendPos {
    #[default]
    Bottom,
    Right,
    Left,
    Top,
}

/// 막대/라인 공용 그룹화 방식 (`c:grouping`). 막대는 `clustered`/`standard`,
/// 라인은 `standard`를 Clustered로 흡수. 라인 누적은 `line_grouping`에 저장. (C1d #2129)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BarGrouping {
    /// 묶은(side-by-side). `clustered`/`standard` 흡수.
    #[default]
    Clustered,
    /// 누적 (시리즈를 카테고리별로 쌓음).
    Stacked,
    /// 백분율 누적 (카테고리 합을 100%로 정규화).
    PercentStacked,
}

/// 분산형 표현 방식 (`c:scatterStyle`). C1b #1660.
///
/// 한컴 분산형 5종은 이 값만으로 렌더가 결정된다(곡선 2종은 동일 `smoothMarker`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ScatterStyle {
    /// 표식만 (점만, 선 없음).
    #[default]
    Marker,
    /// 직선 (선만, 표식 없음).
    Line,
    /// 직선 + 표식.
    LineMarker,
    /// 부드러운 곡선 + 표식.
    SmoothMarker,
}

impl ScatterStyle {
    /// `(선 표시, 곡선 여부, 표식 표시)`.
    pub fn flags(&self) -> (bool, bool, bool) {
        match self {
            Self::Marker => (false, false, true),
            Self::Line => (true, false, false),
            Self::LineMarker => (true, false, true),
            Self::SmoothMarker => (true, true, true),
        }
    }
}

/// 차트 종류
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum OoxmlChartType {
    /// 세로 막대 (barDir=col)
    Column,
    /// 가로 막대 (barDir=bar)
    Bar,
    /// 꺾은선
    Line,
    /// 원형
    Pie,
    /// 분산형 (x,y 산점도) (C1b #1660)
    Scatter,
    /// 주식형 (hiLowLines 고저선 / upDownBars 캔들) (C2a #2277)
    Stock,
    #[default]
    Unknown,
}

impl OoxmlChartType {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Column => "세로 막대",
            Self::Bar => "가로 막대",
            Self::Line => "꺾은선",
            Self::Pie => "원형",
            Self::Scatter => "분산형",
            Self::Stock => "주식형",
            Self::Unknown => "미지원",
        }
    }
}

/// 데이터 시리즈 (막대 한 묶음 또는 선 하나)
#[derive(Debug, Clone, Default)]
pub struct OoxmlSeries {
    /// 저장 계열 식별자. 표시 순서나 현재 Vec 색인과 같다고 가정하지 않는다.
    pub source_index: Option<u32>,
    /// 계열 자체의 `ser/spPr/ln`. 라벨·표식의 선과 구별한다.
    pub shape_line: LineSpec,
    pub name: String,
    /// Y 값 (막대/선/원형). 분산형에서는 `c:yVal`.
    pub values: Vec<f64>,
    /// 분산형 X 값 (`c:xVal`). 분산형 전용이며 그 외 차트에서는 빈 Vec. (C1b #1660)
    pub x_values: Vec<f64>,
    /// Logical Y indices absent from the chart cache. Numeric vectors retain their
    /// original positional API; the renderer leaves these slots empty.
    pub missing_values: Vec<usize>,
    /// Logical X indices absent from a scatter cache.
    pub missing_x_values: Vec<usize>,
    /// RGB 색상 (`0xRRGGBB`), 파서가 확정 못하면 None (렌더러가 기본 팔레트 적용)
    pub color: Option<u32>,
    /// Point-specific fills keyed by the saved logical index.
    pub point_colors: std::collections::BTreeMap<usize, u32>,
    pub point_lines: std::collections::BTreeMap<usize, LineSpec>,
    /// 시리즈 본인의 차트 타입 (콤보 차트에서 바/라인 구분용)
    pub series_type: OoxmlChartType,
    /// 이 시리즈가 속한 플롯의 c:axId 값 목록 (parser 내부에서 axis 분류에 사용)
    pub axis_ids: Vec<String>,
    /// 0 = 기본축(왼쪽/아래), 1 = 보조축(오른쪽/위)
    pub axis_group: u8,
    /// 숫자 포맷 코드 (예: "#,##0")
    pub format_code: Option<String>,
    /// 계열의 `c:dLbls/c:showVal` — 각 막대에 원본 값을 표시한다.
    pub show_values: bool,
    /// 계열 데이터 라벨의 `c:dLbls/c:txPr/a:defRPr@sz` (pt).
    pub data_label_size_pt: Option<f64>,
    /// 계열 데이터 라벨의 `c:dLbls/c:dLblPos@val`.
    pub data_label_position: Option<String>,
    /// 계열 `c:dLbls/c:txPr` 의 글자색.
    pub data_label_color: Option<u32>,
    /// 계열 `c:dLbls/c:numFmt@formatCode` (`sourceLinked="0"`) — 레이블 값 서식.
    pub data_label_format_code: Option<String>,
    /// 계열 `c:dLbls/c:showSerName` — 레이블에 계열 이름을 함께 쓴다.
    pub data_label_show_series_name: bool,
    /// 계열 `c:dLbls/c:separator` — 이름과 값 사이 구분자.
    pub data_label_separator: Option<String>,
    /// 점별 `c:dLbls/c:dLbl` — 해당 점에서 계열 설정을 대신한다.
    pub data_label_points: Vec<DataLabelPoint>,
    /// 점별 `c:dLbl/c:dLblPos@val`. 없는 점은 계열 위치(`data_label_position`)를 따른다.
    pub data_label_point_positions: std::collections::BTreeMap<usize, String>,
    /// 점별 `c:dLbl/c:layout/c:manualLayout` 의 x·y — 기본 자리에서 옮긴 거리(차트 상자 비율).
    pub data_label_point_offsets: std::collections::BTreeMap<usize, (f64, f64)>,
    /// 계열 내부 `<c:marker>` 상태 — 주식형 종가와 꺾은선의 표식 판정에 사용한다. (C2a #2277)
    pub marker_symbol: SeriesMarker,
    /// 계열 레벨 `<c:explosion val>` (%) — 쪼개진원형: 전 슬라이스를 중심각
    /// 방향으로 반지름×값/100 만큼 이동(코퍼스 25). dPt 단위 explosion은
    /// 코퍼스 부재로 범위 외. (C2b #2278 Stage 3 v3)
    pub explosion: Option<f64>,
    /// [#6053] 계열 `<c:spPr><a:ln><a:noFill/>` — 선을 그리지 않는다는 명시.
    ///
    /// **주식형에서만 소비한다.** 코퍼스 주식형은 계열 전건이 이 표기를 달고 있어 선이 없고,
    /// 고저선·캔들만으로 그림이 선다. 표기가 없는 계열(한컴 편집기가 새로 더한 계열)은 기본
    /// 선 스타일이라 한컴이 선으로 그린다 — 그 차이를 담는 필드다.
    ///
    /// 막대·꺾은선·분산형은 자기 규칙(`line_markers`·`scatter_style`)으로 선을 정하므로
    /// 이 값을 보지 않는다.
    pub line_none: bool,
    /// [#6624] 계열 `c:spPr > a:ln w` — 선 굵기(EMU, 12700 = 1pt). 점별(`c:dPt`)·표식
    /// (`c:marker`) 의 spPr 은 제외. 없으면 렌더러가 Office 기본 2.25pt 를 쓴다
    /// (한컴 꺽은선형 실측 3px = 2.25pt).
    pub line_width_emu: Option<u32>,
}

impl OoxmlChart {
    /// 파싱 입력: OOXMLChartContents 원본 바이트 (UTF-8 XML)
    pub fn parse(xml: &[u8]) -> Option<Self> {
        parser::parse_chart_xml(xml)
    }

    /// 주어진 영역에 SVG 조각으로 렌더링한다.
    /// 반환값은 `<g>...</g>` 또는 여러 요소로 구성된 SVG 문자열 조각.
    pub fn render_svg(&self, x: f64, y: f64, w: f64, h: f64) -> String {
        renderer::render_chart_svg(self, x, y, w, h)
    }

    /// 호스트의 실제 글꼴 측정을 범례의 예약 폭과 배치에 공급한다.
    pub fn render_svg_with_text_measure(
        &self,
        bounds: [f64; 4],
        measure: &dyn Fn(&str, f64, &str) -> f64,
    ) -> String {
        let [x, y, w, h] = bounds;
        renderer::render_chart_svg_with_text_measure(self, x, y, w, h, measure)
    }

    /// 시리즈가 여러 타입을 섞어 쓰는지 (콤보 차트) 여부
    pub fn is_combo(&self) -> bool {
        let mut types: std::collections::HashSet<OoxmlChartType> = std::collections::HashSet::new();
        for s in &self.series {
            if s.series_type != OoxmlChartType::Unknown {
                types.insert(s.series_type);
            }
        }
        types.len() > 1
    }
}
