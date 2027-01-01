//! 문서 전체 구조 (Document, Section, SectionDef)

use super::bin_data::{BinData, BinDataContent};
use super::footnote::FootnoteShape;
use super::header_footer::MasterPage;
use super::page::{PageBorderFill, PageDef};
use super::paragraph::Paragraph;
use super::style::{BorderFill, Bullet, CharShape, Font, Numbering, ParaShape, Style, TabDef};
use super::*;

/// rhwp가 HWP5 원본에서 생성한 HWPX임을 표시하는 ZIP 보조 엔트리 경로.
///
/// 이 마커가 있는 HWPX는 XML 컨테이너 형식이지만 pagination/lineSeg 부재 시멘틱은
/// HWP5 원본을 따라야 한다. 한컴은 미지의 ZIP 엔트리를 무시하며, 한컴에서 다시 저장하면
/// 마커가 사라져 native HWPX로 취급된다.
pub const HWP5_ORIGIN_HWPX_MARKER_PATH: &str = "META-INF/rhwp-hwp5-origin";

/// rhwp가 채우기·선 `alpha`를 한/글처럼 0~255 정수로 쓴 HWPX임을 표시하는 ZIP 보조 엔트리.
///
/// 예전 rhwp는 `alpha`를 0.0~1.0 비율로 써서 완전 투명(255)이 정수 `1`과 같은 글자가 된다.
/// rhwp 원본 마커(HWP5·HWP3)가 있는데 이 표지가 없으면 그 시절 저장본이므로 비율로 읽는다.
/// 한컴에서 다시 저장하면 두 마커가 모두 사라져 한컴 정수 규칙을 따른다.
pub const RHWP_BYTE_ALPHA_HWPX_MARKER_PATH: &str = "META-INF/rhwp-byte-alpha";

/// 제어 슬롯을 포함하는 문단 UTF-16 축으로 LineSeg를 저장하는 생산자 계약.
/// 이전 `1` 산출물의 축 해석은 읽기 호환 경로에서 유지한다.
pub const HWP5_ORIGIN_HWPX_PARAGRAPH_AXIS: &[u8] = b"2:paragraph-utf16";

/// HWP3 원본에서 HWPX 로 export 한 산출물 마커 — 재열람 시 hwp3_lineage 를
/// 복원해 직파싱 HWP3 와 같은 레이아웃 계약(저장-스텝 등)을 밟게 한다.
/// 없으면 render-diff 왕복이 프로파일 차이만큼 갈라진다(hwp3-sample p7 14.9px).
pub const HWP3_ORIGIN_HWPX_MARKER_PATH: &str = "META-INF/rhwp-hwp3-origin";

/// [#8303] HWP3 원본에서 만든 HWPX 가 `textpos` 를 문단 UTF-16 축으로 싣는다는 생산자 표지.
///
/// 값은 [`HWP5_ORIGIN_HWPX_PARAGRAPH_AXIS`] 와 같다. 한컴 2020·2024 가 같은 HWP3 을 HWPX 로
/// 저장할 때 구역·단 정의 자리를 센 축으로 쓰고(`hwp3-table-caption` 문단 0 줄 1:
/// `textpos=62`), 그 자리를 뺀 값(46)은 한컴이 표를 한 줄 아래에 인쇄한다. HWP3 원본의
/// 마커 값(`hwp3_page_ownership`)과 분리해 두어, 표지가 없는 이전 산출물은 종전 축으로 읽는다.
pub const HWP3_ORIGIN_HWPX_PARAGRAPH_AXIS_PATH: &str = "META-INF/rhwp-hwp3-paragraph-axis";

/// 원본 HWP3의 외부 생성·재정렬 요청을 저장 왕복에서 보존한다.
pub const HWP3_EXTERNAL_REALIGN_STREAM_PATH: &str = "/RhwpHwp3ExternalRealign";
pub const HWP3_EXTERNAL_REALIGN_HWPX_PATH: &str = "META-INF/rhwp-hwp3-external-realign";

/// [Issue #1770] HWPX-origin 마커 스트림 경로.
///
/// rhwp 의 HWPX→HWP 변환은 LINE_SEG 를 verbatim 직렬화하므로 산출 HWP5 의 IR 은
/// HWPX 시멘틱 그대로다. 재파스 시 이 마커로 `Document::is_hwpx_variant` 를 세워
/// pagination/렌더의 `is_hwpx_source` 분기(RowBreak 분할 tolerance 등)를 HWPX 로
/// 해석한다 — 같은 IR 이 같은 쪽수(roundtrip 자기정합, 2953495 4→5쪽 divergence 해소).
/// 한컴은 미지의 루트 스트림을 무시하고(열림 계약 게이트로 검증), 한컴에서 재저장하면
/// 마커가 사라지며 그 문서는 진짜 native HWP5 가 되므로 시멘틱이 자기일관적이다.
pub const HWPX_ORIGIN_STREAM_PATH: &str = "/RhwpHwpxOrigin";

/// [#8310] `/RhwpHwpxOrigin` 값 — 원본 HWPX 의 저장 줄 계약을 지닌 변환본.
///
/// 한컴 HWPX(rhwp 출처 표식 없음)에서 만든 HWP 는 본문 저장 줄을 원본 HWPX 와 같게 쓴다 —
/// 원본 좌표 스냅샷(#5847)과 "저장 줄 없음". 다시 열 때 HWPX 와 같은 XML import 규칙으로
/// 줄을 재구성해야 같은 조판 입력이 된다. 종전 값 `1` 은 이 계약 없이 쓴 변환본이므로
/// 값으로 구분해 종전 파일의 읽기 규칙을 바꾸지 않는다.
pub const HWPX_ORIGIN_SOURCE_LINES: &[u8] = b"2";

/// [#9039] `/RhwpHwpxOrigin` 의 HWP 줄 규칙 값(`1`)을 HWPX 로 옮기는 ZIP 보조 엔트리.
///
/// 값 `1` 의 HWP 는 HWPX 계보(`hwpx_stored_layout`)로 조판하지만 저장 줄은 HWP 규칙으로
/// 읽는다 — XML import 의 줄 재구성(원점에 머문 본문 사다리 재조판 등)을 하지 않는다.
/// 이 계약을 싣지 않고 HWPX 로 저장하면 다시 열 때 같은 저장 줄이 XML 규칙으로 다시
/// 짜여 원본과 갈라진다(`issue2439_…`: 33문단의 저장 줄 전부). 값은 원본 스트림 값을
/// 그대로 싣고, HWPX → HWP 저장은 이 값을 `/RhwpHwpxOrigin` 으로 되돌린다.
pub const HWPX_ORIGIN_HWPX_MARKER_PATH: &str = "META-INF/rhwp-hwpx-origin";

/// [#3707] HWP3 출처 마커. `RhwpHwpxOrigin` 과 같은 방식이다.
///
/// HWP3 파싱은 `apply_hwp3_origin_fixup` 으로 `margin_bottom` 에서 1600 HU(21.3px)를
/// 빼 한글97 의 마지막 줄 tolerance 를 모방한다. 그 보정은 IR 에만 있고 저장 파일의
/// 여백은 원본 그대로다(그래야 한컴이 보는 기하가 원본과 같다). 그런데 재파싱 때
/// 보정을 다시 걸지 판단하는 조건이 **문단 대비 모양 비율**이라, 저장하며 문단마다
/// 모양이 생성돼 비율이 임계를 넘으면 보정이 사라진다(실측: ps 0.707 · cs 1.115 vs
/// 임계 0.05 / 0.15).
///
/// 그 21.3px 만큼 미주 단 가용이 줄어 단 전환이 일찍 걸리고, 2단 미주의 왼쪽 단이
/// 조기에 닫혀 미주가 다음 쪽으로 밀린다(SO-SUEOP 44쪽). 한컴은 원본·왕복본 모두
/// 두 단을 고르게 채우므로 보정이 유지되는 쪽이 정답지와 맞는다.
///
/// 저장 여백을 줄이는 대신 **출처만 기록**해 재파싱이 보정을 결정론적으로 되건다.
pub const HWP3_ORIGIN_STREAM_PATH: &str = "/RhwpHwp3Origin";

/// 파서가 모델링하지 않는 원시 레코드 (라운드트립 보존용)
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct RawRecord {
    /// 태그 ID
    pub tag_id: u16,
    /// 레벨 (트리 깊이)
    pub level: u16,
    /// 레코드 데이터
    pub data: Vec<u8>,
}

/// HWP 문서 전체를 나타내는 최상위 구조체
#[derive(Debug, Clone, Default)]
pub struct Document {
    /// 파일 헤더 정보
    pub header: FileHeader,
    /// 문서 속성
    pub doc_properties: DocProperties,
    /// 문서 정보 (DocInfo 스트림에서 파싱)
    pub doc_info: DocInfo,
    /// 본문 구역 리스트
    pub sections: Vec<Section>,
    /// 미리보기 데이터 (PrvImage, PrvText)
    pub preview: Option<Preview>,
    /// 바이너리 데이터 콘텐츠 (이미지, OLE 등)
    pub bin_data_content: Vec<BinDataContent>,
    /// 파서가 모델링하지 않는 추가 CFB 스트림 (라운드트립 보존용)
    /// (스트림 경로, 데이터)
    pub extra_streams: Vec<(String, Vec<u8>)>,
    /// HWPX 원본 보조 엔트리 (라운드트립 무손실 보존용).
    /// IR 로 모델링되지 않는 ZIP 엔트리(version.xml, settings.xml, Preview/* 등)의
    /// 원본 바이트를 (경로, 데이터)로 보존한다. HWPX 직렬화 시 하드코딩 상수 대신
    /// 같은 경로의 원본을 그대로 출력하여 플랫폼/인쇄설정/미리보기 손실을 막는다.
    pub hwpx_aux_entries: Vec<(String, Vec<u8>)>,
    /// [Task #1001] HWP3 → HWP5 변환본 여부 (휴리스틱 식별).
    /// 변환본의 ParaShape spacing/margin 은 HWP3 원본의 2배 단위로 저장되어
    /// 한컴 viewer 와 일치하려면 typeset 단계에서 1/2 보정 필요.
    pub is_hwp3_variant: bool,
    /// [Issue #1770] rhwp 가 HWPX 에서 변환한 HWP5 여부 (`/RhwpHwpxOrigin` 마커
    /// 스트림 감지, 결정론). 변환은 LINE_SEG 를 verbatim 직렬화하므로 IR 은 HWPX
    /// 시멘틱 그대로다 — pagination/렌더의 `is_hwpx_source` 분기(RowBreak 분할
    /// tolerance 2.0 vs 64.0px 등)를 HWPX 로 해석해야 같은 IR 이 같은 쪽수가 된다
    /// (roundtrip 자기정합). native HWP5 는 마커가 없어 불변.
    pub is_hwpx_variant: bool,
    /// [#2403 Stage 1] 문서 출처 서명 — 파서가 확정하는 단일 진실.
    /// `is_hwp3_variant`/`is_hwpx_variant` 는 shim 으로 존치하며 파서의 같은
    /// 쓰기 지점에서 동기된다. 레이아웃 분기는 [`Self::layout_profile`] 경유.
    pub provenance: crate::model::provenance::SourceProvenance,
    /// 메모 댓글 관계 (댓글 필드 번호, 부모 메모 필드 번호), 댓글을 단 차례.
    /// HWP `MemoExtended` 스트림·HWPX `Contents/memoExtended.xml` (`model::memo_extended`).
    pub memo_parents: Vec<(u32, u32)>,
}

/// 미리보기 데이터 (PrvImage, PrvText 스트림)
#[derive(Debug, Clone, Default)]
pub struct Preview {
    /// 썸네일 이미지 (BMP 또는 GIF)
    pub image: Option<PreviewImage>,
    /// 미리보기 텍스트
    pub text: Option<String>,
}

/// 썸네일 이미지
#[derive(Debug, Clone)]
pub struct PreviewImage {
    /// 이미지 포맷
    pub format: PreviewImageFormat,
    /// 이미지 바이너리 데이터
    pub data: Vec<u8>,
}

/// 썸네일 이미지 포맷
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PreviewImageFormat {
    /// PNG 이미지
    Png,
    /// BMP 이미지
    Bmp,
    /// GIF 이미지
    Gif,
    /// 알 수 없는 포맷
    Unknown,
}

/// 파일 헤더 정보 (FileHeader 스트림)
#[derive(Debug, Clone, Default)]
pub struct FileHeader {
    /// HWP 버전
    pub version: HwpVersion,
    /// 파일 속성 비트 플래그
    pub flags: u32,
    /// 압축 여부
    pub compressed: bool,
    /// 암호 설정 여부
    pub encrypted: bool,
    /// 배포용 문서 여부
    pub distribution: bool,
    /// 원본 FileHeader 256바이트 (직렬화 시 원본 복원용)
    pub raw_data: Option<Vec<u8>>,
}

/// HWP 파일 버전
#[derive(Debug, Clone, Default)]
pub struct HwpVersion {
    pub major: u8,
    pub minor: u8,
    pub build: u8,
    pub revision: u8,
}

/// 문서 속성 (HWPTAG_DOCUMENT_PROPERTIES)
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct DocProperties {
    /// 원본 레코드 바이트 (라운드트립 보존용)
    pub raw_data: Option<Vec<u8>>,
    /// 구역 개수
    pub section_count: u16,
    /// 페이지 시작 번호
    pub page_start_num: u16,
    /// 각주 시작 번호
    pub footnote_start_num: u16,
    /// 미주 시작 번호
    pub endnote_start_num: u16,
    /// 그림 시작 번호
    pub picture_start_num: u16,
    /// 표 시작 번호
    pub table_start_num: u16,
    /// 수식 시작 번호
    pub equation_start_num: u16,
    /// 캐럿 위치: 리스트 아이디
    pub caret_list_id: u32,
    /// 캐럿 위치: 문단 아이디
    pub caret_para_id: u32,
    /// 캐럿 위치: 문단 내 글자 위치
    pub caret_char_pos: u32,
}

/// 문서 정보 (DocInfo 스트림의 ID 매핑 데이터)
#[derive(Debug, Clone, Default)]
pub struct DocInfo {
    /// 바이너리 데이터 목록
    pub bin_data_list: Vec<BinData>,
    /// 글꼴 목록 (언어별: 한글, 영어, 한자, 일어, 기타, 기호, 사용자)
    pub font_faces: Vec<Vec<Font>>,
    /// 테두리/배경 목록
    pub border_fills: Vec<BorderFill>,
    /// 글자 모양 목록
    pub char_shapes: Vec<CharShape>,
    /// 탭 정의 목록
    pub tab_defs: Vec<TabDef>,
    /// 문단 번호 정의 목록
    pub numberings: Vec<Numbering>,
    /// 글머리표 정의 목록
    pub bullets: Vec<Bullet>,
    /// 문단 모양 목록
    pub para_shapes: Vec<ParaShape>,
    /// 스타일 목록
    pub styles: Vec<Style>,
    /// 파서가 모델링하지 않는 추가 레코드 (DOC_DATA, FORBIDDEN_CHAR 등)
    pub extra_records: Vec<RawRecord>,
    /// [Issue #6208] 문서에 실린 **인쇄 방식**(모아 찍기 등).
    ///
    /// HWP5 는 `DocInfo`/`HWPTAG_DOC_DATA`(tag 27)의 `(u32 key, u32 value)` 목록 중
    /// 키 `0x0006_4006`, HWPX 는 `settings.xml` 의
    /// `<config:config-item name="PrintMethod">` 에 같은 값을 싣는다.
    /// 원본에 항목이 없으면 `None`.
    ///
    /// **rhwp 는 이 값을 출력에 반영하지 않는다** — 파싱·노출 전용이다.
    /// 한글 오라클 PDF 와 대조할 때 이 값이 [`print_method_implies_nup`] 이면
    /// 한글 쪽 장 수·용지 방향이 rhwp 와 다르므로, 좌표를 그대로 견주면 오판한다.
    /// 저장은 `extra_records` / `raw_stream` 의 원본 바이트가 담당하므로 이 필드는
    /// 직렬화에 쓰이지 않는다(파생 값).
    pub print_method: Option<u32>,
    /// 원본 DocInfo 레코드 스트림 바이트 (직렬화 시 원본 복원용)
    pub raw_stream: Option<Vec<u8>>,
    /// Bullet 개수 (ID_MAPPINGS에 포함, bullets.len()과 동기화)
    pub bullet_count: u32,
    /// MemoShape 개수 (ID_MAPPINGS에 포함, 현재 파싱 미지원이지만 보존 필요)
    pub memo_shape_count: u32,
    /// ID_MAPPINGS의 변경 추적 정의·작성자 개수 (원본 보존).
    pub track_change_count: u32,
    pub track_change_author_count: u32,
    /// 읽을 때 검토 이력을 사용했거나 이력을 포기하고 현행 본문을 선택한 HWP5 원본 구역 번호.
    /// 저장할 수 없는 검토 이력을 보고하기 위한 정보다. 편집 후 구역 번호와는 별개이며
    /// DocInfo 레코드로 내보내거나 검토 내용을 현행 본문으로 복원하는 데 쓰지 않는다.
    pub source_viewtext_sections: Vec<u32>,
    /// HWPX 헤더 `<hh:refList>` 안의 `<hh:memoProperties>...</hh:memoProperties>`
    /// (또는 자기닫힘) 블록을 원본 그대로 보존한다. `extra_records`의
    /// HWPTAG_MEMO_SHAPE 바이너리는 hwpx→hwp5 변환 전용이라 hwpx→hwpx
    /// 라운드트립 시 refList에 재방출되지 않아, memoPr(메모 테두리/색상 모양)이
    /// 통째로 소실되는 문제를 splice 보존으로 막는다. 원본에 없으면 None.
    pub memo_properties_xml: Option<String>,
    /// DISTRIBUTE_DOC_DATA 레코드 제거 플래그 (serializer에서 raw_stream surgical remove 수행)
    pub distribute_doc_data_removed: bool,
    /// raw_stream이 model 변경과 동기화되지 않음 (serializer에서 재생성 필요)
    pub raw_stream_dirty: bool,
    /// HWPX 헤더의 `</hh:refList>` 와 `</hh:head>` 사이 문서 설정 블록
    /// (compatibleDocument/docOption/trackchageConfig)을 원본 그대로 보존한다.
    /// 본문과 무관한 문서 전역 설정이라 헤더를 재생성해도 이 구간만은 원본을
    /// splice 해 무손실을 보장한다(content.hpf metadata 보존과 동일 전략).
    /// 원본 HWPX가 없으면(HWP5 경로 등) None → serializer가 하드코딩 폴백.
    pub hwpx_head_tail: Option<String>,
    /// HWPX `<hh:head version="X.Y">` 의 HWPML 스키마 버전. 문서별로 다르므로
    /// (1.2~1.5 등) 원본 값을 보존해 직렬화 때 그대로 재방출한다.
    /// 원본 HWPX가 없으면 None → serializer가 "1.2" 폴백.
    pub hwpml_version: Option<String>,
    /// [#4493] raw_stream 출처 봉인 — 파싱(+로드 픽스업) 완료 시점의 모델 상태와
    /// 원본 바이트의 다이제스트 쌍. 저장 시 둘 다 일치할 때만 raw 를 재사용한다.
    /// 계약 전문은 `model::raw_provenance` 모듈 주석.
    pub raw_provenance: Option<crate::model::raw_provenance::DocInfoSeal>,
}

impl DocInfo {
    /// 문서의 변경 추적 설정(`<hh:trackchageConfig flags>` · HWP5 `HWPTAG_TRACKCHANGE` 첫 `u32`).
    ///
    /// 이 값은 이름과 달리 **조판에 영향을 준다** — 한글이 `flags="0"` 문서를 열면 같은
    /// 내용이 한 쪽 더 늘어난다(00295 실측: 원본 1쪽, rhwp 저장본 2쪽, 이 값만 56 으로
    /// 바꾸면 다시 1쪽). HWP5 는 `HWPTAG_TRACKCHANGE` 레코드 첫 `u32` 에 싣는다(파서가
    /// 모델링하지 않아 `extra_records` 에 원시 보존된다). 레코드가 없으면 56 — 한컴
    /// 실측이다: 코퍼스 6,473 문서 중 4,588 이 레코드를 갖고 그중 4,555 가 56 이며,
    /// 레코드가 **없는** 문서(00000·00001)를 한글로 저장해도 `flags="56"` 이 나온다.
    /// 4바이트가 안 되는 손상 레코드도 기본값으로 떨어진다.
    pub fn track_change_flags(&self) -> u32 {
        self.extra_records
            .iter()
            .find(|r| r.tag_id == crate::parser::tags::HWPTAG_TRACKCHANGE)
            .and_then(|r| r.data.get(..4))
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
            .unwrap_or(TRACK_CHANGE_FLAGS_DEFAULT)
    }
}

/// 한컴이 `HWPTAG_TRACKCHANGE` 없는 문서에 쓰는 변경 추적 설정값 (실측).
pub const TRACK_CHANGE_FLAGS_DEFAULT: u32 = 56;

/// 문서 연결의 번호 이어받기. 한글 2024는 경로 260 WCHAR 뒤의 DWORD에
/// 쪽 번호(bit 0)와 각주 번호(bit 1)를 둔다. DocInfo의 인쇄 방식과 별개다.
#[derive(Clone, Copy, Default)]
pub(crate) struct LinkInheritance {
    pub page: bool,
    pub footnote: bool,
}

impl LinkInheritance {
    pub const STREAM: &str = "/DocOptions/_LinkDoc";
    const PATH_BYTES: usize = 260 * 2;

    pub fn stream(self) -> Vec<u8> {
        let mut data = vec![0; Self::PATH_BYTES];
        let flags = u32::from(self.page) | (u32::from(self.footnote) << 1);
        data.extend_from_slice(&flags.to_le_bytes());
        data
    }

    pub fn from_document(doc: &Document) -> Self {
        let flags = doc
            .extra_streams
            .iter()
            .find(|(path, _)| path == Self::STREAM)
            .and_then(|(_, data)| data.get(Self::PATH_BYTES..Self::PATH_BYTES + 4))
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
            .unwrap_or_default();
        Self {
            page: flags & 1 != 0,
            footnote: flags & 2 != 0,
        }
    }
}

/// HWP5 `HWPTAG_DOC_DATA` 안에서 인쇄 방식을 담는 키.
///
/// 레코드는 `(u32 key, u32 value)` 의 평평한 목록이고 **키 순서가 문서마다 다르다** —
/// 인덱스가 아니라 키로 찾아야 한다(156458354 는 3번째, 156543798 은 3번째지만
/// 뒤쪽 항목들의 순서가 서로 다르다).
pub const HWP5_DOC_DATA_KEY_PRINT_METHOD: u32 = 0x0006_4006;

/// 이 인쇄 방식이 **모아 찍기**(한 장에 여러 쪽)인지.
///
/// 한글 2020 실측(코퍼스 표본 1건씩, COM `FileSaveAs` PDF):
///
/// | 값 | 한글 출력 | rhwp 출력 |
/// |---|---|---|
/// | 0 · 1 · 3 | 세로, 쪽수 일치 | 일치 |
/// | **4** | **2쪽 841×595 가로** | 4쪽 세로 |
/// | **5** | **1쪽 841×595 가로** | 3쪽 세로 |
///
/// 즉 0·1·3 은 용지 기하에 영향이 없고 4·5 만 장 수·방향을 바꾼다.
pub fn print_method_implies_nup(print_method: Option<u32>) -> bool {
    matches!(print_method, Some(4) | Some(5))
}

/// 본문의 구역 (Section)
#[derive(Debug, Clone, Default)]
pub struct Section {
    /// 구역 정의
    pub section_def: SectionDef,
    /// 문단 리스트
    pub paragraphs: Vec<Paragraph>,
    /// 본문 문단 뒤에 저장된 바탕쪽·메모 목록. 본문 raw_stream과 수명을 분리한다.
    pub trailing_lists: Option<crate::model::section_tail::SectionTail>,
    /// 원본 BodyText 레코드 스트림 바이트 (직렬화 시 원본 복원용)
    /// 편집 시 None으로 초기화하여 재직렬화 유도
    pub raw_stream: Option<Vec<u8>>,
    /// [#4488] raw_stream 출처 봉인 — 파싱(+로드 픽스업) 완료 시점의 모델 상태와
    /// 원본 바이트의 다이제스트 쌍. 저장 시 둘 다 일치할 때만 raw 를 재사용한다.
    /// 계약 전문은 `model::raw_provenance` 모듈 주석.
    pub raw_provenance: Option<crate::model::raw_provenance::SectionSeal>,
}

impl Section {
    /// 유효 용지는 원본을 열면 마지막, 나눈 직후에는 첫 정의와 일치한다.
    /// 병합 때도 앞 구역의 첫 용지를 유효값으로 돌려놓는다.
    /// 각 문단에서 정의를 하나씩 내보낼 수 있고 유효값이 양 끝 중 하나와 일치할 때만
    /// 문단마다 보관된 용지 설정을 사용한다.
    pub(crate) fn first_source_page_def(&self) -> Option<&PageDef> {
        let effective = &self.section_def.page_def;
        let (first, rest) = self.paragraphs.split_first()?;
        let mut leading = source_page_defs(first);
        let page = leading.next()?;
        if leading.next().is_some()
            || page.layout_stored_size() != (page.width, page.height)
            || effective.layout_stored_size() != (effective.width, effective.height)
        {
            return None;
        }

        // 한 문단에 여러 정의가 있으면 HWPX가 첫 secPr만 기록하므로
        // 마지막 설정이 사라지지 않게 기존 유효값을 우선한다.
        let mut last = None;
        for paragraph in rest {
            let mut pages = source_page_defs(paragraph);
            if let Some(next) = pages.next() {
                if pages.next().is_some() {
                    return None;
                }
                last = Some(next);
            }
        }

        // 중간 정의와 우연히 같은 값으로 구역 메타만 고친 경우에도 편집을 저장한다.
        let last = last?;
        (same_source_page(page, effective) || same_source_page(last, effective)).then_some(page)
    }

    pub(crate) fn first_page_def_for_export(&self) -> &PageDef {
        // 첫 정의와 유효값이 같은 보통 구역은 편집할 때마다 뒤 문단을 훑을 필요가 없다.
        let effective = &self.section_def.page_def;
        if self
            .paragraphs
            .first()
            .and_then(|p| source_page_defs(p).next())
            .is_some_and(|page| same_source_page(page, effective))
        {
            return effective;
        }
        self.first_source_page_def()
            .unwrap_or(&self.section_def.page_def)
    }

    /// 문단 편집과 조판이 같은 용지를 쓴다. 구역 첫 문단에는 직접 고친
    /// 구역 용지가 우선하며 뒤쪽에서는 마지막 쪽 나누기의 정의를 이어 쓴다.
    pub(crate) fn page_def_for_paragraph(&self, index: usize) -> &PageDef {
        self.paragraphs
            .get(1..=index)
            .and_then(|body| body.iter().rev().find_map(page_def_at_break))
            .unwrap_or_else(|| self.first_page_def_for_export())
    }

    /// `removed` 문단을 지워 유효 용지를 주던 정의가 본문에서 모두 사라지면, 저장본을
    /// 다시 열 때처럼 남은 마지막 정의의 용지를 돌려준다. 남은 정의가 없거나 구역
    /// 메타만 직접 바꿔 처음부터 맞는 정의가 없던 구역은 지금 용지를 그대로 쓴다.
    pub(crate) fn page_def_after_removing(
        &self,
        removed: std::ops::Range<usize>,
    ) -> Option<PageDef> {
        let effective = &self.section_def.page_def;
        let mut lost = false;
        let mut last = None;
        for (index, paragraph) in self.paragraphs.iter().enumerate() {
            for page in source_page_defs(paragraph) {
                let represented = same_source_page(page, effective);
                if removed.contains(&index) {
                    lost |= represented;
                } else if represented {
                    return None;
                } else {
                    last = Some(page);
                }
            }
        }
        // 조판 전용 하단 허용치는 정의가 아니라 문서의 출처가 정한다.
        last.filter(|_| lost).map(|page| PageDef {
            pagination_bottom_tolerance: effective.pagination_bottom_tolerance,
            ..page.clone()
        })
    }

    /// `first` 문단부터 다음 구역 정의 앞까지, 앞 정의의 용지를 이어 쓰는 문단들.
    pub(crate) fn paragraphs_before_next_page_def(&self, first: usize) -> std::ops::Range<usize> {
        let following = &self.paragraphs[first..];
        let count = following
            .iter()
            .position(|paragraph| source_page_defs(paragraph).next().is_some())
            .unwrap_or(following.len());
        first..first + count
    }
}

/// 문단의 구역 정의들이 보관한 용지.
fn source_page_defs(paragraph: &Paragraph) -> impl Iterator<Item = &PageDef> {
    paragraph
        .controls
        .iter()
        .filter_map(|control| match control {
            super::control::Control::SectionDef(def) => Some(&def.page_def),
            _ => None,
        })
}

/// 문단 앞 쪽·구역 나누기로 시작한 용지. 한 문단에 여러 정의가 겹치면
/// 저장 때와 같이 모호한 중간 정의를 적용하지 않는다.
pub(crate) fn page_def_at_break(paragraph: &Paragraph) -> Option<&PageDef> {
    use super::paragraph::ColumnBreakType;
    if !matches!(
        paragraph.column_type,
        ColumnBreakType::Page | ColumnBreakType::Section
    ) {
        return None;
    }
    let mut pages = source_page_defs(paragraph);
    let page = pages.next()?;
    (pages.next().is_none() && page.layout_stored_size() == (page.width, page.height))
        .then_some(page)
}

/// 두 용지의 저장 설정이 같은지 본다. 방향은 landscape로 비교하고 조판 전용
/// 하단 허용치는 비교하지 않는다.
pub(crate) fn same_source_page(a: &PageDef, b: &PageDef) -> bool {
    a.width == b.width
        && a.height == b.height
        && a.margin_left == b.margin_left
        && a.margin_right == b.margin_right
        && a.margin_top == b.margin_top
        && a.margin_bottom == b.margin_bottom
        && a.margin_header == b.margin_header
        && a.margin_footer == b.margin_footer
        && a.margin_gutter == b.margin_gutter
        && a.landscape == b.landscape
        && a.binding == b.binding
        && (a.attr & !1) == (b.attr & !1)
}

/// HWP5 구역 정의 속성 bit 20-21 값과 쪽 번호 종류(`page_num_type`, 1=홀수·2=짝수)를 서로 바꾼다.
/// 한컴 12.30은 HWP에 홀수 시작을 2, 짝수 시작을 1로 쓴다(HWPX `ODD`·`EVEN` 저장본을 HWP로 저장해 확인).
/// 서로 맞바꾸기라 읽기와 쓰기에 함께 쓴다.
pub fn hwp_page_num_type(value: u8) -> u8 {
    match value {
        1 => 2,
        2 => 1,
        other => other,
    }
}

/// 구역 정의 (HWPTAG_CTRL_HEADER - 'secd')
#[derive(Debug, Clone, Default, serde::Serialize)]
pub struct SectionDef {
    /// 구역 자체의 hp:parameterset.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hwpx_parameter_set: Option<Box<crate::model::hwpx_property::HwpxProperty>>,
    /// 프레젠테이션 설정과 그 전용 배경. 일반 인쇄의 쪽 배경과 구별한다.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hwpx_presentation: Option<Box<crate::model::hwpx_property::HwpxProperty>>,
    /// 속성 비트 플래그
    pub flags: u32,
    /// 단 간격
    pub column_spacing: HwpUnit16,
    /// 세로 줄맞춤 간격 (0=off, 양수=HWPUNIT 단위)
    pub line_grid: HwpUnit16,
    /// 가로 줄맞춤 간격 (0=off, 양수=HWPUNIT 단위)
    pub char_grid: HwpUnit16,
    /// 기본 탭 간격
    pub default_tab_spacing: HwpUnit,
    /// 쪽 번호 (0이면 앞 구역에 이어서)
    pub page_num: u16,
    /// 쪽 번호 종류 (flags bit 20-21): 0=이어서, 1=홀수, 2=짝수
    /// (사용자 지정은 page_num > 0 으로 구분)
    pub page_num_type: u8,
    /// 그림 번호
    pub picture_num: u16,
    /// 표 번호
    pub table_num: u16,
    /// 수식 번호
    pub equation_num: u16,
    /// 용지 설정
    pub page_def: PageDef,
    /// 각주 모양
    pub footnote_shape: FootnoteShape,
    /// 미주 모양
    pub endnote_shape: FootnoteShape,
    /// 쪽 테두리/배경
    pub page_border_fill: PageBorderFill,
    /// 머리말 감추기
    pub hide_header: bool,
    /// 꼬리말 감추기
    pub hide_footer: bool,
    /// 바탕쪽 감추기
    pub hide_master_page: bool,
    /// 테두리 감추기
    pub hide_border: bool,
    /// 배경 감추기
    pub hide_fill: bool,
    /// [#5717] 구역 첫 쪽에만 테두리 표시 (HWP5 flags bit 8, HWPX visibility
    /// `border="SHOW_FIRST"`). 한글 2022 실측 — 켜지면 쪽 테두리를 구역 첫 쪽에만
    /// 그린다(꺼진 [X,1,1] 테두리 문서는 전 쪽에 그린다: 156494214 3/3쪽).
    pub first_page_border: bool,
    /// [#5717] 구역 첫 쪽에만 배경 표시 (HWP5 flags bit 9, HWPX visibility
    /// `fill="SHOW_FIRST"`). 성북구 자원순환집행계획 실측: bit9 문서의 남색 배경을
    /// 한글은 1쪽에만, rhwp 는 172쪽 전부에 칠했다.
    pub first_page_fill: bool,
    /// 빈 줄 감추기 (bit 19): 페이지 시작 부분의 빈 줄 2개까지 높이 0 처리
    pub hide_empty_line: bool,
    /// 텍스트 방향 (0: 가로, 1: 세로)
    pub text_direction: u8,
    /// 개요 번호 ID (SectionDef 바이트 14-15, Numbering 테이블 참조, 1-based)
    pub outline_numbering_id: u16,
    /// [#2779] 메모 모양 ID (HWPX `secPr@memoShapeIDRef`, header.xml `hh:memoPr@id` 참조).
    /// HWP5 SECTION_DEF 고정 필드에는 대응 슬롯이 없어 HWPX 경로 전용 보존 필드다.
    pub memo_shape_id: u16,
    /// CTRL_HEADER 데이터의 파싱된 필드 이후 추가 바이트 (라운드트립 보존용)
    pub raw_ctrl_extra: Vec<u8>,
    /// 추가 쪽 테두리/배경 (2번째, 3번째 등)
    pub extra_page_border_fills: Vec<PageBorderFill>,
    /// 파서가 인식하지 못한 자식 레코드 (바탕쪽 등, 라운드트립 보존용).
    /// 첫 중첩 CTRL_HEADER 전의 SectionDef 직접 자식 CTRL_DATA는
    /// Paragraph.ctrl_data_records가 소유한다.
    pub extra_child_records: Vec<RawRecord>,
    /// 바탕쪽 (extra_child_records에서 파싱, 렌더링 전용)
    pub master_pages: Vec<MasterPage>,
}

impl SectionDef {
    /// 원고지 정서법 (HWP5 flags bit 22, HWPX `<hp:grid wonggojiFormat>`).
    pub const WONGOJI_FORMAT: u32 = 1 << 22;

    pub fn wonggoji_format(&self) -> bool {
        self.flags & Self::WONGOJI_FORMAT != 0
    }

    pub fn set_wonggoji_format(&mut self, on: bool) {
        if on {
            self.flags |= Self::WONGOJI_FORMAT;
        } else {
            self.flags &= !Self::WONGOJI_FORMAT;
        }
    }

    /// 원고지 칸 격자. 줄·글자 격자가 모두 있고 원고지 정서법이 켜진 구역만 칸에 맞춰 짠다.
    pub fn cell_grid(&self) -> Option<crate::model::paragraph::CellGrid> {
        (self.wonggoji_format() && self.line_grid > 0 && self.char_grid > 0).then(|| {
            crate::model::paragraph::CellGrid {
                line: i32::from(self.line_grid),
                cell: i32::from(self.char_grid),
            }
        })
    }
}

impl Document {
    /// HWPX 인쇄 설정의 편집 용지 표시 값. 미기재와 미지원 값은 구분한다.
    pub(crate) fn hwpx_print_crop_mark(settings: &[u8]) -> Option<bool> {
        let xml = std::str::from_utf8(settings).ok()?;
        let start = xml.find(r#"name="PrintCropMark""#)?;
        let value_start = start + xml[start..].find('>')? + 1;
        let value_end = value_start + xml[value_start..].find('<')?;
        match xml[value_start..value_end].trim() {
            "0" => Some(false),
            "1" => Some(true),
            _ => None,
        }
    }

    /// 한컴 Print의 편집 용지 표시. 미기재와 지원하지 않는 값은 출력하지 않는다.
    pub(crate) fn print_crop_marks(&self) -> bool {
        if let Some(settings) = self.hwpx_aux_entry("settings.xml") {
            return Self::hwpx_print_crop_mark(settings).unwrap_or(false);
        }
        self.doc_info.extra_records.iter().any(|record| {
            record.tag_id == 27
                && record.data.chunks_exact(8).any(|pair| {
                    u32::from_le_bytes(pair[..4].try_into().unwrap()) == 0x0006_401a
                        && u32::from_le_bytes(pair[4..].try_into().unwrap()) == 1
                })
        })
    }

    /// 문서에 저장된 인쇄 작업 바닥글 설정을 읽는다.
    pub(crate) fn print_auto_footer(&self) -> bool {
        if let Some(settings) = self.hwpx_aux_entry("settings.xml") {
            let Some(xml) = std::str::from_utf8(settings).ok() else {
                return false;
            };
            return xml
                .split_once(r#"name="PrintAutoFootNote""#)
                .and_then(|(_, tail)| tail.split_once('>'))
                .and_then(|(_, value)| value.split_once('<'))
                .is_some_and(|(value, _)| value.trim() == "true");
        }
        self.doc_info.extra_records.iter().any(|record| {
            record.tag_id == crate::parser::tags::HWPTAG_DOC_DATA
                && record.data.chunks_exact(8).any(|pair| {
                    pair[..4] == 0x0006_400a_u32.to_le_bytes() && pair[4..] == 1_u32.to_le_bytes()
                })
        })
    }

    /// HWPX 원본 보조 엔트리를 경로로 조회한다.
    ///
    /// 직렬화기가 하드코딩 상수 대신 원본 바이트를 출력할지 결정할 때 사용한다.
    /// 보존되지 않은 경로면 `None` 을 돌려준다.
    pub fn hwpx_aux_entry(&self, path: &str) -> Option<&[u8]> {
        self.hwpx_aux_entries
            .iter()
            .find(|(p, _)| p == path)
            .map(|(_, d)| d.as_slice())
    }

    /// Paragraph text in HWP5 before 5.0.1.6 uses the legacy Hancom symbol encoding.
    pub(crate) fn uses_legacy_body_symbols(&self) -> bool {
        let v = &self.header.version;
        self.provenance.format == crate::model::provenance::SourceFormat::Hwp5
            && (v.major, v.minor, v.build, v.revision) < (5, 0, 1, 6)
    }

    /// [#8310] 이 HWP 가 원본 HWPX 의 저장 줄 계약(원본 좌표·저장 줄 없음)을 지니는가.
    ///
    /// `/RhwpHwpxOrigin` 의 값이 [`HWPX_ORIGIN_SOURCE_LINES`] 일 때만 참이다. 종전 값(`1`)의
    /// 변환본과 rhwp HWP3 출처 HWPX 에서 만든 HWP 는 종전처럼 HWP 규칙으로 줄을 읽는다.
    pub fn hwpx_origin_keeps_source_lines(&self) -> bool {
        self.extra_streams.iter().any(|(path, value)| {
            path == HWPX_ORIGIN_STREAM_PATH && value == HWPX_ORIGIN_SOURCE_LINES
        })
    }

    /// [#9039] HWPX 계보로 조판하되 저장 줄은 HWP 규칙으로 읽는 문서의 출처 값.
    ///
    /// HWP 는 `/RhwpHwpxOrigin` 값이 [`HWPX_ORIGIN_SOURCE_LINES`] 가 아닐 때(종전 값 `1`),
    /// HWPX 는 그 값을 옮겨 실은 [`HWPX_ORIGIN_HWPX_MARKER_PATH`] 가 있을 때 값을 돌려준다.
    /// 두 형식에서 같은 문서가 같은 줄 읽기 규칙을 쓰도록 저장·읽기가 이 값을 공유한다.
    pub fn hwpx_origin_hwp_line_rules(&self) -> Option<&[u8]> {
        self.extra_streams
            .iter()
            .find(|(path, value)| {
                path == HWPX_ORIGIN_STREAM_PATH && value != HWPX_ORIGIN_SOURCE_LINES
            })
            .map(|(_, value)| value.as_slice())
            .or_else(|| self.hwpx_aux_entry(HWPX_ORIGIN_HWPX_MARKER_PATH))
    }

    /// [#2403 Stage 1] 레이아웃 호환 정책 질의 표면.
    ///
    /// 계보와 실제 저장 포맷을 구분한다. HWP5의 문단 단위·저장 줄은 HWP5 계약을
    /// 사용하고 `hwp3_lineage`만으로 HWP3 좌표 보정을 켜지 않는다.
    /// `hwpx_stored_layout` = (HWPX 컨테이너 && rhwp HWP5→HWPX 산출물 마커
    /// 없음) || rhwp HWPX→HWP 변환본. HWP5→HWPX 마커는 세션 중 부착될 수
    /// 있어 저장 값이 아닌 현재 문서 상태에서 파생한다. `native_hwp5_layout`은
    /// rhwp HWPX 변환 마커가 없는 실제 HWP5 컨테이너에 true다. HWP5-origin HWPX는
    /// `hwp5_stored_pagination_layout`으로 별도 호환 계약을 적용한다.
    pub fn layout_profile(&self) -> crate::model::provenance::LayoutCompatibilityProfile {
        use crate::model::provenance::SourceFormat;
        let hwp5_container = self.provenance.format == SourceFormat::Hwp5;
        let hwp5_origin_hwpx = self.hwpx_aux_entry(HWP5_ORIGIN_HWPX_MARKER_PATH).is_some();
        // 원본 HWP3→HWPX 는 hwp3-origin 마커만 있다. lineage 만으로 hwp3_layout
        // 을 켜면 HWP3→HWP5 변환본 전용 계약(spacing_before *2 등)이 직파싱
        // HWP3(hwp3_layout=false, native=true)와 어긋나 sample16은 64→65,
        // sample11은 151→152로 갈라진다 (#3518, #3737). 그 산출물은 native HWP3와
        // 같은 레이아웃 계약을 쓰며, HWP3→HWP5 변환본의 HWPX는 hwp5-origin
        // 마커가 함께 있어 제외한다.
        let native_hwp3_hwpx = self.provenance.format == SourceFormat::Hwpx
            && self.hwpx_aux_entry(HWP3_ORIGIN_HWPX_MARKER_PATH).is_some()
            && !hwp5_origin_hwpx;
        // HWP5-origin HWPX는 같은 HWP5 문단 단위를 보존한다. 컨테이너 변경만으로
        // HWP3 전용 본문 높이·저장 줄·문단 간격 분기를 다시 켜지 않는다.
        crate::model::provenance::LayoutCompatibilityProfile::new(
            self.provenance.hwp3_lineage
                && !native_hwp3_hwpx
                && !hwp5_container
                && !hwp5_origin_hwpx,
            self.provenance.format == SourceFormat::Hwp3 || native_hwp3_hwpx,
            (self.provenance.format == SourceFormat::Hwpx
                && !hwp5_origin_hwpx
                && !native_hwp3_hwpx)
                || self.provenance.hwpx_lineage,
            self.provenance.format == SourceFormat::Hwpx && !native_hwp3_hwpx,
            hwp5_origin_hwpx,
            hwp5_container && !self.provenance.hwpx_lineage,
        )
        .with_hwp5_container(hwp5_container)
        .with_hwp3_external_realign(
            self.extra_streams
                .iter()
                .any(|(path, value)| path == HWP3_EXTERNAL_REALIGN_STREAM_PATH && value == b"1")
                || self.hwpx_aux_entry(HWP3_EXTERNAL_REALIGN_HWPX_PATH) == Some(b"1"),
        )
        .with_hwp3_password_layout(
            self.provenance.format == SourceFormat::Hwp3 && self.header.encrypted,
        )
        .with_stored_rows_before_hancom_2020(self.provenance.stored_rows_before_hancom_2020)
        // native HWP5 는 로드 시 raw_stream 을 보유한 섹션을 raw_provenance 로
        // 봉인한다(파서 seal_body_raw_provenance). 편집 명령은 raw_stream 만
        // None 으로 지우고 봉인은 남기므로, "봉인은 있는데 raw_stream 이 사라짐"
        // = 이 세션의 문서 변조 신호다. 합성·신규 문서(Document::default 직접
        // 구성)는 봉인 자체가 없어 편집이 아니어도 raw_stream 이 없으므로,
        // raw_stream 부재만으로 판정하면 오탐이다(오라클 미편집인데 편집 게이트
        // 발동). 봉인 존재를 함께 요구해 실제 로드된 문서의 편집만 잡는다.
        .with_session_edited(
            self.provenance.format == SourceFormat::Hwp5
                && self
                    .sections
                    .iter()
                    .any(|s| s.raw_provenance.is_some() && s.raw_stream.is_none()),
        )
    }

    /// 외부 이미지 binDataId가 이미 로드되었는지 확인한다.
    ///
    /// 렌더러는 `bin_data_id - 1` 인덱스를 먼저 조회하므로, 저장소 엔트리의
    /// `id` 필드보다 인덱스 위치를 우선한다. 인덱스가 없을 때만 `id` 검색으로
    /// fallback한다.
    pub(crate) fn external_image_loaded(&self, bin_data_id: u16) -> bool {
        if bin_data_id == 0 {
            return false;
        }

        if let Some(content) = self.bin_data_content.get((bin_data_id - 1) as usize) {
            return !content.data.is_empty();
        }

        self.bin_data_content
            .iter()
            .any(|content| content.id == bin_data_id && !content.data.is_empty())
    }

    /// 편집 중 신규 BinData 의 storage id 를 채번한다.
    ///
    /// `BinDataContent.id` / `BinData.storage_id` 는 저장 시 BIN%04X 스트림
    /// 이름이 되므로 기존 값과 겹치면 안 된다. 순번(len+1) 채번은 storage id 에
    /// 구멍이 있는 문서에서 기존 id 와 충돌해 저장 시 이미지가 뒤바뀌거나
    /// 소실된다. 1-based 순번(위치) 의미인 `ImageAttr.bin_data_id` 와는 다른
    /// 값이므로 분리해서 사용한다 (`renderer::layout::utils::find_bin_data` 참조).
    pub(crate) fn next_bin_data_storage_id(&self) -> u16 {
        let max_content = self
            .bin_data_content
            .iter()
            .map(|c| c.id)
            .max()
            .unwrap_or(0);
        let max_storage = self
            .doc_info
            .bin_data_list
            .iter()
            .map(|b| b.storage_id)
            .max()
            .unwrap_or(0);
        max_content.max(max_storage).saturating_add(1)
    }

    /// 외부 이미지 바이너리를 렌더러 조회 규칙에 맞는 위치에 주입한다.
    ///
    /// 반환값은 실제 주입 여부이다. 호출자는 true일 때 렌더 캐시를 무효화해야 한다.
    pub(crate) fn inject_external_image_data(
        &mut self,
        bin_data_id: u16,
        data: Vec<u8>,
        extension: String,
    ) -> bool {
        if bin_data_id == 0 {
            return false;
        }

        // Link metadata describes the old file, not the replacement payload.
        let actual_extension = match crate::renderer::image_resolver::detect_image_mime_type(&data)
        {
            "image/png" => Some("png"),
            "image/bmp" => Some("bmp"),
            "image/gif" => Some("gif"),
            "image/svg+xml" => Some("svg"),
            "image/jpeg" => Some(if extension.eq_ignore_ascii_case("jpeg") {
                "jpeg"
            } else {
                "jpg"
            }),
            "image/tiff" => Some(if extension.eq_ignore_ascii_case("tif") {
                "tif"
            } else {
                "tiff"
            }),
            _ => None,
        };
        let extension = match actual_extension {
            Some(actual) if !extension.eq_ignore_ascii_case(actual) => actual.to_string(),
            _ => extension,
        };

        let idx = (bin_data_id as usize).saturating_sub(1);
        if idx < self.bin_data_content.len() {
            self.bin_data_content[idx].id = bin_data_id;
            self.bin_data_content[idx].data =
                crate::model::bin_data::BinDataBytes::from_shared(data);
            self.bin_data_content[idx].extension = extension;
        } else {
            self.bin_data_content
                .push(crate::model::bin_data::BinDataContent {
                    id: bin_data_id,
                    data: crate::model::bin_data::BinDataBytes::from_shared(data),
                    extension,
                });
        }

        true
    }

    /// 같은 binDataId를 참조하는 외부 이미지의 표시 경로를 갱신한다.
    pub(crate) fn update_external_image_display_path(
        &mut self,
        bin_data_id: u16,
        display_path: &str,
    ) {
        for section in &mut self.sections {
            for para in &mut section.paragraphs {
                for ctrl in &mut para.controls {
                    let pic = match ctrl {
                        crate::model::control::Control::Picture(p) => p,
                        crate::model::control::Control::Shape(s) => match s.as_mut() {
                            crate::model::shape::ShapeObject::Picture(p) => p,
                            _ => continue,
                        },
                        _ => continue,
                    };
                    if pic.image_attr.bin_data_id == bin_data_id
                        && pic.image_attr.external_path.is_some()
                    {
                        pic.image_attr.external_path = Some(display_path.to_string());
                    }
                }
            }
        }
    }

    /// 배포용(읽기전용) 문서를 편집 가능한 일반 문서로 변환한다.
    ///
    /// 변환 내용:
    /// - FileHeader: distribution 플래그(bit 2) 제거, raw_data 초기화
    /// - DocInfo: DISTRIBUTE_DOC_DATA 레코드 제거, raw_stream 초기화
    ///
    /// 이미 일반 문서인 경우 아무 작업도 하지 않는다.
    /// 반환값: 변환이 실제로 수행되었으면 true
    pub fn convert_to_editable(&mut self) -> bool {
        if !self.header.distribution {
            return false;
        }

        // 1. FileHeader: distribution 플래그 제거
        self.header.distribution = false;
        self.header.flags &= !0x04; // bit 2 제거
        self.header.raw_data = None; // 플래그 변경 반영을 위해 재생성 유도

        // 2. DocInfo: DISTRIBUTE_DOC_DATA 레코드 제거
        // HWPTAG_BEGIN(0x010) + 12 = 0x01C
        const TAG_DISTRIBUTE_DOC_DATA: u16 = 0x01C;
        self.doc_info
            .extra_records
            .retain(|r| r.tag_id != TAG_DISTRIBUTE_DOC_DATA);
        // raw_stream의 surgical remove는 serializer 계층에서 처리
        self.doc_info.distribute_doc_data_removed = true;

        // 3. BodyText: 파싱 시 이미 복호화되어 있으므로 추가 처리 불필요

        true
    }

    /// 기존 CharShape를 복제하고 수정사항을 적용한 후, 동일한 것이 있으면 재사용한다.
    ///
    /// 반환값: 적용된 CharShape의 ID (기존 또는 새로 생성)
    pub fn find_or_create_char_shape(
        &mut self,
        base_id: u32,
        mods: &super::style::CharShapeMods,
    ) -> u32 {
        let base = self
            .doc_info
            .char_shapes
            .get(base_id as usize)
            .cloned()
            .unwrap_or_default();
        let modified = mods.apply_to(&base);

        // 동일한 CharShape가 이미 있는지 검색
        for (i, cs) in self.doc_info.char_shapes.iter().enumerate() {
            if *cs == modified {
                return i as u32;
            }
        }

        // 없으면 새로 추가
        let new_id = self.doc_info.char_shapes.len() as u32;
        self.doc_info.char_shapes.push(modified);
        self.doc_info.raw_stream_dirty = true;
        new_id
    }

    /// [#6788] 선택 안의 각 원본 모양에만 속성을 병합한다. 같은 ID는 한 번만 해소한다.
    pub(crate) fn modified_char_shape_ids(
        &mut self,
        base_ids: Vec<u32>,
        mods: &super::style::CharShapeMods,
    ) -> std::collections::HashMap<u32, u32> {
        let mut ids = std::collections::HashMap::new();
        for base_id in base_ids {
            ids.entry(base_id)
                .or_insert_with(|| self.find_or_create_char_shape(base_id, mods));
        }
        ids
    }

    /// 기존 ParaShape를 복제하고 수정사항을 적용한 후, 동일한 것이 있으면 재사용한다.
    ///
    /// 반환값: 적용된 ParaShape의 ID (기존 또는 새로 생성)
    pub fn find_or_create_para_shape(
        &mut self,
        base_id: u16,
        mods: &super::style::ParaShapeMods,
    ) -> u16 {
        let base = self
            .doc_info
            .para_shapes
            .get(base_id as usize)
            .cloned()
            .unwrap_or_default();
        let modified = mods.apply_to(&base);

        // 동일한 ParaShape가 이미 있는지 검색
        for (i, ps) in self.doc_info.para_shapes.iter().enumerate() {
            if *ps == modified {
                return i as u16;
            }
        }

        // 없으면 새로 추가
        let new_id = self.doc_info.para_shapes.len() as u16;
        self.doc_info.para_shapes.push(modified);
        self.doc_info.raw_stream_dirty = true;
        new_id
    }

    /// 동일한 TabDef가 이미 있으면 그 ID를, 없으면 새로 추가하고 ID를 반환한다.
    pub fn find_or_create_tab_def(&mut self, new_td: super::style::TabDef) -> u16 {
        // 동일한 TabDef가 이미 있는지 검색
        for (i, td) in self.doc_info.tab_defs.iter().enumerate() {
            if *td == new_td {
                return i as u16;
            }
        }

        // 없으면 새로 추가
        let new_id = self.doc_info.tab_defs.len() as u16;
        self.doc_info.tab_defs.push(new_td);
        self.doc_info.raw_stream_dirty = true;
        new_id
    }

    /// [Task #741 후속] 외부 file path 그림 (HWP3 영역 영역 절대 경로 영역 저장된 image)
    /// 영역 의 binary 영역 영역 base_dir 영역 영역 자동 load.
    ///
    /// HWP3 파일 영역 의 image 영역 영역 영역 원본 절대 경로 (예: "D:\\Work\\...\\rdb02.gif")
    /// 영역 저장 영역. 본 환경 영역 영역 영역 path 영역 영역 access 부재 영역 영역 영역,
    /// 본 helper 영역 영역 path 영역 영역 basename 영역 영역 추출 (`rdb02.gif`) → `base_dir`
    /// 영역 영역 영역 file 영역 load → `bin_data_content` 영역 push 영역 → 기존 renderer
    /// 영역 (svg / web_canvas / skia) 영역 영역 영역 image 영역 표시 영역.
    ///
    /// 반환: load 영역 image 영역.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn populate_external_images_from_dir(&mut self, base_dir: &std::path::Path) -> usize {
        use crate::model::control::Control;
        use crate::model::shape::ShapeObject;
        use std::collections::BTreeMap;

        let mut loaded = 0;
        // (storage_id, basename, extension) 영역 영역 image 영역 수집
        let mut to_load: BTreeMap<u16, (String, String)> = BTreeMap::new();
        for section in &self.sections {
            for para in &section.paragraphs {
                for ctrl in &para.controls {
                    let pic = match ctrl {
                        Control::Picture(p) => p,
                        Control::Shape(s) => match s.as_ref() {
                            ShapeObject::Picture(p) => p,
                            _ => continue,
                        },
                        _ => continue,
                    };
                    if let Some(ref path) = pic.image_attr.external_path {
                        let id = pic.image_attr.bin_data_id;
                        // 이미 load 영역 (bin_data_content 영역 영역 entry 보유) 영역 skip
                        if self.external_image_loaded(id) {
                            continue;
                        }

                        // path 영역 영역 basename 추출 (Windows / Unix 영역 모두 대응)
                        let basename = path
                            .rsplit(|c| c == '/' || c == '\\')
                            .next()
                            .unwrap_or(path);
                        let ext = std::path::Path::new(basename)
                            .extension()
                            .and_then(|e| e.to_str())
                            .unwrap_or("")
                            .to_string();
                        to_load.entry(id).or_insert((basename.to_string(), ext));
                    }
                }
            }
        }

        for (id, (basename, ext)) in to_load {
            let full_path = base_dir.join(&basename);
            let data = (|| {
                use std::io::Read;
                let limit = super::bin_data::MAX_BIN_DATA_BYTES;
                // Reject an existing FIFO/device before opening it; validate the
                // opened descriptor as well before the bounded read.
                let metadata = std::fs::metadata(&full_path).ok()?;
                if !metadata.is_file() || metadata.len() > limit as u64 {
                    return None;
                }
                let file = std::fs::File::open(&full_path).ok()?;
                let metadata = file.metadata().ok()?;
                if !metadata.is_file() || metadata.len() > limit as u64 {
                    return None;
                }
                let mut data = Vec::new();
                file.take(limit as u64 + 1).read_to_end(&mut data).ok()?;
                if data.len() > limit {
                    return None;
                }
                let mime = crate::renderer::image_resolver::detect_image_mime_type(&data);
                if mime == "application/octet-stream" {
                    return None;
                }
                // Prefix detection is sufficient for paint routing, but a local
                // sidecar must actually be an SVG document, not arbitrary XML.
                if mime == "image/svg+xml" {
                    let xml = std::str::from_utf8(&data).ok()?;
                    let svg = roxmltree::Document::parse(xml).ok()?;
                    if !svg.root_element().has_tag_name("svg") {
                        return None;
                    }
                }
                Some(data)
            })();
            if let Some(data) = data {
                if !self.inject_external_image_data(id, data, ext) {
                    continue;
                }

                loaded += 1;

                // [한컴 viewer 정합] 원본 절대 경로 영역 영역 access 부재 시 HWP file 영역
                // 영역 같은 dir 영역 image 영역 발견 영역 영역 dialog 영역 영역 영역 의 path 영역
                // resolved local path 영역 영역 갱신 (basename 영역만 부재 영역).
                let resolved = full_path.to_string_lossy().to_string();
                self.update_external_image_display_path(id, &resolved);
            }
        }
        loaded
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_document_default() {
        let doc = Document::default();
        assert_eq!(doc.sections.len(), 0);
        assert_eq!(doc.doc_properties.section_count, 0);
    }

    #[test]
    fn hwp3_native_layout_matches_legacy_version_and_lineage_expression() {
        use crate::model::provenance::SourceFormat;

        // formatting.rs 의 종전 판정식 `version.major==3 && !hwp3_layout()` 이
        // hwp3_native_layout() 과 4개 출처에서 모두 일치함을 고정한다.
        let build = |format: SourceFormat, hwp3_lineage: bool, major: u8| {
            let mut doc = Document::default();
            doc.provenance.format = format;
            doc.provenance.hwp3_lineage = hwp3_lineage;
            doc.header.version.major = major;
            doc
        };

        let cases = [
            // (format, hwp3_lineage, major, 기대 native 여부)
            (SourceFormat::Hwp3, false, 3, true),  // native HWP3
            (SourceFormat::Hwp5, true, 5, false),  // HWP3→HWP5 변환본
            (SourceFormat::Hwp5, false, 5, false), // 일반 HWP5
            (SourceFormat::Hwpx, false, 5, false), // HWPX
        ];

        for (format, lineage, major, expected) in cases {
            let doc = build(format, lineage, major);
            let legacy = doc.header.version.major == 3 && !doc.layout_profile().hwp3_layout();
            let refactored = doc.layout_profile().hwp3_native_layout();
            assert_eq!(legacy, refactored, "{format:?}/{lineage}/{major}");
            assert_eq!(refactored, expected, "{format:?}/{lineage}/{major}");
        }
    }

    #[test]
    fn hwp3_password_layout_requires_native_hwp3_and_encrypted_origin() {
        use crate::model::provenance::SourceFormat;

        let mut hwp3 = Document::default();
        hwp3.provenance.format = SourceFormat::Hwp3;
        assert!(
            !hwp3.layout_profile().hwp3_password_layout(),
            "평문 HWP3에는 암호 원본 전용 레이아웃 계약을 적용하지 않는다"
        );

        hwp3.header.encrypted = true;
        assert!(
            hwp3.layout_profile().hwp3_password_layout(),
            "복호화 뒤에도 보존한 HWP3 암호 플래그가 레이아웃 계약을 선택한다"
        );

        hwp3.provenance.format = SourceFormat::Hwpx;
        assert!(
            !hwp3.layout_profile().hwp3_password_layout(),
            "HWPX 암호 문서는 HWP3 전용 계약을 사용하지 않는다"
        );
    }

    #[test]
    fn test_hwp_version() {
        let ver = HwpVersion {
            major: 5,
            minor: 0,
            build: 3,
            revision: 0,
        };
        assert_eq!(ver.major, 5);
    }

    #[test]
    fn test_convert_to_editable_clears_distribution() {
        let mut doc = Document {
            header: FileHeader {
                flags: 0x05, // compressed + distribution
                distribution: true,
                compressed: true,
                ..Default::default()
            },
            doc_info: DocInfo {
                extra_records: vec![
                    RawRecord {
                        tag_id: 28,
                        level: 0,
                        data: vec![0u8; 256],
                    }, // HWPTAG_DISTRIBUTE_DOC_DATA = HWPTAG_BEGIN(0x10=16) + 12 = 28
                    RawRecord {
                        tag_id: 99,
                        level: 0,
                        data: vec![1, 2, 3],
                    }, // 다른 레코드
                ],
                ..Default::default()
            },
            ..Default::default()
        };

        let converted = doc.convert_to_editable();
        assert!(converted);
        assert!(!doc.header.distribution);
        assert_eq!(doc.header.flags, 0x01); // compressed만 남음
        assert!(doc.header.raw_data.is_none());
        assert!(doc.doc_info.raw_stream.is_none());
        // DISTRIBUTE_DOC_DATA 레코드 제거, 다른 레코드는 보존
        assert_eq!(doc.doc_info.extra_records.len(), 1);
        assert_eq!(doc.doc_info.extra_records[0].tag_id, 99);
    }

    #[test]
    fn test_convert_to_editable_noop_for_normal() {
        let mut doc = Document {
            header: FileHeader {
                flags: 0x01, // compressed only
                distribution: false,
                compressed: true,
                ..Default::default()
            },
            ..Default::default()
        };

        let converted = doc.convert_to_editable();
        assert!(!converted);
        assert_eq!(doc.header.flags, 0x01); // 변경 없음
    }

    #[test]
    fn test_find_or_create_char_shape_reuse() {
        use super::style::{CharShape, CharShapeMods};
        let mut doc = Document::default();
        // 기본 CharShape 하나 추가
        let mut cs = CharShape::default();
        cs.bold = false;
        doc.doc_info.char_shapes.push(cs.clone());

        // bold=true로 수정 → 새 ID 생성
        let mods = CharShapeMods {
            bold: Some(true),
            ..Default::default()
        };
        let id1 = doc.find_or_create_char_shape(0, &mods);
        assert_eq!(id1, 1);
        assert_eq!(doc.doc_info.char_shapes.len(), 2);

        // 동일한 수정 → 기존 ID 재사용
        let id2 = doc.find_or_create_char_shape(0, &mods);
        assert_eq!(id2, 1);
        assert_eq!(doc.doc_info.char_shapes.len(), 2); // 추가 생성 없음
    }

    #[test]
    fn test_find_or_create_para_shape_reuse() {
        use super::style::{Alignment, ParaShape, ParaShapeMods};
        let mut doc = Document::default();
        doc.doc_info.para_shapes.push(ParaShape::default());

        let mods = ParaShapeMods {
            alignment: Some(Alignment::Center),
            ..Default::default()
        };
        let id1 = doc.find_or_create_para_shape(0, &mods);
        assert_eq!(id1, 1);

        // 동일한 수정 → 재사용
        let id2 = doc.find_or_create_para_shape(0, &mods);
        assert_eq!(id2, 1);
        assert_eq!(doc.doc_info.para_shapes.len(), 2);
    }
}
