//! HWP3 파일 파서 메인 모듈
//!
//! HWP3(.hwp) 문서 포맷을 읽고 파싱하여 애플리케이션의 공통 문서 모델로 변환한다.
//! 문서 정보, 요약, 문단, 스타일 등을 종합적으로 처리하는 진입점 역할을 한다.
use crate::model::document::Document;
use snafu::Snafu;
use std::io::{self, Cursor, Read};

mod border_width;
pub mod crypto;
pub mod drawing;
pub mod encoding;
mod equation;
mod font_program;
pub mod johab;
pub mod johab_map;
pub mod ole;
mod outline_numbering;
pub mod paragraph;
mod picture_caption;
pub mod records;
pub mod special_char;
use paragraph::{Hwp3LineInfo, Hwp3ParaInfo};
use records::{Hwp3DocInfo, Hwp3DocSummary};

#[derive(Debug, Snafu)]
pub enum Hwp3Error {
    #[snafu(display("파일 크기가 너무 작습니다."))]
    FileTooSmall,
    #[snafu(display("지원하지 않는 HWP 3.0 기능입니다: {}", feature))]
    UnsupportedFeature { feature: String },
    #[snafu(display("잘못된 파일 시그니처입니다."))]
    InvalidSignature,
    #[snafu(display("입출력 오류가 발생했습니다: {}", source))]
    IoError { source: io::Error },
    #[snafu(display("파싱 오류가 발생했습니다: {}", message))]
    ParseError { message: String },
    #[snafu(display("HWP3 paragraph nesting exceeds {} levels", max_depth))]
    NestingLimitExceeded { max_depth: u32 },
    #[snafu(display("비밀번호가 필요한 암호 문서입니다"))]
    PasswordRequired,
    #[snafu(display("HWP3 암호 오류: {}", source))]
    CryptoError { source: crypto::Hwp3CryptoError },
    #[snafu(display("특수 문자 파싱 오류가 발생했습니다: {:?}", source))]
    SpecialCharError {
        source: special_char::Hwp3SpecialCharError,
    },
}

impl From<io::Error> for Hwp3Error {
    fn from(error: io::Error) -> Self {
        Hwp3Error::IoError { source: error }
    }
}

impl From<special_char::Hwp3SpecialCharError> for Hwp3Error {
    fn from(error: special_char::Hwp3SpecialCharError) -> Self {
        Hwp3Error::SpecialCharError { source: error }
    }
}

impl From<crypto::Hwp3CryptoError> for Hwp3Error {
    fn from(error: crypto::Hwp3CryptoError) -> Self {
        Hwp3Error::CryptoError { source: error }
    }
}

/// HWP3 record buffer 할당 허용 상한 (hard cap).
/// 외부 입력 garbage length 로 인한 거대 alloc → 32-bit WASM panic 방지.
/// 정상 HWP3 record 는 이보다 훨씬 작음. 본 cap 을 넘는 length 는 corrupted/misaligned
/// 로 간주하여 graceful Err 반환.
pub(crate) const HWP3_MAX_RECORD_SIZE: usize = 256 * 1024 * 1024;

/// `parse_hwp3*` 완전 문서 열기가 선택하는 기본 압축 본문 출력 상한.
pub(crate) const DEFAULT_HWP3_DOCUMENT_OPEN_BODY_OUTPUT_BYTES: usize = 256 * 1024 * 1024;

// A parser resource policy, not a format-validity claim. Match the conservative
// HWPX paragraph budget: mutual recursion includes large control/parser frames
// and must also fit the WASM/default worker stack.
const MAX_HWP3_PARAGRAPH_DEPTH: u32 = 16;

thread_local! {
    static HWP3_PARAGRAPH_DEPTH: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

struct ParagraphDepthGuard(u32);

impl ParagraphDepthGuard {
    fn enter() -> Result<Self, Hwp3Error> {
        HWP3_PARAGRAPH_DEPTH.with(|depth| {
            let previous = depth.get();
            if previous >= MAX_HWP3_PARAGRAPH_DEPTH {
                return Err(Hwp3Error::NestingLimitExceeded {
                    max_depth: MAX_HWP3_PARAGRAPH_DEPTH,
                });
            }
            depth.set(previous + 1);
            Ok(Self(previous))
        })
    }
}

impl Drop for ParagraphDepthGuard {
    fn drop(&mut self) {
        HWP3_PARAGRAPH_DEPTH.with(|depth| depth.set(self.0));
    }
}

fn decompress_hwp3_body_limited(data: &[u8], max_bytes: usize) -> Result<Vec<u8>, Hwp3Error> {
    let mut output = Vec::new();
    flate2::read::DeflateDecoder::new(data)
        .take((max_bytes as u64).saturating_add(1))
        .read_to_end(&mut output)
        .map_err(|source| Hwp3Error::IoError { source })?;
    if output.len() > max_bytes {
        return Err(Hwp3Error::ParseError {
            message: format!(
                "HWP3 본문 압축 해제 결과가 {} 바이트 상한을 초과했습니다",
                max_bytes
            ),
        });
    }
    Ok(output)
}

/// length 가 cap 안에 있는지 검증 후 zero-filled `Vec<u8>` 할당.
/// length > cap 일 때 `vec![]` panic 대신 `InvalidData` Err 반환 (#877).
pub(crate) fn alloc_record_buf(length: usize) -> Result<Vec<u8>, io::Error> {
    check_record_count(length)?;
    Ok(vec![0u8; length])
}

/// 선언 길이의 실제 바이트를 읽는다. 잘린 입력의 선언 길이만으로 큰 버퍼를 만들지 않는다.
pub(crate) fn read_record_buf<R: Read>(
    reader: &mut R,
    length: usize,
) -> Result<Vec<u8>, io::Error> {
    check_record_count(length)?;
    let mut data = Vec::new();
    reader.take(length as u64).read_to_end(&mut data)?;
    if data.len() != length {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "truncated HWP3 record",
        ));
    }
    Ok(data)
}

/// 슬라이스 커서는 남은 바이트가 확정되어 있으므로 할당 전에 확인한다.
fn read_cursor_record_buf(reader: &mut Cursor<&[u8]>, length: usize) -> Result<Vec<u8>, io::Error> {
    if length as u64 > (reader.get_ref().len() as u64).saturating_sub(reader.position()) {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "truncated HWP3 record",
        ));
    }
    let mut data = alloc_record_buf(length)?;
    reader.read_exact(&mut data)?;
    Ok(data)
}

/// 외부 입력 바이트 크기를 할당 전에 검증한다.
/// count > cap 일 때 graceful Err 반환 (#877).
pub(crate) fn check_record_count(count: usize) -> Result<(), io::Error> {
    if count > HWP3_MAX_RECORD_SIZE {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "HWP3 record count overflow: requested {}, cap {}",
                count, HWP3_MAX_RECORD_SIZE
            ),
        ));
    }
    Ok(())
}

/// 같은 축 시작 좌표별로 반대 축의 열린 겹침 구간을 색인한다.
///
/// 좌표를 정렬한 tree의 각 node에 자식 구간의 합집합을 저장한다. 최소 시작 좌표 이후의
/// 첫 겹침은 O(log² n)에 찾으며, 후보를 일정 개수만 확인한 뒤 "이웃 없음"으로 바꾸지 않는다.
/// HWP3 셀 개수는 word이므로 tree 깊이는 최대 16이고 저장 구간 수는 O(n log n)이다.
struct Hwp3CellStartIndex {
    starts: Vec<i32>,
    leaf_base: usize,
    intervals: Vec<Vec<(i32, i32)>>,
}

impl Hwp3CellStartIndex {
    fn new(geo: &[(i32, i32, i32, i32)], horizontal: bool) -> Self {
        let start = |i: usize| if horizontal { geo[i].0 } else { geo[i].1 };
        let mut order: Vec<usize> = (0..geo.len()).collect();
        order.sort_unstable_by_key(|&i| start(i));
        let mut starts = Vec::new();
        let mut groups: Vec<Vec<(i32, i32)>> = Vec::new();
        for i in order {
            let coordinate = start(i);
            if starts.last() != Some(&coordinate) {
                starts.push(coordinate);
                groups.push(Vec::new());
            }
            let interval = if horizontal {
                (geo[i].1, geo[i].3)
            } else {
                (geo[i].0, geo[i].2)
            };
            groups.last_mut().expect("coordinate group").push(interval);
        }
        let leaf_base = starts.len().max(1).next_power_of_two();
        let mut intervals = vec![Vec::new(); leaf_base * 2];
        for (i, mut group) in groups.into_iter().enumerate() {
            group.sort_unstable();
            intervals[leaf_base + i] = Self::merge_intervals(&group, &[]);
        }
        for node in (1..leaf_base).rev() {
            intervals[node] = Self::merge_intervals(&intervals[node * 2], &intervals[node * 2 + 1]);
        }
        Self {
            starts,
            leaf_base,
            intervals,
        }
    }

    fn merge_intervals(left: &[(i32, i32)], right: &[(i32, i32)]) -> Vec<(i32, i32)> {
        let mut merged: Vec<(i32, i32)> = Vec::with_capacity(left.len() + right.len());
        let (mut l, mut r) = (0, 0);
        while l < left.len() || r < right.len() {
            let next = if r == right.len() || (l < left.len() && left[l] <= right[r]) {
                let item = left[l];
                l += 1;
                item
            } else {
                let item = right[r];
                r += 1;
                item
            };
            if let Some(last) = merged.last_mut() {
                // 끝점만 맞닿은 구간을 합치면 그 점에 놓인 0높이/0폭 셀의 엄격 겹침
                // 판정이 달라진다. 원래의 b0 < a1 && b1 > a0 계약을 유지한다.
                if next.0 < last.1 || next == *last {
                    last.1 = last.1.max(next.1);
                    continue;
                }
            }
            merged.push(next);
        }
        merged
    }

    fn next_start(&self, minimum: i32, low: i32, high: i32) -> Option<i32> {
        let from = self
            .starts
            .partition_point(|&coordinate| coordinate < minimum);
        self.find_first(1, 0, self.leaf_base, from, low, high)
    }

    fn find_first(
        &self,
        node: usize,
        left: usize,
        right: usize,
        from: usize,
        low: i32,
        high: i32,
    ) -> Option<i32> {
        if right <= from || left >= self.starts.len() {
            return None;
        }
        let intervals = &self.intervals[node];
        let end = intervals.partition_point(|&(begin, _)| begin < high);
        if end == 0 || intervals[end - 1].1 <= low {
            return None;
        }
        if right - left == 1 {
            return Some(self.starts[left]);
        }
        let middle = left + (right - left) / 2;
        self.find_first(node * 2, left, middle, from, low, high)
            .or_else(|| self.find_first(node * 2 + 1, middle, right, from, low, high))
    }
}

/// 같은 행(열)에 걸친 다음 이웃의 시작 변. 기존 40HU 끝 변 반올림 계약은 유지한다.
fn hwp3_next_cell_starts(geo: &[(i32, i32, i32, i32)], horizontal: bool) -> Vec<Option<i32>> {
    const SLACK: i32 = 40;
    let index = Hwp3CellStartIndex::new(geo, horizontal);
    geo.iter()
        .map(|&(x0, y0, x1, y1)| {
            let (start, end, low, high) = if horizontal {
                (x0, x1, y0, y1)
            } else {
                (y0, y1, x0, x1)
            };
            index.next_start((end - SLACK).max(start + 1), low, high)
        })
        .collect()
}

// HWP3 spec (한글문서파일구조3.0.md:248) doc_info offset 122 "빈줄감춤"(0 이외=on).
fn hwp3_hide_empty_line(doc_info: &Hwp3DocInfo) -> bool {
    doc_info.hide_empty_line != 0
}

/// doc_info.compressed(압축 여부)를 FileHeader.compressed 및 raw_data 플래그 비트(0x01)에 반영한다.
fn apply_hwp3_compressed_flag(
    doc_info_compressed: u8,
    header: &mut crate::model::document::FileHeader,
) {
    if doc_info_compressed != 0 {
        header.compressed = true;
        if let Some(raw) = header.raw_data.as_mut() {
            raw[36] |= 0x01;
        }
    }
}

/// HWP3 `border_margin` 은 u16 이고 HWP5 간격은 i16 HU(×4)다.
/// 퍼징 입력(#5196)처럼 여백이 크면 `as i16 * 4` 가 debug overflow 로 패닉한다.
fn hwp3_border_spacing_hu(margin: u16) -> i16 {
    i32::from(margin)
        .saturating_mul(4)
        .clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16
}

fn hwp3_page_border_fill(
    doc_info: &Hwp3DocInfo,
    border_fill_id: u16,
) -> crate::model::page::PageBorderFill {
    // HWP3 원본에는 HWP5/HWPX의 "종이 기준" 선택 기능이 없다.
    // 저장된 border_margin은 쪽 테두리와 본문 사이의 간격이므로 HWP5 모델의
    // Page/BodyBased로 정규화한다. (Task #1129 Stage 24)
    crate::model::page::PageBorderFill {
        attr: 0x01,
        spacing_left: hwp3_border_spacing_hu(doc_info.border_margin_left),
        spacing_right: hwp3_border_spacing_hu(doc_info.border_margin_right),
        spacing_top: hwp3_border_spacing_hu(doc_info.border_margin_top),
        spacing_bottom: hwp3_border_spacing_hu(doc_info.border_margin_bottom),
        border_fill_id,
        basis: crate::model::page::PageBorderBasis::BodyBased,
        ui_basis: crate::model::page::PageBorderUiBasis::Page,
    }
}

/// HWP3 추가 정보 블록 #6(배경이미지)의 파싱 결과.
///
/// HWP3은 쪽 배경을 본문 도형이 아니라 추가 정보 스트림에 독립 저장한다. 따라서
/// 이 정보를 BorderFill의 이미지 채우기로 정규화해야 HWP5/HWPX와 같은 쪽 배경
/// 렌더 경로를 탄다.
#[derive(Debug)]
struct Hwp3BackgroundImageInfo {
    name: String,
    fill_mode: crate::model::style::ImageFillMode,
    brightness: i8,
    contrast: i8,
    effect: u8,
    data: Vec<u8>,
}

#[derive(Debug, Clone, Copy)]
struct Hwp3BackgroundImageRef {
    bin_data_id: u16,
    fill_mode: crate::model::style::ImageFillMode,
    brightness: i8,
    contrast: i8,
    effect: u8,
}

/// HWP3 스펙 §8.6 배경이미지 정보의 display option을 공통 이미지 채우기 모드로
/// 변환한다. 0=바둑판, 1=가운데, 3=쪽 크기다.
fn hwp3_background_fill_mode(display_option: u32) -> crate::model::style::ImageFillMode {
    match display_option {
        0 => crate::model::style::ImageFillMode::TileAll,
        1 => crate::model::style::ImageFillMode::Center,
        3 => crate::model::style::ImageFillMode::Total,
        _ => crate::model::style::ImageFillMode::TileAll,
    }
}

/// HWP3 추가 정보 블록 #6(배경이미지)을 안전하게 해석한다.
///
/// 표 24의 오프셋은 블록 ID/길이(8바이트)를 포함하므로 `data`에서는 8을 뺀다.
/// 한컴 97이 기록한 예약 영역의 8/12/16바이트는 각각 contrast/brightness/effect이며,
/// 동일 문서를 한컴에서 HWP5로 변환한 BorderFill 값과 대조해 확인했다.
fn parse_hwp3_background_image_info(data: &[u8]) -> Option<Hwp3BackgroundImageInfo> {
    const NAME_OFFSET: usize = 24;
    const NAME_LEN: usize = 256;
    const IMAGE_TYPE_OFFSET: usize = 280;
    const DISPLAY_OPTION_OFFSET: usize = 288;
    const CONTRAST_OFFSET: usize = 8;
    const BRIGHTNESS_OFFSET: usize = 12;
    const EFFECT_OFFSET: usize = 16;
    const PAYLOAD_LEN_OFFSET: usize = 320;
    const PAYLOAD_OFFSET: usize = 324;

    if data.len() < PAYLOAD_OFFSET {
        return None;
    }

    let read_u32 = |offset| {
        data.get(offset..offset + 4)
            .and_then(|bytes| bytes.try_into().ok())
            .map(u32::from_le_bytes)
    };
    let read_i32 = |offset| {
        data.get(offset..offset + 4)
            .and_then(|bytes| bytes.try_into().ok())
            .map(i32::from_le_bytes)
    };

    // 0=연결, 2=삽입. 연결 그림은 외부 경로 해석을 이 경로에서 새로 만들지 않는다.
    if read_u32(IMAGE_TYPE_OFFSET)? != 2 {
        return None;
    }
    let payload_len = usize::try_from(read_u32(PAYLOAD_LEN_OFFSET)?).ok()?;
    if payload_len == 0 || payload_len > data.len().saturating_sub(PAYLOAD_OFFSET) {
        return None;
    }

    let to_i8 = |value: i32| value.clamp(i8::MIN as i32, i8::MAX as i32) as i8;
    let raw_effect = read_i32(EFFECT_OFFSET)?;
    let effect = match raw_effect {
        0..=3 => raw_effect as u8,
        _ => 0,
    };
    let name = crate::parser::hwp3::encoding::decode_hwp3_string(
        data.get(NAME_OFFSET..NAME_OFFSET + NAME_LEN)?,
    )
    .trim_end_matches('\0')
    .to_string();

    Some(Hwp3BackgroundImageInfo {
        name,
        fill_mode: hwp3_background_fill_mode(read_u32(DISPLAY_OPTION_OFFSET)?),
        brightness: to_i8(read_i32(BRIGHTNESS_OFFSET)?),
        contrast: to_i8(read_i32(CONTRAST_OFFSET)?),
        effect,
        data: data[PAYLOAD_OFFSET..PAYLOAD_OFFSET + payload_len].to_vec(),
    })
}

/// HWP3 포함 그림의 실제 포맷을 magic으로 판별한다.
fn hwp3_embedded_image_extension(img_data: &[u8]) -> String {
    if img_data.starts_with(b"\xFF\xD8\xFF") {
        "jpg"
    } else if img_data.starts_with(b"\x89PNG\r\n\x1a\n") {
        "png"
    } else if img_data.starts_with(b"GIF87a") || img_data.starts_with(b"GIF89a") {
        "gif"
    } else if img_data.starts_with(b"BM") {
        "bmp"
    } else if img_data.starts_with(b"\xD7\xCD\xC6\x9A") || img_data.starts_with(b"\x01\x00\x09\x00")
    {
        "wmf"
    } else if img_data.len() >= 44
        && img_data.starts_with(b"\x01\x00\x00\x00")
        && &img_data[40..44] == b" EMF"
    {
        "emf"
    } else {
        "bin"
    }
    .to_string()
}

/// HWP3 개체의 CommonObjAttr 필드들에서 HWP5 attr 비트필드를 계산한다.
/// serialize_common_obj_attr이 common.attr 값을 직접 기록하므로,
/// 필드를 설정한 뒤 반드시 이 함수로 attr을 갱신해야 저장→재열기 후 속성이 유지된다.
fn build_common_obj_attr(common: &crate::model::shape::CommonObjAttr) -> u32 {
    use crate::model::shape::{
        HorzAlign, HorzRelTo, SizeCriterion, TextWrap, VertAlign, VertRelTo,
    };
    let mut attr: u32 = 0;
    if common.treat_as_char {
        attr |= 0x01;
    }
    if common.flow_with_text {
        attr |= 1 << 13;
    }
    if common.allow_overlap {
        attr |= 1 << 14;
    }
    attr |= (match common.vert_rel_to {
        VertRelTo::Paper => 0u32,
        VertRelTo::Page => 1,
        VertRelTo::Para => 2,
    }) << 3;
    attr |= (match common.vert_align {
        VertAlign::Top => 0u32,
        VertAlign::Center => 1,
        VertAlign::Bottom => 2,
        VertAlign::Inside => 3,
        VertAlign::Outside => 4,
    }) << 5;
    attr |= (match common.horz_rel_to {
        HorzRelTo::Paper => 0u32,
        HorzRelTo::Page => 1,
        HorzRelTo::Column => 2,
        HorzRelTo::Para => 3,
    }) << 8;
    attr |= (match common.horz_align {
        HorzAlign::Left => 0u32,
        HorzAlign::Center => 1,
        HorzAlign::Right => 2,
        HorzAlign::Inside => 3,
        HorzAlign::Outside => 4,
    }) << 10;
    attr |= (match common.text_wrap {
        TextWrap::Square => 0u32,
        TextWrap::TopAndBottom => 1,
        TextWrap::BehindText => 2,
        TextWrap::InFrontOfText => 3,
        _ => 0,
    }) << 21;
    // 크기 기준 (bit 15-17 너비 / 18-19 높이). HWP3 개체 크기는 항상 HWPUNIT
    // 절대값(IR 기본 Absolute)인데, 종전엔 이 비트를 누락해 0(Paper 퍼센트)으로
    // 저장 → 재파스 시 종이비례 해석으로 개체가 종이×(크기/10000)배 팽창 (#1892
    // 대법원 서식 라운드트립 5449px). 파서 디코드(parse_common_obj_attr)와 동일 매핑.
    attr |= (match common.width_criterion {
        SizeCriterion::Paper => 0u32,
        SizeCriterion::Page => 1,
        SizeCriterion::Column => 2,
        SizeCriterion::Para => 3,
        SizeCriterion::Absolute => 4,
    }) << 15;
    attr |= (match common.height_criterion {
        SizeCriterion::Paper => 0u32,
        SizeCriterion::Page => 1,
        _ => 2,
    }) << 18;
    attr
}

/// HWP3 개체 기준 위치를 공통 IR 기준점으로 바꾼다.
///
/// 실제 암호 HWP3 원본은 값 1의 offset을 문단 왼쪽 여백을 다시 더하지 않은
/// 단(column) 원점 기준으로 저장한다. 이 계약은 같은 문서의 HWP5 변환본과
/// 기준 PDF에서 확인했다. 일반 HWP3에는 기존 `Para` 해석을 보존한다. 이를
/// 전역 `Column`으로 바꾸면 일반 서식의 floating table 폭·flow가 달라진다.
fn hwp3_object_reference_position(
    reference_position: u8,
    use_decrypted_layout_contract: bool,
) -> Option<(
    crate::model::shape::HorzRelTo,
    crate::model::shape::VertRelTo,
)> {
    use crate::model::shape::{HorzRelTo, VertRelTo};

    match reference_position {
        // 글자처럼 취급은 별도 inline 경로이지만, 비상 fallback 좌표는 문단이다.
        0 => Some((HorzRelTo::Para, VertRelTo::Para)),
        // 암호 HWP3만 raw offset이 paragraph margin을 포함하지 않는 column origin이다.
        1 if use_decrypted_layout_contract => Some((HorzRelTo::Column, VertRelTo::Para)),
        1 => Some((HorzRelTo::Para, VertRelTo::Para)),
        2 => Some((HorzRelTo::Page, VertRelTo::Page)),
        3 => Some((HorzRelTo::Paper, VertRelTo::Paper)),
        _ => None,
    }
}

fn build_raw_ctrl_data(common: &crate::model::shape::CommonObjAttr) -> Vec<u8> {
    let mut data = Vec::with_capacity(42);
    data.extend_from_slice(&common.attr.to_le_bytes());
    data.extend_from_slice(&common.vertical_offset.to_le_bytes());
    data.extend_from_slice(&common.horizontal_offset.to_le_bytes());
    data.extend_from_slice(&common.width.to_le_bytes());
    data.extend_from_slice(&common.height.to_le_bytes());
    data.extend_from_slice(&common.z_order.to_le_bytes());
    data.extend_from_slice(&common.margin.left.to_le_bytes());
    data.extend_from_slice(&common.margin.right.to_le_bytes());
    data.extend_from_slice(&common.margin.top.to_le_bytes());
    data.extend_from_slice(&common.margin.bottom.to_le_bytes());
    data.extend_from_slice(&common.instance_id.to_le_bytes());
    data.extend_from_slice(&common.prevent_page_break.to_le_bytes());
    data.extend_from_slice(&0u16.to_le_bytes()); // empty description
    data
}

fn hwp3_color_index_to_color_ref(color: u8) -> crate::model::ColorRef {
    // 한글 3.0 글자 모양의 1바이트 색상값은 기본 8색 인덱스이다.
    // 내부 ColorRef는 0x00BBGGRR 순서이므로 SVG/CSS 변환 전 BGR 값으로 정규화한다.
    match color {
        0 => 0x00000000, // 검정
        1 => 0x00FF0000, // 파랑
        2 => 0x0000FF00, // 초록
        3 => 0x00FFFF00, // 청록
        4 => 0x000000FF, // 빨강
        5 => 0x00FF00FF, // 자주
        6 => 0x0000FFFF, // 노랑
        7 => 0x00FFFFFF, // 흰색
        _ => 0x00000000,
    }
}

/// HWP3 표 42의 셀 색상(word)과 음영 비율을 공통 ColorRef로 합성한다.
///
/// 이 세대의 실제 표 셀 색상은 글자 모양과 같은 기본 8색 팔레트 인덱스다.
/// 음영은 선택한 셀 색상을 흰 바탕에 적용하는 비율이므로, 흰색(7)의 100%는
/// 흰색이어야 한다. 정의되지 않은 확장 값은 기존 동작과 호환되게 검정으로
/// 처리한다.
fn hwp3_table_cell_shade_color(cell_color: u16, shade: u8) -> crate::model::ColorRef {
    let palette_index = u8::try_from(cell_color).unwrap_or(0);
    let base = hwp3_color_index_to_color_ref(palette_index);
    let shade = u32::from(shade.min(100));
    let blend = |component: u32| 255 - ((255 - component) * shade / 100);

    let red = blend(base & 0xFF);
    let green = blend((base >> 8) & 0xFF);
    let blue = blend((base >> 16) & 0xFF);
    red | (green << 8) | (blue << 16)
}

/// HWP3 글자 음영을 공통 ColorRef 로 합성한다. 음영이 없으면 `None`.
///
/// 글자 모양 레코드의 음영은 팔레트 인덱스(offset 23, 0~7)와 음영 비율(offset 25, 0~100%)
/// **조합**이다(`mydocs/tech/한글문서파일구조3.0.md` 표 "글자 모양"). 비율 0 은 음영 없음이고
/// 실문서에서 압도적 다수다 — `samples/SO-SUEOP.hwp` 는 2,511건 전건이 0 이다.
///
/// 합성은 흰 바탕에 팔레트 색을 비율만큼 섞는 채널별 lerp 이고, **정수 절하**가 한컴
/// 저장본과 맞는다(#4155 실측: 0×15%=`0xd8d8d8`, 0×6%=`0xefefef`, 0×40%=`0x999999`).
///
/// 표 셀용 [`hwp3_table_cell_shade_color`] 와 식을 공유하지 않는 이유: 그쪽은 같은 lerp 를
/// `255-(255-c)*r/100` 으로 써서 뺄셈이 정수 나눗셈 바깥에 있어 절상 쪽으로 구르고, 15%/6%
/// 에서 1씩 어긋난다(`0xd9`/`0xf0`). 셀 축은 대응하는 한컴 실측이 없어 여기서 건드리지 않는다.
fn hwp3_char_shade_color(palette_index: u8, shade_ratio: u8) -> Option<crate::model::ColorRef> {
    if shade_ratio == 0 {
        return None;
    }
    let base = hwp3_color_index_to_color_ref(palette_index);
    let ratio = u32::from(shade_ratio.min(100));
    let lerp = |component: u32| (component * ratio + 255 * (100 - ratio)) / 100;

    let red = lerp(base & 0xFF);
    let green = lerp((base >> 8) & 0xFF);
    let blue = lerp((base >> 16) & 0xFF);
    Some(red | (green << 8) | (blue << 16))
}

/// [#2984] HWP3 그림 정보 레코드(348바이트) offset 339~341 의 밝기/명암/그림효과를
/// 읽는다. (`mydocs/tech/한글문서파일구조3.0.md` 10.7절, 표 43 "그림 식별 정보")
fn hwp3_picture_image_effect(info_buf: &[u8]) -> (i8, i8, crate::model::image::ImageEffect) {
    if info_buf.len() < 342 {
        return (0, 0, crate::model::image::ImageEffect::RealPic);
    }
    let effect = match info_buf[341] {
        1 => crate::model::image::ImageEffect::GrayScale,
        2 => crate::model::image::ImageEffect::BlackWhite,
        _ => crate::model::image::ImageEffect::RealPic,
    };
    (info_buf[339] as i8, info_buf[340] as i8, effect)
}

const HWP3_TO_IR_PARA_UNIT: i32 = 8;
// HWP3 문단 여백(left/right/indent)과 문단 앞뒤 간격은 같은 `hunit`으로
// 표기되고, HWP5 저장 계약은 둘 다 ×8이다. [#8304] 한글 97 암호 원본도 같다 —
// 같은 문서를 한컴 2024 가 HWP5 로 저장한 `HWP5-nopassword-123456.hwp` 의 문단
// 365개 앞뒤 간격이 모두 ×8 값이다. 종전 암호 전용 ×4 는 쪽 맨 위 문단의 앞 간격을
// 저장 vpos 보다 작게 만들어(1.9px < 3.8px) 그 쪽 본문 전체를 4px 위로 올렸다.

fn hwp3_para_metric_to_ir(value: i16) -> i32 {
    (value as i32) * HWP3_TO_IR_PARA_UNIT
}

fn hwp3_para_metric_u16_to_ir(value: u16) -> i32 {
    (value as i32) * HWP3_TO_IR_PARA_UNIT
}

fn hwp3_para_spacing_to_ir(value: u16) -> i32 {
    (value as i32) * HWP3_TO_IR_PARA_UNIT
}

fn hwp3_tab_position_to_ir(value: u16) -> u32 {
    (value as u32) * (HWP3_TO_IR_PARA_UNIT as u32)
}

fn reset_hwp3_plain_paragraph_text(para: &mut crate::model::paragraph::Paragraph, text: &str) {
    para.text = text.to_string();
    para.char_offsets.clear();
    let mut utf16_pos = 0u32;
    for ch in para.text.chars() {
        para.char_offsets.push(utf16_pos);
        utf16_pos += ch.encode_utf16(&mut [0; 2]).len() as u32;
    }
    para.char_count = utf16_pos + 1; // +1 for 끝 마커 (HWP5/HWPX 규약과 정합, #3510)
    para.has_para_text = !para.text.is_empty();
}

fn hwp3_paragraphs_have_renderable_content(
    paragraphs: &[crate::model::paragraph::Paragraph],
) -> bool {
    paragraphs
        .iter()
        .any(|para| !para.text.trim().is_empty() || !para.controls.is_empty())
}

fn hwp3_is_treat_as_char_visual_control(ctrl: &crate::model::control::Control) -> bool {
    match ctrl {
        crate::model::control::Control::Picture(pic) => pic.common.treat_as_char,
        crate::model::control::Control::Shape(shape) => shape.common().treat_as_char,
        _ => false,
    }
}

/// HWP3의 개체 호스트 문단이 공백과 inline-object marker만으로 이뤄졌는지 판정한다.
///
/// 대형 TAC 도형의 저장 줄은 도형 높이를 `text_height`로 쓰지만, HWP5 변환본은
/// 줄간격을 2mm(600 HU) 고정값으로 유지한다. 반대로 제목 텍스트와 작은 장식
/// 사각형을 함께 둔 문단은 보통 텍스트 줄간격을 유지해야 한다. 이 둘을 개체의
/// 절대 높이가 아닌 HWP3 원문 구조로 구분한다.
fn hwp3_text_is_inline_object_marker_only(text: &str) -> bool {
    // `strip_hwp3_single_tac_visual_marker`가 제어문자 하나짜리 호스트를 빈 문자열로
    // 정규화한 뒤 이 판정이 실행된다. 빈 경우를 제외하면 기존의 shape TAC 600 HU
    // 계약을 잃어 다른 HWP3 문서의 페이지 흐름이 변한다.
    text.chars()
        .all(|ch| ch.is_whitespace() || ch == '\u{FFFC}')
}

/// 암호 HWP3 fixture의 차례 항목은 inline 도형 하나와 쪽 번호 숫자만을 본문에
/// 둔다. 원본 저장 줄 간격은 160% 문단 비율이 아니라 HWP5 변환본의 840 HU
/// 고정값이다. 일반 제목 문단도 inline 도형을 가질 수 있으므로, 숫자-only 본문과
/// 도형 하나라는 원문 구조까지 함께 확인해 이 목차 계약만 분리한다.
fn hwp3_is_password_toc_page_number_host(para: &crate::model::paragraph::Paragraph) -> bool {
    let has_page_number = para.text.chars().any(|ch| ch.is_ascii_digit());
    has_page_number
        && para
            .text
            .chars()
            .all(|ch| ch.is_ascii_digit() || ch.is_whitespace() || ch == '\u{FFFC}')
        && para.controls.len() == 1
        && matches!(
            para.controls.first(),
            Some(crate::model::control::Control::Shape(shape)) if shape.common().treat_as_char
        )
}

fn hwp3_paragraph_has_treat_as_char_table(para: &crate::model::paragraph::Paragraph) -> bool {
    para.controls.iter().any(|ctrl| {
        matches!(
            ctrl,
            crate::model::control::Control::Table(table) if table.common.treat_as_char
        )
    })
}

/// HWP5 변환본이 HWP3 inline 개체 호스트에 보존하는 고정 후행 줄간격(2mm).
const HWP3_TAC_OBJECT_LINE_SPACING_HU: i32 = 600;

/// HWP3 percent 줄간격의 추가 간격을 계산한다.
///
/// 손상 문서는 line spacing과 글꼴 높이를 비정상적으로 크게 가질 수 있다. i64에서
/// 계산한 뒤 i32 경계로 포화해, debug overflow panic과 `as i32` wrap을 모두 막는다.
fn hwp3_percent_line_spacing(text_height: i32, line_spacing_ratio: i32) -> i32 {
    // V3의 줄 좌표는 1/1800인치 단위다. 비율 계산도 그 단위에서 반올림한
    // 뒤 공통 IR의 1/7200인치로 옮긴다. IR 단위에서 버림하면 13pt/155%는
    // 715가 되어 한컴의 716과 줄마다 차이가 누적된다(3pt/155%는 164).
    let numerator = i64::from(text_height) * (i64::from(line_spacing_ratio) - 100);
    let rounded = if numerator >= 0 {
        (numerator + 200) / 400
    } else {
        (numerator - 200) / 400
    };
    let spacing = rounded * 4;
    spacing.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
}

/// 인라인 개체의 물리 높이와 별개로, 해당 줄의 글자모양이 소유하는 높이.
/// 개체 자리표시자 자체의 모양은 후행 글줄 간격의 근거로 사용하지 않는다.
fn hwp3_line_font_height(
    para: &crate::model::paragraph::Paragraph,
    char_shapes: &[crate::model::style::CharShape],
    text_start: u32,
    text_end: u32,
) -> Option<i32> {
    let mut position = 0u32;
    para.text
        .chars()
        .filter_map(|ch| {
            let start = position;
            position += ch.len_utf16() as u32;
            if start < text_start || start >= text_end || ch == '\u{FFFC}' || ch.is_control() {
                return None;
            }
            let index = para
                .char_shapes
                .partition_point(|shape| shape.start_pos <= start)
                .saturating_sub(1);
            let shape = para.char_shapes.get(index)?;
            char_shapes
                .get(shape.char_shape_id as usize)
                .map(|shape| shape.base_size)
        })
        .max()
}

/// 암호 HWP3 차례의 텍스트 포함 inline 도형 호스트 후행 줄간격. 같은 문서의
/// HWP5 변환본과 한컴 PDF에서 840 HU임을 확인했다.
const HWP3_PASSWORD_TOC_LINE_SPACING_HU: i32 = 840;

fn strip_hwp3_single_tac_visual_marker(para: &mut crate::model::paragraph::Paragraph) {
    if para.text == "\u{FFFC}"
        && para.controls.len() == 1
        && hwp3_is_treat_as_char_visual_control(&para.controls[0])
    {
        reset_hwp3_plain_paragraph_text(para, "");
        para.has_para_text = true;
    }
}

fn hwp3_ir_para_metric_to_line_box(value: i32) -> i32 {
    value / 2
}

pub(crate) fn convert_char_shape(
    hwp3_cs: &crate::parser::hwp3::records::Hwp3CharShape,
) -> crate::model::style::CharShape {
    let mut cs = crate::model::style::CharShape::default();
    // HWP 3.0에서 크기는 pt당 25 단위로 주어집니다. 내부 모델의 base_size는 HWPUNIT(pt당 100 단위)입니다.
    // 따라서 size * 4를 하면 올바른 base_size를 얻을 수 있습니다.

    cs.base_size = (hwp3_cs.size as i32) * 4;
    cs.font_ids = [
        hwp3_cs.font_indices[0] as u16,
        hwp3_cs.font_indices[1] as u16,
        hwp3_cs.font_indices[2] as u16,
        hwp3_cs.font_indices[3] as u16,
        hwp3_cs.font_indices[4] as u16,
        hwp3_cs.font_indices[5] as u16,
        hwp3_cs.font_indices[6] as u16,
    ];
    cs.ratios = hwp3_cs.ratios;
    cs.spacings = hwp3_cs.spacings;
    cs.text_color = hwp3_color_index_to_color_ref(hwp3_cs.text_color);
    // [#2958 → #4155] 글자 음영은 팔레트 인덱스(offset 23) 단독이 아니라 음영 비율
    // (offset 25)과의 조합이다. #2958 은 인덱스만 복사해 비율 0(=음영 없음)인 글자까지
    // 검정 음영으로 만들었고, 그 HWP5 저장본을 연 한컴이 본문을 검정 막대로 덮었다.
    cs.shade_color = hwp3_char_shade_color(hwp3_cs.shade_color, hwp3_cs.shade_ratio)
        .unwrap_or(crate::model::color::NONE);
    cs.attr = hwp3_cs.attr as u32;
    cs.italic = hwp3_cs.is_italic();
    cs.bold = hwp3_cs.is_bold();
    cs.underline_type = if hwp3_cs.is_underline() {
        crate::model::style::UnderlineType::Bottom
    } else {
        crate::model::style::UnderlineType::None
    };
    cs.outline_type = if hwp3_cs.is_outline() { 1 } else { 0 };
    cs.shadow_type = if hwp3_cs.is_shadow() { 1 } else { 0 };
    // 위첨자(attr 0x20)/아래첨자(attr 0x40). 접근자는 있었으나 매핑이 빠져
    // 렌더러(글자 축소·baseline 이동)가 소비하는 IR 필드가 항상 false 였다.
    cs.superscript = hwp3_cs.is_superscript();
    cs.subscript = hwp3_cs.is_subscript();
    // attr 0x80(글꼴에 어울리는 빈칸 사용). 접근자 is_font_blank()는 있었으나
    // 호출부가 없어 IR CharShape.use_font_space가 항상 false로 저장됐다.
    cs.use_font_space = hwp3_cs.is_font_blank();
    cs
}

pub(crate) fn convert_para_shape(
    hwp3_ps: &crate::parser::hwp3::records::Hwp3ParaShape,
    doc_tab_defs: &mut Vec<crate::model::style::TabDef>,
) -> crate::model::style::ParaShape {
    convert_para_shape_with_layout_contract(hwp3_ps, doc_tab_defs, false)
}

/// HWP3 문단 모양을 공통 IR로 변환한다.
///
/// 평문 HWP3는 기존 ×8 저장 계약을 보존한다. 실제 암호 HWP3 원본에서만
/// `use_decrypted_layout_contract`를 켜 HWP5 변환본·한컴 PDF로 확인한 ×4 문단
/// 간격 계약을 적용한다.
fn convert_para_shape_with_layout_contract(
    hwp3_ps: &crate::parser::hwp3::records::Hwp3ParaShape,
    doc_tab_defs: &mut Vec<crate::model::style::TabDef>,
    use_decrypted_layout_contract: bool,
) -> crate::model::style::ParaShape {
    let mut ps = crate::model::style::ParaShape::default();
    // HWP3 여백/들여쓰기 단위는 hunit(1/1800인치)이다. 공통 ParaShape IR은
    // HWP5/HWPX와 같이 실제 HWPUNIT 값의 2배 스케일로 저장하므로 4*2를 곱한다.
    // [#7172] HWP3 은 음수 들여쓰기(내어쓰기) 문단에서 **후속 줄** 기준 여백을
    // 저장한다. HWP5 `ParaShape.margin_left` 는 **첫 줄** 기준이므로 들여쓰기를
    // 더해 옮겨야 한다. 종전에는 이 정규화를 암호 HWP3 fixture 에만 걸었다.
    //
    // 암호 문서가 아닌 264쪽 문서를 한/글 자신의 HWP5 변환본과 전 문단 대조하면
    // `음수 들여쓰기 -> 여백 + 들여쓰기(0 하한)` 이 **3,699/3,699 전건 성립**하고
    // 반례가 0 이다(들여쓰기 >= 0 인 문단은 여백이 이미 전건 일치한다). 곧 이
    // 계약은 암호 HWP3 한정이 아니라 일반 규칙이다.
    //
    // 잠긴 동안 저장본은 여백을 과하게 실었고, 줄 폭이 좁아져 한/글이 같은 문서를
    // 8쪽 더 썼다(272쪽 vs 정본 264쪽 — 이 필드만 되돌리면 263쪽).
    let first_line_margin = if hwp3_ps.indent < 0 {
        (i32::from(hwp3_ps.left_margin) + i32::from(hwp3_ps.indent)).max(0) as u16
    } else {
        hwp3_ps.left_margin
    };
    ps.margin_left = hwp3_para_metric_u16_to_ir(first_line_margin);
    ps.margin_right = hwp3_para_metric_u16_to_ir(hwp3_ps.right_margin);
    ps.indent = hwp3_para_metric_to_ir(hwp3_ps.indent);

    // 줄 간격: MSB가 1이면 hunit 단위의 절대 간격을 의미하고, 그 외에는 퍼센트를 의미합니다.
    if (hwp3_ps.line_spacing & 0x8000) != 0 {
        ps.line_spacing_type = crate::model::style::LineSpacingType::Fixed;
        ps.line_spacing = ((hwp3_ps.line_spacing & 0x7FFF) as i32) * 4;
    } else {
        ps.line_spacing_type = crate::model::style::LineSpacingType::Percent;
        ps.line_spacing = hwp3_ps.line_spacing as i32;
    }

    ps.spacing_after = hwp3_para_spacing_to_ir(hwp3_ps.margin_bottom);
    ps.spacing_before = hwp3_para_spacing_to_ir(hwp3_ps.margin_top);
    ps.alignment = match hwp3_ps.align {
        0 | 6 => crate::model::style::Alignment::Justify,
        1 => crate::model::style::Alignment::Left,
        2 => crate::model::style::Alignment::Right,
        3 => crate::model::style::Alignment::Center,
        4 => crate::model::style::Alignment::Distribute,
        // [#6864] HWP3 정렬 필드는 0..=7이다. SO-SUEOP의 원값 7은
        // 한컴 HWPX에서 DISTRIBUTE_SPACE로 변환된다. 6(sample11)은
        // JUSTIFY이므로 머리말 전체를 Split으로 바꾸면 안 된다.
        5 | 7 => crate::model::style::Alignment::Split,
        _ => crate::model::style::Alignment::Justify,
    };

    // [#5554] HWP3 에는 줄나눔 기준(어절/글자) 필드가 없고, 한글 2022 HWP3
    // 임포터는 정렬에서 유도한다 — 양쪽 정렬 문단은 어절(KEEP_WORD, attr1 bit7=1),
    // 그 외 정렬은 글자(BREAK_WORD). 한글 SaveAs HWPX 정답지 2건 6,097문단
    // 전수에서 예외 0 으로 확인한 규칙이다(07615: JUSTIFY→KEEP 2,988·기타→BREAK
    // 711, 교차검증 문서: 822/1,576). 배선하지 않으면 h2x 산출이 전량
    // BREAK_WORD 로 나가 본문 줄바꿈이 정답지와 어긋난다.
    // 원값 7의 공백 분배도 한컴 변환본에서는 KEEP_WORD를 유지한다.
    if matches!(ps.alignment, crate::model::style::Alignment::Justify) || hwp3_ps.align == 7 {
        ps.attr1 |= 1 << 7;
    }

    // [#2976] 문단 테두리 연결(인접 문단끼리 테두리를 이어 그릴지) 플래그.
    // 접근자 border_connection()은 있었으나 attr1 bit 28(HWPX 직렬화기·편집
    // 커맨드가 공유하는 규약)로 배선되지 않아 항상 소실되었다.
    if hwp3_ps.border_connection() {
        ps.attr1 |= 1 << 28;
    }

    // [Task #741 Stage 6] HWP3 ParaShape tabs[40] → Document IR TabDef 변환.
    // - HWP3 tab struct: tab_type(u8) → leader(u8) → position(u16 LE) — 4 bytes.
    // - default tab pattern (slot N: position=1000*(N+1) hunit, tab_type=0, leader=0) 은 system 기본 탭이므로 제외.
    // - explicit user tab: tab_type 또는 leader != 0, 또는 position 이 default 패턴과 다름.
    let mut tab_items: Vec<crate::model::style::TabItem> = Vec::new();
    for (i, t) in hwp3_ps.tabs.iter().enumerate() {
        let default_pos = 1000u16.saturating_mul((i as u16).saturating_add(1));
        let is_default = t.tab_type == 0 && t.leader == 0 && t.position == default_pos;
        let is_empty = t.tab_type == 0 && t.leader == 0 && t.position == 0;
        if is_default || is_empty {
            continue;
        }
        // [Task #741 Stage 7] HWP3 leader → HWP5 fill_type 정합 매핑.
        // 한컴 변환본 cross-ref 영역 (sample10 paragraph 29: HWP3 leader=1 → HWP5 fill_type=3 점선).
        // HWP5 fill_type: 0=없음, 1=실선, 2=파선, 3=점선, 4=일점쇄선, 5=이점쇄선, 6=긴파선,
        //                 7=원형점선, 8=이중실선, 9=얇고굵은이중선, 10=굵고얇은이중선, 11=삼중선
        let fill_type = match t.leader {
            0 => 0, // 없음 → 없음
            1 => 3, // HWP3 leader (켜짐) → HWP5 점선 (한컴 변환본 정합)
            other => other,
        };
        tab_items.push(crate::model::style::TabItem {
            position: hwp3_tab_position_to_ir(t.position),
            hwpx_case_position_char: false,
            tab_type: t.tab_type,
            fill_type,
        });
    }
    if !tab_items.is_empty() {
        let new_td = crate::model::style::TabDef {
            raw_data: None,
            attr: 0,
            tabs: tab_items,
            auto_tab_left: false,
            auto_tab_right: false,
        };
        let id = doc_tab_defs.iter().position(|td| *td == new_td);
        ps.tab_def_id = match id {
            Some(idx) => idx as u16,
            None => {
                doc_tab_defs.push(new_td);
                (doc_tab_defs.len() - 1) as u16
            }
        };
    }

    ps
}

// [#3303] V3 문단 모양(표 13)에는 테두리 선 종류/굵기/색 필드가 없다(offset 181은
// on/off 뿐). 한컴 2022는 border=1을 "선 없음"으로 매핑한다 — 한컴 자체 변환
// SO-SUEOP.hwpx에서 paraPr/border → borderFill 4방향 type="NONE" 실측. 따라서
// BorderFill 구조(참조·연결 속성)는 유지하되 선은 그리지 않는다. BorderLineType의
// Rust default가 Solid라서 명시적으로 None을 채워야 하며(#2995의 Solid 합성이
// 42쪽 지문 상자·음영 문단 좌우 세로선 오렌더의 뿌리였다), 음영(shade_ratio)
// 경로도 같은 이유로 선은 항상 None이다.
fn hwp3_para_shape_border_fill(
    hwp3_ps: &crate::parser::hwp3::records::Hwp3ParaShape,
) -> Option<crate::model::style::BorderFill> {
    if hwp3_ps.shade_ratio == 0 && !hwp3_ps.has_border() {
        return None;
    }
    let mut bf = crate::model::style::BorderFill::default();
    for b in bf.borders.iter_mut() {
        b.line_type = crate::model::style::BorderLineType::None;
    }
    if hwp3_ps.shade_ratio > 0 {
        let ratio = hwp3_ps.shade_ratio.min(100) as u32;
        let gray = (255 * (100 - ratio) / 100) as u8;
        let color = u32::from_le_bytes([gray, gray, gray, 0]);
        bf.fill.fill_type = crate::model::style::FillType::Solid;
        bf.fill.solid = Some(crate::model::style::SolidFill {
            background_color: color,
            pattern_color: 0,
            pattern_type: -1,
        });
    }
    Some(bf)
}

fn hwp3_para_line_box(
    para_shape: Option<&crate::model::style::ParaShape>,
    column_width_hu: i32,
) -> (i32, i32) {
    let Some(ps) = para_shape else {
        return (0, column_width_hu.max(0));
    };

    let margin_left = hwp3_ir_para_metric_to_line_box(ps.margin_left);
    let margin_right = hwp3_ir_para_metric_to_line_box(ps.margin_right);
    let indent = hwp3_ir_para_metric_to_line_box(ps.indent);

    // [#7172] `margin_left` 는 위에서 **첫 줄 기준**으로 정규화됐다(음수 들여쓰기면
    // `left_margin + indent`). 여기서 들여쓰기를 다시 더하면 이중 적용이 된다.
    // 종전에는 여백이 정확히 `|들여쓰기|` 만큼 부풀어 두 오류가 상쇄됐을 뿐이다.
    // 한/글 정본 실측(SO-SUEOP): 여백 6000 · 들여쓰기 -2000 일 때 줄 상자는
    // `(3000, 39520)` 즉 **여백/2** 이고 들여쓰기가 섞이지 않는다.
    let left = margin_left.max(0);
    let right = margin_right.max(0);
    let start = left.min(column_width_hu.max(0));
    let width = column_width_hu.saturating_sub(start).saturating_sub(right);
    (start, width.max(0))
}

/// HWP3는 Square(어울림) 그림의 저장 line segment에 그림과 글자 사이 기본 여백을
/// 넣지 않는다. 한컴의 HWP5 변환본과 기준 PDF는 160 HWP3 hunit(=640 공통 HU)을
/// 추가한 좌표를 사용한다.
const HWP3_SQUARE_WRAP_TEXT_GAP_HU: i32 = 640;

fn hwp3_square_wrap_occupied_width(
    width: i32,
    left: i32,
    right: i32,
    use_decrypted_layout_contract: bool,
) -> i32 {
    if use_decrypted_layout_contract {
        width
    } else {
        // 한컴의 HWP5·HWPX 변환본과 같이 저장 줄 시작은 그림의 왼쪽 바깥 여백,
        // 폭, 오른쪽 바깥 여백을 모두 지난 자리다. 배치는 저장 줄을 그대로 쓴다.
        width.saturating_add(left).saturating_add(right)
    }
}

/// HWP3 Square 그림 옆 텍스트의 저장 line box를 공통 IR 좌표계로 만든다.
///
/// 일반 문단의 `para_line_box`는 이미 좌·우 문단 여백을 포함한다. 따라서 그림
/// 오른쪽/왼쪽에서 시작하는 wrap box도 같은 경계를 써야 하며, 렌더 단계에서
/// 문단 여백을 다시 더하지 않는다.
fn hwp3_square_wrap_line_box(
    picture_left_hu: i32,
    picture_width_hu: i32,
    para_line_box: (i32, i32),
    column_width_hu: i32,
    use_decrypted_layout_contract: bool,
) -> Option<(i32, i32)> {
    let picture_right_hu = picture_left_hu.saturating_add(picture_width_hu);
    if picture_right_hu <= 0 || picture_left_hu >= column_width_hu {
        return None;
    }

    // 일반 HWP3의 저장 좌표 계약은 #1692의 SO-SUEOP fixture로 검증되어 있다.
    // 암호 HWP3 fixture에서 확인한 paragraph inset + 기본 gap 보정은 이 계약과
    // 다르므로, 복호화 원본임을 호출자가 보장한 경우에만 적용한다.
    if !use_decrypted_layout_contract {
        return if picture_left_hu < column_width_hu / 2 {
            let start = picture_right_hu.max(0);
            (start < column_width_hu).then_some((start, column_width_hu - start))
        } else {
            let width = picture_left_hu.min(column_width_hu).max(0);
            (width > 0).then_some((0, width))
        };
    }

    let text_left = para_line_box.0.max(0);
    let text_right = text_left
        .saturating_add(para_line_box.1.max(0))
        .min(column_width_hu.max(0));
    if text_right <= text_left {
        return None;
    }

    if picture_left_hu < column_width_hu / 2 {
        let start = picture_right_hu
            .saturating_add(HWP3_SQUARE_WRAP_TEXT_GAP_HU)
            .max(text_left);
        (start < text_right).then_some((start, text_right - start))
    } else {
        let end = picture_left_hu
            .saturating_sub(HWP3_SQUARE_WRAP_TEXT_GAP_HU)
            .min(text_right);
        (end > text_left).then_some((text_left, end - text_left))
    }
}

fn hwp3_para_flow_spacing(para_shape: Option<&crate::model::style::ParaShape>) -> (i32, i32) {
    let Some(ps) = para_shape else {
        return (0, 0);
    };

    // ParaShape 에 ×8로 보존한 간격을 흐름 좌표에서는 절반(×4)으로 쓴다 — 저장 vpos 와
    // 같은 스케일이다(암호 HWP3 도 같다, #8304).
    (ps.spacing_before.max(0) / 2, ps.spacing_after.max(0) / 2)
}

/// 단일 inline 개체만 있는 본문 줄의 종료 간격을 인접 저장 프레임에서 읽는다.
/// 다음 문단 앞 간격은 그 문단의 소유이고 이 문단의 아래 간격은 문단 모양이 따로 더하므로,
/// 둘 다 개체 줄의 후행 간격에 포함하지 않는다.
fn hwp3_inline_object_closing_spacing(
    next_cursor: &Cursor<&[u8]>,
    source_line: &Hwp3LineInfo,
    line_height: i32,
    inherited_spacing_before: i32,
    own_spacing_after: i32,
    body_height_hu: i32,
) -> Option<i32> {
    let mut cursor = next_cursor.clone();
    let next = Hwp3ParaInfo::read(&mut cursor).ok()?;
    if next.char_count == 0 || next.line_count == 0 {
        return None;
    }
    let next_line = Hwp3LineInfo::read(&mut cursor).ok()?;
    let next_frame_break = next_line.break_flag & 0x8000 != 0 && next_line.break_flag & 0x0003 != 0;
    if next_frame_break || next_line.pgy < source_line.pgy {
        return None;
    }
    let current_origin = i32::from(source_line.pgy) * 4;
    let next_origin = i32::from(next_line.pgy) * 4;
    if current_origin > body_height_hu || next_origin > body_height_hu {
        return None;
    }
    let next_before = next
        .para_shape
        .as_ref()
        .map_or(inherited_spacing_before, |shape| {
            i32::from(shape.margin_top) * 4
        });
    let spacing = next_origin - current_origin - line_height - own_spacing_after - next_before;
    (spacing >= 0).then_some(spacing)
}

/// HWP3 스펙 offset 111 각주 분리선 길이 종류(0=5cm, 1=본문 폭의 1/3, 2=단 너비,
/// 3 이상=없음)를 HWP5/OWPML 의 구분선 길이로 변환한다.
///
/// [#7174] `0`(5cm)은 고정 HWPUNIT 이 아니라 **OWPML sentinel `-1`(5cm)** 이다.
/// 한/글 자신의 HWP3 변환본이 그렇게 적는다 — HWP5 `FOOTNOTE_SHAPE` 는 이 자리가
/// `FF FF FF FF`(i32 −1)이고, 같은 문서의 HWPX 변환본은 `<hp:noteLine length="-1">` 이다
/// (`samples/SO-SUEOP.hwp` · `samples/hwp3-sample10.hwp`, 한/글 2020 11.0.0.9136).
/// 종전의 `14160` 은 같은 5cm 를 고정값으로 적은 것이라 그려지는 길이는 같지만
/// (`note_separator_length_px`: −1 → `dpi*5/2.54`, 14160 → 188.80px vs 188.98px)
/// 저장 계약이 정본과 달랐다.
///
/// `1`·`2`(본문 폭 1/3 · 단 너비)는 정본 표본이 없어 종전의 계산값을 유지한다 —
/// OWPML 의 상대 sentinel(−3·−4)은 각주 경로에서 1/3 폭으로만 해석되므로
/// (`footnote_separator_length_px`) 지금 바꾸면 `2`(단 너비)가 좁아진다.
fn hwp3_footnote_separator_length(footnote_line_width: u8, column_width_hu: i32) -> i32 {
    match footnote_line_width {
        0 => HWP3_SEPARATOR_LENGTH_5CM,
        1 => column_width_hu / 3,
        2 => column_width_hu,
        _ => 0,
    }
}

/// OWPML `noteLine length` 의 5cm sentinel.
const HWP3_SEPARATOR_LENGTH_5CM: i32 = -1;

/// HWP5 `FOOTNOTE_SHAPE` 의 구분선 길이는 **4바이트**다. [#7862] 이후 IR 은 그 값을
/// `separator_length`(i32) 하나로 읽고 쓰므로 sentinel(`-1` 등)도 그대로 둔다.
/// `separator_margin_top` 은 HWPX `aboveLine` 전용 슬롯이라 HWP3 변환에서는 비운다.
fn hwp3_apply_separator_length(shape: &mut crate::model::footnote::FootnoteShape, length: i32) {
    shape.separator_length = length;
    shape.separator_margin_top = 0;
}

fn hwp3_note_column_width_hu(column_width_hu: i32) -> i32 {
    // HWP3 미주는 HWPX 기준 출력처럼 본문 영역 안에서 2단으로 흘린다.
    // 한글 97 계열의 기본 미주 단 간격은 5mm에 해당하는 1416 HWPUNIT로 본다.
    const HWP3_NOTE_COLUMN_GAP_HU: i32 = 1416;
    column_width_hu
        .saturating_sub(HWP3_NOTE_COLUMN_GAP_HU)
        .saturating_div(2)
        .max(1)
}

/// doc_info.encrypted(암호 설정 여부)를 FileHeader.encrypted 및 raw_data 플래그 비트(0x02)에 반영한다.
fn apply_hwp3_encrypted_flag(
    doc_info_encrypted: u16,
    header: &mut crate::model::document::FileHeader,
) {
    if doc_info_encrypted != 0 {
        header.encrypted = true;
        if let Some(raw) = header.raw_data.as_mut() {
            raw[36] |= 0x02;
        }
    }
}

/// [#7174] HWP3 `doc_info` offset 110 "각주 옵션"을 각주/미주 **번호의 닫는 장식 문자**로
/// 읽는다. 스펙(한글문서파일구조3.0.md:244)의 타입은 `echar` 이고 설명은
/// "`')'` = 각주 번호에 `')'` 를 붙임, 0 = 안 붙임" — 즉 바이트 값이 곧 장식 문자이며
/// 플래그가 아니다. 코퍼스 HWP3 38건은 전부 `41`(=`)`) 이라 두 해석의 차이가 드러나지
/// 않지만, 스펙 타입을 따라 문자로 읽는다. 장식이 될 수 없는 바이트(제어문자·비 ASCII)는
/// "안 붙임"으로 떨어뜨려 본문에 제어문자가 새지 않게 한다.
///
/// 각주 모양의 뒤 장식(`suffix_char`)과 본문에 남은 리터럴 제거가 **같은 값**을 봐야
/// 번호가 한 번만 그려지므로 두 곳이 이 함수를 공유한다.
fn hwp3_note_number_suffix_char(doc_info: &Hwp3DocInfo) -> char {
    match doc_info.footnote_bracket {
        0x20..=0x7e => doc_info.footnote_bracket as char,
        _ => '\0',
    }
}

fn hwp3_default_endnote_shape(doc_info: &Hwp3DocInfo) -> crate::model::footnote::FootnoteShape {
    use crate::model::footnote::{
        FootnoteNumbering, FootnotePlacement, FootnoteShape, NumberFormat,
    };

    // [#7174] 미주 구분선 여백은 **한/글 기본값**이고 각주 값을 물려받지 않는다.
    //
    // HWP3 문서 정보에는 미주 전용 여백 필드가 없다(`Hwp3DocInfo` 는 각주만 갖는다).
    // 그래서 한/글은 변환할 때 자기 기본값을 쓴다 — `samples/SO-SUEOP.hwp` 는 각주
    // 여백이 213·142 hunit(×4 = 852·568)인데, 같은 파일의 한/글 2020 변환본은
    // 미주를 852/568 이 아니라 **864/576** 으로 적는다.
    //
    // ```text
    //   HWPX  <hp:footNotePr><hp:noteSpacing betweenNotes="284" belowLine="568" aboveLine="852"/>
    //         <hp:endNotePr> <hp:noteSpacing betweenNotes="0"   belowLine="576" aboveLine="864"/>
    //   HWP5  FOOTNOTE_SHAPE(각주) 852/568 · FOOTNOTE_SHAPE(미주) 864/576
    // ```
    //
    // 종전에는 Task #2772·#3054 가 각주 값을 미주에 배선했고(그래서 852/568),
    // 게다가 "구분선 위"를 HWPX 슬롯(`separator_margin_top`)에 넣어 HWP5 저장본에서는
    // 통째로 0 이 됐다 — 각주 쪽 슬롯 결함(#7181)과 같은 모양이다. 위 정본에 맞춘다.
    //
    // 코퍼스 대조: 저장소 HWP5 표본에서 미주 `(margin_top|margin_bottom|note_spacing)`
    // 분포의 둘째 최빈값이 정확히 `0|864|576`(30건)이다.
    const HANCOM_ENDNOTE_SEPARATOR_ABOVE_HU: i16 = 864;
    const HANCOM_ENDNOTE_SEPARATOR_BELOW_HU: i16 = 576;

    let mut shape = FootnoteShape {
        number_format: NumberFormat::Digit,
        // doc_info offset 110 "각주 옵션": ')' = 번호에 ')' 붙임, 0 = 안 붙임.
        // 파싱만 되고(footnote_bracket) 항상 ')' 로 하드코딩되어 옵션을 끈 문서도
        // ')' 가 표시되던 문제.
        suffix_char: if doc_info.footnote_bracket != 0 {
            ')'
        } else {
            '\0'
        },
        start_number: 1,
        // HWP5 슬롯: `separator_margin_bottom` 이 한컴 UI "구분선 위",
        // `note_spacing` 이 "구분선 아래"다(`FootnoteShape` 모델 주석).
        separator_margin_bottom: HANCOM_ENDNOTE_SEPARATOR_ABOVE_HU,
        note_spacing: HANCOM_ENDNOTE_SEPARATOR_BELOW_HU,
        separator_line_width: 1,
        separator_color: 0x00000000,
        numbering: FootnoteNumbering::Continue,
        placement: FootnotePlacement::EachColumn,
        // doc_info offset 108(footnote_between_margin)은 미주에 배선하지 않는다 —
        // 한컴 HWP3→HWPX 변환 실측(SO-SUEOP: endNotePr betweenNotes=0)과
        // PDF 쪽범위 골든(issue_1692) 모두 미주 간격 0 을 요구한다 (#3032).
        ..Default::default()
    };
    shape.attr = shape.encode_attr();
    shape
}

/// 미주 두 단의 기본 단 정의. 한/글이 `samples/SO-SUEOP.hwp`를 HWPX로 바꾼 저장본은
/// 이 구분선을 `colLine type="DASH" width="0.2 mm"`로 쓴다. 곧 점선(3)이다.
fn hwp3_default_endnote_column_def() -> crate::model::page::ColumnDef {
    crate::model::page::ColumnDef {
        column_count: 2,
        same_width: true,
        spacing: 1416,
        separator_type: 3,
        separator_width: 3,
        separator_color: 0x00000000,
        ..Default::default()
    }
}

fn hwp3_default_body_column_def() -> crate::model::page::ColumnDef {
    crate::model::page::ColumnDef {
        column_count: 1,
        same_width: true,
        spacing: 0,
        ..Default::default()
    }
}

/// [#2001] `parse_paragraph_list` 문자 스캔의 공유 가변 상태 — 컨트롤 코드
/// `match ch` 의 arm 들이 공유하는 캐리오버 묶음 (문자 인덱스 i 와 utf16_len 은
/// 값 전달 + 반환으로 처리해 본문 무변경 이동을 보장한다).
struct Hwp3CharScan<'a> {
    text_string: &'a mut String,
    char_offsets: &'a mut Vec<u32>,
    hwp3_char_to_utf16_pos: &'a mut Vec<u32>,
    controls: &'a mut Vec<crate::model::control::Control>,
    ctrl_data_records: &'a mut Vec<Option<Vec<u8>>>,
    /// [#4680] 제목 차례 표시(HWP3 코드 25). **글자 축을 소비하지 않는** 부수 채널이라
    /// `text_string` 이 아니라 여기 쌓아야 직렬화기가 8유닛 인라인 컨트롤을 낸다.
    title_marks: &'a mut Vec<crate::model::paragraph::TitleMark>,
    /// [#4680] 이 문단이 실제로 쓴 HWP5 제어 문자 비트. 직렬화기는 "출처가 제어
    /// 표기였는가" 를 이 비트로 판정해 하이픈·고정폭 빈칸을 리터럴과 가른다.
    control_mask: &'a mut u32,
    /// [#7170] HWP3 인라인 탭이 담은 탭 폭과 점끌기 여부. 한글은 문단 `TabDef` 가 아니라
    /// 이 인라인 값으로 차례의 점선을 그리므로, HWP5 탭 확장으로 옮겨야 한다.
    tab_extended: &'a mut Vec<[u16; 7]>,
    use_decrypted_layout_contract: bool,
}

/// [#2003] `parse_object_control_char` 의 개체 파싱 캐리오버 묶음 — 개체 디스패치가
/// 채우고 후속(인터루드·tail)이 소비한다.
struct Hwp3DrawingCarry<'a> {
    nested_paragraphs: &'a mut Vec<crate::model::paragraph::Paragraph>,
    parsed_table: &'a mut Option<crate::model::table::Table>,
    parsed_equation: &'a mut Option<crate::model::control::Equation>,
    parsed_picture: &'a mut Option<crate::model::image::Picture>,
    parsed_line: &'a mut Option<crate::model::shape::LineShape>,
    parsed_drawing_object: &'a mut Option<crate::model::shape::ShapeObject>,
    parsed_obj_type: &'a mut u16,
    parsed_is_hypertext: &'a mut bool,
    info_buf: &'a mut Vec<u8>,
}

/// HWP3 표/그림 바깥여백·안여백 필드(부호 있는 16비트, 단위 1/100mm)를 IR HU
/// (1/7200inch) 스케일(×4)로 변환한다.
///
/// [오버플로 결함] 종전엔 `read_i16(..) * 4` 로 직접 계산했다. `i16 * i16` 연산은
/// 결과가 여전히 `i16` 인데, 절댓값이 8192 이상인 입력(HWP3 문서에서 드물지만
/// 파일 포맷상 유효한 범위, 또는 손상/적대적 입력)에서 곱셈이 `i16` 범위를
/// 넘으면 debug 빌드(오버플로 체크 on, 테스트가 기본으로 도는 프로필)에서
/// 곧바로 패닉한다. `read_hwp3_padding_scaled`(셀 패딩, #task-diag-exit-codes)와
/// 동형으로 `i32` 중간값을 거쳐 오버플로 패닉 없이 계산한다.
fn read_hwp3_margin_scaled(mut bytes: &[u8]) -> i16 {
    use byteorder::{LittleEndian, ReadBytesExt};
    let raw = bytes.read_i16::<LittleEndian>().unwrap_or(0) as i32;
    (raw * 4) as i16
}

/// [#2003 추출] 개체 컨트롤 디스패치 — ch==10(표/글상자/수식/버튼)·11(그리기)·
/// 14~17·29·5~8 의 if-else 체인 전체. 원본 무변경 이동 (셀·캡션은
/// `parse_paragraph_list` 재귀). 반환 `Some(중단여부)` = 호출자 조기 return,
/// `None` = 후속(인터루드·tail) 진행. i/utf16_len 은 읽기 전용.
///
/// [#3050] 이 함수는 컨트롤을 push 하지 않는다. 해석에 필요한 원본 바이트는
/// `info_buf` 로만 넘기고, `Control` 생성·push 는 호출자 tail 에서 제어문자
/// 1개당 정확히 1개만 한다(그래서 `controls`/`ctrl_data_records` 도 받지 않는다).
#[allow(clippy::too_many_arguments)]
/// HWP3 셀 패딩 바이트(부호 있는 16비트, 단위 1/100mm)를 IR HU(1/7200inch)
/// 스케일(×4)로 변환한다.
///
/// [부호 확장 결함] 종전엔 `read_i16(..) as u32 * 4` 로 계산했다. 음수 i16를
/// 곧바로 `as u32` 로 캐스팅하면 부호 확장된 큰 양수(예: -5 → 4294967291)가
/// 되고, 거기에 `* 4` 를 곱하면 release 빌드에서는 오버플로가 랩어라운드돼
/// 엉뚱한 패딩 값이 나오고 debug 빌드(오버플로 체크 on, 테스트가 기본으로
/// 도는 프로필)에서는 곱셈 자체가 패닉한다. 음수 셀 패딩(HWP3 문서에서
/// 드물지만 유효한 값)을 만나면 파서가 죽거나 표가 깨지는 결함이었다.
/// `i32` 중간값을 거치면 부호가 보존되고 오버플로 없이 계산된다.
fn read_hwp3_padding_scaled(mut bytes: &[u8]) -> i16 {
    use byteorder::{LittleEndian, ReadBytesExt};
    let raw = bytes.read_i16::<LittleEndian>().unwrap_or(0) as i32;
    (raw * 4) as i16
}

/// 글자 모양을 문서 풀에 **중복 없이** 등록하고 그 id 를 돌려준다.
///
/// HWP3 은 문단마다 대표 글자 모양을, 런마다 개별 글자 모양을 **값으로** 들고 있다.
/// 그대로 밀어 넣으면 같은 모양이 수천 벌 쌓인다 — 264쪽 문서 실측에서 13,902개가
/// 쌓였고 고유한 것은 166개뿐이라 `DocInfo` 비압축이 1,291KB 였다(같은 문서를 한/글이
/// 저장하면 166개·63KB). HWP5 의 글자 모양 id 는 여러 문단이 **공유하는 것이 정상**이고,
/// 이 풀은 등록된 뒤 인덱스로 수정되지 않으므로(읽기와 push 뿐) 공유가 안전하다.
fn intern_char_shape(
    pool: &mut Vec<crate::model::style::CharShape>,
    shape: crate::model::style::CharShape,
) -> u16 {
    if let Some(i) = pool.iter().position(|c| *c == shape) {
        return i as u16;
    }
    pool.push(shape);
    (pool.len() - 1) as u16
}

/// 문단 모양을 문서 풀에 중복 없이 등록하고 그 id 를 돌려준다.
/// 사유와 안전성 근거는 [`intern_char_shape`] 와 같다(실측 2,784개 → 고유 691개).
fn intern_para_shape(
    pool: &mut Vec<crate::model::style::ParaShape>,
    shape: crate::model::style::ParaShape,
) -> u16 {
    if let Some(i) = pool.iter().position(|p| *p == shape) {
        return i as u16;
    }
    pool.push(shape);
    (pool.len() - 1) as u16
}

/// 테두리/배경을 문서 풀에 중복 없이 등록하고 **0-based 인덱스**를 돌려준다.
/// 저장되는 `border_fill_id` 는 1-based 라 호출부에서 +1 한다(실측 638개 → 고유 7개).
fn intern_border_fill(
    pool: &mut Vec<crate::model::style::BorderFill>,
    fill: crate::model::style::BorderFill,
) -> u16 {
    if let Some(i) = pool.iter().position(|b| *b == fill) {
        return i as u16;
    }
    pool.push(fill);
    (pool.len() - 1) as u16
}

fn parse_hwp3_object_dispatch(
    body_cursor: &mut Cursor<&[u8]>,
    doc_char_shapes: &mut Vec<crate::model::style::CharShape>,
    doc_para_shapes: &mut Vec<crate::model::style::ParaShape>,
    doc_border_fills: &mut Vec<crate::model::style::BorderFill>,
    doc_tab_defs: &mut Vec<crate::model::style::TabDef>,
    pic_name_to_id: &mut std::collections::HashMap<String, u16>,
    body_left_hu: i32,
    column_width_hu: i32,
    use_decrypted_layout_contract: bool,
    ch: u16,
    header_val1: u32,
    i: usize,
    utf16_len: u32,
    carry: &mut Hwp3DrawingCarry<'_>,
) -> Result<Option<bool>, Hwp3Error> {
    use byteorder::{LittleEndian, ReadBytesExt};
    let _ = (i, utf16_len);
    let Hwp3DrawingCarry {
        nested_paragraphs,
        parsed_table,
        parsed_equation,
        parsed_picture,
        parsed_line,
        parsed_drawing_object,
        parsed_obj_type,
        parsed_is_hypertext,
        info_buf,
    } = carry;
    if ch == 10 {
        // 표 / 글상자 / 수식 / 버튼
        info_buf.resize(84, 0);
        if let Err(_) = body_cursor.read_exact(info_buf.as_mut_slice()) {
            return Ok(Some(true));
        }
        let obj_type = if info_buf.len() >= 80 {
            (&info_buf[78..80]).read_u16::<LittleEndian>().unwrap_or(0)
        } else {
            0
        };
        let other_options = if info_buf.len() >= 16 {
            (&info_buf[14..16]).read_u16::<LittleEndian>().unwrap_or(0)
        } else {
            0
        };
        **parsed_obj_type = obj_type;
        **parsed_is_hypertext = (other_options & 0x10) != 0;
        let cell_count = if info_buf.len() >= 82 {
            (&info_buf[80..82]).read_u16::<LittleEndian>().unwrap_or(1)
        } else {
            1
        };

        // 이들은 모두 같은 구조를 가집니다: 84바이트 정보 -> 각 셀당 27바이트 -> 셀당 문단 리스트 -> 캡션 문단.
        let mut table = crate::model::table::Table::default();

        table.outer_margin_left = read_hwp3_margin_scaled(&info_buf[18..20]);
        table.outer_margin_right = read_hwp3_margin_scaled(&info_buf[20..22]);
        table.outer_margin_top = read_hwp3_margin_scaled(&info_buf[22..24]);
        table.outer_margin_bottom = read_hwp3_margin_scaled(&info_buf[24..26]);
        table.common.margin.left = table.outer_margin_left;
        table.common.margin.right = table.outer_margin_right;
        table.common.margin.top = table.outer_margin_top;
        table.common.margin.bottom = table.outer_margin_bottom;

        table.padding.left = read_hwp3_margin_scaled(&info_buf[26..28]);
        table.padding.right = read_hwp3_margin_scaled(&info_buf[28..30]);
        table.padding.top = read_hwp3_margin_scaled(&info_buf[30..32]);
        table.padding.bottom = read_hwp3_margin_scaled(&info_buf[32..34]);

        table.common.width =
            ((&info_buf[42..44]).read_u16::<LittleEndian>().unwrap_or(0) as u32) * 4;
        table.common.height =
            ((&info_buf[44..46]).read_u16::<LittleEndian>().unwrap_or(0) as u32) * 4;

        let ref_pos = info_buf[8];
        table.common.treat_as_char = ref_pos == 0;
        if let Some((horz_rel_to, vert_rel_to)) =
            hwp3_object_reference_position(ref_pos, use_decrypted_layout_contract)
        {
            table.common.horz_rel_to = horz_rel_to;
            table.common.vert_rel_to = vert_rel_to;
        }

        // 그림 피함(offset 9): 0=자리차지(TopAndBottom), 1=투명, 2=어울림
        let text_wrap = info_buf[9];
        // table.common.treat_as_char remains ref_pos == 0
        table.common.text_wrap = match text_wrap {
            0 => crate::model::shape::TextWrap::TopAndBottom, // 자리차지
            1 => crate::model::shape::TextWrap::BehindText,   // 투명 (글자 뒤)
            2 => crate::model::shape::TextWrap::Square,       // 어울림
            _ => crate::model::shape::TextWrap::Square,
        };

        let horz_align = (&info_buf[10..12]).read_i16::<LittleEndian>().unwrap_or(0);
        if horz_align == -1 {
            table.common.horz_align = crate::model::shape::HorzAlign::Left;
        } else if horz_align == -2 {
            table.common.horz_align = crate::model::shape::HorzAlign::Right;
        } else if horz_align == -3 {
            table.common.horz_align = crate::model::shape::HorzAlign::Center;
        } else {
            table.common.horz_align = crate::model::shape::HorzAlign::Left;
            table.common.horizontal_offset = (horz_align as i32 * 4) as u32;
        }

        let vert_align = (&info_buf[12..14]).read_i16::<LittleEndian>().unwrap_or(0);
        if vert_align == -1 {
            table.common.vert_align = crate::model::shape::VertAlign::Top;
        } else if vert_align == -2 {
            table.common.vert_align = crate::model::shape::VertAlign::Bottom;
        } else if vert_align == -3 {
            table.common.vert_align = crate::model::shape::VertAlign::Center;
        } else {
            table.common.vert_align = crate::model::shape::VertAlign::Top;
            table.common.vertical_offset = (vert_align as i32 * 4) as u32;
        }
        table.common.attr = build_common_obj_attr(&table.common);
        // typeset.rs는 table.attr(=common.attr)로 is_tac/text_wrap을 판정한다.
        // HWP5 파서도 table.attr = table.common.attr 로 동기화하므로 동일하게 설정한다.
        table.attr = table.common.attr;
        // HWP5 저장 시 serialize_table이 raw_ctrl_data를 그대로 기록한다.
        // 미리 채워두면 serializer/hwpx_to_hwp 수정 없이 attr가 올바르게 저장된다.
        table.raw_ctrl_data = build_raw_ctrl_data(&table.common);

        // [#5916] 셀 여백은 원값(×4)을 그대로 보존한다. 종전엔 기본값 튜플
        // (35 hunit ×4 = 140 균일)을 한글 2022 임포터 실측 규칙 (510,510,141,141)
        // 로 사상했는데(#5557), 현행 오라클인 한글 2024 는 HWP5·HWPX SaveAs
        // 모두 140 균일을 유지하고 조판도 140 기준이다 — 05434 실측에서 510
        // 사상이 표를 부풀려 되살린 기호(#5860)와 겹치며 2쪽 서식을 3쪽으로
        // 밀었고, HWPTAG_TABLE 안여백만 140 으로 되돌리면 2쪽으로 복귀한다.
        let cell_padding_left = read_hwp3_padding_scaled(&info_buf[34..36]);
        let cell_padding_right = read_hwp3_padding_scaled(&info_buf[36..38]);
        let cell_padding_top = read_hwp3_padding_scaled(&info_buf[38..40]);
        let cell_padding_bottom = read_hwp3_padding_scaled(&info_buf[40..42]);

        table.padding.left = cell_padding_left;
        table.padding.right = cell_padding_right;
        table.padding.top = cell_padding_top;
        table.padding.bottom = cell_padding_bottom;

        let caption_width = (&info_buf[46..48]).read_u16::<LittleEndian>().unwrap_or(0) as u32 * 4;
        let caption_height = (&info_buf[48..50]).read_u16::<LittleEndian>().unwrap_or(0) as i32 * 4;
        let caption_pos = (&info_buf[70..72]).read_u16::<LittleEndian>().unwrap_or(0);

        let mut cells = Vec::new();
        let cell_buf = match read_cursor_record_buf(body_cursor, 27 * (cell_count as usize)) {
            Ok(b) => b,
            Err(_) => return Ok(Some(true)),
        };

        // 격자 경계는 셀 왼쪽 변 x 전부(허용치 없음)와 표 오른쪽 끝, 위쪽 변 y 전부와 표 아래쪽 끝이다.
        // 오른쪽·아래쪽 변은 경계를 만들지 않는다 — 셀 높이 합이 틀보다 짧은 칸이 가짜 행을 만들고,
        // 1단위 어긋난 변을 허용치로 묶으면 다른 열이 합쳐진다. 셀이 끝나는 자리는 같은 행에 걸친
        // 오른쪽 이웃의 왼쪽 변(아래는 아래 이웃의 위쪽 변)이다. 한컴 HWP3→HWPX 변환본
        // (samples/hwp3-sample16-hwp5.hwpx 의 "접 수 번 호"·"사업책임자(주계약자)"·"투입인력 개인별 경력사항
        // 확인서", hwp3-table-cell-order 한컴 2020 재저장본)의 rowCnt·colCnt·셀 앵커와 일치한다.
        let geo: Vec<(i32, i32, i32, i32)> = (0..cell_count as usize)
            .map(|i| {
                let c = &cell_buf[i * 27..i * 27 + 27];
                let x = (&c[4..6]).read_u16::<LittleEndian>().unwrap_or(0) as i32 * 4;
                let y = (&c[6..8]).read_u16::<LittleEndian>().unwrap_or(0) as i32 * 4;
                let w = (&c[8..10]).read_u16::<LittleEndian>().unwrap_or(0) as i32 * 4;
                let h = (&c[10..12]).read_u16::<LittleEndian>().unwrap_or(0) as i32 * 4;
                (x, y, x + w, y + h)
            })
            .collect();
        let right = geo.iter().map(|g| g.2).max().unwrap_or(0);
        let bottom = geo.iter().map(|g| g.3).max().unwrap_or(0);
        let mut xs: Vec<i32> = geo
            .iter()
            .map(|g| g.0)
            .chain(std::iter::once(right))
            .collect();
        let mut ys: Vec<i32> = geo
            .iter()
            .map(|g| g.1)
            .chain(std::iter::once(bottom))
            .collect();
        xs.sort_unstable();
        xs.dedup();
        ys.sort_unstable();
        ys.dedup();
        let next_x = hwp3_next_cell_starts(&geo, true);
        let next_y = hwp3_next_cell_starts(&geo, false);

        table.col_count = if xs.len() > 1 {
            (xs.len() - 1) as u16
        } else {
            1
        };
        table.row_count = if ys.len() > 1 {
            (ys.len() - 1) as u16
        } else {
            1
        };

        for i in 0..cell_count as usize {
            let offset = i * 27;
            let cell_info = &cell_buf[offset..offset + 27];

            let mut cell = crate::model::table::Cell::default();

            let x = (&cell_info[4..6]).read_u16::<LittleEndian>().unwrap_or(0) as i32 * 4;
            let y = (&cell_info[6..8]).read_u16::<LittleEndian>().unwrap_or(0) as i32 * 4;
            let w = (&cell_info[8..10]).read_u16::<LittleEndian>().unwrap_or(0) as i32 * 4;
            let h = (&cell_info[10..12]).read_u16::<LittleEndian>().unwrap_or(0) as i32 * 4;

            let c1 = xs.binary_search(&x).unwrap_or(cell_info[1] as usize);
            let c2 = next_x[i]
                .and_then(|v| xs.binary_search(&v).ok())
                .unwrap_or(xs.len() - 1);
            let r1 = ys.binary_search(&y).unwrap_or(cell_info[0] as usize);
            let r2 = next_y[i]
                .and_then(|v| ys.binary_search(&v).ok())
                .unwrap_or(ys.len() - 1);

            cell.row = r1 as u16;
            cell.col = c1 as u16;
            cell.col_span = (c2.saturating_sub(c1)).max(1) as u16;
            cell.row_span = (r2.saturating_sub(r1)).max(1) as u16;

            cell.width = w as u32;
            cell.height = h as u32;

            cell.padding.left = cell_padding_left;
            cell.padding.right = cell_padding_right;
            cell.padding.top = cell_padding_top;
            cell.padding.bottom = cell_padding_bottom;

            let v_align = cell_info[19];
            cell.vertical_align = match v_align {
                1 => crate::model::table::VerticalAlign::Center,
                2 => crate::model::table::VerticalAlign::Bottom,
                _ => crate::model::table::VerticalAlign::Top,
            };

            let mut border_fill = crate::model::style::BorderFill::default();

            let hwp3_line_to_border = |line_val: u8| -> crate::model::style::BorderLine {
                use crate::model::style::BorderLineType;
                // HWP3 선 종류: 0=투명, 1=실선, 2=굵은 실선, 3=점선, 4=2중 실선
                let (line_type, width) = match line_val {
                    1 => (BorderLineType::Solid, 1), // 한컴 정상 저장의 기본 얇은 선: 0.12mm
                    2 => (BorderLineType::Solid, 6), // 0.4mm (굵은 실선)
                    3 => (BorderLineType::Dot, 1),   // 기본 얇은 선과 같은 두께
                    4 => (BorderLineType::Double, border_width::DOUBLE_LINE_WIDTH),
                    _ => (BorderLineType::None, 0),
                };
                crate::model::style::BorderLine {
                    line_type,
                    width,
                    color: 0,
                }
            };

            border_fill.borders[0] = hwp3_line_to_border(cell_info[20]); // 왼쪽
            border_fill.borders[1] = hwp3_line_to_border(cell_info[21]); // 오른쪽
            border_fill.borders[2] = hwp3_line_to_border(cell_info[22]); // 위쪽
            border_fill.borders[3] = hwp3_line_to_border(cell_info[23]); // 아래쪽

            let shade = cell_info[24];
            if shade > 0 && shade <= 100 {
                let mut fill = crate::model::style::Fill::default();
                fill.fill_type = crate::model::style::FillType::Solid;
                let cell_color = (&cell_info[2..4]).read_u16::<LittleEndian>().unwrap_or(0);
                let color = hwp3_table_cell_shade_color(cell_color, shade);
                fill.solid = Some(crate::model::style::SolidFill {
                    background_color: color,
                    pattern_color: 0,
                    pattern_type: -1,
                });
                border_fill.fill = fill;
            }

            let diag = cell_info[25] & 0x03;
            if diag != 0 {
                border_fill.diagonal.diagonal_type = 1; // 실선 (BorderLineType::Solid = 1)
                                                        // HWP3의 기본 대각선도 한컴 저장본과 Print에서 0.12mm다.
                border_fill.diagonal.width = 1;
                match diag {
                    1 => {
                        // 역슬래시 \
                        border_fill.attr |= 0b010 << 5;
                    }
                    2 => {
                        // 슬래시 /
                        border_fill.attr |= 0b010 << 2;
                    }
                    3 => {
                        // 교차 X
                        border_fill.attr |= (0b010 << 2) | (0b010 << 5);
                    }
                    _ => {}
                }
            }

            // 1-based (렌더러 규칙). 표 셀마다 새로 밀면 테두리가 같은 셀 수백 개가
            // 제각각 항목을 차지한다 — 264쪽 문서 실측 638개, 고유한 것은 7개였다.
            cell.border_fill_id = intern_border_fill(doc_border_fills, border_fill) + 1;

            // 중복된 스팬 계산 제거됨

            let nested = parse_paragraph_list(
                body_cursor,
                doc_char_shapes,
                doc_para_shapes,
                doc_border_fills,
                doc_tab_defs,
                pic_name_to_id,
                body_left_hu,
                column_width_hu,
                0,
                use_decrypted_layout_contract,
            )?;
            cell.paragraphs = nested;
            // HWP3 원본에는 HWP5형 수평 줄 상자가 없다. 좁은 칸에서 문단
            // 여백이 가용 폭을 모두 먹으면 한/글은 문단 왼쪽 여백을 풀고
            // 1440HU 최소 상자를 합성한다. 명시적인 들여쓰기 표식은 남긴다.
            let inner_width = w - i32::from(cell_padding_left) - i32::from(cell_padding_right);
            let minimum = crate::renderer::composer::HANGUL_MIN_CELL_LINE_WIDTH_HWPUNIT;
            for paragraph in &mut cell.paragraphs {
                if paragraph.controls.is_empty() && inner_width >= minimum {
                    if let Some(shape) = doc_para_shapes.get(paragraph.para_shape_id as usize) {
                        let (_, width) = hwp3_para_line_box(Some(shape), inner_width);
                        if shape.margin_left > 0 && width < minimum {
                            for line in &mut paragraph.line_segs {
                                line.column_start = 0;
                                line.segment_width = minimum;
                            }
                        }
                    }
                }
            }
            // HWP5 계약: 모든 셀 LIST_HEADER 는 최소 1개 문단을 가져야 한다. 빈 셀
            // (nPara=0)을 방출하면 한글 2022 가 LIST_HEADER 뒤 다음 레코드를 문단으로
            // 오독해 문서 전체 개방을 거부한다(크롤 빈티지 5986748 표 셀 COM 이등분:
            // 빈 셀 LIST 제거로 개방). IR 을 자기정합하게 유지하려 파서에서 빈 문단
            // 하나로 보정한다(직렬화기 보정은 --verify fixpoint 를 깬다).
            if cell.paragraphs.is_empty() {
                // line_segs 는 비운다 — 빈 문단(text 없음)의 PARA_LINE_SEG 는 직렬화
                // 후 재파싱에서 0개로 돌아와(레이아웃 시 재계산) IR↔직렬화 fixpoint 를
                // 깬다. 한글은 개방 시 lineseg 를 재계산하므로 비워도 개방에 지장 없다.
                cell.paragraphs.push(crate::model::paragraph::Paragraph {
                    char_count: 1,
                    char_shapes: vec![crate::model::paragraph::CharShapeRef {
                        start_pos: 0,
                        char_shape_id: 0,
                    }],
                    ..Default::default()
                });
            }
            cells.push(cell);
        }
        table.cells = cells;
        // [열두 번째 계약] HWP3 표는 셀이 서로 겹칠 수 있다(원본이 중복 셀·과다 span 을
        // 담음). 한글의 HWP3 임포터는 겹침을 해소(중복 제거·span 클립)해 클린 격자로
        // 저장하지만, 우리가 raw 겹침 셀을 그대로 방출하면 한글 HWP5 파서가 격자
        // 재구성 중 무한 반복(개방 STALL)한다(크롤 빈티지 21854281 의 11×5 표: c1 이
        // c4 슬리버 열을 침범 + 중복 c4 로 겹침 18). 행-우선으로 배치하며 이미 점유된
        // 칸을 침범하지 않도록 col_span/row_span 을 클립하고, 원점이 이미 점유됐으면
        // (완전 중복) 버린다. 겹침이 없는 표에는 no-op.
        {
            let rows = table.row_count as usize;
            let cols = table.col_count as usize;
            if rows > 0 && cols > 0 && rows.saturating_mul(cols) <= 0x4000 {
                table.cells.sort_by_key(|c| (c.row, c.col));
                let mut occupied = vec![false; rows * cols];
                let mut resolved = Vec::with_capacity(table.cells.len());
                for mut cell in table.cells.drain(..) {
                    let r0 = cell.row as usize;
                    let c0 = cell.col as usize;
                    if r0 >= rows || c0 >= cols || occupied[r0 * cols + c0] {
                        continue; // 격자 밖이거나 이미 점유(중복) → 버린다
                    }
                    let mut cs = (cell.col_span.max(1) as usize).min(cols - c0);
                    for k in 1..cs {
                        if occupied[r0 * cols + (c0 + k)] {
                            cs = k;
                            break;
                        }
                    }
                    let mut rs = (cell.row_span.max(1) as usize).min(rows - r0);
                    'outer: for k in 1..rs {
                        for cc in c0..c0 + cs {
                            if occupied[(r0 + k) * cols + cc] {
                                rs = k;
                                break 'outer;
                            }
                        }
                    }
                    for r in r0..r0 + rs {
                        for cc in c0..c0 + cs {
                            occupied[r * cols + cc] = true;
                        }
                    }
                    cell.col_span = cs as u16;
                    cell.row_span = rs as u16;
                    resolved.push(cell);
                }
                table.cells = resolved;
            }
        }
        // [열한 번째 계약] HWP3 표는 셀이 격자를 완전히 덮지 않을 수 있다(원본이 일부
        // 격자를 비움). 한글 2022 는 열 때 미커버 격자를 빈 셀로 자동 채우는데, 우리가
        // 안 채우면 그리드에 구멍이 남아 렌더가 무한 반복(개방 STALL)한다(크롤 빈티지
        // 20110627 의 12×14 표: 행0 열5~13 등 9칸 미커버로 STALL). 미커버 격자를 빈
        // 1×1 셀로 메워 격자를 완성한다(오라클도 119→128 셀로 9칸을 채운다).
        {
            let rows = table.row_count as usize;
            let cols = table.col_count as usize;
            if rows > 0 && cols > 0 && rows.saturating_mul(cols) <= 0x4000 {
                let mut covered = vec![false; rows * cols];
                for c in &table.cells {
                    let r0 = c.row as usize;
                    let c0 = c.col as usize;
                    for r in r0..(r0 + (c.row_span.max(1) as usize)).min(rows) {
                        for cc in c0..(c0 + (c.col_span.max(1) as usize)).min(cols) {
                            covered[r * cols + cc] = true;
                        }
                    }
                }
                for r in 0..rows {
                    for cc in 0..cols {
                        if covered[r * cols + cc] {
                            continue;
                        }
                        let mut filler = crate::model::table::Cell {
                            row: r as u16,
                            col: cc as u16,
                            col_span: 1,
                            row_span: 1,
                            border_fill_id: 1,
                            width: xs
                                .get(cc + 1)
                                .zip(xs.get(cc))
                                .map(|(a, b)| (a - b).max(0) as u32)
                                .unwrap_or(0),
                            height: ys
                                .get(r + 1)
                                .zip(ys.get(r))
                                .map(|(a, b)| (a - b).max(0) as u32)
                                .unwrap_or(0),
                            ..Default::default()
                        };
                        // 셀 계약(nPara≥1): char_count=1 빈 문단 하나 (아홉 번째 계약).
                        filler.paragraphs.push(crate::model::paragraph::Paragraph {
                            char_count: 1,
                            char_shapes: vec![crate::model::paragraph::CharShapeRef {
                                start_pos: 0,
                                char_shape_id: 0,
                            }],
                            ..Default::default()
                        });
                        table.cells.push(filler);
                    }
                }
            }
        }
        // HWP3 셀 스트림은 시각적 배치 순서라 병합 행에서 행-우선이 깨질 수 있다.
        // Cell 목록의 IR 계약(행 우선 순서)을 여기서 복원한다 — 한글 2022는
        // row_sizes 로 셀을 순차 소비하므로 순서가 어긋나면 개방이 멈춘다.
        table.cells.sort_by_key(|c| (c.row, c.col));
        table.rebuild_grid();
        table.rebuild_row_sizes();
        let caption_paras = parse_paragraph_list(
            body_cursor,
            doc_char_shapes,
            doc_para_shapes,
            doc_border_fills,
            doc_tab_defs,
            pic_name_to_id,
            body_left_hu,
            column_width_hu,
            0,
            use_decrypted_layout_contract,
        )?;
        let caption_direction = match caption_pos {
            0 => crate::model::shape::CaptionDirection::Bottom,
            1 => crate::model::shape::CaptionDirection::Top,
            2 => crate::model::shape::CaptionDirection::Left,
            3 => crate::model::shape::CaptionDirection::Right,
            _ => crate::model::shape::CaptionDirection::Bottom,
        };
        if hwp3_paragraphs_have_renderable_content(&caption_paras) {
            // HWP3 표 정보에는 캡션의 실제 세로 점유가 따로 저장된다. 텍스트
            // 줄높이만 예약하면 위 캡션과 표가 겹친다. 저장된 전체 높이에서
            // 글줄 상자를 뺀 나머지를 캡션-표 간격으로 옮긴다. 마지막 줄간격도
            // 이 물리 높이에 포함되므로 다시 더하지 않는다.
            let text_height = caption_paras
                .iter()
                .filter_map(|para| {
                    para.line_segs
                        .last()
                        .map(|last| last.vertical_pos + last.line_height)
                })
                .max()
                .unwrap_or(0);
            let caption_gap = if caption_height > 0
                && matches!(
                    caption_direction,
                    crate::model::shape::CaptionDirection::Top
                        | crate::model::shape::CaptionDirection::Bottom
                ) {
                caption_height
                    .saturating_sub(text_height)
                    .max(0)
                    .min(i16::MAX as i32) as i16
            } else {
                0
            };
            table.caption = Some(crate::model::shape::Caption {
                direction: caption_direction,
                width: caption_width as _,
                spacing: caption_gap,
                paragraphs: caption_paras,
                ..Default::default()
            });
        }

        if obj_type == 2 {
            let baseline_1800dpi = (&info_buf[76..78]).read_u16::<LittleEndian>().unwrap_or(0);
            **parsed_equation = Some(equation::from_box(table, baseline_1800dpi));
        } else {
            **parsed_table = Some(table);
        }
    } else if ch == 11 {
        // 그림
        info_buf.resize(348, 0);
        if let Err(_) = body_cursor.read_exact(info_buf.as_mut_slice()) {
            return Ok(Some(true));
        }

        let mut pic = crate::model::image::Picture::default();
        pic.common.width = ((&info_buf[42..44]).read_u16::<LittleEndian>().unwrap_or(0) as u32) * 4;
        pic.common.height =
            ((&info_buf[44..46]).read_u16::<LittleEndian>().unwrap_or(0) as u32) * 4;

        pic.shape_attr.original_width = pic.common.width;
        pic.shape_attr.original_height = pic.common.height;
        pic.shape_attr.current_width = pic.common.width;
        pic.shape_attr.current_height = pic.common.height;
        pic.shape_attr.render_sx = 1.0;
        pic.shape_attr.render_sy = 1.0;

        let ref_pos = info_buf[8];
        pic.common.treat_as_char = ref_pos == 0;
        // HWP3의 문단 기준 그림은 본문에 묶인 개체다. 한컴의 독립
        // HWP3→HWP5 저장본은 본문 영역 제한/겹침 허용 두 비트로 이를
        // 나타낸다. 둘을 기본 false로 두면 외부 HWP5 조판에서 그림의
        // 호스트 줄이 사라져 다음 문단과 쪽 경계가 당겨진다.
        pic.common.flow_with_text = ref_pos == 1;
        pic.common.allow_overlap = ref_pos == 1;
        if let Some((horz_rel_to, vert_rel_to)) =
            hwp3_object_reference_position(ref_pos, use_decrypted_layout_contract)
        {
            pic.common.horz_rel_to = horz_rel_to;
            pic.common.vert_rel_to = vert_rel_to;
        }

        // 그림 피함(offset 9): 0=자리차지(TopAndBottom), 1=투명(InFrontOfText), 2=어울림(Square)
        let text_wrap = info_buf[9];
        pic.common.text_wrap = match text_wrap {
            0 => crate::model::shape::TextWrap::TopAndBottom, // 자리차지
            1 => crate::model::shape::TextWrap::InFrontOfText, // 투명 (글자 앞)
            2 => crate::model::shape::TextWrap::Square,       // 어울림
            _ => crate::model::shape::TextWrap::Square,
        };
        // [Task #877 Stage 4] treat_as_char=true (ref_pos=0) 이면 wrap=Square 모순
        // → InFrontOfText 로 강제. sample16 paragraph 394 picture (treat_as_char=true,
        // wrap=Square) 가 paragraph 의 3 lines 마다 SVG image 중복 렌더링되는 회귀.
        if pic.common.treat_as_char
            && matches!(pic.common.text_wrap, crate::model::shape::TextWrap::Square)
        {
            pic.common.text_wrap = crate::model::shape::TextWrap::TopAndBottom;
        }

        pic.common.margin.left = read_hwp3_margin_scaled(&info_buf[18..20]);
        pic.common.margin.right = read_hwp3_margin_scaled(&info_buf[20..22]);
        pic.common.margin.top = read_hwp3_margin_scaled(&info_buf[22..24]);
        pic.common.margin.bottom = read_hwp3_margin_scaled(&info_buf[24..26]);

        pic.padding.left = read_hwp3_margin_scaled(&info_buf[26..28]);
        pic.padding.right = read_hwp3_margin_scaled(&info_buf[28..30]);
        pic.padding.top = read_hwp3_margin_scaled(&info_buf[30..32]);
        pic.padding.bottom = read_hwp3_margin_scaled(&info_buf[32..34]);

        // HWP3 표44의 기타 옵션 bit0은 그림 외곽이다. 종류·색·굵기
        // 필드는 없으며 독립 Print는 검정 600dpi 한 점(0.12pt) 외곽을
        // 그린다. 여백이나 캡션 범주와 별개의 원본 속성으로 보존한다.
        let picture_options = (&info_buf[14..16]).read_u16::<LittleEndian>().unwrap_or(0);
        if picture_options & 1 != 0 {
            pic.border_attr.attr = 1;
            pic.border_width = 12;
            pic.border_attr.width = 12;
        }

        let horz_align = (&info_buf[10..12]).read_i16::<LittleEndian>().unwrap_or(0);
        if horz_align == -1 {
            pic.common.horz_align = crate::model::shape::HorzAlign::Left;
        } else if horz_align == -2 {
            pic.common.horz_align = crate::model::shape::HorzAlign::Right;
        } else if horz_align == -3 {
            pic.common.horz_align = crate::model::shape::HorzAlign::Center;
        } else {
            pic.common.horz_align = crate::model::shape::HorzAlign::Left;
            pic.common.horizontal_offset = (horz_align as i32 * 4) as u32;
        }

        let vert_align = (&info_buf[12..14]).read_i16::<LittleEndian>().unwrap_or(0);
        if vert_align == -1 {
            pic.common.vert_align = crate::model::shape::VertAlign::Top;
        } else if vert_align == -2 {
            pic.common.vert_align = crate::model::shape::VertAlign::Bottom;
        } else if vert_align == -3 {
            pic.common.vert_align = crate::model::shape::VertAlign::Center;
        } else {
            pic.common.vert_align = crate::model::shape::VertAlign::Top;
            pic.common.vertical_offset = (vert_align as i32 * 4) as u32;
        }
        pic.common.attr = build_common_obj_attr(&pic.common);

        // [#2984] 밝기/명암/그림효과 (offset 339~341) 미반영 → 흑백/그레이스케일/
        // 밝기·명암 보정된 HWP3 그림이 원본 컬러 그대로 렌더링되던 문제 수정.
        let (brightness, contrast, effect) = hwp3_picture_image_effect(&info_buf);
        pic.image_attr.brightness = brightness;
        pic.image_attr.contrast = contrast;
        pic.image_attr.effect = effect;

        let n_ext_from_buf = (&info_buf[0..4]).read_u32::<LittleEndian>().unwrap_or(0);
        let n_ext = n_ext_from_buf;

        // [Task #877] garbage length 로 인한 거대 alloc → WASM panic 방지.
        let ext_buf = match read_cursor_record_buf(body_cursor, n_ext as usize) {
            Ok(b) => b,
            Err(_) => return Ok(Some(true)),
        };

        let pic_type = info_buf[74];
        if pic_type == 0 || pic_type == 1 || pic_type == 2 {
            let pic_name_buf = &info_buf[83..83 + 256];
            let mut pic_name = crate::parser::hwp3::encoding::decode_hwp3_string(pic_name_buf);
            pic_name = pic_name.trim_end_matches('\0').to_string();

            let _block_num = (&info_buf[62..64]).read_u16::<LittleEndian>().unwrap_or(0);
            let _pic_info_size = (&info_buf[58..62]).read_u32::<LittleEndian>().unwrap_or(0);

            if !pic_name.is_empty() {
                // [Task #824] pic_type == 0 (외부 파일) 만 external_path
                // 설정. pic_type == 1 (OLE) / 2 (Embedded) 는 pic_name 이
                // 내부 참조명 (예: "E$$00000.jpg") 이므로 external_path
                // 설정 시 그림 속성 dialog 가 외부 파일로 오표시됨
                // (한컴오피스 2022 정합).
                if pic_type == 0 {
                    pic.image_attr.external_path = Some(pic_name.clone());
                }
                let next_id = (pic_name_to_id.len() + 1) as u16;
                let id = *pic_name_to_id.entry(pic_name).or_insert(next_id);
                pic.image_attr.bin_data_id = id;
            }
        } else if pic_type == 3 {
            let mut ext_cursor = std::io::Cursor::new(ext_buf.as_slice());
            match crate::parser::hwp3::drawing::parse_drawing_object_tree(
                &mut ext_cursor,
                doc_char_shapes,
                doc_para_shapes,
                doc_border_fills,
                doc_tab_defs,
                pic_name_to_id,
            ) {
                Ok(drawing_obj) => {
                    **parsed_drawing_object = Some(drawing_obj);
                }
                Err(error @ Hwp3Error::NestingLimitExceeded { .. }) => return Err(error),
                Err(e) => {
                    eprintln!("Failed to parse drawing object tree: {:?}", e);
                }
            }
        }

        let caption_pos = (&info_buf[70..72]).read_u16::<LittleEndian>().unwrap_or(0);
        let caption_width = (&info_buf[46..48]).read_u16::<LittleEndian>().unwrap_or(0) as u32 * 4;
        let caption_paras = parse_paragraph_list(
            body_cursor,
            doc_char_shapes,
            doc_para_shapes,
            doc_border_fills,
            doc_tab_defs,
            pic_name_to_id,
            body_left_hu,
            column_width_hu,
            0,
            use_decrypted_layout_contract,
        )?;
        let caption_direction = match caption_pos {
            0 => crate::model::shape::CaptionDirection::Bottom,
            1 => crate::model::shape::CaptionDirection::Top,
            2 => crate::model::shape::CaptionDirection::Left,
            3 => crate::model::shape::CaptionDirection::Right,
            _ => crate::model::shape::CaptionDirection::Bottom,
        };

        let caption = hwp3_paragraphs_have_renderable_content(&caption_paras).then(|| {
            crate::model::shape::Caption {
                direction: caption_direction,
                width: caption_width as _,
                spacing: picture_caption::stored_gap(&info_buf, caption_direction),
                paragraphs: caption_paras,
                ..Default::default()
            }
        });

        if pic_type == 0 || pic_type == 1 || pic_type == 2 {
            pic.caption = caption;
            **parsed_picture = Some(pic);
        } else if pic_type == 3 {
            // For drawing objects, we might attach the caption if the root is a known shape
            if let Some(mut drawing_obj) = parsed_drawing_object.take() {
                match &mut drawing_obj {
                    crate::model::shape::ShapeObject::Group(g) => {
                        g.caption = caption.clone();
                        pic.common.width = g.common.width;
                        pic.common.height = g.common.height;
                        g.common = pic.common.clone();
                    }
                    crate::model::shape::ShapeObject::Line(l) => {
                        l.drawing.caption = caption.clone();
                        pic.common.width = l.common.width;
                        pic.common.height = l.common.height;
                        l.common = pic.common.clone();
                    }
                    crate::model::shape::ShapeObject::Rectangle(r) => {
                        r.drawing.caption = caption.clone();
                        pic.common.width = r.common.width;
                        pic.common.height = r.common.height;
                        r.common = pic.common.clone();
                    }
                    crate::model::shape::ShapeObject::Ellipse(e) => {
                        e.drawing.caption = caption.clone();
                        pic.common.width = e.common.width;
                        pic.common.height = e.common.height;
                        e.common = pic.common.clone();
                    }
                    crate::model::shape::ShapeObject::Arc(a) => {
                        a.drawing.caption = caption.clone();
                        pic.common.width = a.common.width;
                        pic.common.height = a.common.height;
                        a.common = pic.common.clone();
                    }
                    crate::model::shape::ShapeObject::Polygon(p) => {
                        p.drawing.caption = caption.clone();
                        pic.common.width = p.common.width;
                        pic.common.height = p.common.height;
                        p.common = pic.common.clone();
                    }
                    crate::model::shape::ShapeObject::Curve(c) => {
                        c.drawing.caption = caption.clone();
                        pic.common.width = c.common.width;
                        pic.common.height = c.common.height;
                        c.common = pic.common.clone();
                    }
                    crate::model::shape::ShapeObject::Picture(p) => {
                        p.caption = caption.clone();
                        pic.common.width = p.common.width;
                        pic.common.height = p.common.height;
                        p.common = pic.common.clone();
                    }
                    _ => {}
                }
                **parsed_drawing_object = Some(drawing_obj);
            }
        }
    } else if ch == 14 {
        // 선
        info_buf.resize(84, 0);
        if let Err(_) = body_cursor.read_exact(info_buf.as_mut_slice()) {
            return Ok(Some(true));
        }

        let mut line = crate::model::shape::LineShape::default();
        let base_pos = info_buf.get(8).copied().unwrap_or(0);
        let (horz_rel_to, vert_rel_to) =
            hwp3_object_reference_position(base_pos, use_decrypted_layout_contract).unwrap_or((
                crate::model::shape::HorzRelTo::Para,
                crate::model::shape::VertRelTo::Para,
            ));
        line.common.horz_rel_to = horz_rel_to;
        line.common.vert_rel_to = vert_rel_to;
        line.common.treat_as_char = base_pos == 0;
        line.common.affect_line_spacing = info_buf[60] == 1;

        line.common.horizontal_offset =
            ((&info_buf[10..12]).read_i16::<LittleEndian>().unwrap_or(0) as i32 * 4) as u32;
        line.common.vertical_offset =
            ((&info_buf[12..14]).read_i16::<LittleEndian>().unwrap_or(0) as i32 * 4) as u32;

        line.common.width = (&info_buf[42..44]).read_u16::<LittleEndian>().unwrap_or(0) as u32 * 4;
        line.common.height = (&info_buf[44..46]).read_u16::<LittleEndian>().unwrap_or(0) as u32 * 4;

        line.start.x = (&info_buf[70..72]).read_i16::<LittleEndian>().unwrap_or(0) as i32 * 4;
        line.start.y = (&info_buf[72..74]).read_i16::<LittleEndian>().unwrap_or(0) as i32 * 4;
        line.end.x = (&info_buf[74..76]).read_i16::<LittleEndian>().unwrap_or(0) as i32 * 4;
        line.end.y = (&info_buf[76..78]).read_i16::<LittleEndian>().unwrap_or(0) as i32 * 4;

        let thickness = (&info_buf[78..80]).read_u16::<LittleEndian>().unwrap_or(0);
        let shade = (&info_buf[80..82]).read_u16::<LittleEndian>().unwrap_or(0);
        let color = (&info_buf[82..84]).read_u16::<LittleEndian>().unwrap_or(0);

        line.drawing.border_line.width = thickness as i32 * 4;
        line.drawing.border_line.color = color as u32;
        // HWP3 표 47에는 선 종류 필드가 없다. 저장한 굵기의 연속선을 그린다.
        line.drawing.border_line.attr = u32::from(thickness != 0);

        if shade > 0 && shade <= 100 {
            let mut fill = crate::model::style::Fill::default();
            fill.fill_type = crate::model::style::FillType::Solid;
            let c = 255 - (shade as u32 * 255 / 100) as u8;
            let fill_color = u32::from_le_bytes([c, c, c, 0]);
            fill.solid = Some(crate::model::style::SolidFill {
                background_color: fill_color,
                pattern_color: 0,
                pattern_type: -1,
            });
            line.drawing.fill = fill;
        }

        **parsed_line = Some(line);
    } else if ch == 15 {
        // 숨은 설명
        info_buf.resize(8, 0);
        if let Err(_) = body_cursor.read_exact(info_buf.as_mut_slice()) {
            return Ok(Some(true));
        }
        **nested_paragraphs = parse_paragraph_list(
            body_cursor,
            doc_char_shapes,
            doc_para_shapes,
            doc_border_fills,
            doc_tab_defs,
            pic_name_to_id,
            body_left_hu,
            column_width_hu,
            0,
            use_decrypted_layout_contract,
        )?;
    } else if ch == 16 {
        // 머리말/꼬리말
        info_buf.resize(10, 0);
        if let Err(_) = body_cursor.read_exact(info_buf.as_mut_slice()) {
            return Ok(Some(true));
        }
        **nested_paragraphs = parse_paragraph_list(
            body_cursor,
            doc_char_shapes,
            doc_para_shapes,
            doc_border_fills,
            doc_tab_defs,
            pic_name_to_id,
            body_left_hu,
            column_width_hu,
            0,
            use_decrypted_layout_contract,
        )?;
    } else if ch == 17 {
        // 각주/미주
        info_buf.resize(14, 0);
        if let Err(_) = body_cursor.read_exact(info_buf.as_mut_slice()) {
            return Ok(Some(true));
        }
        let is_endnote = (&info_buf[10..12]).read_u16::<LittleEndian>().unwrap_or(0) == 1;
        let note_column_width_hu = if is_endnote {
            hwp3_note_column_width_hu(column_width_hu)
        } else {
            column_width_hu
        };
        **nested_paragraphs = parse_paragraph_list(
            body_cursor,
            doc_char_shapes,
            doc_para_shapes,
            doc_border_fills,
            doc_tab_defs,
            pic_name_to_id,
            body_left_hu,
            note_column_width_hu,
            0,
            use_decrypted_layout_contract,
        )?;
        if is_endnote {
            paragraph::normalize_saved_endnote_marker_size(nested_paragraphs, doc_char_shapes);
        }
    } else if ch == 29 {
        // 상호 참조
        if header_val1 < 1000000 {
            info_buf.resize(header_val1 as usize, 0);
            if let Err(_) = body_cursor.read_exact(info_buf.as_mut_slice()) {
                return Ok(Some(true));
            }
        }
    } else if ch == 5 {
        // [Task #877] 필드 코드 (spec §10.1, 표 33): 가변 길이 8 + n bytes.
        // header_val1 = n (필드 코드 세부 정보 길이).
        // 현재 8 byte (ch + dword + ch close) 소비 완료, 추가 n bytes 소비.
        if header_val1 > 0 {
            let field_data = match read_cursor_record_buf(body_cursor, header_val1 as usize) {
                Ok(b) => b,
                Err(_) => return Ok(Some(true)),
            };
            // [#3050] field_data 는 상호참조(ch==29)와 같은 계약으로 info_buf 에만
            // 실어 보내고, Control::Field 생성은 호출자 tail 에서 한 번만 한다.
            // 이 분기에서 직접 push 하면 tail 캐치올(`else`)이 Control::Unknown 을
            // 한 번 더 push 해 "제어문자 1개 = Control 1개" 불변식이 깨진다.
            **info_buf = field_data;
        }
    } else if ch == 6 {
        // [Task #877] 책갈피 (spec §10.2, 표 36): 42 bytes total.
        // - offset 0..2: ch=6 (begin) [outer loop 에서 read 완료]
        // - offset 2..6: dword 자료구조 길이 = 34 [_=> else 의 header_val1 으로 read 완료]
        // - offset 6..8: ch=6 (close) [_=> else 의 ch2 로 read 완료]
        // - offset 8..40: hchar array[16] = 책갈피 이름 (32 bytes) — 추가 read 필요
        // - offset 40..42: word 책갈피 종류 (2 bytes) — 추가 read 필요
        // 총 추가 34 bytes (= header_val1 값과 동일).
        // cc count 는 outer i+=3 으로 4 hchars (= 8 bytes) 만 차지.
        let mut bookmark_extra = [0u8; 34];
        if let Err(_) = body_cursor.read_exact(&mut bookmark_extra) {
            return Ok(Some(true));
        }
        // [#3050 동형] bookmark_extra 는 상호참조(ch==29)·필드코드(ch==5)와 같은
        // 계약으로 info_buf 에만 실어 보내고, Control::Field 생성은 호출자 tail 에서
        // 한 번만 한다. 이 분기에서 직접 push 하면 tail 캐치올(`else`)이
        // Control::Unknown 을 한 번 더 push 해 "제어문자 1개 = Control 1개"
        // 불변식이 깨진다.
        **info_buf = bookmark_extra.to_vec();
    } else if ch == 7 {
        // [Task #877] 날짜 형식 (spec §10.3, 표 37): 84 bytes total.
        // - offset 0..2: ch=7 (begin) [outer read]
        // - offset 2..82: hchar array[40] = 80 bytes 날짜 형식 (추가 read)
        // - offset 82..84: ch=7 (close) (추가 read)
        // 현재 outer loop + _=> else 에서 8 byte (ch + 6 byte header) 소비.
        // 추가 76 byte 소비 필요.
        let mut date_fmt = [0u8; 76];
        if let Err(_) = body_cursor.read_exact(&mut date_fmt) {
            return Ok(Some(true));
        }
    } else if ch == 8 {
        // [Task #877] 날짜 코드 (spec §10.4, 표 38): 96 bytes total.
        // - offset 0..2: ch=8 (begin) [outer read]
        // - offset 2..82: hchar array[40] 형식 (80 bytes)
        // - offset 82..90: word array[4] 날짜 (8 bytes)
        // - offset 90..94: word array[2] 시각 (4 bytes)
        // - offset 94..96: ch=8 (close) (2 bytes)
        // 현재 _=> else 에서 8 byte 소비. 추가 88 byte 필요.
        let mut date_code = [0u8; 88];
        if let Err(_) = body_cursor.read_exact(&mut date_code) {
            return Ok(Some(true));
        }
    } else {
        // 알 수 없음 (코드 0-4, 12, 27 등 예약 문자)
        // 8바이트 헤더(ch+field+ch2)만 소비. header_val1은 길이 필드가 아님.
        // ch=3 실증: hex dump에서 ch2=0x2E('.')로 스펙의 반복코드와 불일치.
        // 헤더 직후가 정상 단락 내용이므로 추가 skip 없음.
    }
    Ok(None)
}

/// [#2001 추출] 컨트롤 코드 catch-all(`_`) arm — GSO/개체(표·글상자·수식·버튼 등)
/// 컨트롤 문자 파싱. 원본 arm 본문의 무변경 이동이며, 문자 루프를 향하던 `break`
/// 17곳은 반환값 `(i, utf16_len, 문자루프중단)` 으로 치환됐다.
#[allow(clippy::too_many_arguments)]
fn parse_object_control_char(
    body_cursor: &mut Cursor<&[u8]>,
    doc_char_shapes: &mut Vec<crate::model::style::CharShape>,
    doc_para_shapes: &mut Vec<crate::model::style::ParaShape>,
    doc_border_fills: &mut Vec<crate::model::style::BorderFill>,
    doc_tab_defs: &mut Vec<crate::model::style::TabDef>,
    pic_name_to_id: &mut std::collections::HashMap<String, u16>,
    body_left_hu: i32,
    column_width_hu: i32,
    body_height_hu: i32,
    ch: u16,
    para_info: &Hwp3ParaInfo,
    mut i: usize,
    mut utf16_len: u32,
    scan: &mut Hwp3CharScan<'_>,
) -> Result<(usize, u32, bool), Hwp3Error> {
    use byteorder::{LittleEndian, ReadBytesExt};
    let Hwp3CharScan {
        text_string,
        char_offsets,
        hwp3_char_to_utf16_pos,
        controls,
        ctrl_data_records,
        use_decrypted_layout_contract,
        ..
    } = scan;
    let header_val1 = match body_cursor.read_u32::<LittleEndian>() {
        Ok(v) => v,
        Err(_) => return Ok((i, utf16_len, true)),
    };
    let _ch2 = match body_cursor.read_u16::<LittleEndian>() {
        Ok(v) => v,
        Err(_) => return Ok((i, utf16_len, true)),
    };
    for k in 0..3usize {
        if i + k < hwp3_char_to_utf16_pos.len() {
            hwp3_char_to_utf16_pos[i + k] = utf16_len;
        }
    }
    i += 3; // 8바이트 헤더는 char_count에서 4개의 hchar를 차지합니다 (여기서 1개 읽고 3개 건너뜀)

    let mut nested_paragraphs = Vec::new();
    let mut parsed_table = None;
    let mut parsed_equation = None;
    let mut parsed_picture = None;
    let mut parsed_line = None;
    let mut parsed_drawing_object: Option<crate::model::shape::ShapeObject> = None;
    let mut parsed_obj_type = 0;
    let mut parsed_is_hypertext = false;

    let mut info_buf = Vec::new();

    let early_return = parse_hwp3_object_dispatch(
        body_cursor,
        doc_char_shapes,
        doc_para_shapes,
        doc_border_fills,
        doc_tab_defs,
        pic_name_to_id,
        body_left_hu,
        column_width_hu,
        *use_decrypted_layout_contract,
        ch,
        header_val1,
        i,
        utf16_len,
        &mut Hwp3DrawingCarry {
            nested_paragraphs: &mut nested_paragraphs,
            parsed_table: &mut parsed_table,
            parsed_equation: &mut parsed_equation,
            parsed_picture: &mut parsed_picture,
            parsed_line: &mut parsed_line,
            parsed_drawing_object: &mut parsed_drawing_object,
            parsed_obj_type: &mut parsed_obj_type,
            parsed_is_hypertext: &mut parsed_is_hypertext,
            info_buf: &mut info_buf,
        },
    )?;
    if let Some(break_char_loop) = early_return {
        return Ok((i, utf16_len, break_char_loop));
    }
    // 날짜 코드(8, 표 38, 96바이트)는 문단 리스트·별도 정보 없이 문단 글자 배열 안에
    // 통째로 실린 고정 크기 특수 문자라, 문단 정보의 글자 수(hchar 단위)가 구조체 전체
    // (48 hchar)를 센다 — 한/글 저장본 41868(국세청 서식)의 머리말 문단이 글자 수 49 =
    // 날짜 코드 48 + 문단 끝 1 이다. 위 8바이트 머리(4 hchar)만 세면 문단 끝 뒤의 바이트를
    // 글자로 읽어 본문 전체가 어긋난다. 날짜 형식(7)은 같은 모양이지만 한/글 저장본
    // 근거가 아직 없어 종전 계산을 둔다.
    let fixed_hchars = if ch == 8 { 96 / 2 } else { 4 };
    // 여기서 `i` 는 머리 4 hchar 다음 자리다. 나머지 hchar 도 같은 IR 위치에 묶는다.
    let rest = fixed_hchars - 4;
    for slot in hwp3_char_to_utf16_pos.iter_mut().skip(i).take(rest) {
        *slot = utf16_len;
    }
    i += rest;

    let is_non_tac_table = ch == 10
        && parsed_table
            .as_ref()
            .is_some_and(|table| !table.common.treat_as_char);
    let is_non_tac_picture = ch == 11
        && parsed_picture
            .as_ref()
            .is_some_and(|picture| !picture.common.treat_as_char);
    let is_tac_picture_or_shape = ch == 11
        && (parsed_picture
            .as_ref()
            .is_some_and(|pic| pic.common.treat_as_char)
            || parsed_drawing_object
                .as_ref()
                .is_some_and(|shape| shape.common().treat_as_char));
    let is_tac_line = ch == 14
        && parsed_line
            .as_ref()
            .is_some_and(|line| line.common.treat_as_char);
    let is_control_only_marker = text_string.is_empty() && i >= para_info.char_count as usize;
    // 머리말/꼬리말도 실제 8유닛 제어 슬롯을 소유한다. 이를 0으로 세면
    // 구조 컨트롤과 쪽번호의 슬롯 수가 어긋나 HWPX에서 표식을 글자로 낸다.
    // 떠 있는 그림은 그림 노드가 내용을 소유하며 본문 대체 글자를 갖지 않는다.
    let preserve_invisible_anchor_gap =
        ch == 16 || ch == 17 || is_non_tac_table || is_non_tac_picture;
    // ch=15(숨은설명), ch=16(머리말/꼬리말), 비-TAC 표·그림,
    // 단독 TAC 그림/도형/선 자리 문단은 화면에 보이는 대체 글자를
    // 만들지 않는다. 미주/각주와 비-TAC 표는 본문 안의 8유닛 앵커 슬롯을
    // 별도로 보존해 컨트롤 위치를 잃지 않게 한다.
    let omit_visible_marker = ch == 15
        || ch == 16
        || preserve_invisible_anchor_gap
        || (is_control_only_marker && (is_tac_picture_or_shape || is_tac_line));
    if omit_visible_marker && preserve_invisible_anchor_gap {
        utf16_len += 8;
    }
    // [#4957] 가시 개체 자리의 슬롯 폭 결정은 **컨트롤이 실제로 생성된 뒤**로 미룬다.
    //
    // 종전에는 여기서 `U+FFFC` 를 본문 글자로 밀어 넣고 1유닛만 셌다. 그 문자는 직렬화기
    // 두 곳(HWP5·HWPX)이 모두 모르는 값이라 리터럴로 기록됐고, 저장본을 한글로 열면 표·
    // 그림 자리에 원본에 없던 개체 문자가 생겼다. 한글은 같은 HWP3 원본에서 그 자리에
    // 아무 글자도 내지 않고 8유닛 컨트롤 슬롯만 쓴다(오라클 대조).
    //
    // 다만 아래 `controls.push` 는 **조건부**라, 파싱이 개체를 만들지 못한 경로가 있다.
    // 그때 슬롯만 넓히면 "컨트롤 없는 8유닛 갭"이 생겨 뒤 컨트롤의 슬롯 대응이 밀린다
    // (미주 표시가 제 오프셋을 잃는다 — #3492 가 지키는 계약).
    let controls_len_before_object = controls.len();
    let emit_visible_object_slot = !omit_visible_marker;

    if ch == 10 {
        // [#8304] 하이퍼텍스트 상자도 1x1 표 구조로 저장된다(스펙 박스 종류 3=버튼 + 기타
        // 옵션 하이퍼텍스트 비트). 같은 문서를 한컴 2024 가 HWP5 로 저장하면 그 자리에
        // 글상자와 안의 글(`고객지원(http://haansoft.netian.com)`)이 남는데, 종전에는 표를
        // 버리고 하이퍼링크 컨트롤만 남겨 상자 안 글이 화면에서 사라졌다. 글이 든 상자는
        // 아래 상자 종류별 경로(버튼 = 표)로 보존한다. 빈 상자는 한컴 Print 에 아무것도
        // 그려지지 않으므로(hwp3-sample16 2쪽 목차) 종전대로 하이퍼링크 슬롯만 둔다.
        let hypertext_box_has_text = parsed_table.as_ref().is_some_and(|table| {
            table
                .cells
                .iter()
                .flat_map(|cell| &cell.paragraphs)
                .any(|para| para.text.chars().any(|c| !c.is_whitespace()))
        });
        if parsed_is_hypertext && !hypertext_box_has_text {
            let mut text = String::new();
            if let Some(table) = &parsed_table {
                if let Some(cell) = table.cells.first() {
                    for para in &cell.paragraphs {
                        text.push_str(&para.text);
                        text.push('\n');
                    }
                }
            }
            controls.push(crate::model::control::Control::Hyperlink(
                crate::model::control::Hyperlink {
                    url: String::new(), // TODO: TagID 3에서 추출
                    text: text.trim().to_string(),
                },
            ));
        } else if let Some(eq) = parsed_equation {
            controls.push(crate::model::control::Control::Equation(Box::new(eq)));
        } else if parsed_obj_type == 1 {
            if let Some(table) = parsed_table {
                // HWP3 obj_type=1 글상자는 1x1 표 구조가 자리차지 흐름과
                // 내부 여백을 이미 담고 있으므로 Table IR 그대로 보존한다.
                controls.push(crate::model::control::Control::Table(Box::new(table)));
            } else {
                let mut rect = crate::model::shape::RectangleShape::default();
                rect.drawing.text_box = Some(crate::model::shape::TextBox::default());
                controls.push(crate::model::control::Control::Shape(Box::new(
                    crate::model::shape::ShapeObject::Rectangle(rect),
                )));
            }
        } else if parsed_obj_type == 3 {
            if let Some(table) = parsed_table {
                // [#6874] HWP3 obj_type=3 은 캡션을 담은 1x1 표 구조로 저장되고,
                // 한글도 그것을 **표로** 만든다(정본 HWP3 -> HWPX 대조:
                // `hp:tbl 2 / hp:btn 0`, 현행은 `hp:tbl 1 / hp:btn 1`).
                //
                // 종전에는 그 표를 버리고 `FormObject{PushButton}` 만 남겨, 캡션이
                // 본문 글자가 아니라 개체 속성이 됐다. 코퍼스 `2955289` 는 그 때문에
                // 표 하나와 본문 12자(`- 581-13 -`)를 통째로 잃었고, 한글이 원본에서
                // 보여 주는 그 글자가 저장본에 없다. 바로 위 `obj_type == 1`(글상자)이
                // 같은 이유로 이미 Table IR 을 보존한다 — `obj_type = 3` 만 버렸다.
                //
                // 배치는 `#6266` 이 한글 2024 COM PDF 로 잠근 계약이다. 표로 두면
                // 세로 기준이 `VertRelTo::Paper` 경로로 가므로, 그 기준 높이를 실제
                // 용지 높이로 바로잡는 수정(`renderer/layout/table_layout.rs` 의 같은
                // 이슈 주석)이 **함께** 있어야 그 계약이 산다.
                controls.push(crate::model::control::Control::Table(Box::new(table)));
            } else {
                let mut form = crate::model::control::FormObject::default();
                form.form_type = crate::model::control::FormType::PushButton;
                form.enabled = true;
                controls.push(crate::model::control::Control::Form(Box::new(form)));
            }
        } else if let Some(table) = parsed_table {
            controls.push(crate::model::control::Control::Table(Box::new(table)));
        } else {
            controls.push(crate::model::control::Control::Unknown(
                crate::model::control::UnknownControl::default(),
            ));
        }
    } else if ch == 11 {
        if let Some(drawing) = parsed_drawing_object {
            controls.push(crate::model::control::Control::Shape(Box::new(drawing)));
        } else if let Some(pic) = parsed_picture {
            controls.push(crate::model::control::Control::Picture(Box::new(pic)));
        } else {
            controls.push(crate::model::control::Control::Unknown(
                crate::model::control::UnknownControl::default(),
            ));
        }
    } else if ch == 14 {
        if let Some(line) = parsed_line {
            controls.push(crate::model::control::Control::Shape(Box::new(
                crate::model::shape::ShapeObject::Line(line),
            )));
        } else {
            controls.push(crate::model::control::Control::Unknown(
                crate::model::control::UnknownControl::default(),
            ));
        }
    } else if ch == 15 {
        let mut hidden_comment = crate::model::control::HiddenComment::default();
        hidden_comment.paragraphs = nested_paragraphs;
        controls.push(crate::model::control::Control::HiddenComment(Box::new(
            hidden_comment,
        )));
    } else if ch == 16 {
        controls.push(hwp3_header_footer_control(&info_buf, nested_paragraphs));
    } else if ch == 17 {
        let is_endnote = (&info_buf[10..12]).read_u16::<LittleEndian>().unwrap_or(0) == 1;

        if is_endnote {
            let mut endnote = crate::model::footnote::Endnote::default();
            endnote.paragraphs = nested_paragraphs;
            controls.push(crate::model::control::Control::Endnote(Box::new(endnote)));
        } else {
            let mut footnote = crate::model::footnote::Footnote::default();
            footnote.paragraphs = nested_paragraphs;
            controls.push(crate::model::control::Control::Footnote(Box::new(footnote)));
        }
    } else if ch == 29 {
        let mut field = crate::model::control::Field::default();
        field.field_type = crate::model::control::FieldType::CrossRef;

        let kind = info_buf.first().copied().unwrap_or(0);
        let target_name_bytes = if info_buf.len() >= 38 {
            &info_buf[1..38]
        } else {
            &[]
        };
        let target_name = crate::parser::hwp3::encoding::decode_hwp3_string(target_name_bytes)
            .trim_end_matches('\0')
            .to_string();

        let ref_type = if info_buf.len() >= 40 {
            (&info_buf[38..40]).read_u16::<LittleEndian>().unwrap_or(0)
        } else {
            0
        };
        let n = if info_buf.len() >= 42 {
            (&info_buf[40..42]).read_u16::<LittleEndian>().unwrap_or(0)
        } else {
            0
        };

        let ref_content_bytes = if info_buf.len() >= 46 + (n as usize) {
            &info_buf[46..46 + (n as usize)]
        } else if info_buf.len() > 46 {
            &info_buf[46..]
        } else {
            &[]
        };
        let ref_content = crate::parser::hwp3::encoding::decode_hwp3_string(ref_content_bytes)
            .trim_end_matches('\0')
            .to_string();

        // 명령어 문자열로 결합하거나 대상 이름을 사용
        if kind == 0 {
            field.command = format!("Target:{}", target_name);
        } else {
            field.command = format!(
                "Ref:{},Target:{},Content:{}",
                ref_type, target_name, ref_content
            );
        }
        field.properties = ref_type as u32;
        field.extra_properties = kind;

        controls.push(crate::model::control::Control::Field(field));
    } else if ch == 5 {
        // [#3050] 필드 코드(spec §10.1, 표 33). 개체 디스패치가 info_buf 에 담아 준
        // 필드 세부 정보 원본 바이트를 Control::Field 로 배선한다. 여기에 전용
        // 분기가 없으면 캐치올로 떨어져 Control::Unknown 이 되어 필드가 IR 에서
        // 사라진다. 상호참조(ch==29)와 동일하게 tail 에서만 push 해 제어문자
        // 1개당 Control 이 정확히 1개 유지되도록 한다.
        let mut field = crate::model::control::Field::default();
        field.field_type = crate::model::control::FieldType::Unknown;
        field.command = crate::parser::hwp3::encoding::decode_hwp3_string(info_buf.as_slice())
            .trim_end_matches('\0')
            .to_string();
        controls.push(crate::model::control::Control::Field(field));
    } else if ch == 6 {
        // [#3524, #3050 동형] 책갈피(spec §10.2, 표 36). 개체 디스패치가 info_buf 에 담아 준
        // 34바이트(0..32 = hchar[16] 책갈피 이름, 32..34 = word 책갈피 종류)를
        // 공통 Control::Bookmark 로 배선한다. 종전에는 디스패치가 직접 push 한 뒤 이 tail
        // 캐치올(`else`)로 떨어져 Control::Unknown 이 한 번 더 push 됐고, 제어문자
        // 1개에 Control 이 2개가 되어 이후 문자↔컨트롤 정렬이 밀렸다.
        let name_buf = if info_buf.len() >= 32 {
            &info_buf[0..32]
        } else {
            info_buf.as_slice()
        };
        let name = crate::parser::hwp3::encoding::decode_hwp3_string(name_buf)
            .trim_end_matches('\0')
            .to_string();
        // 종류(offset 32..34)는 공통 IR 의 Bookmark 에 자리가 없어 싣지 않는다.
        // 이름은 공통 표현으로 HWP5 저장기까지 보존된다.
        controls.push(crate::model::control::Control::Bookmark(
            crate::model::control::Bookmark { name },
        ));
    } else {
        controls.push(crate::model::control::Control::Unknown(
            crate::model::control::UnknownControl {
                ctrl_id: ch as u32,
                ..Default::default()
            },
        ));
    }
    ctrl_data_records.push(None);

    // [#4957] 여기서 슬롯 폭을 확정한다. 위 `controls.push` 가 조건부라, 컨트롤이 실제로
    // 생겼을 때만 8유닛 슬롯을 세고 가시 글자를 남기지 않는다. 컨트롤이 안 생긴 경로는
    // 종전 동작(1유닛 + 자리표시 글자)을 그대로 둔다 — 슬롯만 넓히면 "컨트롤 없는 갭" 이
    // 생겨 뒤 컨트롤의 슬롯 대응이 밀린다(#3492 가 지키는 미주 오프셋 계약).
    if emit_visible_object_slot {
        char_offsets.push(utf16_len);
        // [#4957] 가시 개체는 **자리표시 글자 하나 + 8유닛 슬롯**이다. 암호 HWP3 경로가
        // 이미 쓰던 계약을 전 경로로 넓힌 것이고, #3504 가 자동번호에 쓴 모양과 같다
        // (공백 하나 + 8유닛). 글자 인덱스는 그대로라 `char_shapes` 경계가 밀리지 않는다.
        //
        // 종전에는 컨트롤이 생겨도 1유닛만 세어, 직렬화기의 자리표시자 판정
        // (`next_offset >= offset + 8`)이 실패하고 마커가 리터럴로 기록됐다 — 저장본을
        // 한글로 열면 표·그림 자리에 원본에 없던 개체 문자가 생겼다.
        //
        // 컨트롤이 안 생긴 경로는 슬롯을 넓히지 않는다. 넓히면 "컨트롤 없는 8유닛 갭"이
        // 생겨 뒤 컨트롤의 슬롯 대응이 밀린다(#3492 가 지키는 미주 오프셋 계약).
        utf16_len += if controls.len() > controls_len_before_object {
            8
        } else {
            1
        };
        text_string.push('\u{FFFC}');
    }

    Ok((i, utf16_len, false))
}

/// [#2001 추출] 컨트롤 코드 18..=21 (필드/감추기 계열) — 원본 arm 무변경 이동.
/// 문자 루프 break 는 반환값 (i, utf16_len, true) 로 치환.
fn parse_field_control_char(
    body_cursor: &mut Cursor<&[u8]>,
    ch: u16,
    mut i: usize,
    mut utf16_len: u32,
    scan: &mut Hwp3CharScan<'_>,
) -> Result<(usize, u32, bool), Hwp3Error> {
    use byteorder::{LittleEndian, ReadBytesExt};
    let Hwp3CharScan {
        text_string,
        char_offsets,
        hwp3_char_to_utf16_pos,
        controls,
        ctrl_data_records,
        use_decrypted_layout_contract,
        ..
    } = scan;
    match ch {
        18..=21 => {
            let mut buf = [0u8; 6];
            if let Err(_) = body_cursor.read_exact(&mut buf) {
                return Ok((i, utf16_len, true));
            }
            for k in 0..3usize {
                if i + k < hwp3_char_to_utf16_pos.len() {
                    hwp3_char_to_utf16_pos[i + k] = utf16_len;
                }
            }
            i += 3;
            // 암호 HWP3의 쪽번호 위치(ch=20)는 문서/구역 설정 control이며 본문의
            // 인라인 개체가 아니다. 같은 문서의 HWP5 변환본도 PARA_TEXT marker를
            // 남기지 않는다. 일반 HWP3는 기존 marker를 보존한다. 이를 전역으로
            // 제거하면 기존 서식의 본문 흐름과 CharShape 위치가 달라진다.
            if ch != 20 || !*use_decrypted_layout_contract {
                char_offsets.push(utf16_len);
                // AutoNumber(ch=18)은 HWP5 패턴("  ")과 일치하도록 공백으로 저장
                if ch == 18 {
                    text_string.push(' ');
                    // [#3504] 자동번호는 공통 IR 규약상 **확장 컨트롤 8 코드유닛**을
                    // 차지한다(HWP5 파서와 동일). 종전에는 1 유닛만 세어 char_offsets 가
                    // 연속이었고, 직렬화의 placeholder 판정
                    // (serializer/body_text.rs 의 `next_offset >= offset + 8`)이 실패했다.
                    // 그러면 공백이 리터럴로 쓰이고 컨트롤이 문단 **끝**에 다시 방출돼,
                    // 재파싱 때 말미 공백 1칸이 생겼다 (SO-SUEOP 미주 213건).
                    utf16_len += 8;
                } else {
                    // [#4957] 새번호(19)·쪽번호 위치(20)·쪽 감추기(21)도 공통 IR 에서는
                    // **확장 컨트롤 8 코드유닛**이다(직렬화 매핑이 전부 `0x0015`).
                    // 1 유닛만 세면 자동번호가 겪던 함정이 그대로 재현된다 — 직렬화의
                    // 자리표시자 판정(`next_offset >= offset + 8`)이 실패해 `U+FFFC` 가
                    // 리터럴로 기록되고, 저장본을 한글로 열면 원본에 없던 개체 문자가
                    // 쪽번호 자리에 생긴다(#3504 와 같은 결).
                    text_string.push('\u{FFFC}');
                    utf16_len += 8;
                }
            }

            let ctrl = match ch {
                18 => {
                    let mut auto_num = crate::model::control::AutoNumber::default();
                    let n_type = (&buf[0..2]).read_u16::<LittleEndian>().unwrap_or(0);
                    auto_num.number_type = match n_type {
                        1 => crate::model::control::AutoNumberType::Footnote,
                        2 => crate::model::control::AutoNumberType::Endnote,
                        3 => crate::model::control::AutoNumberType::Picture,
                        4 => crate::model::control::AutoNumberType::Table,
                        5 => crate::model::control::AutoNumberType::Equation,
                        _ => crate::model::control::AutoNumberType::Page,
                    };
                    auto_num.number = (&buf[2..4]).read_u16::<LittleEndian>().unwrap_or(0);
                    crate::model::control::Control::AutoNumber(auto_num)
                }
                19 => {
                    let mut new_num = crate::model::control::NewNumber::default();
                    let n_type = (&buf[0..2]).read_u16::<LittleEndian>().unwrap_or(0);
                    new_num.number_type = match n_type {
                        1 => crate::model::control::AutoNumberType::Footnote,
                        2 => crate::model::control::AutoNumberType::Endnote,
                        3 => crate::model::control::AutoNumberType::Picture,
                        4 => crate::model::control::AutoNumberType::Table,
                        5 => crate::model::control::AutoNumberType::Equation,
                        _ => crate::model::control::AutoNumberType::Page,
                    };
                    new_num.number = (&buf[2..4]).read_u16::<LittleEndian>().unwrap_or(0);
                    crate::model::control::Control::NewNumber(new_num)
                }
                20 => {
                    let mut pos = crate::model::control::PageNumberPos::default();
                    pos.position = (&buf[0..2]).read_u16::<LittleEndian>().unwrap_or(0) as u8;
                    let format_code = (&buf[2..4]).read_u16::<LittleEndian>().unwrap_or(0) as u8;
                    match format_code {
                        0 => pos.format = 0, // 숫자
                        1 => pos.format = 2, // 대문자 로마자
                        2 => pos.format = 3, // 소문자 로마자
                        3 => {
                            pos.format = 0;
                            pos.dash_char = '-';
                        }
                        4 => {
                            pos.format = 2;
                            pos.dash_char = '-';
                        }
                        5 => {
                            pos.format = 3;
                            pos.dash_char = '-';
                        }
                        _ => pos.format = 0,
                    }
                    crate::model::control::Control::PageNumberPos(pos)
                }
                21 => {
                    let kind = (&buf[0..2]).read_u16::<LittleEndian>().unwrap_or(0);
                    if kind == 1 {
                        let mut hide = crate::model::control::PageHide::default();
                        let flags = (&buf[2..4]).read_u16::<LittleEndian>().unwrap_or(0);
                        hide.hide_header = (flags & 1) != 0;
                        hide.hide_footer = (flags & 2) != 0;
                        hide.hide_page_num = (flags & 4) != 0;
                        hide.hide_border = (flags & 8) != 0;
                        crate::model::control::Control::PageHide(hide)
                    } else if kind == 0 {
                        // [#4680] 제어문자 21 의 종류 0 은 **항상 홀수쪽으로 시작**이다
                        // (`mydocs/tech/한글문서파일구조3.0.md` §10.15 표 56: 0 = 홀수로
                        // 시작, 1 = 감춤). 종전에는 이 자리가 catch-all 로 떨어져
                        // `Control::Unknown { ctrl_id: 21 }` 이 됐다.
                        //
                        // 그 21 은 HWP5 저장에서 **구조 오염**이 된다. HWP5 의 ctrl_id 는
                        // 네 글자 코드('pgct'·'pghd' …)이고, 저장기는 Unknown 을 개체
                        // 제어문자 자리(0x000B)와 `CTRL_HEADER` 에 그대로 쓴다. 한글은
                        // 그런 문단을 만나면 문서를 열지 못한다 — 264쪽 HWP3 문서
                        // `1170000-200500003 독일의 법령체계와 입법심사기준` 이 개방 거부됐고,
                        // 그 코드가 있는 42쪽 한 장만 뽑아도 같은 거부가 재현된다.
                        // rhwp 자신은 산출물을 그대로 되읽으므로 자기검증으로는 안 보인다.
                        //
                        // 값은 같은 문서의 한/글 HWP5 저장본에서 온다 — `pgct` 4건이
                        // 모두 payload 2(= 홀수 쪽)이고 개수도 우리 4건과 맞는다. 종류 1
                        // (감춤)이 `pghd` 인 것도 같은 대조로 확인된다(00472: HWP3 감출
                        // 대상 7 ↔ 한/글 `pghd` 0x23 = 머리말·꼬리말·쪽번호).
                        // 코퍼스 HWP3 38건 전수에서 `Control::Unknown` 은 이 4건이 전부다.
                        // 규격에 종류는 0·1 뿐이므로 그 밖의 값은 종전 경로로 둔다.
                        crate::model::control::Control::PageNumCtrl(
                            crate::model::control::PageNumCtrl {
                                page_starts_on: crate::model::control::PageStartsOn::Odd,
                            },
                        )
                    } else {
                        crate::model::control::Control::Unknown(
                            crate::model::control::UnknownControl {
                                ctrl_id: ch as u32,
                                ..Default::default()
                            },
                        )
                    }
                }
                _ => {
                    crate::model::control::Control::Unknown(crate::model::control::UnknownControl {
                        ctrl_id: ch as u32,
                        ..Default::default()
                    })
                }
            };
            controls.push(ctrl);
            ctrl_data_records.push(None);
        }
        _ => unreachable!("caller 가 보장하는 컨트롤 코드 범위 밖: {ch}"),
    }
    Ok((i, utf16_len, false))
}

/// [#2001 추출] 고정 크기 데이터 컨트롤 코드 9개 arm (탭 9, 고정폭 공백 30|31,
/// 24|25, 26, 28, 22, 23, 7|8, TOC 참조 1) — 원본 arm 무변경 이동.
/// 문자 루프 break 는 반환값 (i, utf16_len, true) 로 치환.
fn parse_simple_control_char(
    body_cursor: &mut Cursor<&[u8]>,
    ch: u16,
    mut i: usize,
    mut utf16_len: u32,
    scan: &mut Hwp3CharScan<'_>,
) -> Result<(usize, u32, bool), Hwp3Error> {
    use byteorder::{LittleEndian, ReadBytesExt};
    let Hwp3CharScan {
        text_string,
        char_offsets,
        hwp3_char_to_utf16_pos,
        controls,
        ctrl_data_records,
        control_mask,
        title_marks,
        tab_extended,
        ..
    } = scan;
    match ch {
        30 | 31 => {
            let mut buf = [0u8; 2];
            if let Err(_) = body_cursor.read_exact(&mut buf) {
                return Ok((i, utf16_len, true));
            }
            if i < hwp3_char_to_utf16_pos.len() {
                hwp3_char_to_utf16_pos[i] = utf16_len;
            }
            i += 1;
            char_offsets.push(utf16_len);
            utf16_len += 1;
            // [#4680] 고정폭 빈칸(31)을 **일반 공백**으로 눌러 쓰면 저장본에서 HWP5
            // 제어 문자 0x1F 가 사라지고 `control_mask` 비트 31 도 안 선다. 같은 문서의
            // 한/글 HWP5 변환본은 `U+2007` 을 쓴다(`hwp3-sample16` 대조: 한/글만
            // U+2007×3, 우리만 U+0020×2). IR 규약대로 가시 등가물 + 비트로 옮긴다.
            //
            // 묶음 빈칸(30)은 어느 쪽으로도 증거가 없어 종전 그대로 둔다.
            if ch == 31 {
                **control_mask |= 1u32 << 0x001F;
            }
            text_string.push(if ch == 30 { '\u{00A0}' } else { '\u{2007}' });
        }
        24 => {
            // [#2765] HWP3 spec §10.18 표 59: 하이픈(24) = 6 bytes 구조
            //   offset 0: hchar(=24) [outer read] / offset 2: hunit 너비 / offset 4: hchar(=24)
            // 실제 하이픈 글리프이므로 '-' 를 방출한다 (6 bytes = 3 hchar 소비).
            let mut buf = [0u8; 4];
            if let Err(_) = body_cursor.read_exact(&mut buf) {
                return Ok((i, utf16_len, true));
            }
            for k in 0..2usize {
                if i + k < hwp3_char_to_utf16_pos.len() {
                    hwp3_char_to_utf16_pos[i + k] = utf16_len;
                }
            }
            i += 2;
            char_offsets.push(utf16_len);
            utf16_len += 1;
            // [#4680] 하이픈 글리프 '-'(U+002D) 를 방출하면 저장본이 HWP5 제어 문자
            // 0x18 을 잃고 `control_mask` 비트 24 도 안 선다 — 264쪽 문서에서 한/글은
            // 96문단에 그 비트를 세운다. IR 은 하이픈 제어를 U+00AD + 비트 24 로 쓴다.
            **control_mask |= 1u32 << 0x0018;
            text_string.push('\u{00AD}');
        }
        25 => {
            // [#2765] HWP3 spec §10.19 표 60: 제목/표/그림차례 표시(25) = 6 bytes 구조
            //   offset 0: hchar(=25) [outer read]
            //   offset 2: hunit 종류 (0=제목차례, 1=표차례, 2=그림차례)
            //   offset 4: hchar(=25)
            // 차례(TOC) 항목 표식 — 비가시 마크이므로 글리프를 방출하지 않는다.
            // (종전: 하이픈(24)과 동일 arm 에서 '-' 를 잘못 방출 → 본문 텍스트 오염.
            //  한컴 HWP5 변환본 정답지에도 이 표식은 가시 글리프가 없다.)
            // 바이트/hchar 소비량(6 bytes = 3 hchar)은 하이픈과 동일하게 유지하되,
            // text_string/char_offsets/utf16_len 은 건드리지 않아
            // char_offsets.len() == text.chars().count() 불변식을 보존한다.
            // [#4680] 다만 **버리면 안 된다**. 한/글 변환본은 이 표식을 코드 0x0008
            // 8유닛 인라인 컨트롤로 싣고 `control_mask` 비트 8 을 세운다(264쪽 문서
            // 실측: 비트 8 이 125문단, `PARA_TEXT` 안 0x0008 148건 전부 `Mtit`).
            // 통째로 빠뜨리면 이 표식 **하나만** 있던 문단은 `PARA_TEXT` 레코드째
            // 사라져, `PARA_HEADER` 가 글자 수를 선언해 놓고 본문이 없는 자기모순
            // 레코드가 된다. 글자 축을 안 쓰는 부수 채널이라 `title_marks` 로 보낸다.
            let mut buf = [0u8; 4];
            if let Err(_) = body_cursor.read_exact(&mut buf) {
                return Ok((i, utf16_len, true));
            }
            title_marks.push(crate::model::paragraph::TitleMark {
                char_idx: text_string.chars().count(),
                ignore: true,
            });
            // 이 표식은 저장본 `PARA_TEXT` 에서 **8 코드유닛**을 차지한다
            // (직렬화기 `push_extended_ctrl` 이 코드+id+예약+코드를 쓰고 `prev_end += 8`).
            // 글자 축은 안 쓰므로 `text_string`·`char_offsets` 는 그대로 두되 — 종전
            // 주석이 지킨 `char_offsets.len() == text.chars().count()` 불변식은 **길이**에
            // 관한 것이라 그대로다 — 뒤따르는 글자의 **오프셋 값**이 저장본과 어긋나지
            // 않도록 길이만 앞세운다. 이걸 빼면 저장 왕복에서 미주 표시와 글자모양 끝
            // 경계가 밀린다(#3495 문단 90: 0→5 · #3532 문단 340: 53→43).
            utf16_len += 8;
            for k in 0..2usize {
                if i + k < hwp3_char_to_utf16_pos.len() {
                    hwp3_char_to_utf16_pos[i + k] = utf16_len;
                }
            }
            i += 2;
        }
        9 => {
            // [#929] HWP3 spec §10.5 표 39: 탭 = 8 bytes 구조
            //   offset 0: hchar(=9)  [outer read 완료]
            //   offset 2: hunit       탭 폭
            //   offset 4: word        점끌기 여부
            //   offset 6: hchar(=9)  닫기
            // char_count 단위는 hchar(2B); 8 bytes = 4 hchar 차지 → i += 3 추가.
            let mut buf = [0u8; 6];
            if let Err(_) = body_cursor.read_exact(&mut buf) {
                return Ok((i, utf16_len, true));
            }
            for k in 0..3usize {
                if i + k < hwp3_char_to_utf16_pos.len() {
                    hwp3_char_to_utf16_pos[i + k] = utf16_len;
                }
            }
            // [#7170] 탭 폭과 점끌기 여부를 HWP5 인라인 탭 확장으로 옮긴다. 종전에는
            // 둘 다 읽고 버려서, HWP3 에서 온 문단이 저장본에서 탭 폭 0 · 채움 없음이
            // 됐다 — 차례의 점선이 통째로 사라진다.
            //
            // 한글은 문단 `TabDef` 가 아니라 이 인라인 값으로 점선을 그린다. 같은 문서의
            // 한글 HWP5 변환본은 `TAB_DEF` 가 우리와 동일한데 인라인만 다르고, 채움만
            // 싣고 폭을 0 으로 두면 한글 출력이 한 글자도 바뀌지 않는다.
            //
            // 정본의 확장은 `[폭_lo, 폭_hi, 0x0003, 0, 0, 0, 0x0009]` 형상이다. 폭은
            // 112/112 가 4의 배수여서 hunit x 4 = HWPUNIT 환산과 부합한다. `ext[2]` 의
            // 저바이트가 채움 종류(3 = 점선), 고바이트가 탭 종류인데 정본이 고바이트
            // 0(미지정)을 쓰므로 그대로 둔다 — 종류는 `TabDef` 가 정한다.
            let tab_width_hunit = (&buf[0..2]).read_u16::<LittleEndian>().unwrap_or(0);
            let tab_dot_fill = (&buf[2..4]).read_u16::<LittleEndian>().unwrap_or(0);
            let tab_width_hwpunit = (tab_width_hunit as u32).saturating_mul(4);
            // [#7170] 폭·채움이 둘 다 비면 저장값이 없는 탭이다 — 자리표로 실어 순번을
            // 지키고, 소비자가 `TabDef` 기준으로 다시 계산한다.
            tab_extended.push(if tab_width_hwpunit == 0 && tab_dot_fill == 0 {
                crate::model::paragraph::TAB_EXT_PLACEHOLDER
            } else {
                [
                    (tab_width_hwpunit & 0xFFFF) as u16,
                    (tab_width_hwpunit >> 16) as u16,
                    if tab_dot_fill != 0 { 3 } else { 0 },
                    0,
                    0,
                    0,
                    0x0009,
                ]
            });
            i += 3;
            char_offsets.push(utf16_len);
            // [Task #1950] HWP5 시멘틱: 탭은 PARA_TEXT 에서 8 code-unit
            // (0x0009 + 확장 7)을 차지한다. char_offsets/char_count/char_shape
            // start_pos(hwp3_char_to_utf16_pos)를 8-unit 으로 통일해야 HWP5
            // 직렬화(탭 8-unit 확장) 후 char_shape 정렬이 어긋나지 않는다
            // (HWP3-origin 변환본 탭 run 3+1 분할·376px 이탈 방지, 2955331).
            utf16_len += 8;
            text_string.push('\t');
        }
        23 => {
            let mut buf = [0u8; 8];
            if let Err(_) = body_cursor.read_exact(&mut buf) {
                return Ok((i, utf16_len, true));
            }
            for k in 0..4usize {
                if i + k < hwp3_char_to_utf16_pos.len() {
                    hwp3_char_to_utf16_pos[i + k] = utf16_len;
                }
            }
            i += 4;
            char_offsets.push(utf16_len);
            utf16_len += 8;
            text_string.push('\u{FFFC}');
            let mut overlap = crate::model::control::CharOverlap::default();
            // 스펙 §10.17 표 58: buf[0..6] = 겹칠 글자 hchar array[3]
            // (최대 3자, 남는 부분 0 패딩), buf[6..8] = 닫는 코드(늘 23).
            // 0 이 아닌 hchar 만 johab 디코딩해 IR 에 보존한다.
            for k in 0..3usize {
                let v = (&buf[k * 2..k * 2 + 2])
                    .read_u16::<LittleEndian>()
                    .unwrap_or(0);
                if v != 0 {
                    overlap
                        .chars
                        .push(crate::parser::hwp3::johab::decode_johab(v));
                }
            }
            controls.push(crate::model::control::Control::CharOverlap(overlap));
            ctrl_data_records.push(None);
        }
        22 => {
            let mut buf = [0u8; 22];
            if let Err(_) = body_cursor.read_exact(&mut buf) {
                return Ok((i, utf16_len, true));
            }
            for k in 0..11usize {
                if i + k < hwp3_char_to_utf16_pos.len() {
                    hwp3_char_to_utf16_pos[i + k] = utf16_len;
                }
            }
            i += 11;
            char_offsets.push(utf16_len);
            utf16_len += 8;
            text_string.push('\u{FFFC}');
            // 스펙 §10.16 표 57: 필드 이름은 파일 오프셋 2..22 (= 추가로 읽은
            // buf 의 [0..20]). 종전 buf[2..22] 는 이름 앞 2바이트를 유실하고
            // 닫는 코드(0x0016)를 이름에 혼입시켰다.
            let name_buf = &buf[0..20];
            let name = crate::parser::hwp3::encoding::decode_hwp3_string(name_buf)
                .trim_end_matches('\0')
                .to_string();
            let mut field = crate::model::control::Field::default();
            field.field_type = crate::model::control::FieldType::MailMerge;
            field.command = name;
            controls.push(crate::model::control::Control::Field(field));
            ctrl_data_records.push(None);
        }
        26 => {
            let mut buf = [0u8; 244];
            if let Err(_) = body_cursor.read_exact(&mut buf) {
                return Ok((i, utf16_len, true));
            }
            for k in 0..122usize {
                if i + k < hwp3_char_to_utf16_pos.len() {
                    hwp3_char_to_utf16_pos[i + k] = utf16_len;
                }
            }
            i += 122;
            char_offsets.push(utf16_len);
            utf16_len += 8;
            text_string.push('\u{FFFC}');

            // [#8304] 찾아보기 표시(스펙 §10.20 표 61): 키워드 두 개는 `hchar array[60]`
            // (파일 오프셋 2..122, 122..242 = buf[0..120], buf[120..240]). 공통 IR 의
            // 찾아보기 표시로 옮긴다 — HWP5 `idxm`·HWPX `indexmark` 와 같은 컨트롤이라 두
            // 저장 경로가 함께 보존한다. 쪽 번호(buf[240..242])는 조판이 다시 매긴다.
            controls.push(crate::model::control::Control::IndexMark(
                crate::model::control::IndexMark {
                    first_key: crate::parser::hwp3::encoding::decode_hchar_array(&buf[0..120]),
                    second_key: crate::parser::hwp3::encoding::decode_hchar_array(&buf[120..240]),
                },
            ));
            ctrl_data_records.push(None);
        }
        28 => {
            let mut buf = [0u8; 62];
            if let Err(_) = body_cursor.read_exact(&mut buf) {
                return Ok((i, utf16_len, true));
            }
            for k in 0..31usize {
                if i + k < hwp3_char_to_utf16_pos.len() {
                    hwp3_char_to_utf16_pos[i + k] = utf16_len;
                }
            }
            i += 31;
            // [#4957] 개요번호 마커는 본문에 **아무 자취도 남기지 않는다.**
            //
            // `fixup_hwp3_outline_fields` 가 이 마커를 소비해 번호 정보를 `ParaShape` 로
            // 옮긴 뒤 공통 IR 에서 컨트롤을 걷어낸다(#3492). 그런데 자리표시 글자는 `text`
            // 에 남아 있었고, 짝 컨트롤이 없으니 직렬화기가 그걸 리터럴로 기록했다 —
            // 저장본을 한글로 열면 원본에 없던 개체 문자가 생긴다.
            //
            // 8유닛으로 넓히는 것도 답이 아니다. 컨트롤이 걷힌 뒤 "컨트롤 없는 8유닛 갭"이
            // 남아 미주 오프셋·char_count 규약이 깨진다(실측 확인). 컨트롤도 글자도 남지
            // 않는 것이 #3492 계약의 완성형이다.

            let kind = (&buf[0..2]).read_u16::<LittleEndian>().unwrap_or(0);
            let shape = buf[2];
            let level = buf[3];

            let mut field = crate::model::control::Field::default();
            field.field_type = crate::model::control::FieldType::Unknown;
            // 표 62의 사용자 정의 번호 모양과 앞뒤 장식은 뒤의 공통 번호 정의를
            // 만들 때까지 보존한다. 마커 자체는 기존과 같이 공통 IR에서 제거한다.
            let custom = buf[18..60]
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>();
            field.command = format!(
                "Outline:kind={}:shape={}:level={}:custom={}",
                kind, shape, level, custom
            );

            controls.push(crate::model::control::Control::Field(field));
            ctrl_data_records.push(None);
        }
        1 => {
            // [Task #741 Stage 8] HWP3 ch=1 = TOC entry inline page number reference.
            // Format: ch=1 marker (2 bytes) + 0x0009 marker (2 bytes) + digit1 ASCII (2 bytes) + digit2 ASCII or 0x000D (2 bytes).
            // 한컴 viewer 가 차례 (TOC) entry 의 page 번호를 inline 으로 저장하는 영역.
            // header_val1 second u16 = digit1 ASCII, ch2 = digit2 ASCII OR 0x000D (1-digit terminator).
            let header_val1 = match body_cursor.read_u32::<LittleEndian>() {
                Ok(v) => v,
                Err(_) => return Ok((i, utf16_len, true)),
            };
            let ch2 = match body_cursor.read_u16::<LittleEndian>() {
                Ok(v) => v,
                Err(_) => return Ok((i, utf16_len, true)),
            };
            // hchar slot count: 1 (initial read) + 3 (8 byte total per spec).
            for k in 0..3usize {
                if i + k < hwp3_char_to_utf16_pos.len() {
                    hwp3_char_to_utf16_pos[i + k] = utf16_len;
                }
            }
            i += 3;

            // Decode page number digits.
            let digit1_u16 = ((header_val1 >> 16) & 0xFFFF) as u16;
            let mut page_str = String::new();
            if (0x0030..=0x0039).contains(&digit1_u16) {
                page_str.push(char::from_u32(digit1_u16 as u32).unwrap_or('?'));
            }
            if (0x0030..=0x0039).contains(&ch2) {
                page_str.push(char::from_u32(ch2 as u32).unwrap_or('?'));
            }

            if !page_str.is_empty() {
                for c in page_str.chars() {
                    char_offsets.push(utf16_len);
                    utf16_len += c.len_utf16() as u32;
                    text_string.push(c);
                }
            } else {
                // unrecognized — fall back to placeholder
                char_offsets.push(utf16_len);
                utf16_len += 8;
                text_string.push('\u{FFFC}');
                controls.push(crate::model::control::Control::Unknown(
                    crate::model::control::UnknownControl {
                        ctrl_id: ch as u32,
                        ..Default::default()
                    },
                ));
                ctrl_data_records.push(None);
            }
        }
        _ => unreachable!("caller 가 보장하는 컨트롤 코드 범위 밖: {ch}"),
    }
    Ok((i, utf16_len, false))
}

// Keep the depth check in a small frame before entering the large parser body.
#[inline(never)]
pub(crate) fn parse_paragraph_list(
    body_cursor: &mut Cursor<&[u8]>,
    doc_char_shapes: &mut Vec<crate::model::style::CharShape>,
    doc_para_shapes: &mut Vec<crate::model::style::ParaShape>,
    doc_border_fills: &mut Vec<crate::model::style::BorderFill>,
    doc_tab_defs: &mut Vec<crate::model::style::TabDef>,
    pic_name_to_id: &mut std::collections::HashMap<String, u16>,
    body_left_hu: i32,
    column_width_hu: i32,
    body_height_hu: i32,
    use_decrypted_layout_contract: bool,
) -> Result<Vec<crate::model::paragraph::Paragraph>, Hwp3Error> {
    let _depth_guard = ParagraphDepthGuard::enter()?;
    parse_paragraph_list_inner(
        body_cursor,
        doc_char_shapes,
        doc_para_shapes,
        doc_border_fills,
        doc_tab_defs,
        pic_name_to_id,
        body_left_hu,
        column_width_hu,
        body_height_hu,
        use_decrypted_layout_contract,
    )
}

#[inline(never)]
fn parse_paragraph_list_inner(
    body_cursor: &mut Cursor<&[u8]>,
    doc_char_shapes: &mut Vec<crate::model::style::CharShape>,
    doc_para_shapes: &mut Vec<crate::model::style::ParaShape>,
    doc_border_fills: &mut Vec<crate::model::style::BorderFill>,
    doc_tab_defs: &mut Vec<crate::model::style::TabDef>,
    pic_name_to_id: &mut std::collections::HashMap<String, u16>,
    body_left_hu: i32,
    column_width_hu: i32,
    body_height_hu: i32,
    use_decrypted_layout_contract: bool,
) -> Result<Vec<crate::model::paragraph::Paragraph>, Hwp3Error> {
    use crate::model::paragraph::{CharShapeRef, LineSeg, Paragraph};
    use byteorder::{LittleEndian, ReadBytesExt};

    let mut paragraphs = Vec::new();
    let mut current_para_shape_id = 0u16;
    let mut prev_para_had_flags_break: bool = false;
    let mut prev_last_pgy: u16 = 0;
    // Square wrap 그림 어울림 구역: (column_start, segment_width, pgy_start, pgy_end)
    // 떠다니는 Square wrap 그림 문단을 만나면 갱신, pgy가 pgy_end를 넘으면 초기화.
    let mut active_wrap_zone: Option<(i32, i32, u16, u16)> = None;
    // [Task #604 Stage A+D] Square wrap 그림 영역 끝 vpos (HU, section 누적 절대값).
    // wrap zone 안 LineSeg 의 vpos 가 본 값을 넘으면 cs/sw=0/full 전환.
    // 0 = wrap zone 비활성. 새 그림 만나면 (anchor 시작 vpos + total_height) 로 갱신.
    let mut wrap_zone_end_vpos: i32 = 0;
    // [Task #604 Stage D-2] active wrap zone cs/sw — 후속 paragraph 가 wrap zone 안일 때
    // 본 cs/sw 로 cs/sw=0 LineSeg 을 정합 채움 (HWP3 의 pgy-based 검출 실패 보완).
    let mut active_wrap_cs_sw: Option<(i32, i32)> = None;
    // section 단위 누적 vpos (HWP5 IR 표준: page 상단 기준 절대값).
    // 새 paragraph 시작 시 이 값을 첫 LineSeg vpos 로 사용.
    let mut acc_section_vpos: i32 = 0;
    // body_left/right_hu 는 column_width_hu 로 사용
    let _section_acc_marker = 0;

    loop {
        let para_start_pos = body_cursor.position();
        let para_info = Hwp3ParaInfo::read(&mut *body_cursor)?;
        if para_info.char_count == 0 {
            break; // 빈 문단, 리스트 끝
        }

        if para_info.follow_prev_para_shape == 0 {
            if let Some(ref hwp3_ps) = para_info.para_shape {
                let mut ps = convert_para_shape_with_layout_contract(
                    hwp3_ps,
                    doc_tab_defs,
                    use_decrypted_layout_contract,
                );
                if let Some(bf) = hwp3_para_shape_border_fill(hwp3_ps) {
                    // 1-based (렌더러 규칙). 테두리를 먼저 정리해야 문단모양 정리가
                    // 의미를 갖는다 — 문단마다 새 id 가 붙으면 같은 문단모양도 전부
                    // 달라 보인다.
                    ps.border_fill_id = intern_border_fill(doc_border_fills, bf) + 1;
                }
                current_para_shape_id = intern_para_shape(doc_para_shapes, ps);
            }
        }
        let para_shape_id = current_para_shape_id;

        let rep_char_shape_id = intern_char_shape(
            doc_char_shapes,
            convert_char_shape(&para_info.rep_char_shape),
        );

        let mut line_infos = Vec::with_capacity(para_info.line_count as usize);
        for _ in 0..para_info.line_count {
            line_infos.push(Hwp3LineInfo::read(&mut *body_cursor)?);
        }

        let mut hwp3_inline_shapes = Vec::new();
        if para_info.include_char_shape != 0 {
            for i in 0..para_info.char_count {
                let flag = body_cursor
                    .read_u8()
                    .map_err(|e| Hwp3Error::IoError { source: e })?;
                if flag != 1 {
                    use crate::parser::hwp3::records::Hwp3CharShape;
                    let shape = Hwp3CharShape::read(&mut *body_cursor)?;
                    let shape_id = intern_char_shape(doc_char_shapes, convert_char_shape(&shape));
                    hwp3_inline_shapes.push((i as usize, shape_id));
                }
            }
        }

        let mut controls = Vec::new();

        let mut ctrl_data_records = Vec::new();
        // [#4680] 문자 루프가 채우고 문단 조립에서 IR 로 옮긴다.
        let mut para_control_mask: u32 = 0;
        let mut para_title_marks: Vec<crate::model::paragraph::TitleMark> = Vec::new();
        let mut para_tab_extended: Vec<[u16; 7]> = Vec::new();
        let mut text_string = String::new();
        let mut char_offsets = Vec::with_capacity(para_info.char_count as usize);
        let mut hwp3_char_to_utf16_pos = vec![0; para_info.char_count as usize];
        let mut utf16_len = 0;

        let mut i = 0;
        while i < para_info.char_count as usize {
            if i < hwp3_char_to_utf16_pos.len() {
                hwp3_char_to_utf16_pos[i] = utf16_len;
            }
            let ch_pos = body_cursor.position();
            let ch = body_cursor
                .read_u16::<LittleEndian>()
                .map_err(|e| Hwp3Error::IoError { source: e })?;

            i += 1;

            if ch > 0 && ch <= 31 && ch != 13 {
                match ch {
                    // [#2844] ch=7(날짜 형식)/ch=8(날짜 코드)는 각각 84/96바이트짜리
                    // 가변폭 구조체이며, 이 arm 이 처리하는 다른 코드들처럼 8바이트에
                    // 맞춰떨어지지 않는다. `_` 캐치올(parse_object_control_char)에 남아
                    // 있는 Task #877의 76/88바이트 스킵 로직으로 라우팅해야 한다.
                    1 | 9 | 22 | 23 | 24 | 25 | 26 | 28 | 30 | 31 => {
                        let (next_i, next_utf16_len, break_char_loop) = parse_simple_control_char(
                            body_cursor,
                            ch,
                            i,
                            utf16_len,
                            &mut Hwp3CharScan {
                                text_string: &mut text_string,
                                char_offsets: &mut char_offsets,
                                hwp3_char_to_utf16_pos: &mut hwp3_char_to_utf16_pos,
                                controls: &mut controls,
                                ctrl_data_records: &mut ctrl_data_records,
                                control_mask: &mut para_control_mask,
                                title_marks: &mut para_title_marks,
                                tab_extended: &mut para_tab_extended,
                                use_decrypted_layout_contract,
                            },
                        )?;
                        i = next_i;
                        utf16_len = next_utf16_len;
                        if break_char_loop {
                            break;
                        }
                    }
                    18..=21 => {
                        let (next_i, next_utf16_len, break_char_loop) = parse_field_control_char(
                            body_cursor,
                            ch,
                            i,
                            utf16_len,
                            &mut Hwp3CharScan {
                                text_string: &mut text_string,
                                char_offsets: &mut char_offsets,
                                hwp3_char_to_utf16_pos: &mut hwp3_char_to_utf16_pos,
                                controls: &mut controls,
                                ctrl_data_records: &mut ctrl_data_records,
                                control_mask: &mut para_control_mask,
                                title_marks: &mut para_title_marks,
                                tab_extended: &mut para_tab_extended,
                                use_decrypted_layout_contract,
                            },
                        )?;
                        i = next_i;
                        utf16_len = next_utf16_len;
                        if break_char_loop {
                            break;
                        }
                    }
                    _ => {
                        let (next_i, next_utf16_len, break_char_loop) = parse_object_control_char(
                            body_cursor,
                            doc_char_shapes,
                            doc_para_shapes,
                            doc_border_fills,
                            doc_tab_defs,
                            pic_name_to_id,
                            body_left_hu,
                            column_width_hu,
                            body_height_hu,
                            ch,
                            &para_info,
                            i,
                            utf16_len,
                            &mut Hwp3CharScan {
                                text_string: &mut text_string,
                                char_offsets: &mut char_offsets,
                                hwp3_char_to_utf16_pos: &mut hwp3_char_to_utf16_pos,
                                controls: &mut controls,
                                ctrl_data_records: &mut ctrl_data_records,
                                control_mask: &mut para_control_mask,
                                title_marks: &mut para_title_marks,
                                tab_extended: &mut para_tab_extended,
                                use_decrypted_layout_contract,
                            },
                        )?;
                        i = next_i;
                        utf16_len = next_utf16_len;
                        if break_char_loop {
                            break;
                        }
                    }
                }
            } else if ch != 0 && ch != 13 {
                if let Some((leading, araea, trailing)) =
                    crate::parser::hwp3::johab::decode_johab_araea_jamo(ch)
                {
                    // HWP3의 한 hchar가 HWPX에서는 옛한글 자모 2~3개가 된다.
                    // char_offsets는 출력 문자마다 하나여야 하고, source hchar 위치는
                    // 이미 loop 시작에서 hwp3_char_to_utf16_pos에 기록했으므로 둘을
                    // 각각 갱신해 글자 모양·줄 시작 오프셋도 뒤따르게 한다.
                    for decoded in [leading, Some(araea), trailing].into_iter().flatten() {
                        char_offsets.push(utf16_len);
                        utf16_len += decoded.len_utf16() as u32;
                        text_string.push(decoded);
                    }
                    continue;
                }
                let s = crate::parser::hwp3::johab::decode_johab(ch);
                // ch 0x0080..0x7FFF 범위: decode_johab가 매핑 못 하면 '?'를 반환한다.
                // ASCII '?'(=0x003F)와 달리, 이 범위의 미지원 코드는 한글/한자/필드
                // 코드일 가능성이 높으므로 '?' 그대로 출력하지 않고 건너뛴다.
                if s == '?' && ch >= 0x0080 {
                    continue;
                }
                char_offsets.push(utf16_len);
                utf16_len += s.len_utf16() as u32;
                text_string.push(s);
            }
        }

        // 원문 제목의 공백·문자/제어 슬롯·글자모양 축을 함께 보존한다.
        // 컨트롤 조합만으로 원문에 없는 장식을 합성하지 않는다.
        let mut para = Paragraph::default();
        // [#3494, #3510] 공통 IR 의 char_count 는 **문단 종결자를 포함**한다
        // (model/paragraph.rs:1042 `+1 for paragraph end marker`, HWP5 PARA_HEADER.nChars 와 동일).
        // utf16_len 은 본문+컨트롤 코드 유닛 합이라 종결자가 빠져 있었다.
        para.char_count = utf16_len + 1;
        para.para_shape_id = para_shape_id;
        para.char_offsets = char_offsets;
        para.text = text_string;
        para.controls = controls;
        para.ctrl_data_records = ctrl_data_records;
        // [#4680] HWP3 문단 레코드의 `style_index` 는 지금까지 읽고 버려졌다. 그래서
        // `DocInfo` 에 스타일을 다 써놓고 **모든 문단이 0번을 가리켰다**(07615 실측
        // 3,699/3,699). 한/글은 같은 문서에서 10종을 쓴다. 스타일 풀은 HWP3 등장
        // 순서대로 쌓이므로 인덱스가 그대로 대응한다.
        para.style_id = para_info.style_index;
        para.control_mask = para_control_mask;
        para.title_marks = para_title_marks;
        // [#7170] 폭과 채움이 **둘 다 비면** 그 확장은 직렬화기의 "데이터 없음"
        // 마커(`[0,…,0,0x0009]`)와 글자 그대로 같아진다. 종전에는 재파스에서 그 항목이
        // 사라져 뒤 탭의 확장이 순번으로 밀렸고, 그래서 그런 탭이 하나라도 있는 문단은
        // 통째로 싣지 않았다 — 같은 문단의 **멀쩡한 탭까지** 폭·채움을 잃었다.
        // 이제 두 파서가 마커를 자리표로 실어 순번을 지키므로(`tab_ext_is_placeholder`)
        // 문단을 버리지 않고 그대로 싣는다.
        para.tab_extended = para_tab_extended;
        para.has_para_text =
            !para.text.is_empty() || !para.controls.is_empty() || !para.title_marks.is_empty();
        strip_hwp3_single_tac_visual_marker(&mut para);

        let mut char_shapes = Vec::new();
        char_shapes.push(CharShapeRef {
            start_pos: 0,
            char_shape_id: rep_char_shape_id as u32,
        });

        for (idx, shape_id) in hwp3_inline_shapes {
            if idx < hwp3_char_to_utf16_pos.len() {
                let utf16_pos = hwp3_char_to_utf16_pos[idx];
                char_shapes.push(CharShapeRef {
                    start_pos: utf16_pos,
                    char_shape_id: shape_id as u32,
                });
            }
        }

        // [Task #1008 격차 D] 같은 start_pos 에 여러 CharShape 가 push 된 경우
        // (rep CharShape + inline shape change at pos=0) 마지막 (inline) 만 유지.
        // HWP3 raw 구조상 rep + inline pos=0 둘 다 발생 가능 — sample16 pi=4 에서
        // rep id=57 base_size=1000 (10pt) + inline id=58 base_size=1400 (14pt)
        // 중복 시, renderer 가 첫 번째 (10pt) 를 leading 8 chars 에 적용하여
        // cumulative char-by-char drift 발생. inline override 가 의미적으로 정확.
        let mut deduped: Vec<CharShapeRef> = Vec::with_capacity(char_shapes.len());
        for cs in char_shapes {
            if let Some(last) = deduped.last_mut() {
                if last.start_pos == cs.start_pos {
                    *last = cs;
                    continue;
                }
            }
            deduped.push(cs);
        }
        para.char_shapes = deduped;

        let mut base_size = 1000;
        let mut line_spacing_ratio = 160;
        let mut fixed_line_spacing = None;

        // 대표 모양은 문단 끝의 기본 글꼴일 수 있다. 실제 첫 글자·개체
        // 마커의 모양이 있으면 그 호스트 글꼴에서 줄 여유를 계산한다.
        if let Some(char_shape) = para
            .char_shapes
            .first()
            .and_then(|shape| doc_char_shapes.get(shape.char_shape_id as usize))
            .or_else(|| doc_char_shapes.get(rep_char_shape_id as usize))
        {
            base_size = char_shape.base_size;
        }
        if let Some(para_shape) = doc_para_shapes.get(para_shape_id as usize) {
            if para_shape.line_spacing_type == crate::model::style::LineSpacingType::Percent {
                line_spacing_ratio = para_shape.line_spacing as i32;
            } else {
                fixed_line_spacing = Some(para_shape.line_spacing);
            }
        }
        let para_shape = doc_para_shapes.get(para_shape_id as usize);
        let para_line_box = hwp3_para_line_box(para_shape, column_width_hu);
        let para_flow_spacing = hwp3_para_flow_spacing(para_shape);

        let fallback_text_height = base_size as i32;
        // [Task #604 Stage D-2] HWP5 IR 정합: percent 줄간격도 lh=th, ls=th*(ratio-100)/100
        // 분리 인코딩. 시각 줄 높이 (item h) 는 lh 값 → HWP5 변환본과 동등 (lh=900/ls=540
        // 가 lh=1440/ls=0 보다 60% 작은 시각 높이 → 페이지 회귀 해소).
        let (mut fallback_line_height, fallback_line_spacing) =
            if let Some(fixed) = fixed_line_spacing {
                paragraph::fixed_line_metrics(fallback_text_height, fixed)
            } else {
                // percent: lh=th, ls=th*(ratio-100)/100
                (
                    fallback_text_height,
                    hwp3_percent_line_spacing(fallback_text_height, line_spacing_ratio),
                )
            };
        fallback_line_height = fallback_line_height.max(100); // 0 방지
        let fallback_baseline_distance = (fallback_text_height as f32 * 0.85) as i32;

        // Square wrap 그림 어울림 구역 계산 (per-line, pgy 기반)
        // controls가 완성된 이후, line_segs 생성 전에 수행한다.
        let first_pgy_here = line_infos.first().map(|l| l.pgy).unwrap_or(0);
        let last_pgy_here = line_infos.last().map(|l| l.pgy).unwrap_or(first_pgy_here);

        // 이 문단에 Square wrap 그림이 있으면 구역 좌표(pgy_start, pgy_end) 계산.
        // horizontal_offset은 용지(paper) 기준 절대 좌표(HU).
        // column-relative로 변환하여 그림이 왼쪽이면 텍스트가 오른쪽에, 오른쪽이면 왼쪽에 흐르게 함.
        let pic_wrap_zone: Option<(i32, i32, u16, u16)> = para.controls.iter().find_map(|c| {
            if let crate::model::control::Control::Picture(pic) = c {
                if !pic.common.treat_as_char
                    && matches!(pic.common.text_wrap, crate::model::shape::TextWrap::Square)
                    && pic.common.horizontal_offset > 0
                {
                    use crate::model::shape::HorzRelTo;
                    let h_off = pic.common.horizontal_offset as i32;
                    let pic_w = hwp3_square_wrap_occupied_width(
                        pic.common.width as i32,
                        pic.common.margin.left as i32,
                        pic.common.margin.right as i32,
                        use_decrypted_layout_contract,
                    );

                    // 용지 기준 오프셋을 컬럼 기준으로 변환
                    let pic_left_col = match pic.common.horz_rel_to {
                        HorzRelTo::Paper => h_off - body_left_hu,
                        _ => h_off, // Para/Page: 이미 컬럼 기준으로 간주
                    };
                    let (cs, sw) = hwp3_square_wrap_line_box(
                        pic_left_col,
                        pic_w,
                        para_line_box,
                        column_width_hu,
                        use_decrypted_layout_contract,
                    )?;

                    let v_off_hunit = (pic.common.vertical_offset / 4) as u16;
                    let h_hunit = (pic.common.height / 4) as u16;
                    // Para-relative: v_off는 문단 기준 상대 좌표 → first_pgy_here에 더함
                    // Paper/Page-relative: v_off는 용지 기준 절대 좌표 → pgy와 직접 비교
                    let pgy_start = match pic.common.vert_rel_to {
                        crate::model::shape::VertRelTo::Para => {
                            first_pgy_here.saturating_add(v_off_hunit)
                        }
                        _ => v_off_hunit,
                    };
                    let pgy_end = pgy_start.saturating_add(h_hunit);
                    Some((cs, sw, pgy_start, pgy_end))
                } else {
                    None
                }
            } else {
                None
            }
        });

        // 페이지 경계 여부 (pgy 감소 = 새 페이지)
        // [Task #604 Stage D-2] 명시적 페이지 break (이전 para flags&0x02) 도 포함.
        // first_pgy_here=0 케이스 (새 페이지 시작 정확히 pgy=0) 도 정합 검출.
        let is_page_break =
            prev_para_had_flags_break || (prev_last_pgy > 0 && first_pgy_here < prev_last_pgy);

        // 현재 문단에 적용할 어울림 구역:
        // 자신이 그림 호스트면 pic_wrap_zone, 아니면 이전 문단에서 이어진 active_wrap_zone.
        let current_zone: Option<(i32, i32, u16, u16)> = pic_wrap_zone.or(if is_page_break {
            None
        } else {
            active_wrap_zone
        });

        // active_wrap_zone 갱신
        if let Some(new_zone) = pic_wrap_zone {
            active_wrap_zone = Some(new_zone);
        } else if let Some((_, _, _, pgy_end)) = active_wrap_zone {
            if is_page_break || last_pgy_here >= pgy_end {
                active_wrap_zone = None;
            }
        }

        let mut line_segs = Vec::with_capacity(line_infos.len().max(1));
        if line_infos.is_empty() {
            // line_infos 없음: first_pgy_here로 구역 판정
            let cs_sw = current_zone.and_then(|(cs, sw, pgy_start, pgy_end)| {
                if first_pgy_here >= pgy_start && first_pgy_here < pgy_end {
                    Some((cs, sw))
                } else {
                    None
                }
            });
            let (column_start, segment_width) = cs_sw.unwrap_or(para_line_box);
            line_segs.push(LineSeg {
                text_start: 0,
                line_height: fallback_line_height,
                text_height: fallback_text_height,
                baseline_distance: fallback_baseline_distance,
                line_spacing: fallback_line_spacing,
                column_start,
                segment_width,
                tag: LineSeg::TAG_SINGLE_SEGMENT_LINE,
                ..Default::default()
            });
        } else {
            let inline_equation_positions = paragraph::inline_equation_positions(&para);
            for (line_index, linfo) in line_infos.iter().enumerate() {
                let char_idx = linfo.start_pos as usize;
                let text_start = if char_idx < hwp3_char_to_utf16_pos.len() {
                    hwp3_char_to_utf16_pos[char_idx]
                } else {
                    utf16_len
                };
                // 저장 줄의 공백 보정은 HWP3 hunit(1/1800인치)이다.
                // UTF-16 줄 시작과 함께 보존해 편집·재조판 시 stale 값과 구분한다.
                para.hwp3_saved_space_corrections
                    .push((text_start, linfo.space_correction));
                let text_end = line_infos
                    .get(line_index + 1)
                    .and_then(|line| hwp3_char_to_utf16_pos.get(line.start_pos as usize))
                    .copied()
                    .unwrap_or(u32::MAX);
                let has_inline_equation = inline_equation_positions
                    .iter()
                    .any(|position| (text_start..text_end).contains(position));

                let mut th = (linfo.line_height as i32) * 4;
                // [#4680 실험] HWP3 저장 줄높이는 **줄 상자**(글자+여유)다. 그걸 그대로
                // 글자 높이(th)로 쓰면 문단 줄간격(160%)이 그 위에 또 곱해져 줄이 부푼다.
                // 한컴 자신의 HWP3→HWPX 변환본은 `vertsize` 를 **문단 대표 글자 크기**로
                // 적는다(04442 실측 33/34 문단 일치). 인라인 개체가 없는 줄에 한해 맞춘다.
                let max_char_height = para
                    .char_shapes
                    .iter()
                    .filter_map(|cs| doc_char_shapes.get(cs.char_shape_id as usize))
                    .map(|cs| cs.base_size)
                    .max()
                    .unwrap_or(fallback_text_height);
                if th > fallback_text_height
                    && max_char_height <= fallback_text_height
                    && para.controls.is_empty()
                {
                    th = fallback_text_height;
                }

                let lh;
                let bl;
                let ls;

                if th == 0 {
                    lh = fallback_line_height;
                    th = fallback_text_height;
                    bl = fallback_baseline_distance;
                    ls = fallback_line_spacing;
                } else {
                    // [Task #604 Stage D-2] HWP5 IR 정합: lh=th, ls 분리 인코딩
                    bl = (th as f32 * 0.85) as i32;
                    if let Some(fixed) = fixed_line_spacing {
                        (lh, ls) = paragraph::fixed_line_metrics(th, fixed);
                    } else {
                        lh = th;
                        // [Task #741] TAC 그림 paragraph (treat_as_char=true) 의 line_spacing
                        // 정합화 — 한컴 HWP5 변환본 IR 정합 (paragraph 12 ls=600 HU = 2mm).
                        // 본 환경 HWP3 파서가 line_spacing_ratio (160%) × th (image height)
                        // 기반 계산 → ls=th×0.6 큰 값 → paragraph height 비정상 → 페이지 분할
                        // 위반. TAC 그림 paragraph 시 ls=600 (작은 고정값) 으로 강제.
                        // [Task #877 Stage 3 v2] sample16 표지 RFP 박스 (Rectangle drawing object,
                        // treat_as_char=true) 도 TAC 영역에 포함한다. 단, 작은 장식 사각형과
                        // 제목 텍스트가 같은 줄에 있을 때까지 고정 600 HU를 적용하면 본문의
                        // 정상 줄간격(예: 160% × 1600 HU = 960 HU)이 축소된다. 가시 본문과
                        // 장식이 섞인 줄에는 문단 비율을 쓰고, 개체만 있는 줄의 종료
                        // 간격은 아래에서 인접 저장 프레임으로 추가 확인한다.
                        let has_tac_picture = para.controls.iter().any(|c| match c {
                            crate::model::control::Control::Picture(p) => p.common.treat_as_char,
                            crate::model::control::Control::Shape(s) => {
                                use crate::model::shape::ShapeObject;
                                match s.as_ref() {
                                    ShapeObject::Picture(p) => p.common.treat_as_char,
                                    _ => false,
                                }
                            }
                            _ => false,
                        });
                        let has_tac_shape = para.controls.iter().any(|ctrl| {
                            matches!(
                                ctrl,
                                crate::model::control::Control::Shape(shape)
                                    if shape.common().treat_as_char
                            )
                        });
                        let has_marker_only_tac_shape =
                            hwp3_text_is_inline_object_marker_only(&para.text) && has_tac_shape;
                        let has_password_toc_page_number = use_decrypted_layout_contract
                            && hwp3_is_password_toc_page_number_host(&para);
                        // 글자보다 높지 않은 inline 도형은 보통 글줄 간격을
                        // 소비한다. marker-only라는 사실만으로 큰 개체의 고정
                        // 종료 간격을 적용하면 뒤 글줄의 저장 프레임을 밀어낸다.
                        ls = if has_password_toc_page_number {
                            HWP3_PASSWORD_TOC_LINE_SPACING_HU
                        } else if has_inline_equation {
                            // 수식 상자 높이와 호스트 글꼴의 줄 여유는 별개다.
                            // 같은 원본 줄에 속한 글자모양만 간격의 기준으로 쓴다.
                            let host_height = paragraph::host_font_height_in_range(
                                &para,
                                doc_char_shapes,
                                text_start..text_end,
                                fallback_text_height,
                            );
                            hwp3_percent_line_spacing(host_height, line_spacing_ratio)
                        } else if has_tac_picture
                            || (has_marker_only_tac_shape && th > max_char_height)
                        {
                            if use_decrypted_layout_contract {
                                HWP3_TAC_OBJECT_LINE_SPACING_HU
                            } else {
                                // 줄 여유는 개체 높이가 아니라 원본 호스트 글꼴에서 나온다.
                                // 공백+개체인 줄도 정상 저장본의 문단 간격을 보존한다.
                                fallback_line_spacing
                            }
                        } else if has_tac_shape {
                            // 줄 상자·기준선에는 도형 높이를 보존한다. 그 높이에
                            // 문단 비율을 곱하면 큰 도형 뒤의 간격까지 커져 다음
                            // 글줄을 밀어낸다. 해당 줄의 실제 글자 높이가 간격을 소유한다.
                            let text_end = line_infos
                                .get(line_index + 1)
                                .and_then(|next| {
                                    hwp3_char_to_utf16_pos.get(next.start_pos as usize)
                                })
                                .copied()
                                .unwrap_or(utf16_len);
                            let text_height =
                                hwp3_line_font_height(&para, doc_char_shapes, text_start, text_end)
                                    .unwrap_or(fallback_text_height);
                            hwp3_percent_line_spacing(text_height, line_spacing_ratio)
                        } else {
                            hwp3_percent_line_spacing(th, line_spacing_ratio)
                        };
                    }
                }

                // [Task #604 Stage D-2] HWP3 break_flag 의 페이지/단 경계 hint 는 IR
                // tag 에 누설하지 않음. HWP5 IR 정합: tag bit 0/1 은 paragraph/column 의
                // "first line of" semantic 만 표현. HWP3 의 break_flag 는 stale layout
                // hint (원래 HWP3 가 본 줄에서 페이지/단 break 했음) → 본 환경 typeset
                // 의 자체 pagination 과 충돌 → 본 hint 누설 시 강제 페이지 break 발생.
                // Stage A+D vpos 누적 정합화로 자연스러운 pagination 정합.
                let tag = LineSeg::TAG_SINGLE_SEGMENT_LINE;

                // 이 줄의 pgy로 어울림 구역 판정 (per-line)
                //
                // 앵커 문단(pic_wrap_zone.is_some()): 자신이 그림 호스트이므로 pgy 무관하게 적용.
                //
                // [Task #604 Stage 3] 후속 문단: pgy_end 만 검사 (pgy_start 가드 제거).
                // 본 정정 이전: `pgy >= pgy_start && pgy < pgy_end` 양방향 검사. 그러나
                // wrap text 문단의 첫 줄 pgy 가 anchor 의 pgy_start 미만 인 경우 발생
                // (예: hwp3-sample5.hwp pi=75 첫 3 줄). 결과 cs/sw=0 → 그림 좌측 (x=56.7)
                // 에 텍스트 그려짐 → 그림과 겹침 (Issue #604).
                //
                // 본질: 후속 wrap text 문단은 anchor 그림 우측에 정합 배치되어야 하며,
                // pgy_start 미만의 줄도 wrap zone 의 일부. pgy_end 만 가드해 그림 아래로
                // 흘러간 줄 (cs=0 인 정상 줄) 만 wrap zone 외 판정.
                let line_cs_sw = current_zone.and_then(|(cs, sw, _pgy_start, pgy_end)| {
                    if pic_wrap_zone.is_some() || linfo.pgy < pgy_end {
                        Some((cs, sw))
                    } else {
                        None
                    }
                });
                let (column_start, segment_width) = line_cs_sw.unwrap_or(para_line_box);

                // [Task #604 Stage A+D] HWP3 본질 유지: lh / ls 그대로 (Stage 5 B-2 revert).
                // HWP5 v2024 변환본 분석 결과 lh+ls 누적값이 본 환경 HWP3 의 lh 와 동등
                // (HWP5: lh=900+ls=540=1440 / HWP3: lh=1440+ls=0=1440). vpos 누적 정합화는
                // paragraphs.push 후 후처리에서 처리.
                line_segs.push(LineSeg {
                    text_start,
                    vertical_pos: 0,
                    line_height: lh,
                    text_height: th,
                    baseline_distance: bl,
                    line_spacing: ls,
                    column_start,
                    segment_width,
                    tag,
                });
            }
        }
        let char_count = para.text.chars().count();
        // line_infos가 있으면 한글97 저장 레이아웃을 신뢰하여 reflow 생략.
        // line_infos가 없을 때만 폴백으로 글자 수 기반 reflow를 수행한다.
        if line_infos.is_empty()
            && line_segs.len() == 1
            && !para.text.contains('\n')
            && char_count > 40
        {
            let base_seg = line_segs.remove(0);
            let mut reflowed_segs = Vec::new();
            let mut last_break_utf16 = 0;
            let mut current_utf16 = 0;

            let chunk_max = 38;
            let mut current_chunk_len = 0;
            let mut last_space_idx = None;
            let mut last_space_utf16 = None;

            for (i, ch) in para.text.chars().enumerate() {
                if ch == ' ' {
                    last_space_idx = Some(i);
                    last_space_utf16 = Some(current_utf16);
                }

                current_utf16 += ch.len_utf16() as u32;
                current_chunk_len += 1;

                if current_chunk_len > chunk_max {
                    let (break_idx, break_utf16) = if let Some(sp_idx) = last_space_idx {
                        (sp_idx + 1, last_space_utf16.unwrap() + 1)
                    } else {
                        (i, current_utf16 - ch.len_utf16() as u32)
                    };

                    let mut seg = base_seg.clone();
                    seg.text_start = last_break_utf16;
                    reflowed_segs.push(seg);

                    last_break_utf16 = break_utf16;
                    current_chunk_len = (i + 1).saturating_sub(break_idx);
                    last_space_idx = None;
                    last_space_utf16 = None;
                }
            }

            if last_break_utf16 < current_utf16 || reflowed_segs.is_empty() {
                let mut seg = base_seg.clone();
                seg.text_start = last_break_utf16;
                reflowed_segs.push(seg);
            }

            para.line_segs = reflowed_segs;
        } else {
            para.line_segs = line_segs;
        }
        // [#9426] HWP3 줄 정보에는 하이픈 표지가 없다. 한/글의 HWP3 가져오기는 하이픈(24)
        // 자리에서 나뉜 줄에 HWP5 LineSeg bit 19 를 세우고, 그 비트가 있어야 줄 끝 하이픈을
        // 그린다. 비트 없이 저장하면 한/글은 같은 줄 나눔에서 하이픈을 지운다.
        para.sync_auto_hyphenation_tags();

        // TAC 표의 줄 높이는 표 자체 높이지만 뒤 간격은 원래 글자 줄의
        // 간격이다. 표 높이에 배율을 곱하거나 일반 HWP3의 간격을 0으로
        // 지우지 않는다. 독립 정상 저장·Print의 host 뒤 띠와 대응한다.
        // TAC 표의 높이는 저장 상자 그대로 두고, 표 소유 줄의 백분율 후행 간격만
        // 대표 글꼴로 계산한다. 앞 빈 줄·텍스트 줄까지 표 간격을 부여하지 않도록
        // 측정·배치가 쓰는 컨트롤 소속 조회를 공유한다.
        // 암호 문서의 인쇄 계약과 고정 줄간격은 기존 값으로 보존한다.
        if hwp3_paragraph_has_treat_as_char_table(&para) {
            let table_lines: Vec<usize> = para
                .controls
                .iter()
                .enumerate()
                .filter_map(|(index, control)| match control {
                    crate::model::control::Control::Table(table) if table.common.treat_as_char => {
                        crate::renderer::layout::control_line_seg_index(&para, index)
                    }
                    _ => None,
                })
                .collect();
            for (index, seg) in para.line_segs.iter_mut().enumerate() {
                seg.line_height = seg.text_height;
                seg.line_spacing = if use_decrypted_layout_contract {
                    HWP3_TAC_OBJECT_LINE_SPACING_HU
                } else if fixed_line_spacing.is_some() {
                    seg.line_spacing
                } else if table_lines.contains(&index) {
                    fallback_line_spacing
                } else {
                    // 표 앞의 빈 줄도 원래 물리 상자와 간격을 소유한다.
                    // 같은 저장 프레임의 다음 줄이 있으면 pgy 차이를 소비하고,
                    // reset/마지막 줄은 이미 계산한 자체 글꼴 간격을 보존한다.
                    line_infos
                        .get(index)
                        .zip(line_infos.get(index + 1))
                        .and_then(|(line, next)| {
                            i32::from(next.pgy)
                                .checked_sub(i32::from(line.pgy) + i32::from(line.line_height))
                                .filter(|gap| *gap >= 0)
                                .map(|gap| gap * 4)
                        })
                        .unwrap_or(seg.line_spacing)
                };
            }
        }

        // 글자처럼 취급하는 수식의 기준선은 수식 자체가 소유한다. 상자의
        // 85%를 글꼴 기준선으로 추정하면 분수 전체와 뒤 문단이 아래로 밀린다.
        let equation_line_frames = para
            .controls
            .iter()
            .enumerate()
            .filter_map(|(index, control)| match control {
                crate::model::control::Control::Equation(eq) if eq.common.treat_as_char => {
                    crate::renderer::layout::control_line_seg_index(&para, index).map(|line| {
                        let baseline = (u64::from(eq.common.height)
                            * u64::from(eq.baseline.max(0) as u16)
                            / 100)
                            .min(i32::MAX as u64) as i32;
                        (line, baseline.max(fallback_baseline_distance))
                    })
                }
                _ => None,
            })
            .fold(
                std::collections::BTreeMap::<usize, i32>::new(),
                |mut lines, (index, baseline)| {
                    lines
                        .entry(index)
                        .and_modify(|existing| *existing = (*existing).max(baseline))
                        .or_insert(baseline);
                    lines
                },
            );
        for (index, baseline) in equation_line_frames {
            if let Some(seg) = para.line_segs.get_mut(index) {
                seg.baseline_distance = baseline;
                if fixed_line_spacing.is_none() {
                    seg.line_spacing = fallback_line_spacing;
                }
            }
        }

        if para.text.is_empty()
            && para.controls.len() == 1
            && !hwp3_paragraph_has_treat_as_char_table(&para)
            && hwp3_is_treat_as_char_visual_control(&para.controls[0])
        {
            for seg in para.line_segs.iter_mut() {
                // 개체 높이는 줄 상자가 소유하고, 뒤의 글줄 간격은 호스트의
                // 대표 글자 크기·문단 비율이 소유한다. 텍스트가 없다는 이유로
                // 이를 없애면 다음 문단이 개체의 후행 간격만큼 앞당겨진다.
                seg.line_spacing = if use_decrypted_layout_contract || fixed_line_spacing.is_some()
                {
                    0
                } else {
                    fallback_line_spacing
                };
            }
        }

        // HWP3 후처리: tac=false(부동) + 자리차지(TopAndBottom) 그림의
        // caption.width=0 보정 (layout_body_picture 캡션 렌더링에 그림 너비 사용).
        // paginator는 Control::Picture 처리 시 pic_h를 current_height에 추가하므로
        // line_height 보정은 이중 계산을 유발한다 — caption.width만 보정한다.
        for ctrl in para.controls.iter_mut() {
            if let crate::model::control::Control::Picture(pic) = ctrl {
                if !pic.common.treat_as_char
                    && pic.common.text_wrap == crate::model::shape::TextWrap::TopAndBottom
                {
                    if let Some(ref mut caption) = pic.caption {
                        if caption.width == 0 {
                            caption.width = pic.common.width;
                        }
                    }
                }
            }
        }

        // Fix 1: HWP3 그림 자리차지 LINE_SEG 제거
        // HWP3은 비-TAC TopAndBottom 그림 높이를 LINE_SEG(th=0, lh≈그림높이)로 인코딩한다.
        // HWP5/HWPX에는 이 패턴이 없고, 그림 높이는 typeset.rs pushdown_h로만 반영된다.
        // HWP3에서 이 자리차지 LINE_SEG를 유지하면 높이가 이중 계산되므로 제거한다.
        {
            let non_tac_pic_heights: Vec<i32> = para
                .controls
                .iter()
                .filter_map(|c| {
                    if let crate::model::control::Control::Picture(pic) = c {
                        if !pic.common.treat_as_char
                            && matches!(
                                pic.common.text_wrap,
                                crate::model::shape::TextWrap::TopAndBottom
                            )
                        {
                            return Some(pic.common.height as i32);
                        }
                    }
                    None
                })
                .collect();
            if !non_tac_pic_heights.is_empty() {
                para.line_segs.retain(|seg| {
                    !(seg.text_height == 0
                        && non_tac_pic_heights
                            .iter()
                            .any(|&h| (seg.line_height as i32 - h).abs() < 1000))
                });
            }
        }

        paragraph::apply_line_indentation(
            &mut para.line_segs,
            para_shape.map_or(0, |shape| shape.indent),
        );

        let last_pgy = line_infos.last().map(|l| l.pgy).unwrap_or(0);
        // pgy=0 줄(그림 호스트 등)은 기준 미갱신이 원칙이나, 이 문단이 새 페이지를
        // 시작했다면(is_page_break) 이전 페이지의 pgy 기준을 유지하면 안 된다 —
        // 유지 시 다음 문단의 정상 pgy(새 페이지 좌표)가 이전 페이지 기준보다 작아
        // 거짓 페이지 경계가 재승격된다 (#2151: hwp3-sample14 pi16 그림 pgy=0 →
        // pi17 pgy=3521 < 15441 오판, 그림만 있는 유령 페이지 생성).
        if last_pgy > 0 || is_page_break {
            prev_last_pgy = last_pgy;
        }
        let is_top_level_body = body_height_hu > 0 && column_width_hu >= 30000;
        if is_top_level_body
            && !use_decrypted_layout_contract
            && para.controls.len() == 1
            && hwp3_text_is_inline_object_marker_only(&para.text)
            && line_infos.len() == 1
            && para.line_segs.len() == 1
        {
            let inline = match &para.controls[0] {
                crate::model::control::Control::Table(table) => table.common.treat_as_char,
                crate::model::control::Control::Equation(eq) => eq.common.treat_as_char,
                other => hwp3_is_treat_as_char_visual_control(other),
            };
            if inline && para_info.flags & 0x02 == 0 {
                if let Some(spacing) = hwp3_inline_object_closing_spacing(
                    body_cursor,
                    &line_infos[0],
                    para.line_segs[0].line_height,
                    para_flow_spacing.0,
                    para_flow_spacing.1,
                    body_height_hu,
                ) {
                    para.line_segs[0].line_spacing = spacing;
                }
            }
        }
        // HWP3 pgy 감소는 저장 당시 자연 페이지 경계를 담고 있지만, 페이지 첫 제목
        // 직후에도 다시 감소하는 경우가 있다. 현재 페이지에 최소한의 본문 높이가
        // 쌓였을 때만 자연 페이지 경계로 승격해 단독 제목 페이지를 막는다.
        const HWP3_MIN_NATURAL_PAGE_BREAK_CONTENT_HU: i32 = 12000;
        let pgy_page_break = is_top_level_body
            && !prev_para_had_flags_break
            && is_page_break
            && acc_section_vpos >= HWP3_MIN_NATURAL_PAGE_BREAK_CONTENT_HU;
        let first_line_page_break = is_top_level_body
            && acc_section_vpos >= HWP3_MIN_NATURAL_PAGE_BREAK_CONTENT_HU
            && line_infos
                .first()
                .is_some_and(|first_line| first_line.break_flag & 0x8001 == 0x8001);

        // para_info.flags bit 1은 명시적 쪽나누기이고, pgy/break_flag는 선별된
        // 자연 페이지 경계이다. 표 셀/미주 등 nested paragraph list에서는
        // body_height_hu=0 이므로 자연 페이지 승격이 일어나지 않는다.
        // 보이는 글자와 저장 글줄의 점유는 다른 상태다. 유효한 빈 줄도
        // 실제 쪽 시작을 소유한다. 좌표만 리셋하고 소속을 버리면 빈 줄은
        // 앞 쪽에서 숨겨지고 뒤 표가 그 줄 높이만큼 위로 이동한다.
        let mut force_vpos_reset = false;
        if prev_para_had_flags_break || pgy_page_break || first_line_page_break {
            let is_empty_no_ctrl = para.text.is_empty() && para.controls.is_empty();
            let owns_stored_empty_line =
                line_infos.first().is_some_and(|line| line.line_height > 0);
            if !is_empty_no_ctrl || owns_stored_empty_line {
                para.column_type = crate::model::paragraph::ColumnBreakType::Page;
                // pgy/break_flag 승격은 저장 당시 자연 쪽 경계일 뿐 사용자의 명시적
                // 쪽나눔이 아니다. 합성 표시를 남겨 저장 포맷 방출에서 제외한다
                // (명시 flags bit1 나눔만 실제 pageBreak 로 저장).
                para.page_break_synthesized = !prev_para_had_flags_break;
            } else {
                force_vpos_reset = true;
                // 빈 줄도 새 물리 쪽에 속한다. cursor만0으로 만들면 빈 줄은
                // 앞 쪽 꼬리에 남고 다음 표에서 한 줄이 사라진다. 원본의 물리
                // 소속만 보존하고 저장 시 사용자 쪽나눔을 새로 방출하지 않는다.
                para.column_type = crate::model::paragraph::ColumnBreakType::Page;
                para.page_break_synthesized = true;
            }
        }
        prev_para_had_flags_break = para_info.flags & 0x02 != 0;

        // [Task #604 Stage A+D] HWP5 IR 표준 정합화: paragraph 간 vpos 연결 + 그림
        // 영역 끝 시 cs/sw=0/full 전환 + paragraph 내 vpos 누적.
        //
        // 본질 (Stage A 진단):
        // - HWP5 v2024 변환본 분석 결과 LineSeg.vpos 는 section 단위 누적 절대값
        // - paragraph 내 wrap zone 안 줄 (cs>0) → 그림 영역 끝 시 cs=0/sw=full 전환
        //   (예: pi=75 ls[18] cs=37164 → ls[19] cs=0 at vpos=28800)
        // - paragraph 간 vpos 연결: next.vpos = prev.last_vpos + lh + ls
        //
        // 본 정정으로 본 환경 rhwp 의 typeset/layout vpos 기반 로직 (Task #321/332/412
        // 등) 이 HWP3 파서 출력에 정합 동작 → 시각 결함 자연스럽게 정정.
        {
            // 페이지 break 시 vpos reset (anchor 검출 전 reset 필수 — Stage A+D 정정)
            // [Task #724] force_vpos_reset (빈 paragraph + page break flag) 도 reset 적용
            let starts_new_page = matches!(
                para.column_type,
                crate::model::paragraph::ColumnBreakType::Page
            ) || force_vpos_reset;
            if starts_new_page {
                acc_section_vpos = 0;
                wrap_zone_end_vpos = 0;
            }

            // paragraph 시작 시 그림 anchor 검출 → wrap_zone_end_vpos + active_wrap_cs_sw 갱신
            // (Control::Picture / Control::Shape 안의 ShapeObject::Picture 모두 검사)
            #[derive(Default)]
            struct AnchorInfo {
                total_h: i32,
                cs: i32,
                sw: i32,
                paper_top: bool,
            }
            let pic_anchor: Option<AnchorInfo> = para.controls.iter().find_map(|c| {
                let pic_common = match c {
                    crate::model::control::Control::Picture(pic) => Some(&pic.common),
                    crate::model::control::Control::Shape(s) => {
                        if let crate::model::shape::ShapeObject::Picture(pic) = s.as_ref() {
                            Some(&pic.common)
                        } else {
                            None
                        }
                    }
                    _ => None,
                };
                if let Some(cm) = pic_common {
                    if !cm.treat_as_char
                        && matches!(cm.text_wrap, crate::model::shape::TextWrap::Square)
                        && cm.horizontal_offset > 0
                    {
                        use crate::model::shape::HorzRelTo;
                        let h_off = cm.horizontal_offset as i32;
                        let pic_w = hwp3_square_wrap_occupied_width(
                            cm.width as i32,
                            cm.margin.left as i32,
                            cm.margin.right as i32,
                            use_decrypted_layout_contract,
                        );
                        let pic_left_col = match cm.horz_rel_to {
                            HorzRelTo::Paper => h_off - body_left_hu,
                            _ => h_off,
                        };
                        let (cs, sw) = hwp3_square_wrap_line_box(
                            pic_left_col,
                            pic_w,
                            para_line_box,
                            column_width_hu,
                            use_decrypted_layout_contract,
                        )?;
                        let total_h =
                            cm.height as i32 + cm.margin.top as i32 + cm.margin.bottom as i32;
                        // paper-relative 이고 페이지 상단 근처 (offset ≈ body top)
                        // 인 anchor 만 페이지 break 정합 reset 대상.
                        use crate::model::shape::VertRelTo;
                        let paper_top = matches!(cm.vert_rel_to, VertRelTo::Paper)
                            && (cm.vertical_offset as i32) <= body_left_hu.saturating_add(2400);
                        return Some(AnchorInfo {
                            total_h,
                            cs,
                            sw,
                            paper_top,
                        });
                    }
                }
                None
            });
            if let Some(anc) = pic_anchor {
                if anc.paper_top {
                    // [Task #604 Stage D-2] paper-top anchor — acc_vpos reset (HWP5 정합).
                    // HWP5 변환본의 paper-relative anchor (pi=74) 는 vpos=0 인코딩 →
                    // typeset Task #321 vpos-reset guard 가 자연스러운 페이지 break 트리거
                    // → 그림 + wrap text 같은 페이지 정합.
                    acc_section_vpos = 0;
                }
                // wrap zone 영역 끝 = anchor 시작 vpos + 그림 total height
                wrap_zone_end_vpos = acc_section_vpos.saturating_add(anc.total_h);
                active_wrap_cs_sw = Some((anc.cs, anc.sw));
            }

            // LineSeg vpos 누적 + wrap zone cs/sw 정합 인코딩 + 끝 시 전환
            // [Task #604 Stage D-2] paragraph 내 line wrap 시 vpos reset 정합:
            // line_infos[i].pgy < line_infos[i-1].pgy → 본 line 이 새 페이지 시작 (HWP3
            // 가 한글97 layout 시점에 본 line 부터 새 페이지 인식). HWP5 v2024 변환본의
            // paragraph 내 ls[i].vpos=0 영역 정합 (typeset Task #321 vpos-reset guard
            // 영역 trigger 정합).
            // [#8304] 글자처럼 취급 표 호스트도 자기 앞 간격을 누적한다. 같은 문서의 한컴
            // HWP5 변환본은 표 문단 첫 줄 vpos 에 앞 문단 뒤 간격과 표 문단 앞 간격을 모두
            // 넣는다(3쪽 표: 2984 + 1600 + 568 + 568 = 5720). 종전 암호 전용 생략은 표
            // 뒤 내용을 9px 위로 올렸다.
            if !para.line_segs.is_empty() {
                acc_section_vpos = acc_section_vpos.saturating_add(para_flow_spacing.0);
            }
            for (i, seg) in para.line_segs.iter_mut().enumerate() {
                if i > 0 && i < line_infos.len() && line_infos[i].pgy < line_infos[i - 1].pgy {
                    // 새 페이지 시작 — vpos reset
                    acc_section_vpos = 0;
                    wrap_zone_end_vpos = 0;
                    // Preserve the stored page owner, not only its coordinate.
                    // A zero local cursor alone cannot distinguish a page start
                    // from a wrapped/control-local origin after conversion.
                    seg.tag |= LineSeg::TAG_FIRST_LINE_OF_PAGE;
                }
                seg.vertical_pos = acc_section_vpos;

                if wrap_zone_end_vpos > 0 && acc_section_vpos < wrap_zone_end_vpos {
                    // wrap zone 영역 안 — cs/sw 정합 인코딩 (HWP3 pgy-based 누락 보완)
                    if seg.column_start == 0 && seg.segment_width == 0 {
                        if let Some((cs, sw)) = active_wrap_cs_sw {
                            seg.column_start = cs;
                            seg.segment_width = sw;
                        }
                    }
                } else if wrap_zone_end_vpos > 0 && acc_section_vpos >= wrap_zone_end_vpos {
                    // wrap zone 영역 끝 — 문단 고유 여백 box 로 복귀.
                    if seg.column_start > 0 || seg.segment_width == 0 {
                        seg.column_start = para_line_box.0;
                        seg.segment_width = para_line_box.1;
                    }
                } else if wrap_zone_end_vpos == 0 {
                    // [Task #1692 Stage 4] wrap zone 비활성 줄은 HWP3 ParaShape 의
                    // 좌/우 여백을 LINE_SEG box 로 반영한다.
                    if seg.column_start == 0 && seg.segment_width == 0 {
                        seg.column_start = para_line_box.0;
                        seg.segment_width = para_line_box.1;
                    }
                }

                // 다음 줄 vpos 누적
                acc_section_vpos = acc_section_vpos
                    .saturating_add(seg.line_height)
                    .saturating_add(seg.line_spacing);
            }
            if !para.line_segs.is_empty() {
                acc_section_vpos = acc_section_vpos.saturating_add(para_flow_spacing.1);
            }
        }

        // HWP3 표 12의 bit 15는 단/페이지 구분 정보의 유효성이다. 그 비트만으로
        // 줄 전체를 버리지 않는다. 글자 높이만 남고 줄 시작·좌표·구분이 모두
        // 비어 있는 레코드는 저장된 줄 구성을 인증하지 않는다. 이를 저장 줄로
        // 수용하면 실제 너비로 감겨야 하는 본문과 셀을 한 줄로 고정한다.
        // 문단/개체 속성은 보존하고 공통 composer가 줄 구성과 높이를 정한다.
        // 다만 가시 텍스트 없이 TAC 표 하나만 있는 문단에는 나눌 텍스트가
        // 없다. 표의 자체 프레임이 그 한 줄을 소유하며, 저장 줄의 간격은
        // 유효하다. 이를 버리면 새 재조판 경로가 빈 글줄과 간격을 추가해
        // 같은 표를 다음 쪽으로 넘길 수 있다.
        let standalone_inline_table = para.controls.len() == 1
            && hwp3_paragraph_has_treat_as_char_table(&para)
            && para
                .text
                .chars()
                .all(|ch| ch.is_whitespace() || ch.is_control() || ch == '\u{fffc}');
        if !line_infos.is_empty()
            && !standalone_inline_table
            && line_infos.iter().all(|line| {
                line.start_pos == 0
                    && line.space_correction == 0
                    && line.pgy == 0
                    && line.sx == 0
                    && line.psx == 0
                    && line.break_flag == 0
            })
        {
            para.line_segs.clear();
        }
        paragraphs.push(para);
    }

    // [Task #604 Stage 2b] wrap_precomputed 후처리 제거 — IR 부채 청산.
    // 본 후처리는 PR #589 보완6/8 에서 도입된 HWP3 휴리스틱 (vertical_pos==0
    // 패턴 검출) 을 IR 에 누설했던 메커니즘. typeset.rs 의 wrap_around state machine
    // 매칭 + ColumnContent.wrap_anchors 메타데이터 채널로 정합 대체됨.
    // (anchor 종류 (Picture vs Table) 기반 분기 → typeset.rs:495~)

    Ok(paragraphs)
}

/// HWP 3.0 포맷 바이너리를 파싱하여 내부 Document 모델로 변환한다.
///
/// 비밀번호 암호 문서는 비밀번호 없이 열 수 없으므로 `Hwp3Error::PasswordRequired`를
/// 반환한다. 비밀번호가 있는 호출자는 `parse_hwp3_with_password`를 사용한다.
pub fn parse_hwp3(data: &[u8]) -> Result<Document, Hwp3Error> {
    parse_hwp3_with_open_body_limit(data, DEFAULT_HWP3_DOCUMENT_OPEN_BODY_OUTPUT_BYTES)
}

/// 자동 포맷 감지 진입점이 선택한 HWP3 본문 출력 상한을 적용한다.
///
/// 이 함수는 완전 문서 열기 계층 사이의 내부 계약이며, HWP3의 바이트 해제 helper는
/// 전달받은 상한을 기계적으로만 강제한다.
pub(crate) fn parse_hwp3_with_open_body_limit(
    data: &[u8],
    max_body_output_bytes: usize,
) -> Result<Document, Hwp3Error> {
    parse_hwp3_inner(data, false, max_body_output_bytes)
}

fn parse_hwp3_inner(
    data: &[u8],
    use_decrypted_layout_contract: bool,
    max_body_output_bytes: usize,
) -> Result<Document, Hwp3Error> {
    if data.len() < 30 {
        return Err(Hwp3Error::FileTooSmall);
    }

    if &data[0..23] != b"HWP Document File V3.00" {
        return Err(Hwp3Error::InvalidSignature);
    }

    // 기본 Document 껍데기를 생성한다.
    let mut doc = Document::default();
    doc.provenance.format = crate::model::provenance::SourceFormat::Hwp3;
    // version.major=3: assign_auto_numbers()가 HWP3 문단 카운팅 방식을 사용하도록 표시.
    // 직렬화(serialize_file_header)는 raw_data가 Some이면 개별 필드 대신 raw_data를 사용.
    // → raw_data에 HWP5 헤더를 설정하면 저장 시 올바른 HWP5 CFB 파일이 생성된다.
    doc.header.version.major = 3;
    {
        use crate::parser::header::{FILE_HEADER_SIZE, HWP_SIGNATURE};
        let mut hwp5_hdr = vec![0u8; FILE_HEADER_SIZE];
        hwp5_hdr[..HWP_SIGNATURE.len()].copy_from_slice(HWP_SIGNATURE);
        // 버전 5.0.3.0 (major=5, minor=0, build=3, revision=0) — HWP5 일반 호환 버전
        hwp5_hdr[35] = 5; // major
        hwp5_hdr[34] = 0; // minor
        hwp5_hdr[33] = 3; // build
        hwp5_hdr[32] = 0; // revision
                          // flags = 0: 비압축, 비암호, 비배포
        doc.header.raw_data = Some(hwp5_hdr);
    }

    let mut cursor = Cursor::new(&data[30..]); // 파일 인식 정보(30 바이트) 건너뜀

    // 1. 문서 정보 파싱 (128 바이트)
    let doc_info = Hwp3DocInfo::read(&mut cursor)?;

    // 공식 3.x 표 3의 offset 28, bit 0은 외부 생성 문서의 realign 요청이다.
    // 원시 탭 폭은 보존하되 소비자가 오래된 배치 캐시와 구분할 수 있게 전달한다.
    if doc_info.reserved1 & 1 != 0 {
        doc.extra_streams.push((
            crate::model::document::HWP3_EXTERNAL_REALIGN_STREAM_PATH.to_string(),
            b"1".to_vec(),
        ));
    }

    if doc_info.encrypted != 0 {
        return Err(Hwp3Error::PasswordRequired);
    }

    // 쪽 시작 번호 / 각주 시작 번호를 공용 IR(DocProperties)로 매핑한다.
    // 소비처(assign_auto_numbers, fixup_hwp3_notes)는 이미 이 필드를 읽지만
    // 종전엔 HWP3 파서가 doc_properties 를 전혀 채우지 않아 항상 0(→1)로 시작했다.
    // HWP5(doc_info.rs)·HWPX(hwpx/header.rs)는 이미 매핑하는 필드다.
    doc.doc_properties.page_start_num = doc_info.start_page_number;
    doc.doc_properties.footnote_start_num = doc_info.footnote_start_number;

    // doc_info.compressed(압축 여부)를 FileHeader.compressed 및 raw_data 플래그 비트(0x01)에
    // 반영한다. 본문 압축 해제(아래 4번)에는 doc_info.compressed를 쓰지만 종전엔 헤더 raw_data를
    // 항상 flags=0(비압축)으로 하드코딩해 doc.header.compressed가 실제 값과 무관하게 false였다.
    apply_hwp3_compressed_flag(doc_info.compressed, &mut doc.header);

    // 2. 문서 요약 파싱 (1008 바이트)
    let doc_summary = Hwp3DocSummary::read(&mut cursor)?;

    // 3. 정보 블록 파싱 (`doc_info.info_block_length` 만큼)
    let mut info_blocks = Vec::new();
    let current_pos = cursor.position();
    let info_block_end = current_pos + doc_info.info_block_length as u64;
    while cursor.position() < info_block_end {
        use crate::parser::hwp3::records::Hwp3InfoBlock;
        if let Ok(block) = Hwp3InfoBlock::read(&mut cursor) {
            info_blocks.push(block);
        } else {
            break;
        }
    }
    cursor.set_position(info_block_end);

    // 4. 본문 텍스트 압축 해제 (`doc_info.compressed` 확인 후 `flate2` 사용)
    //
    // [보안] `info_block_length` 는 u16 이지만 **문서가 정하는 값**이라, 짧은/손상된
    // 파일에서 본문 시작 오프셋이 파일 끝을 넘길 수 있다. 종전엔 `&data[start..]` 가
    // 그대로 슬라이싱해 `range start index N out of range` 패닉(DoS)이었다 — 신뢰 경계
    // 밖 `.hwp` 로 `parse_hwp3` 를 부르는 라이브러리·MCP 소비자를 죽인다. 경계를 확인해
    // 파싱 오류로 끝낸다(오버플로 방지 위해 saturating_add).
    let body_start = 30usize
        .saturating_add(current_pos as usize)
        .saturating_add(doc_info.info_block_length as usize);
    let remaining_data = match data.get(body_start..) {
        Some(slice) => slice,
        None => {
            return Err(Hwp3Error::ParseError {
                message: format!(
                    "정보 블록 길이({})가 파일 범위를 벗어납니다 (본문 시작 {} > 파일 크기 {})",
                    doc_info.info_block_length,
                    body_start,
                    data.len()
                ),
            });
        }
    };

    let decompressed_data;
    let body_data = if doc_info.compressed != 0 {
        decompressed_data = decompress_hwp3_body_limited(remaining_data, max_body_output_bytes)?;
        &decompressed_data[..]
    } else {
        remaining_data
    };

    let mut body_cursor = Cursor::new(body_data);

    // 5. 글꼴 이름 파싱 (7가지 언어별 반복)
    let mut font_faces = Vec::new();
    for _lang_idx in 0..7u8 {
        use byteorder::{LittleEndian, ReadBytesExt};
        let nfonts = body_cursor
            .read_u16::<LittleEndian>()
            .map_err(|e| Hwp3Error::IoError { source: e })?;
        let mut face_list = Vec::new();
        for _ in 0..nfonts {
            let mut font_name_buf = [0u8; 40];
            body_cursor
                .read_exact(&mut font_name_buf)
                .map_err(|e| Hwp3Error::IoError { source: e })?;
            let font_name = crate::parser::hwp3::encoding::decode_hwp3_string(&font_name_buf);
            use crate::model::style::Font;
            let mut font = Font::default();
            // HWP3 legacy 글꼴 이름을 한/글 변환기가 쓰는 이름으로 옮긴다
            // (`hwp3_font_name_to_hwp5`). alt_name 에 원본을 보존한다.
            let mapped_name = hwp3_font_name_to_hwp5(&font_name);
            font_program::preserve_source_kind(&mut font, &font_name, &mapped_name);
            if mapped_name != font_name {
                font.alt_name = Some(font_name.clone());
            }
            font.name = mapped_name;
            // 이름 목록이 가리키는 원 프로그램의 계약을 공통 IR에 전달한다.
            // 표시 글꼴과 자간 선언은 보존하며 downstream의 포맷 추정을 없앤다.
            font.native_program = match font.name.as_str() {
                "휴먼명조" => Some(crate::model::style::NativeFontProgram::HumanMyeongJo),
                "한양신명조" => {
                    Some(crate::model::style::NativeFontProgram::HanyangSinMyeongJo)
                }
                _ => None,
            };
            // '옛한글'은 한컴의 HFT face다. HWP3 이름 목록에는 유형 바이트가
            // 없지만 한컴 2020 재저장본은 이 face를 type="HFT"로 보존한다.
            // unknown으로 두면 기존 HFT 치환·폭 규칙을 건너뛰고 고딕으로
            // 대체되므로 원본 face와 함께 해당 유형을 전달한다.
            // 독립 한컴 재저장본도 기본 '고딕'·'명조'를 HFT로 선언한다. 이름만
            // 남기고 unknown으로 전달하면 확인한 원본 고정폭을 소비하지 못한다.
            if matches!(font.name.as_str(), "옛한글" | "고딕" | "명조" | "산세리프") {
                font.alt_type = 2;
            }
            face_list.push(font);
        }
        font_faces.push(face_list);
    }
    doc.doc_info.font_faces = font_faces;

    let mut doc_char_shapes = Vec::new();
    let mut doc_para_shapes = Vec::new();
    let mut doc_styles = Vec::new();
    let mut doc_border_fills = Vec::new();
    let mut doc_tab_defs: Vec<crate::model::style::TabDef> = Vec::new();

    doc_char_shapes.push(crate::model::style::CharShape::default());
    // 인덱스 0 폴백도 줄간격 160% 로 — 0 은 이제 "advance 0" 의 실값이다.
    doc_para_shapes.push(crate::model::style::ParaShape {
        line_spacing: 160,
        line_spacing_type: crate::model::style::LineSpacingType::Percent,
        ..Default::default()
    });
    doc_border_fills.push(crate::model::style::BorderFill::default()); // 인덱스 0은 기본 빈값
    doc_tab_defs.push(crate::model::style::TabDef::default()); // 인덱스 0 = 빈 tab def (정의 없음)

    // 6. 스타일 파싱
    use byteorder::{LittleEndian, ReadBytesExt};
    let nstyles = body_cursor
        .read_u16::<LittleEndian>()
        .map_err(|e| Hwp3Error::IoError { source: e })?;
    for _ in 0..nstyles {
        use crate::parser::hwp3::records::Hwp3Style;
        let style = Hwp3Style::read(&mut body_cursor)?;

        doc_char_shapes.push(convert_char_shape(&style.char_shape));
        let c_id = (doc_char_shapes.len() - 1) as u16;

        doc_para_shapes.push(convert_para_shape_with_layout_contract(
            &style.para_shape,
            &mut doc_tab_defs,
            use_decrypted_layout_contract,
        ));
        let p_id = (doc_para_shapes.len() - 1) as u16;

        use crate::model::style::Style;
        let mut modern_style = Style::default();
        modern_style.local_name = style.name.clone();
        modern_style.english_name = style.name;
        modern_style.char_shape_id = c_id;
        modern_style.para_shape_id = p_id;
        doc_styles.push(modern_style);
    }

    let mut pic_name_to_id = std::collections::HashMap::new();

    // 7. 문단 리스트 파싱 및 Document Model(IR)로 매핑 변환
    // Square wrap 어울림 계산을 위해 페이지 레이아웃 정보 전달 (단위: HWPUNIT)
    // [#5696] 제본 여백은 본문 왼쪽을 그만큼 밀어낸다 — `Rect::page_areas` 가
    // `margin_left + margin_gutter` 로 본문을 잡으므로 사다리 합성도 같은 폭을 써야
    // 한다. 종전에는 여기서만 빠져 있어 `hwp3-sample19`(제본 8.0mm) 의 119 행 전부가
    // 상자보다 1.06 배 넓은 `segment_width` 를 실었다 — 한컴 변환본은 `37420` 인데
    // 우리는 본문 폭 그대로 `39688` 이었다(차 `2268HU` = 정확히 8.0mm).
    let body_gutter_hu = doc_info.binding_margin as i32 * 4;
    let body_left_hu = doc_info.left_margin as i32 * 4 + body_gutter_hu;
    let body_right_hu = doc_info.right_margin as i32 * 4;
    let paper_width_hu = doc_info.paper_width as i32 * 4;
    let paper_height_hu = doc_info.paper_length as i32 * 4;
    let column_width_hu = (paper_width_hu - body_left_hu - body_right_hu).max(1);
    let body_height_hu = paper_height_hu
        .saturating_sub(doc_info.header_length as i32 * 4)
        .saturating_sub(doc_info.top_margin as i32 * 4)
        .saturating_sub(doc_info.footer_length as i32 * 4)
        .saturating_sub(doc_info.bottom_margin as i32 * 4)
        .max(1);
    let mut paragraphs = parse_paragraph_list(
        &mut body_cursor,
        &mut doc_char_shapes,
        &mut doc_para_shapes,
        &mut doc_border_fills,
        &mut doc_tab_defs,
        &mut pic_name_to_id,
        body_left_hu,
        column_width_hu,
        body_height_hu,
        use_decrypted_layout_contract,
    )?;

    // 추가 정보 블록 읽기 (압축 해제된 스트림의 끝 부분)
    let mut additional_info_blocks = Vec::new();
    let body_end = body_data.len() as u64;
    while body_cursor.position() < body_end {
        use crate::parser::hwp3::records::Hwp3AdditionalInfoBlock;
        if let Ok(block) = Hwp3AdditionalInfoBlock::read(&mut body_cursor) {
            if block.id == 0 && block.length == 0 {
                break;
            }
            additional_info_blocks.push(block);
        } else {
            break;
        }
    }

    let mut doc_bin_data_list = Vec::new();
    let mut temp_bin_data_content = Vec::new();
    let mut processed_ids = std::collections::HashSet::new();
    let mut hyperlink_urls: Vec<String> = Vec::new();
    let mut background_image: Option<Hwp3BackgroundImageRef> = None;

    for block in additional_info_blocks {
        if block.id == 1 {
            // 포함된 이미지
            if block.data.len() >= 24 {
                let name_buf = &block.data[0..16];
                let mut name = crate::parser::hwp3::encoding::decode_hwp3_string(name_buf);
                name = name.trim_end_matches('\0').to_string();

                let id = if let Some(&id) = pic_name_to_id.get(&name) {
                    id
                } else {
                    let next_id = (pic_name_to_id.len() + 1) as u16;
                    pic_name_to_id.insert(name.clone(), next_id);
                    next_id
                };

                // [보안] `block.data.len()` 은 문서가 정한 length 라 24~31 일 수 있다.
                // 위 `>= 24` 가드는 name(`[0..16]`)만 보장하므로 `[32..]` 슬라이스는
                // 별도로 경계를 확인한다 — 종전엔 24~31 바이트 블록에서 슬라이스 시작
                // OOB 패닉(DoS)이었다. 이미지 데이터가 없는 짧은 블록은 빈 바이트로 둔다.
                let img_data = block.data.get(32..).unwrap_or(&[]).to_vec();

                // WMF/EMF도 포함한 magic 기반 확장자 판별. 배경 이미지(#6)도 같은
                // BinData 경로를 사용하므로 공용 helper로 유지한다.
                let ext = hwp3_embedded_image_extension(&img_data);

                let content = crate::model::bin_data::BinDataContent {
                    id,
                    extension: ext.clone(),
                    data: img_data.into(),
                };
                let bin_data = crate::model::bin_data::BinData {
                    storage_id: id,
                    extension: Some(ext),
                    data_type: crate::model::bin_data::BinDataType::Embedding,
                    compression: crate::model::bin_data::BinDataCompression::Default,
                    attr: 1, // type=Embedding(bits 0-3=1), compression=Default(bits 4-5=0)
                    ..Default::default()
                };
                temp_bin_data_content.push(content);
                doc_bin_data_list.push(bin_data);
                processed_ids.insert(id);
            }
        } else if use_decrypted_layout_contract && block.id == 6 {
            // HWP3 스펙 §8.6: 본문 개체와 별도로 저장된 쪽 배경 이미지.
            // 한글 97 암호 원본에서 HWP5 변환본·PDF와 대조해 확정한 레이아웃
            // 계약이다. 같은 ID가 있는 일반 HWP3의 추가 정보 블록은 구조가
            // 호환된다는 근거가 없으므로 여기서 배경으로 승격하지 않는다.
            // 종전에는 암호 HWP3의 블록을 소비만 하고 버려 큰 배경 그림이 사라졌다.
            if let Some(bg) = parse_hwp3_background_image_info(&block.data) {
                let id = if let Some(&id) = pic_name_to_id.get(&bg.name) {
                    id
                } else {
                    let next_id = (pic_name_to_id.len() + 1) as u16;
                    pic_name_to_id.insert(bg.name.clone(), next_id);
                    next_id
                };
                let ext = hwp3_embedded_image_extension(&bg.data);
                let content = crate::model::bin_data::BinDataContent {
                    id,
                    extension: ext.clone(),
                    data: bg.data.into(),
                };
                let bin_data = crate::model::bin_data::BinData {
                    storage_id: id,
                    extension: Some(ext),
                    data_type: crate::model::bin_data::BinDataType::Embedding,
                    compression: crate::model::bin_data::BinDataCompression::Default,
                    attr: 1,
                    ..Default::default()
                };
                temp_bin_data_content.push(content);
                doc_bin_data_list.push(bin_data);
                processed_ids.insert(id);
                background_image = Some(Hwp3BackgroundImageRef {
                    bin_data_id: id,
                    fill_mode: bg.fill_mode,
                    brightness: bg.brightness,
                    contrast: bg.contrast,
                    effect: bg.effect,
                });
            }
        } else if block.id == 2 {
            // [#3363] OLE 정보 (스펙 표 82): 인식 정보(4B) + CFB 스토리지.
            // 그림 코드(pic_type=1)의 이름은 root 서브 스토리지명이며, 개체별로
            // standalone CFB로 재포장해 HWPX BinData/*.ole 과 동일 형식으로 주입한다.
            // 종전에는 이 블록이 미처리라 pic_type=1 BinData 가 payload 없는 Link 로
            // 남아 외부 파일 경로로 오노출됐다(사이드카 워크어라운드의 발생 지점).
            let ole_info = match crate::parser::hwp3::ole::Hwp3OleInfo::read(
                std::io::Cursor::new(block.data.as_slice()),
                block.data.len() as u32,
            ) {
                Ok(info) => info,
                Err(_) => continue, // 시그니처/길이 불일치 — 관대하게 건너뜀
            };
            for (name, cfb_bytes) in
                crate::parser::hwp3::ole::extract_ole_payloads(&ole_info.storage_data)
            {
                let id = if let Some(&id) = pic_name_to_id.get(&name) {
                    id
                } else {
                    let next_id = (pic_name_to_id.len() + 1) as u16;
                    pic_name_to_id.insert(name.clone(), next_id);
                    next_id
                };
                let ext = "ole".to_string();
                let content = crate::model::bin_data::BinDataContent {
                    id,
                    extension: ext.clone(),
                    data: cfb_bytes.into(),
                };
                let bin_data = crate::model::bin_data::BinData {
                    storage_id: id,
                    extension: Some(ext),
                    data_type: crate::model::bin_data::BinDataType::Embedding,
                    compression: crate::model::bin_data::BinDataCompression::Default,
                    attr: 1, // type=Embedding(bits 0-3=1), compression=Default(bits 4-5=0)
                    ..Default::default()
                };
                temp_bin_data_content.push(content);
                doc_bin_data_list.push(bin_data);
                processed_ids.insert(id);
            }
        } else if block.id == 3 {
            // 추가정보블록 #1 TagID 3 = 하이퍼텍스트(HyperLink) 정보
            // 구조 (스펙 §8.3): 각 항목 617바이트, n개 연속
            //   data[  0..256]: 건너뛸 파일 이름(URL) — kchar[256], null 종료
            //   data[256..288]: 건너뛸 책갈피 — hchar[16]
            //   data[288..613]: 매크로 (도스용) — byte[325]
            //   data[613]     : 종류 (0,1=한글 2=HTML/ETC)
            //   data[614..617]: 예약
            const ENTRY_SIZE: usize = 617;
            let n = block.data.len() / ENTRY_SIZE;
            for i in 0..n {
                let offset = i * ENTRY_SIZE;
                if offset + 256 <= block.data.len() {
                    let url = crate::parser::hwp3::encoding::decode_hwp3_string(
                        &block.data[offset..offset + 256],
                    );
                    hyperlink_urls.push(url);
                }
            }
        }
    }

    // 하이퍼링크 URL을 본문 단락의 Control::Hyperlink에 등장 순서대로 적용
    if !hyperlink_urls.is_empty() {
        let mut url_idx = 0;
        for para in &mut paragraphs {
            for ctrl in &mut para.controls {
                if let crate::model::control::Control::Hyperlink(hl) = ctrl {
                    if url_idx < hyperlink_urls.len() {
                        hl.url = hyperlink_urls[url_idx].clone();
                        url_idx += 1;
                    }
                }
            }
        }
    }

    let max_id = pic_name_to_id.values().max().copied().unwrap_or(0);
    // 그림 번호마다 연결 레코드 자리를 먼저 채우고, 문서 안에 담긴 그림이 제 자리를 덮는다.
    // 남은 자리(연결 그림)는 저장 스트림이 없다(`is_link_slot` — 저장할 때 건너뛴다).
    let mut doc_bin_data_content: Vec<crate::model::bin_data::BinDataContent> = (0..max_id)
        .map(|_| crate::model::bin_data::link_slot())
        .collect();

    for content in temp_bin_data_content {
        let id = content.id;
        if id > 0 && id <= max_id {
            doc_bin_data_content[(id - 1) as usize] = content;
        }
    }

    // 연결(Link) 항목은 이름→id 맵에서 만든다. HashMap 순회 순서는 실행마다 바뀌므로
    // id 순으로 붙인다(#8218).
    let mut link_names: Vec<(&String, &u16)> = pic_name_to_id.iter().collect();
    link_names.sort_by_key(|(_, id)| **id);
    for (name, id) in link_names {
        if !processed_ids.contains(id) {
            let ext = name.rsplit('.').next().unwrap_or("bin").to_string();
            let bin_data = crate::model::bin_data::BinData {
                storage_id: *id,
                extension: Some(ext),
                data_type: crate::model::bin_data::BinDataType::Link,
                abs_path: Some(name.clone()),
                rel_path: Some(name.clone()),
                compression: crate::model::bin_data::BinDataCompression::Default,
                ..Default::default()
            };
            doc_bin_data_list.push(bin_data);
        }
    }

    use crate::model::document::{Section, SectionDef};
    use crate::model::page::PageDef;

    let mut section_def = SectionDef::default();
    section_def.page_def = PageDef {
        width: (doc_info.paper_width as u32) * 4,
        height: (doc_info.paper_length as u32) * 4,
        margin_left: (doc_info.left_margin as u32) * 4,
        margin_right: (doc_info.right_margin as u32) * 4,
        margin_top: (doc_info.top_margin as u32) * 4,
        margin_bottom: (doc_info.bottom_margin as u32) * 4,
        margin_header: (doc_info.header_length as u32) * 4,
        margin_footer: (doc_info.footer_length as u32) * 4,
        margin_gutter: (doc_info.binding_margin as u32) * 4,
        // HWP3 last-line tolerance: 한글97은 마지막 줄이 본문 영역을 약간 넘어도 해당 페이지에 배치한다.
        // margin_bottom 을 직접 줄이면 쪽 테두리/페이지 번호 위치까지 영향받으므로
        // pagination_bottom_tolerance 로 paginator 에게만 추가 공간을 허용한다.
        // min(1600, margin_bottom) 으로 clamp: 기존 saturating_sub 동작과 동일한 상한 유지.
        pagination_bottom_tolerance: if doc_info.reserved1 & 1 != 0
            || !paragraphs.iter().any(|para| {
                !para.line_segs.is_empty()
                    && para
                        .text
                        .chars()
                        .any(|ch| !ch.is_whitespace() && !ch.is_control() && ch != '\u{fffc}')
            }) {
            // 외부 생성 문서는 한글97의 마지막 줄 배치를 증언하지 않는다.
            0
        } else {
            1600u32.min((doc_info.bottom_margin as u32) * 4)
        },
        landscape: doc_info.paper_direction != 0,
        ..Default::default()
    };
    // 파싱만 되고 SectionDef.hide_empty_line 으로 배선되지 않아 페이지 시작부 빈 줄이
    // 항상 정상 높이로 렌더되던 문제 (#issue).
    section_def.hide_empty_line = hwp3_hide_empty_line(&doc_info);

    // HWP3 스펙(한글문서파일구조3.0.md:245) offset 111 각주 분리선 길이 종류.
    // 기존 코드는 doc_info.footnote_line_width 를 파싱만 하고 버려 항상
    // separator_length=0(선 없음)으로 렌더링했다.
    hwp3_apply_separator_length(
        &mut section_def.footnote_shape,
        hwp3_footnote_separator_length(doc_info.footnote_line_width, column_width_hu),
    );
    section_def.footnote_shape.separator_line_type = if doc_info.footnote_line_width == 3 {
        0
    } else {
        1
    };
    section_def.footnote_shape.separator_line_width = 1;
    // [#7174] 구분선 여백을 **HWP5 슬롯**에 배선한다. `FootnoteShape` 는 포맷별로
    // 슬롯이 갈리고(모델 주석) HWP5 저장은 `separator_margin_bottom`(구분선 위)과
    // `note_spacing`(구분선 아래)을 쓴다. 종전에는 각주 모양에 이 배선이 아예 없어
    // 저장본의 구분선 여백이 0 이었다 — 구분선이 본문과 각주에 붙는다.
    //
    // 한/글 네이티브 HWP5 정본 실측: `FOOTNOTE_SHAPE[0]` 이 구분선 위 852 ·
    // 아래 568 이고, 이는 `doc_info` 의 hunit 값 213·142 에 ×4 한 값과 같다.
    if doc_info.footnote_line_margin != 0 {
        section_def.footnote_shape.separator_margin_bottom =
            (doc_info.footnote_line_margin as i16).saturating_mul(4);
    }
    if doc_info.footnote_text_margin != 0 {
        section_def.footnote_shape.note_spacing =
            (doc_info.footnote_text_margin as i16).saturating_mul(4);
    }
    // [#7174] 각주 번호의 **닫는 장식 문자**와 **시작 번호**를 각주 모양에 배선한다.
    //
    // 종전에는 둘 다 배선이 없어 저장본의 `FOOTNOTE_SHAPE` 가 뒤 장식 0 · 시작 번호 0
    // 으로 나갔다. 한글은 본문의 각주 참조 번호를 이 두 값으로 그리므로, 원본이
    // `1)` 로 보여 주던 참조가 저장본에서 `1` 이 된다 — 264쪽 표본에서 정확히 230개의
    // `)` 가 사라진다(각주 230개). 각주 **영역**의 번호는 이 값이 아니라 자동 번호
    // (`atno`) 컨트롤 자신의 장식 필드로 그려지므로 여기서 겹쳐 그려지지 않는다.
    //
    // 기대값의 출처는 한글 자신의 HWP5 변환본이다 — `FOOTNOTE_SHAPE[0]` 의 뒤 장식
    // `41`(=`)`), 시작 번호 `1`. 둘 다 원본 `doc_info` 의 값과 그대로 같다(offset 110
    // = 41, offset 100 = 1).
    //
    // offset 110 은 스펙(한글문서파일구조3.0.md:244)에서 타입이 `echar` 이고
    // "`')'` = 각주 번호에 `')'` 를 붙임, 0 = 안 붙임" 이다. 즉 **바이트 값이 곧 장식
    // 문자**이며 플래그가 아니다. 코퍼스 HWP3 38건은 전부 `41` 이라 두 해석의 차이가
    // 드러나지 않지만, 스펙 타입을 따라 문자로 읽는다. 장식이 될 수 없는 바이트
    // (제어문자·비 ASCII)는 "안 붙임"으로 떨어뜨려 본문에 제어문자가 새지 않게 한다.
    section_def.footnote_shape.suffix_char = hwp3_note_number_suffix_char(&doc_info);
    // offset 100 "각주시작번호"(스펙 240행). HWP5 의 시작 번호는 1 부터이므로 0 은
    // "지정 없음" 으로 보고 1 로 떨어뜨린다. 코퍼스 38건은 전부 1 이다.
    section_def.footnote_shape.start_number = if doc_info.footnote_start_number != 0 {
        doc_info.footnote_start_number
    } else {
        1
    };
    // [#3032] doc_info offset 108 "각주와 각주 사이의 간격"(footnote_between_margin)을
    // footnote_shape.raw_unknown("주석 사이")에 hunit ×4 = HWPUNIT 변환으로 배선한다.
    // 적용처·스케일 근거는 한컴 자체 HWP3→HWPX 변환 실측(SO-SUEOP.hwpx:
    // footNotePr betweenNotes=284=71×4 / endNotePr betweenNotes=0) — 각주 전용이며
    // 미주(endnote_shape)는 0 을 유지한다 (PR #3036 검토에서 적용처 정정).
    section_def.footnote_shape.raw_unknown = doc_info.footnote_between_margin.saturating_mul(4);

    // HWP3 문서 정보의 테두리와 추가 정보 #6 배경이미지는 HWP5/HWPX에서 하나의
    // BorderFill로 표현된다. 둘 중 하나라도 있으면 같은 쪽 배경 채우기로 정규화한다.
    if doc_info.border_type > 0 || background_image.is_some() {
        use crate::model::style::{BorderFill, BorderLine, BorderLineType};
        let mut page_border = BorderFill::default();
        if doc_info.border_type > 0 {
            // HWP3 spec (한글문서파일구조3.0.md:850) 선 종류 체계:
            //   0=없음, 1=실선, 2=굵은 실선, 3=점선, 4=2중 실선
            // sample16 border_type=4 → 한컴 정답지 이중 실선 (Task #987).
            // 주의: 2=굵은 실선이 스펙이나 현재 Dash 매핑 — 범위 외라 본 타스크에서 미수정,
            //       보고서에 후속 과제로 기록.
            let line_type = match doc_info.border_type {
                1 => BorderLineType::Solid,
                2 => BorderLineType::Dash,
                3 => BorderLineType::Dot,
                4 => BorderLineType::Double,
                _ => BorderLineType::Solid, // 5 이상: 미정의 → Solid fallback
            };
            // HWP5 폭 인덱스7은 이중선 전체0.5mm다. 기본 얇은 선 폭과 구분한다.
            let bl = BorderLine {
                line_type,
                width: if doc_info.border_type == 4 {
                    border_width::DOUBLE_LINE_WIDTH
                } else {
                    1
                },
                color: 0x00000000,
            };
            page_border.borders = [bl, bl, bl, bl];
        }
        if let Some(background) = background_image {
            // [#8304] 쪽 배경 그림은 구역 첫 쪽에만 그린다. 같은 문서를 한컴 2024 가 HWP5 로
            // 저장하면 구역 정의 bit 9(첫 쪽에만 배경, 0x0200)를 켜고 bit 8(테두리)은 끈다.
            // 독립 Print PDF 도 2쪽부터 배경 그림이 없다. 블록 #6 의 어느 예약 필드가 이
            // 선택을 담는지는 표본이 하나라 확정하지 못했다(후보: 오프셋 0·292 값 1).
            section_def.flags |= 0x0200;
            section_def.first_page_fill = true;
            page_border.fill.fill_type = crate::model::style::FillType::Image;
            page_border.fill.image = Some(crate::model::style::ImageFill {
                fill_mode: background.fill_mode,
                brightness: background.brightness,
                contrast: background.contrast,
                effect: background.effect,
                bin_data_id: background.bin_data_id,
            });
        }
        doc_border_fills.push(page_border);
        // 1-based ID (렌더러 규칙). 렌더러 layout.rs 는 border_fill_id - 1 로 인덱싱하므로
        // push 직후 len() 이 방금 넣은 항목의 1-based ID. mod.rs:310/1043 과 동일 규칙.
        // (Task #987) 기존 (len-1) 0-based 는 off-by-one — Double 대신 인접 빈 border 가
        // 렌더되어 이중선이 화면에 나타나지 않던 원인.
        let bfid = doc_border_fills.len() as u16;
        section_def.page_border_fill = hwp3_page_border_fill(&doc_info, bfid);
    }

    let section = Section {
        section_def,
        paragraphs,
        raw_provenance: None,
        raw_stream: None,
        trailing_lists: None,
    };
    doc.sections.push(section);

    doc.doc_info.char_shapes = doc_char_shapes;
    doc.doc_info.para_shapes = doc_para_shapes;
    doc.doc_info.styles = doc_styles;
    doc.doc_info.border_fills = doc_border_fills;
    doc.doc_info.tab_defs = doc_tab_defs;
    // HWP5 의 binDataId 는 BIN_DATA 레코드의 1부터 센 위치다. 내장 항목을 먼저, 연결 항목을
    // 나중에 붙였으므로 두 종류의 id 가 섞이면 위치와 id 가 어긋난다. id 순으로 맞춘다
    // (id 는 1부터 빈틈 없이 매긴다 — 위 `doc_bin_data_content` 와 같은 색인).
    doc_bin_data_list.sort_by_key(|bin_data| bin_data.storage_id);
    doc.doc_info.bin_data_list = doc_bin_data_list;
    doc.bin_data_content = doc_bin_data_content;

    // [#3363] 추가 정보 블록 id=2 에서 payload 를 확보한 pic_type=1 그림을 OLE
    // 컨트롤로 변환한다 (Link 노출 이전에 수행 — payload 확보분은 Link 대상 아님).
    fixup_hwp3_ole_pictures(&mut doc);

    // HWP3 pic_type=1 OLE도 payload가 없으면 Link BinData로 남는다.
    // 같은 디렉터리의 외부 파일을 로드할 수 있도록 공통 Link 경로 전달을 적용한다.
    super::populate_link_image_paths(&mut doc);

    crate::parser::assign_auto_numbers_from_fields(&mut doc);
    fixup_hwp3_notes(&mut doc, &doc_info);
    fixup_hwp3_outline_fields(&mut doc);
    fixup_hwp3_picture_numbers(&mut doc);
    fixup_hwp3_outline_bullets(&mut doc);

    Ok(doc)
}

/// 비밀번호와 함께 HWP3 문서를 파싱한다.
///
/// 압축 HWP3 암호 본문은 이 모듈 경계에서만 복호화한 뒤 기존 HWP3 파서로 넘긴다.
/// 일반 HWP3 문서에 비밀번호를 전달하면 기존 파서와 같은 결과를 반환한다.
pub fn parse_hwp3_with_password(data: &[u8], password: &[u8]) -> Result<Document, Hwp3Error> {
    parse_hwp3_with_open_body_limit_and_password(
        data,
        password,
        DEFAULT_HWP3_DOCUMENT_OPEN_BODY_OUTPUT_BYTES,
    )
}

/// 자동 포맷 감지 진입점이 선택한 HWP3 본문 출력 상한을 비밀번호 경로에도 적용한다.
pub(crate) fn parse_hwp3_with_open_body_limit_and_password(
    data: &[u8],
    password: &[u8],
    max_body_output_bytes: usize,
) -> Result<Document, Hwp3Error> {
    if !crypto::is_hwp3_password_protected(data)? {
        return parse_hwp3_with_open_body_limit(data, max_body_output_bytes);
    }

    let decrypted = crypto::decrypt_hwp3_password_document(data, password)?;
    let mut document = parse_hwp3_inner(&decrypted, true, max_body_output_bytes)?;
    // 원본이 암호 문서였다는 메타데이터는 IR에 남긴다. HWP 저장기는 이 플래그를
    // 감지해 평문 HWP로 저장하므로 복호화 비밀번호나 암호문은 출력에 보존하지 않는다.
    apply_hwp3_encrypted_flag(1, &mut document.header);
    apply_hwp3_compressed_flag(1, &mut document.header);
    Ok(document)
}

#[derive(Debug)]
struct Hwp3NoteFixupState {
    footnote_number: u16,
    endnote_number: u16,
    has_endnote: bool,
    /// [#7174] 주석 본문에 리터럴로 남은 번호 장식 문자. 각주 모양의 뒤 장식과 **같은
    /// 값**이라야 번호가 한 번만 그려진다.
    number_suffix: char,
}

fn fixup_hwp3_notes(doc: &mut crate::model::document::Document, doc_info: &Hwp3DocInfo) {
    let para_shapes = doc.doc_info.para_shapes.clone();
    let mut state = Hwp3NoteFixupState {
        footnote_number: doc.doc_properties.footnote_start_num.max(1),
        endnote_number: doc.doc_properties.endnote_start_num.max(1),
        has_endnote: false,
        number_suffix: hwp3_note_number_suffix_char(doc_info),
    };

    for section in &mut doc.sections {
        for paragraph in &mut section.paragraphs {
            fixup_hwp3_notes_in_controls(&mut paragraph.controls, &mut state);
        }
    }

    // [#3676] 구역 첫 문단의 단 정의(`cold`)는 미주와 무관하게 항상 있어야 한다. 한글은
    // `secd` 뒤에 `cold` 가 없는 구역을 **파일 전체 거부**로 처리한다 — 미주가 없는 HWP3
    // 변환본이 그래서 안 열렸다(`3050521 형사 제1심 소송기록`, #3676 잔여 1건).
    // 한글 저장본과 대조하면 `CTRL_HEADER` 가 7개인데 변환본은 6개였고, 빠진 하나가
    // 정확히 `cold` 다.
    for section in &mut doc.sections {
        ensure_hwp3_initial_body_column_def(&mut section.paragraphs);
    }

    // [#7174] 미주 모양은 **미주가 없어도** 적는다 — 한/글 변환본이 그렇다.
    // `samples/hwp3-sample10.hwp`(미주 0개)의 한/글 2020 HWP5 변환본도 미주 모양에
    // 864/576 · 시작 번호 1 · 뒤 장식 `)` 를 채운다. 종전처럼 비워 두면 그 문서에
    // 미주를 하나 넣는 순간 구분선 굵기 0 · 시작 번호 0 인 모양이 쓰인다.
    // 미주 단 보정(`fixup_hwp3_answer_column_def`)은 종전대로 미주가 있을 때만 한다.
    for section in &mut doc.sections {
        section.section_def.endnote_shape = hwp3_default_endnote_shape(doc_info);
    }

    if state.has_endnote {
        for section in &mut doc.sections {
            let page_def = &section.section_def.page_def;
            let body_width_hu = page_def
                .width
                .saturating_sub(page_def.margin_left)
                .saturating_sub(page_def.margin_right) as i32;
            fixup_hwp3_answer_column_def(&mut section.paragraphs, &para_shapes, body_width_hu);
        }
    }

    // [#5542/#5532] 구역 첫 문단에 SectionDef 컨트롤을 합성하고 secd/cold 의
    // 8유닛 슬롯을 문단 좌표계에 계상한다 — 모든 앞머리 컨트롤 합성이 끝난
    // 뒤(위 fixup 들 포함) 한 번만.
    for section in &mut doc.sections {
        let section_def = section.section_def.clone();
        account_hwp3_section_leading_control_units(&mut section.paragraphs, section_def);
    }
}

/// [#5542] 구역 첫 문단의 IR 계약 정합 — `Control::SectionDef` 합성 + 슬롯 계상.
///
/// HWP5 파서(`body_text.rs`)는 구역 첫 문단 controls 에 `SectionDef`/`ColumnDef` 를
/// 싣고, PARA_TEXT 의 확장 컨트롤 코드가 8유닛씩 위치 좌표(char_offsets·char_shapes·
/// lineseg textpos·char_count)를 전진시킨다. HWPX 파서도 `secPr`/`colPr` 마다 같은
/// 8유닛을 센다. HWP3 파서는 두 컨트롤을 텍스트 스트림 밖에서 합성해 왔는데
/// (SectionDef 는 아예 미합성 — HWP5 직렬화기가 임시 사본으로 보완, #1915),
/// 위치 계상이 빠져 h2x 저장-재파싱에서 구역 첫 문단의 char_shapes 경계가 컨트롤
/// 몫만큼 어긋났다(hwp3-curve·hwp3-sample5 paragraph[0]: +16, --verify exit 3).
/// 좌표만 전진시키고 SectionDef 컨트롤이 없으면, HWPX 직렬화기의 hidden-슬롯 정합
/// (#1591 v2: slot_count == 가시 + hidden)이 증거 불일치로 mismatch 폴백에 빠져
/// 저장 lineseg 가 억제된다 — 컨트롤 합성과 좌표 계상은 한 몸이다.
///
/// 직렬화기는 같은 좌표계(char_offsets)로 텍스트를 사상하므로 출력 run 구조는
/// 불변이고, 저장 linesegarray 의 textpos 만 재파싱 좌표와 정합하게 된다.
fn account_hwp3_section_leading_control_units(
    paragraphs: &mut [crate::model::paragraph::Paragraph],
    section_def: crate::model::document::SectionDef,
) {
    use crate::model::control::Control;

    let Some(first) = paragraphs.first_mut() else {
        return;
    };
    // SectionDef 존재 = 이미 이 보정을 거친(또는 좌표가 계상된 HWP5/HWPX 계열)
    // 문단 — 재적용해도 좌표를 다시 밀지 않는다(멱등).
    if first
        .controls
        .iter()
        .any(|control| matches!(control, Control::SectionDef(_)))
    {
        return;
    }
    first
        .controls
        .insert(0, Control::SectionDef(Box::new(section_def)));
    // ctrl_data_records[i] ↔ controls[i] 병렬 계약 유지 (#3214).
    if !first.ctrl_data_records.is_empty() {
        first.ctrl_data_records.insert(0, None);
    }

    // 재파싱이 세게 될 앞머리 슬롯(secd·cold 연쇄) 수만큼 좌표를 전진시킨다.
    let slots = first
        .controls
        .iter()
        .take_while(|control| matches!(control, Control::SectionDef(_) | Control::ColumnDef(_)))
        .count() as u32;
    let shift = slots * 8;
    if shift == 0 {
        return;
    }
    for offset in &mut first.char_offsets {
        *offset += shift;
    }
    for char_shape in &mut first.char_shapes {
        // 선두 대표 글자모양(start_pos=0)은 컨트롤 슬롯까지 덮으므로 0 을 유지한다.
        if char_shape.start_pos > 0 {
            char_shape.start_pos += shift;
        }
    }
    for line_seg in &mut first.line_segs {
        if line_seg.text_start > 0 {
            line_seg.text_start += shift;
        }
    }
    first.char_count += shift;
}

fn ensure_hwp3_initial_body_column_def(paragraphs: &mut [crate::model::paragraph::Paragraph]) {
    use crate::model::control::Control;

    let Some(first_paragraph) = paragraphs.first_mut() else {
        return;
    };
    if first_paragraph
        .controls
        .iter()
        .any(|control| matches!(control, Control::ColumnDef(_)))
    {
        return;
    }

    first_paragraph
        .controls
        .insert(0, Control::ColumnDef(hwp3_default_body_column_def()));
    // ctrl_data_records[i] ↔ controls[i] 병렬 계약 유지 (#3214) — 앞삽입이
    // 기존 Some(data) 의 대응을 밀지 않게 한다.
    if !first_paragraph.ctrl_data_records.is_empty() {
        first_paragraph.ctrl_data_records.insert(0, None);
    }
}

fn fixup_hwp3_answer_column_def(
    paragraphs: &mut [crate::model::paragraph::Paragraph],
    para_shapes: &[crate::model::style::ParaShape],
    body_width_hu: i32,
) {
    use crate::model::control::Control;

    let Some(paragraph) = paragraphs.iter_mut().rev().find(|paragraph| {
        paragraph.text.contains("해답")
            && !paragraph
                .controls
                .iter()
                .any(|control| matches!(control, Control::ColumnDef(_)))
    }) else {
        return;
    };

    let column_def = hwp3_default_endnote_column_def();
    let note_column_width_hu = hwp3_note_column_width_hu(body_width_hu);
    let para_shape = para_shapes.get(paragraph.para_shape_id as usize);
    let (column_start, segment_width) = hwp3_para_line_box(para_shape, note_column_width_hu);
    paragraph.controls.insert(0, Control::ColumnDef(column_def));
    for line_seg in &mut paragraph.line_segs {
        line_seg.column_start = column_start;
        line_seg.segment_width = segment_width;
    }
}

fn fixup_hwp3_notes_in_paragraphs(
    paragraphs: &mut [crate::model::paragraph::Paragraph],
    state: &mut Hwp3NoteFixupState,
) {
    for paragraph in paragraphs {
        fixup_hwp3_notes_in_controls(&mut paragraph.controls, state);
    }
}

fn normalize_hwp3_note_line_vpos(paragraph: &mut crate::model::paragraph::Paragraph) {
    if paragraph.line_segs.len() <= 1 {
        return;
    }

    let mut expected_vpos = None;
    for line_seg in &mut paragraph.line_segs {
        if let Some(expected) = expected_vpos {
            if line_seg.vertical_pos == 0 && expected > 0 {
                // HWP3 미주 내부에는 실제 단/쪽 리셋이 아닌 후속 줄 vpos=0이
                // 저장되는 사례가 있다. 본문 문단의 페이지 리셋 의미는 유지하고,
                // note 내부 일반 연속줄만 이전 줄 advance 기준으로 복원한다.
                line_seg.vertical_pos = expected;
            }
        }

        expected_vpos = Some(
            line_seg
                .vertical_pos
                .saturating_add(line_seg.line_height)
                .saturating_add(line_seg.line_spacing),
        );
    }
}

/// [#7174] HWP3 는 각주/미주 번호의 닫는 장식을 **주석 본문의 첫 글자**로 저장한다.
/// HWP5 는 그 장식을 각주 모양(`FOOTNOTE_SHAPE`)이 번호와 함께 그리므로, 리터럴을 그대로
/// 두면 주석 영역 번호가 `1))` 로 두 번 그려진다.
///
/// 264쪽 표본(`1170000-200500003_D0150004-1-001`, 각주 230개)을 한글로 열어 실측한
/// 값이다. 각주 모양에 뒤 장식을 배선하기 전/후와 정본(한글 자신의 HWP5 변환본)의
/// 추출 글자 수다.
///
/// ```text
///   정본            283,780자    본문 참조 `1)` · 주석 영역 `1)`
///   배선 전         283,556자    본문 참조 `1`  · 주석 영역 `1)`  (`)` 230개 부족)
///   배선만          284,016자    본문 참조 `1)` · 주석 영역 `1))` (`)` 230개 과잉)
/// ```
///
/// 대상을 양쪽에서 잠근다 — 문서가 장식을 켰고(`suffix`), 첫 글자가 **자동 번호의
/// 8유닛 자리표시자**이며(`char_offsets` 가 `0, 8` 로 시작), 그 다음 글자가 바로 그
/// 장식 문자일 때만 한 글자를 떼고 자동 번호에 장식을 설정한다.
/// 리터럴이 없는 문단에서는 자동 번호에 장식만 설정한다. 범위 정보를 가진
/// 문단(구역 태그·필드·제목 표시·형광펜)의 리터럴은 오프셋과 함께 보존한다.
fn normalize_hwp3_note_number_suffix(
    paragraphs: &mut [crate::model::paragraph::Paragraph],
    suffix: char,
) {
    use crate::model::control::{AutoNumberType, Control};

    if suffix == '\0' {
        return;
    }
    let Some(para) = paragraphs.first_mut() else {
        return;
    };
    let Some(Control::AutoNumber(marker)) = para.controls.first_mut() else {
        return;
    };
    if !matches!(
        marker.number_type,
        AutoNumberType::Footnote | AutoNumberType::Endnote
    ) {
        return;
    }
    // 자리표시자는 글자 하나지만 저장본에서 확장 컨트롤 8 코드유닛을 차지한다(#3504).
    // 그 형상이 아니면 자동 번호 자리가 아니므로 손대지 않는다.
    if para.char_offsets.len() < 2 || para.char_offsets[0] != 0 || para.char_offsets[1] != 8 {
        return;
    }
    let mut chars = para.text.chars();
    if chars.next().is_none() {
        return;
    }
    if chars.next() != Some(suffix) {
        marker.suffix_char = suffix;
        return;
    }
    if !para.range_tags.is_empty()
        || !para.field_ranges.is_empty()
        || !para.title_marks.is_empty()
        || !para.markpen_marks.is_empty()
    {
        return;
    }

    let removed_at = para.char_offsets[1];
    let removed_units = suffix.len_utf16() as u32;

    let mut text = String::with_capacity(para.text.len());
    for (idx, ch) in para.text.chars().enumerate() {
        if idx != 1 {
            text.push(ch);
        }
    }
    para.text = text;
    para.char_offsets.remove(1);
    for offset in para.char_offsets.iter_mut().skip(1) {
        *offset = offset.saturating_sub(removed_units);
    }
    para.char_count = para.char_count.saturating_sub(removed_units);
    // 자동 번호가 문서 옵션의 장식을 한 번 그리도록 리터럴을 옮긴다.
    marker.suffix_char = suffix;
    for shape in &mut para.char_shapes {
        if shape.start_pos > removed_at {
            shape.start_pos = shape.start_pos.saturating_sub(removed_units);
        }
    }
    for seg in &mut para.line_segs {
        if seg.text_start > removed_at {
            seg.text_start = seg.text_start.saturating_sub(removed_units);
        }
    }
}

fn fixup_hwp3_notes_in_controls(
    controls: &mut [crate::model::control::Control],
    state: &mut Hwp3NoteFixupState,
) {
    use crate::model::control::Control;

    for control in controls {
        match control {
            Control::Footnote(footnote) => {
                footnote.number = state.footnote_number;
                state.footnote_number = state.footnote_number.saturating_add(1);
                footnote.after_decoration_letter = ')' as u16;
                footnote.number_shape = 0;
                normalize_hwp3_note_number_suffix(&mut footnote.paragraphs, state.number_suffix);
                fixup_hwp3_notes_in_paragraphs(&mut footnote.paragraphs, state);
            }
            Control::Endnote(endnote) => {
                state.has_endnote = true;
                endnote.number = state.endnote_number;
                state.endnote_number = state.endnote_number.saturating_add(1);
                endnote.after_decoration_letter = ')' as u16;
                endnote.number_shape = 0;
                normalize_hwp3_note_number_suffix(&mut endnote.paragraphs, state.number_suffix);
                for paragraph in &mut endnote.paragraphs {
                    normalize_hwp3_note_line_vpos(paragraph);
                }
                fixup_hwp3_notes_in_paragraphs(&mut endnote.paragraphs, state);
            }
            Control::Table(table) => {
                for cell in &mut table.cells {
                    fixup_hwp3_notes_in_paragraphs(&mut cell.paragraphs, state);
                }
                if let Some(caption) = &mut table.caption {
                    fixup_hwp3_notes_in_paragraphs(&mut caption.paragraphs, state);
                }
            }
            Control::Picture(picture) => {
                if let Some(caption) = &mut picture.caption {
                    fixup_hwp3_notes_in_paragraphs(&mut caption.paragraphs, state);
                }
            }
            Control::Shape(shape) => {
                if let Some(drawing) = shape.drawing_mut() {
                    if let Some(caption) = &mut drawing.caption {
                        fixup_hwp3_notes_in_paragraphs(&mut caption.paragraphs, state);
                    }
                    if let Some(text_box) = &mut drawing.text_box {
                        fixup_hwp3_notes_in_paragraphs(&mut text_box.paragraphs, state);
                    }
                }
            }
            Control::Header(header) => {
                fixup_hwp3_notes_in_paragraphs(&mut header.paragraphs, state);
            }
            Control::Footer(footer) => {
                fixup_hwp3_notes_in_paragraphs(&mut footer.paragraphs, state);
            }
            _ => {}
        }
    }
}

fn fixup_hwp3_outline_fields(doc: &mut crate::model::document::Document) {
    use crate::model::style::HeadType;

    let numbering_id = ensure_hwp3_default_outline_numbering(&mut doc.doc_info.numberings);
    let mut custom_numberings = std::collections::HashMap::<String, u16>::new();
    // 다른 단계의 형식은 아직 독립 출력으로 확인되지 않았다. 하나의 번호 정의를
    // 공유하는 실제 사용 단계가 모두 확인된 형식일 때만 공통 정의로 바꾼다.
    let mut supported_custom = std::collections::HashMap::<String, bool>::new();
    for section in &doc.sections {
        for paragraph in &section.paragraphs {
            if let Some((level, Some(custom))) = hwp3_outline_number_info(paragraph) {
                let supported = outline_numbering::custom_numbering(&custom)
                    .is_some_and(|numbering| numbering.heads[level as usize].number_format == 8);
                supported_custom
                    .entry(custom)
                    .and_modify(|all| *all &= supported)
                    .or_insert(supported);
            }
        }
    }
    for section in &mut doc.sections {
        if section.section_def.outline_numbering_id == 0 {
            section.section_def.outline_numbering_id = numbering_id;
        }

        for paragraph in &mut section.paragraphs {
            let Some((level, custom)) = hwp3_outline_number_info(paragraph) else {
                continue;
            };
            let paragraph_numbering_id = if let Some(custom) =
                custom.filter(|key| supported_custom.get(key) == Some(&true))
            {
                if let Some(&id) = custom_numberings.get(&custom) {
                    id
                } else if let Some(numbering) = outline_numbering::custom_numbering(&custom) {
                    if let Ok(id) = u16::try_from(doc.doc_info.numberings.len() + 1) {
                        doc.doc_info.numberings.push(numbering);
                        custom_numberings.insert(custom, id);
                        id
                    } else {
                        numbering_id
                    }
                } else {
                    numbering_id
                }
            } else {
                numbering_id
            };

            // HWP3 Outline field는 앞쪽 control marker를 본문 text에 남긴다.
            // 번호 문단으로 복원한 뒤 보이는 legacy marker만 제거한다.
            while paragraph
                .text
                .chars()
                .next()
                .is_some_and(|ch| ch == '-' || ch == '\u{FFFC}')
            {
                if paragraph.delete_text_at(0, 1) == 0 {
                    break;
                }
            }

            let Some(base_shape) = doc
                .doc_info
                .para_shapes
                .get(paragraph.para_shape_id as usize)
                .cloned()
            else {
                continue;
            };

            let mut outline_shape = base_shape;
            outline_shape.head_type = HeadType::Number;
            outline_shape.numbering_id = paragraph_numbering_id;
            outline_shape.para_level = level;
            outline_shape.attr1 &= !((0x03 << 23) | (0x07 << 25));
            outline_shape.attr1 |= (0x02 << 23) | ((level as u32 & 0x07) << 25);

            doc.doc_info.para_shapes.push(outline_shape);
            paragraph.para_shape_id = (doc.doc_info.para_shapes.len() - 1) as u16;
        }

        // [#3492] 번호 정보를 ParaShape 로 옮겼으니 HWP3 전용 마커는 공통 IR 에서 걷어낸다.
        for paragraph in &mut section.paragraphs {
            strip_hwp3_outline_marker_controls(paragraph);
        }
    }
}

/// [#3492] 소비를 마친 HWP3 개요번호 마커 컨트롤을 문단에서 제거한다.
///
/// 이 마커는 HWP3 전용 표현이고 **텍스트 앵커가 없다** — 오브젝트 문자를 남기지 않아
/// `char_offsets` 어디에도 대응 위치가 없다. 번호는 이미 `ParaShape::head_type`·`para_level`
/// 과 `Numbering` 으로 옮겨졌으므로 마커 자체는 잔재다.
///
/// 공통 IR 에 남겨 두면 HWP5 저장기가 자리 없는 컨트롤에 필드 begin/end(각 8 코드 유닛)를
/// 지어내 문자 수를 부풀리고, 재파싱하면 필드로 복원되지 않아 `convert --verify` 가 손실로
/// 판정한다(SO-SUEOP.hwp 93건).
fn strip_hwp3_outline_marker_controls(paragraph: &mut crate::model::paragraph::Paragraph) {
    use crate::model::control::Control;

    for i in (0..paragraph.controls.len()).rev() {
        let Control::Field(field) = &paragraph.controls[i] else {
            continue;
        };
        if !field.command.starts_with("Outline:") {
            continue;
        }
        paragraph.controls.remove(i);
        // ctrl_data_records 는 controls 와 인덱스가 1:1 이므로 같이 지워 정렬을 유지한다.
        if i < paragraph.ctrl_data_records.len() {
            paragraph.ctrl_data_records.remove(i);
        }
    }
}

fn ensure_hwp3_default_outline_numbering(
    numberings: &mut Vec<crate::model::style::Numbering>,
) -> u16 {
    use crate::model::style::{Numbering, NumberingHead};

    if !numberings.is_empty() {
        return 1;
    }

    let mut numbering = Numbering {
        start_number: 0,
        level_start_numbers: [1; crate::model::style::NUMBERING_LEVELS],
        ..Default::default()
    };
    // HWP3 개요는 7수준이다. 8~10수준은 비워 둔다.
    let texts = ["^1.", "^2)", "(^3)", "^4.", "^5)", "(^6)", "^7"];
    for (format, text) in numbering.level_formats.iter_mut().zip(texts) {
        *format = text.to_string();
    }

    let formats = [2, 0, 0, 8, 8, 8, 1];
    for (head, number_format) in numbering.heads.iter_mut().zip(formats) {
        *head = NumberingHead {
            number_format,
            // HWP3 개요 번호(표 62)는 실제 번호 뒤에서 본문이 이어진다.
            // 한컴 변환본도 번호를 본문 앞의 문자로 저장한다. 변환한 번호 정의는
            // 참조 한 자리 칸이 아닌 현재 번호의 전진을 공통 조판에서 소비한다.
            attr: 1 << 2,
            // HWP3 기본 개요는 문단 글자 모양을 따르며 문서의 0번을 참조하지 않는다.
            char_shape_id: u32::MAX,
            ..Default::default()
        };
    }

    numberings.push(numbering);
    1
}

fn hwp3_outline_number_info(
    paragraph: &crate::model::paragraph::Paragraph,
) -> Option<(u8, Option<String>)> {
    use crate::model::control::Control;

    paragraph.controls.iter().find_map(|control| {
        let Control::Field(field) = control else {
            return None;
        };
        let level = hwp3_outline_command_level(&field.command)?;
        let shape = field
            .command
            .split(':')
            .find_map(|part| part.strip_prefix("shape="));
        let custom = (shape == Some("0"))
            .then(|| {
                field
                    .command
                    .split(':')
                    .find_map(|part| part.strip_prefix("custom="))
            })
            .flatten()
            .map(str::to_owned);
        Some((level, custom))
    })
}

fn hwp3_outline_command_level(command: &str) -> Option<u8> {
    if !command.starts_with("Outline:") {
        return None;
    }

    let mut kind = None;
    let mut level = None;
    for part in command.split(':') {
        if let Some(value) = part.strip_prefix("kind=") {
            kind = value.parse::<u8>().ok();
        } else if let Some(value) = part.strip_prefix("level=") {
            level = value.parse::<u8>().ok();
        }
    }

    if kind != Some(1) {
        return None;
    }

    Some(level.unwrap_or(0).min(6))
}

// HWP3 legacy 글꼴 이름 → 한/글 변환기(HWP3 → HWP5/HWPX)가 쓰는 이름.
//
// 한/글은 HWP3 의 한양 글꼴을 `한양*` HFT 로 옮긴다. `HY*` 는 이름이 비슷한 별개의
// TrueType 글꼴이라(예: `HY신명조` 의 둥근 따옴표는 1.0em, `한양신명조` 는 0.446em)
// 그 이름을 쓰면 한/글도 다른 글꼴로 그린다(#7810). 표는 저장소의 한/글 변환본
// (`samples/hwp3-sample*-hwp5*`, `*-hwpx.hwpx`) 대비 실측이며, 증거가 없는 이름은
// 그대로 둔다. `고딕` 은 한/글도 `고딕` 으로 둔다.
fn hwp3_font_name_to_hwp5(name: &str) -> String {
    match name.trim() {
        "신명조" => "한양신명조".to_string(),
        // 한컴 2024 저장 HWP5의 한글·영문 슬롯은 HWP3 `견명조`를 이 HFT로 옮긴다.
        // 같은 문서의 한컴 2020 Print도 해당 프로그램의 비례 영문 전진과 일치한다.
        "견명조" => "한양견명조".to_string(),
        "중고딕" => "한양중고딕".to_string(),
        "견고딕" => "한양견고딕".to_string(),
        "그래픽" => "한양그래픽".to_string(),
        "궁서" => "한양궁서".to_string(),
        _ => name.to_string(),
    }
}

/// [Task #877 Stage 4] HWP3 → IR 변환 후 outline list 글머리 자동 prefix.
///
/// HWP3 raw 에는 paragraph 의 글머리 정보가 부재. 한컴 HWP5 변환기는 paragraph
/// 의 margins/indent 패턴을 보고 자동으로 ◦ 글머리를 추가하는 휴리스틱을 가짐
/// (sample16 paragraph 91/100/110 등 — " ◦ 주요업무에..." 형태).
///
/// rhwp 도 같은 휴리스틱 도입: HWP3 paragraph 의 ParaShape (L=6500, R=1000,
/// I=-2500, ls=130) + 첫 char 공백 패턴을 만족하면 paragraph text 시작에 "◦ "
/// 자동 prefix 추가.
///
/// 회귀 위험 최소화: 다른 HWP3 sample (sample, sample10, sample14) 에서 이
/// 좁은 패턴 매치되는 paragraph 0개 확인.
fn fixup_hwp3_outline_bullets(doc: &mut crate::model::document::Document) {
    // [Task #877 Stage 4] 1단계 글머리 ○ 패턴 (sample16 paragraph 393.text_box.p[1] 등):
    // raw 첫 char 가 공백이고 paragraph 가 본문 같은 영역에 속한 outline list item.
    // text_box paragraph (nested) 의 PS 패턴 확인 결과:
    // - p[1] " 업무특성..." ps_id=415 — 외부 paragraph 89 와 다른 ps
    // 동일 휴리스틱 적용 (margins 패턴) — 단 nested 도 처리하도록 재귀.
    let para_shapes = doc.doc_info.para_shapes.clone();
    for section in &mut doc.sections {
        for para in &mut section.paragraphs {
            apply_bullet_fixup_recursive(para, &para_shapes);
        }
    }
}

fn apply_bullet_fixup_recursive(
    para: &mut crate::model::paragraph::Paragraph,
    para_shapes: &[crate::model::style::ParaShape],
) {
    apply_bullet_fixup_single(para, para_shapes);
    // controls 안의 nested paragraphs 재귀 처리
    for ctrl in &mut para.controls {
        use crate::model::control::Control;
        use crate::model::shape::ShapeObject;
        match ctrl {
            Control::Shape(s) => {
                let common_mut: Option<&mut crate::model::shape::DrawingObjAttr> = match s.as_mut()
                {
                    ShapeObject::Rectangle(r) => Some(&mut r.drawing),
                    ShapeObject::Ellipse(e) => Some(&mut e.drawing),
                    ShapeObject::Polygon(p) => Some(&mut p.drawing),
                    ShapeObject::Curve(c) => Some(&mut c.drawing),
                    ShapeObject::Arc(a) => Some(&mut a.drawing),
                    ShapeObject::Line(l) => Some(&mut l.drawing),
                    _ => None,
                };
                if let Some(d) = common_mut {
                    if let Some(tb) = &mut d.text_box {
                        for p in &mut tb.paragraphs {
                            // nested text_box paragraph: ○ 휴리스틱 추가 적용
                            apply_textbox_bullet_fixup(p);
                            apply_bullet_fixup_recursive(p, para_shapes);
                        }
                    }
                }
            }
            Control::Table(t) => {
                for cell in &mut t.cells {
                    for p in &mut cell.paragraphs {
                        apply_bullet_fixup_recursive(p, para_shapes);
                    }
                }
            }
            _ => {}
        }
    }
}

/// nested text_box (Rectangle 안 본문 영역) paragraph 의 1단계 ○ 글머리 자동 추가.
/// 한컴 HWP5 변환기 휴리스틱: text_box 안의 paragraph 가 " " (공백) + (한글/영문) 시작
/// 이면 ○ prefix 자동 부여. "  - " (공백+공백+dash) 같은 이미 prefix 있는 case 는 skip.
fn apply_textbox_bullet_fixup(para: &mut crate::model::paragraph::Paragraph) {
    if !para.text.starts_with(' ') {
        return;
    }
    let chars: Vec<char> = para.text.chars().take(3).collect();
    if chars.len() < 2 {
        return;
    }
    let second = chars[1];
    // skip: 이미 글머리 있는 경우 / 두번째 char 가 공백 (sub-item) / 두번째 char 가 dash
    if second == '○' || second == '◦' || second == '●' {
        return;
    }
    if second == ' ' {
        return;
    }
    if second == '-' {
        return;
    }

    let bullet_str = "○ ";
    let inserted_chars: u32 = 2;
    let inserted_utf16: u32 = bullet_str.chars().map(|c| c.len_utf16() as u32).sum();

    let mut new_text = String::with_capacity(para.text.len() + bullet_str.len());
    new_text.push(' ');
    new_text.push_str(bullet_str);
    new_text.push_str(&para.text[1..]);
    para.text = new_text;
    para.char_count = para.char_count.saturating_add(inserted_chars);

    for off in para.char_offsets.iter_mut().skip(1) {
        *off = off.saturating_add(inserted_utf16);
    }
    for cs in para.char_shapes.iter_mut() {
        if cs.start_pos > 0 {
            cs.start_pos = cs.start_pos.saturating_add(inserted_chars);
        }
    }
}

fn apply_bullet_fixup_single(
    para: &mut crate::model::paragraph::Paragraph,
    para_shapes: &[crate::model::style::ParaShape],
) {
    let ps_id = para.para_shape_id as usize;
    if ps_id >= para_shapes.len() {
        return;
    }
    let ps = &para_shapes[ps_id];
    let margin_left = hwp3_ir_para_metric_to_line_box(ps.margin_left);
    let margin_right = hwp3_ir_para_metric_to_line_box(ps.margin_right);
    let indent = hwp3_ir_para_metric_to_line_box(ps.indent);

    // 2단계 글머리 ◦ 패턴: margins (L=6500, R=1000, I=-2500) + ls=130|145
    let is_level2 = margin_left == 6500
        && margin_right == 1000
        && indent == -2500
        && (ps.line_spacing == 130 || ps.line_spacing == 145);

    // 1단계 글머리 ○ 패턴 — sample16 paragraph 393.text_box.paragraphs (nested):
    // p[1] ps_id=415 " 업무특성..." → ps 가 외부 paragraph 와 다름.
    // ParaShape 패턴 확인 후 적용. 우선 ls=130 + indent=-2000 패턴 (paragraph 89 와 동일) 시도.
    // 단 nested 처리 시 paragraph 393 text_box 안의 첫 char 가 공백 + 본문 paragraph
    // 패턴이면 ○ 추가.
    let is_level1 =
        margin_left == 6000 && margin_right == 1000 && indent == -2000 && ps.line_spacing == 100; // text_box paragraph 의 ls=100

    let bullet_str = if is_level1 {
        "○ "
    } else if is_level2 {
        "◦ "
    } else {
        return;
    };

    if !para.text.starts_with(' ') {
        return;
    }
    let second = para.text.chars().nth(1).unwrap_or(' ');
    if second == '◦' || second == '○' {
        return;
    }
    // 첫 non-space char 가 '-' (sub-item dash) 면 skip.
    // sample16 paragraph 398/399 ("◦    - 하드웨어..." 등) 의 raw text 가
    // 공백 + dash 시작 — 한컴 viewer 는 본 paragraph 에 ◦ 추가 안 함
    // (sub-item marker 이미 dash 로 표시됨). apply_textbox_bullet_fixup 의
    // 동일 정책 적용.
    let first_non_space = para.text.chars().find(|c| *c != ' ').unwrap_or(' ');
    if first_non_space == '-' {
        return;
    }

    let inserted_chars: u32 = 2;
    let inserted_utf16: u32 = bullet_str.chars().map(|c| c.len_utf16() as u32).sum();
    let inserted_bytes: usize = bullet_str.len();

    let mut new_text = String::with_capacity(para.text.len() + inserted_bytes);
    new_text.push(' ');
    new_text.push_str(bullet_str);
    new_text.push_str(&para.text[1..]);
    para.text = new_text;
    para.char_count = para.char_count.saturating_add(inserted_chars);

    for off in para.char_offsets.iter_mut().skip(1) {
        *off = off.saturating_add(inserted_utf16);
    }
    for cs in para.char_shapes.iter_mut() {
        if cs.start_pos > 0 {
            cs.start_pos = cs.start_pos.saturating_add(inserted_chars);
        }
    }
}

// [#3363] ext "ole" payload 가 실제 주입된 그림(pic_type=1)만 OLE 컨트롤로 변환한다.
// 렌더러의 기존 OLE preview/HMapsi 경로(shape_layout)와 OLE 선택 경로(#3319/#3321)를
// 그대로 상속하고, HWPX 저장 시 hp:ole 로 방출된다(한컴 변환과 동형). payload 미확보
// pic_type=1 은 현행(Picture + Link) 유지 — 행동 변화를 payload 확보 케이스로 한정.
fn fixup_hwp3_ole_pictures(doc: &mut crate::model::document::Document) {
    let ole_ids: std::collections::HashSet<u16> = doc
        .bin_data_content
        .iter()
        .filter(|c| c.extension == "ole")
        .map(|c| c.id)
        .collect();
    if ole_ids.is_empty() {
        return;
    }
    for section in &mut doc.sections {
        for para in &mut section.paragraphs {
            convert_ole_pictures_in_controls(&mut para.controls, &ole_ids);
        }
    }
}

fn convert_ole_pictures_in_controls(
    controls: &mut [crate::model::control::Control],
    ole_ids: &std::collections::HashSet<u16>,
) {
    use crate::model::control::Control;
    for ctrl in controls.iter_mut() {
        match ctrl {
            Control::Picture(pic) if ole_ids.contains(&pic.image_attr.bin_data_id) => {
                let mut ole = crate::model::shape::OleShape::default();
                ole.common = pic.common.clone();
                ole.extent_x = pic.common.width as i32;
                ole.extent_y = pic.common.height as i32;
                ole.bin_data_id = pic.image_attr.bin_data_id as u32;
                ole.caption = pic.caption.take();
                *ctrl = Control::Shape(Box::new(crate::model::shape::ShapeObject::Ole(Box::new(
                    ole,
                ))));
            }
            Control::Table(table) => {
                for cell in &mut table.cells {
                    for para in &mut cell.paragraphs {
                        convert_ole_pictures_in_controls(&mut para.controls, ole_ids);
                    }
                }
                if let Some(ref mut caption) = table.caption {
                    for para in &mut caption.paragraphs {
                        convert_ole_pictures_in_controls(&mut para.controls, ole_ids);
                    }
                }
            }
            Control::Header(h) => {
                for para in &mut h.paragraphs {
                    convert_ole_pictures_in_controls(&mut para.controls, ole_ids);
                }
            }
            Control::Footer(f) => {
                for para in &mut f.paragraphs {
                    convert_ole_pictures_in_controls(&mut para.controls, ole_ids);
                }
            }
            _ => {}
        }
    }
}

fn fixup_hwp3_picture_numbers(doc: &mut crate::model::document::Document) {
    let start = doc.doc_properties.picture_start_num.saturating_sub(1);
    let mut pic_counter: u16 = start;
    for section in &mut doc.sections {
        for para in &mut section.paragraphs {
            assign_pic_numbers_in_controls(&mut para.controls, &mut pic_counter);
        }
    }
}

fn assign_pic_numbers_in_controls(
    controls: &mut [crate::model::control::Control],
    pic_counter: &mut u16,
) {
    use crate::model::control::{AutoNumberType, Control};
    for ctrl in controls.iter_mut() {
        match ctrl {
            Control::Picture(pic) => {
                // HWP3는 캡션 없는 그림도 암묵적 그림 순번에 포함한다.
                // 이 범주를 IR에 명시해 HWP5/HWPX 저장 후에도 같은 개체가 센다.
                pic.common.numbering_type = crate::model::shape::ObjectNumberingType::Picture;
                // HWP5 방출기는 bit 28 원시 비트도 소비한다. 암묵적 범주를
                // 정규화하는 이 경계에서 enum과 같은 PICTURE(001)로 맞춘다.
                pic.common.hwp5_gen_shape_attr_bit28 = false;
                *pic_counter += 1;
                let num = *pic_counter;
                if let Some(ref mut caption) = pic.caption {
                    for para in &mut caption.paragraphs {
                        for cap_ctrl in &mut para.controls {
                            if let Control::AutoNumber(an) = cap_ctrl {
                                if an.number_type == AutoNumberType::Picture {
                                    an.assigned_number = num;
                                }
                            }
                        }
                    }
                }
            }
            Control::Table(table) => {
                for cell in &mut table.cells {
                    for para in &mut cell.paragraphs {
                        assign_pic_numbers_in_controls(&mut para.controls, pic_counter);
                    }
                }
                if let Some(ref mut caption) = table.caption {
                    for para in &mut caption.paragraphs {
                        assign_pic_numbers_in_controls(&mut para.controls, pic_counter);
                    }
                }
            }
            Control::Header(h) => {
                for para in &mut h.paragraphs {
                    assign_pic_numbers_in_controls(&mut para.controls, pic_counter);
                }
            }
            Control::Footer(f) => {
                for para in &mut f.paragraphs {
                    assign_pic_numbers_in_controls(&mut para.controls, pic_counter);
                }
            }
            _ => {}
        }
    }
}

/// V3 머리말/꼬리말 저장 종류·적용 범위를 공통 컨트롤로 옮긴다.
fn hwp3_header_footer_control(
    info: &[u8],
    paragraphs: Vec<crate::model::paragraph::Paragraph>,
) -> crate::model::control::Control {
    use crate::model::header_footer::{Footer, Header, HeaderFooterApply};
    let apply_to = match info.get(9).copied().unwrap_or(0) {
        1 => HeaderFooterApply::Even,
        2 => HeaderFooterApply::Odd,
        _ => HeaderFooterApply::Both,
    };
    if info.get(8).copied().unwrap_or(0) == 1 {
        let mut footer = Footer::default();
        footer.paragraphs = paragraphs;
        footer.apply_to = apply_to;
        // V3 꼬리말은 아래 여백 밴드의 아래끝에 정렬한다. 한컴의 독립
        // 재저장도 BOTTOM으로 정규화한다. 원본에 없는 밴드 높이는 만들지 않는다.
        footer.list_attr = 2 << 21;
        footer.raw_ctrl_extra = info.to_vec();
        crate::model::control::Control::Footer(Box::new(footer))
    } else {
        let mut header = Header::default();
        header.paragraphs = paragraphs;
        header.apply_to = apply_to;
        header.raw_ctrl_extra = info.to_vec();
        crate::model::control::Control::Header(Box::new(header))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::control::Control;
    use crate::model::document::{Document, Section};
    use crate::model::paragraph::Paragraph;
    use std::fs::File;
    use std::io::Read;

    #[test]
    fn open_decompression_hwp3_body_rejects_output_past_limit() {
        use std::io::Write;

        let plain = vec![0_u8; 4096];
        let mut encoder =
            flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::best());
        encoder.write_all(&plain).unwrap();
        let compressed = encoder.finish().unwrap();
        assert!(compressed.len() < 1024);

        assert!(matches!(
            decompress_hwp3_body_limited(&compressed, 1024),
            Err(Hwp3Error::ParseError { .. })
        ));
        assert_eq!(
            decompress_hwp3_body_limited(&compressed, plain.len()).unwrap(),
            plain
        );
    }

    /// [robustness] 손상된 HWP3 의 큰 line_spacing 으로 line-spacing 곱셈
    /// `th * (ratio-100)` 이 i32 오버플로로 패닉하던 회귀(hwp3/mod.rs:3070).
    /// 이제 i64 중간연산이라 패닉 없이 Ok/Err 로 우아하게 끝나야 한다. 패닉하면
    /// 이 테스트가 abort 되어 실패한다.
    #[test]
    fn corrupt_hwp3_line_spacing_does_not_overflow_panic() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/samples/hwp3-sample11.hwp");
        let data = std::fs::read(path).expect("샘플 읽기");
        let mut corrupt = data.clone();
        let pos = corrupt.len() * 10 / 100; // 감사기가 패닉을 재현한 결정적 손상
        corrupt[pos] ^= 0xFF;
        let _ = parse_hwp3(&corrupt); // 결과값 무관 — 패닉만 안 하면 통과
    }

    #[test]
    fn percent_line_spacing_saturates_corrupt_extremes() {
        assert_eq!(hwp3_percent_line_spacing(1_000, 160), 600);
        assert_eq!(hwp3_percent_line_spacing(i32::MAX, i32::MAX), i32::MAX);
        assert_eq!(hwp3_percent_line_spacing(i32::MIN, i32::MAX), i32::MIN);
    }

    /// [#3676] `cold`는 미주 fixup의 부수 효과가 아니라 구역 본문 계약이다.
    /// 미주가 전혀 없는 HWP3에서도 한글 저장본처럼 첫 문단에 단 정의가 하나 있어야 한다.
    #[test]
    fn issue_3676_no_endnote_section_gets_one_initial_column_def() {
        let mut doc = Document {
            sections: vec![Section {
                paragraphs: vec![Paragraph::default()],
                ..Default::default()
            }],
            ..Default::default()
        };

        fixup_hwp3_notes(&mut doc, &Hwp3DocInfo::default());
        let controls = &doc.sections[0].paragraphs[0].controls;
        // [#5542] 구역 첫 문단은 secd → cold 연쇄로 시작한다(HWP5 파서 IR 동형).
        assert!(
            matches!(controls.first(), Some(Control::SectionDef(_))),
            "HWP3 구역 첫 문단은 secd로 시작해야 한다"
        );
        assert!(
            matches!(controls.get(1), Some(Control::ColumnDef(_))),
            "미주가 없어도 HWP3 구역 첫 문단은 secd 뒤 cold가 있어야 한다"
        );
        let char_count_after_first = doc.sections[0].paragraphs[0].char_count;

        // parser fixup이 재적용되어도 이미 존재하는 secd/cold를 중복하지 않고,
        // [#5542] 슬롯 좌표 계상(char_count 전진)도 다시 밀지 않는다(멱등).
        fixup_hwp3_notes(&mut doc, &Hwp3DocInfo::default());
        assert_eq!(
            doc.sections[0].paragraphs[0]
                .controls
                .iter()
                .filter(|control| matches!(control, Control::ColumnDef(_)))
                .count(),
            1
        );
        assert_eq!(
            doc.sections[0].paragraphs[0]
                .controls
                .iter()
                .filter(|control| matches!(control, Control::SectionDef(_)))
                .count(),
            1
        );
        assert_eq!(
            doc.sections[0].paragraphs[0].char_count,
            char_count_after_first
        );
    }

    #[test]
    fn read_hwp3_padding_scaled_preserves_negative_values_without_overflow() {
        let negative_five: [u8; 2] = (-5i16).to_le_bytes();
        assert_eq!(read_hwp3_padding_scaled(&negative_five), -20);
        assert_eq!(read_hwp3_padding_scaled(&30i16.to_le_bytes()), 120);
        assert_eq!(read_hwp3_padding_scaled(&0i16.to_le_bytes()), 0);
    }

    #[test]
    fn read_hwp3_margin_scaled_preserves_large_negative_values_without_overflow_panic() {
        let large_negative: [u8; 2] = (-9000i16).to_le_bytes();
        assert_eq!(read_hwp3_margin_scaled(&large_negative), (-36000i32) as i16);
        assert_eq!(read_hwp3_margin_scaled(&(-100i16).to_le_bytes()), -400);
        assert_eq!(read_hwp3_margin_scaled(&200i16.to_le_bytes()), 800);
        assert_eq!(read_hwp3_margin_scaled(&0i16.to_le_bytes()), 0);
    }

    #[test]
    fn read_hwp3_padding_scaled_preserves_large_negative_values_without_overflow_panic() {
        let large_negative: [u8; 2] = (-9000i16).to_le_bytes();
        assert_eq!(
            read_hwp3_padding_scaled(&large_negative),
            (-36000i32) as i16
        );
        assert_eq!(read_hwp3_padding_scaled(&(-1i16).to_le_bytes()), -4);
    }

    #[test]
    fn test_convert_para_shape_wires_border_connection_into_attr1_bit28() {
        // [#2976] border_connection() 접근자는 있었으나 attr1 bit 28로 배선되지
        // 않아 항상 소실되던 결함의 회귀 테스트.
        let mut hwp3_ps = crate::parser::hwp3::records::Hwp3ParaShape::default();
        hwp3_ps.border_connection = 1;
        let mut doc_tab_defs = Vec::new();
        let ps = convert_para_shape(&hwp3_ps, &mut doc_tab_defs);
        assert_eq!(
            (ps.attr1 >> 28) & 1,
            1,
            "border_connection이 attr1 bit 28로 배선되어야 함"
        );
    }

    #[test]
    fn hwp3_para_spacing_is_x8_for_plain_and_password_documents() {
        // HWP3 문단 metric 은 HWP5 저장 계약에서 모두 ×8이다. [#8304] 한글 97 암호 원본도
        // 같다 — 같은 문서의 한컴 2024 HWP5 변환본(HWP5-nopassword-123456.hwp)은 문단
        // 365개의 앞뒤 간격을 ×8 값으로 저장한다. 흐름 좌표는 그 절반(저장 vpos 스케일)이다.
        let mut hwp3_ps = crate::parser::hwp3::records::Hwp3ParaShape::default();
        hwp3_ps.left_margin = 875;
        hwp3_ps.margin_top = 71;
        hwp3_ps.margin_bottom = 142;

        let mut doc_tab_defs = Vec::new();
        let ps = convert_para_shape(&hwp3_ps, &mut doc_tab_defs);
        assert_eq!(ps.margin_left, 7000, "여백은 line box 계약의 ×8을 유지");
        assert_eq!(ps.spacing_before, 568, "일반 HWP3 문단 앞 간격은 71×8");
        assert_eq!(ps.spacing_after, 1136, "일반 HWP3 문단 뒤 간격은 142×8");
        assert_eq!(
            hwp3_para_flow_spacing(Some(&ps)),
            (284, 568),
            "문단 간격은 저장 vpos와 같은 스케일로 누적해야 한다"
        );

        let password_ps = convert_para_shape_with_layout_contract(&hwp3_ps, &mut Vec::new(), true);
        assert_eq!(
            (password_ps.spacing_before, password_ps.spacing_after),
            (ps.spacing_before, ps.spacing_after),
            "암호 HWP3 문단 앞뒤 간격도 ×8"
        );
        assert_eq!(hwp3_para_flow_spacing(Some(&password_ps)), (284, 568));
    }

    #[test]
    fn hwp3_square_wrap_line_box_keeps_paragraph_insets_and_default_gap() {
        // HWP3 password fixture p1: 그림 x=632, width=2228. HWP5 변환본과
        // 한컴 PDF의 first two lines는 cs=3500, sw=36520이다.
        assert_eq!(
            hwp3_square_wrap_line_box(632, 2228, (3500, 36520), 42520, true),
            Some((3500, 36520))
        );
        // 우측 그림은 같은 문단 좌측 여백에서 시작하고, 그림 앞의 기본 gap만큼
        // 우측 경계를 줄여야 한다.
        assert_eq!(
            hwp3_square_wrap_line_box(30000, 4000, (3500, 36520), 42520, true),
            Some((3500, 25860))
        );
    }

    #[test]
    fn hwp3_negative_indent_normalizes_to_the_first_line_margin() {
        // [#7172] HWP3 은 내어쓰기 문단에서 **후속 줄** 기준 여백을 저장하고,
        // HWP5 `ParaShape.margin_left` 는 **첫 줄** 기준이다. `한글 97 안내문`
        // 3쪽 설명 문단은 margin=2932 hunit · 내어쓰기=-2057 hunit 이고, 한컴
        // 변환 HWP5 는 첫 줄 기준 875 hunit(=7000 HU)을 쓴다.
        //
        // 종전에는 이 정규화를 암호 fixture 에만 걸었다. 암호가 아닌 264쪽 문서를
        // 한컴 변환본과 전 문단 대조하면 `음수 들여쓰기 -> 여백 + 들여쓰기(0 하한)`
        // 이 3,699/3,699 전건 성립하고 반례가 0 이다. `SO-SUEOP` 도 이 정규화로
        // 여백 불일치가 17건 -> 0건이 된다. 곧 일반 규칙이다.
        let mut hwp3_ps = crate::parser::hwp3::records::Hwp3ParaShape::default();
        hwp3_ps.left_margin = 2932;
        hwp3_ps.indent = -2057;

        let ps = convert_para_shape(&hwp3_ps, &mut Vec::new());
        assert_eq!(ps.margin_left, 7000, "첫 줄 기준 (2932-2057) hunit");
        assert_eq!(ps.indent, -16456, "들여쓰기는 그대로 옮긴다");
        assert_eq!(ps.margin_right, 0, "오른쪽 여백은 이 정규화 범위 밖");

        // 암호 경로도 같은 값이어야 한다 — 더 이상 갈리지 않는다.
        let password_ps = convert_para_shape_with_layout_contract(&hwp3_ps, &mut Vec::new(), true);
        assert_eq!(password_ps.margin_left, ps.margin_left);
        assert_eq!(password_ps.indent, ps.indent);

        // 반례: 들여쓰기가 0 이상이면 저장 여백을 그대로 보존한다.
        let mut plain = crate::parser::hwp3::records::Hwp3ParaShape::default();
        plain.left_margin = 2932;
        plain.indent = 1000;
        let plain_ps = convert_para_shape(&plain, &mut Vec::new());
        assert_eq!(
            plain_ps.margin_left, 23456,
            "양수 들여쓰기 문단은 저장 left_margin 을 보존한다"
        );
    }

    #[test]
    fn issue_hwp3_endnote_suffix_char_wires_footnote_bracket_flag() {
        // doc_info offset 110 "각주 옵션" footnote_bracket 이 파싱만 되고 항상 ')' 로
        // 하드코딩되어, 옵션을 끈(footnote_bracket=0) 문서도 미주 번호에 ')' 가 붙던 문제.
        let on = Hwp3DocInfo {
            footnote_bracket: 1,
            ..Default::default()
        };
        assert_eq!(hwp3_default_endnote_shape(&on).suffix_char, ')');

        let off = Hwp3DocInfo::default();
        assert_eq!(hwp3_default_endnote_shape(&off).suffix_char, '\0');
    }

    #[test]
    fn hwp3_maps_footnote_separator_length() {
        // doc_info.footnote_line_width(스펙 offset 111, 각주 분리선 길이 종류)를
        // 파싱만 하고 버리던 기존 버그: section_def.footnote_shape.separator_length 가
        // 값과 무관하게 항상 0(선 없음)으로 남았다.
        // [#7174] 5cm 는 고정 HWPUNIT(종전 14160)이 아니라 OWPML sentinel −1 이다 —
        // 한/글 2020 변환본이 그렇게 적는다(`samples/issue7174/SO-SUEOP-hancom2020.hwpx`
        // 의 `<hp:noteLine length="-1">`).
        assert_eq!(hwp3_footnote_separator_length(0, 9999), -1); // 5cm sentinel
        assert_eq!(hwp3_footnote_separator_length(1, 9000), 3000); // 본문 폭의 1/3
        assert_eq!(hwp3_footnote_separator_length(2, 9000), 9000); // 단 너비
        assert_eq!(hwp3_footnote_separator_length(3, 9000), 0); // 없음
    }

    #[test]
    fn test_hwp3_para_shape_border_fill_maps_border_flag_to_no_lines() {
        // [#3303] V3 문단 모양에는 선 종류 필드가 없어, 한컴 2022는 border=1 을
        // "선 없음"으로 매핑한다(한컴 변환 SO-SUEOP.hwpx: borderFill 4방향 NONE).
        // BorderFill 구조는 생성·참조하되 4방향 선은 None 이어야 한다 —
        // #2995 의 Solid 합성은 42쪽 지문 상자 오렌더의 원인이었다.
        let mut hwp3_ps = crate::parser::hwp3::records::Hwp3ParaShape::default();
        hwp3_ps.border = 1;
        let bf = hwp3_para_shape_border_fill(&hwp3_ps).expect("border_fill 이 생성되어야 함");
        assert!(bf
            .borders
            .iter()
            .all(|b| b.line_type == crate::model::style::BorderLineType::None));
        assert!(bf.fill.solid.is_none());
    }

    #[test]
    fn test_hwp3_para_shape_border_fill_shade_has_fill_without_lines() {
        // [#3303] 음영 경로도 BorderLineType 의 Rust default(Solid) 아티팩트 없이
        // 배경 채움만 배선돼야 한다 — 종전엔 음영 문단 좌우에 세로선이 오렌더됐다
        // (hwp3-sample4 실측).
        let mut hwp3_ps = crate::parser::hwp3::records::Hwp3ParaShape::default();
        hwp3_ps.shade_ratio = 20;
        let bf = hwp3_para_shape_border_fill(&hwp3_ps).expect("border_fill 이 생성되어야 함");
        assert!(bf
            .borders
            .iter()
            .all(|b| b.line_type == crate::model::style::BorderLineType::None));
        assert_eq!(bf.fill.fill_type, crate::model::style::FillType::Solid);
        assert!(bf.fill.solid.is_some());
    }

    #[test]
    fn test_hwp3_para_shape_border_fill_absent_returns_none() {
        // border=0, shade_ratio=0 이면 border_fill 을 만들지 않는다 (기존 동작 유지).
        let hwp3_ps = crate::parser::hwp3::records::Hwp3ParaShape::default();
        assert!(hwp3_para_shape_border_fill(&hwp3_ps).is_none());
    }

    #[test]
    fn hwp3_maps_compressed_flag() {
        // doc_info.compressed != 0 이면 FileHeader.compressed 와 raw_data 플래그 비트가
        // 반영돼야 한다. 종전엔 배선이 없어 항상 false 였다.
        let mut header = crate::model::document::FileHeader {
            raw_data: Some(vec![0u8; crate::parser::header::FILE_HEADER_SIZE]),
            ..Default::default()
        };
        apply_hwp3_compressed_flag(1, &mut header);
        assert!(header.compressed);
        assert_eq!(header.raw_data.unwrap()[36] & 0x01, 0x01);
    }

    #[test]
    fn task3054_hwp3_endnote_separator_below_is_the_hancom_default() {
        // [Task #3054 → #7174] 위와 같은 축의 "구분선 아래"다. 한/글 2020 변환본의
        // 미주는 각주 값(142 hunit ×4 = 568)이 아니라 **576** 을 적는다
        // (HWPX: endNotePr belowLine="576" · footNotePr belowLine="568").
        let doc_info = Hwp3DocInfo {
            footnote_text_margin: 50,
            ..Default::default()
        };
        let shape = hwp3_default_endnote_shape(&doc_info);
        assert_eq!(shape.note_spacing, 576);

        let default_shape = hwp3_default_endnote_shape(&Hwp3DocInfo::default());
        assert_eq!(default_shape.note_spacing, 576);
    }

    #[test]
    fn test_alloc_record_buf_overflow_returns_err() {
        // [Task #877] garbage length 입력 시 panic 대신 graceful Err 반환.
        // 32-bit WASM 의 RawVec capacity overflow panic 방지 검증.
        let r = alloc_record_buf(HWP3_MAX_RECORD_SIZE + 1);
        assert!(r.is_err());
        let e = r.unwrap_err();
        assert_eq!(e.kind(), std::io::ErrorKind::InvalidData);
        let msg = format!("{}", e);
        assert!(
            msg.contains("HWP3 record") && msg.contains("overflow"),
            "msg was: {msg:?}"
        );

        let r2 = alloc_record_buf(0xDC000000); // sample16 실측 garbage 값 (~3.69 GB)
        assert!(r2.is_err());
    }

    #[test]
    fn test_alloc_record_buf_within_cap_ok() {
        // 정상 범위 길이는 그대로 vec 생성.
        let r = alloc_record_buf(1024);
        assert!(r.is_ok());
        assert_eq!(r.unwrap().len(), 1024);
    }

    #[test]
    fn test_check_record_count_overflow_returns_err() {
        // garbage point_count / cell_count 등을 Vec::with_capacity 전에 가드.
        assert!(check_record_count(HWP3_MAX_RECORD_SIZE + 1).is_err());
        assert!(check_record_count(0xFFFFFFFF).is_err());
        assert!(check_record_count(1024).is_ok());
    }

    #[test]
    fn test_hwp3_field_code_ch5_produces_field_control() {
        // [Task #877 후속] ch==5 필드 코드는 field_data 를 읽고도 IR Field로
        // 배선되지 않고 소실됐다. 8바이트 헤더(dword len=4 + ch2) + 4바이트
        // payload 를 합성해 Control::Field 로 배선되는지 검증.
        let payload = b"ABCD";
        let mut body = Vec::new();
        body.extend_from_slice(&(payload.len() as u32).to_le_bytes()); // header_val1
        body.extend_from_slice(&5u16.to_le_bytes()); // ch2 (close)
        body.extend_from_slice(payload);

        let mut body_cursor = Cursor::new(body.as_slice());
        let mut doc_char_shapes = Vec::new();
        let mut doc_para_shapes = Vec::new();
        let mut doc_border_fills = Vec::new();
        let mut doc_tab_defs = Vec::new();
        let mut pic_name_to_id = std::collections::HashMap::new();
        let para_info = Hwp3ParaInfo {
            follow_prev_para_shape: 0,
            char_count: 10,
            line_count: 1,
            include_char_shape: 0,
            flags: 0,
            special_char_flags: 0,
            style_index: 0,
            rep_char_shape: Default::default(),
            para_shape: None,
        };
        let mut text_string = String::new();
        let mut char_offsets = Vec::new();
        let mut hwp3_char_to_utf16_pos = vec![0u32; 10];
        let mut controls = Vec::new();
        let mut ctrl_data_records = Vec::new();
        let mut para_control_mask: u32 = 0;
        let mut para_title_marks: Vec<crate::model::paragraph::TitleMark> = Vec::new();
        let mut para_tab_extended: Vec<[u16; 7]> = Vec::new();
        let mut scan = Hwp3CharScan {
            text_string: &mut text_string,
            char_offsets: &mut char_offsets,
            hwp3_char_to_utf16_pos: &mut hwp3_char_to_utf16_pos,
            controls: &mut controls,
            ctrl_data_records: &mut ctrl_data_records,
            control_mask: &mut para_control_mask,
            title_marks: &mut para_title_marks,
            tab_extended: &mut para_tab_extended,
            use_decrypted_layout_contract: false,
        };

        parse_object_control_char(
            &mut body_cursor,
            &mut doc_char_shapes,
            &mut doc_para_shapes,
            &mut doc_border_fills,
            &mut doc_tab_defs,
            &mut pic_name_to_id,
            0,
            0,
            0,
            5,
            &para_info,
            0,
            0,
            &mut scan,
        )
        .unwrap();

        assert!(
            controls
                .iter()
                .any(|c| matches!(c, crate::model::control::Control::Field(_))),
            "ch==5 필드 코드가 Control::Field 로 배선되지 않음: {controls:?}"
        );
    }

    #[test]
    fn test_hwp3_field_code_ch5_pushes_exactly_one_control() {
        // [#3050] ch==5 는 개체 디스패치에서 Control::Field 를 push 한 뒤에도
        // tail 캐치올(`else`)로 떨어져 Control::Unknown 을 한 번 더 push 했다.
        // 제어문자 마커 1개당 Control 이 2개가 되어 이후 문자↔컨트롤 정렬이
        // 밀리므로, 정확히 1개만 push 되는지 검증한다.
        let payload = b"ABCD";
        let mut body = Vec::new();
        body.extend_from_slice(&(payload.len() as u32).to_le_bytes()); // header_val1
        body.extend_from_slice(&5u16.to_le_bytes()); // ch2 (close)
        body.extend_from_slice(payload);

        let mut body_cursor = Cursor::new(body.as_slice());
        let mut doc_char_shapes = Vec::new();
        let mut doc_para_shapes = Vec::new();
        let mut doc_border_fills = Vec::new();
        let mut doc_tab_defs = Vec::new();
        let mut pic_name_to_id = std::collections::HashMap::new();
        let para_info = Hwp3ParaInfo {
            follow_prev_para_shape: 0,
            char_count: 10,
            line_count: 1,
            include_char_shape: 0,
            flags: 0,
            special_char_flags: 0,
            style_index: 0,
            rep_char_shape: Default::default(),
            para_shape: None,
        };
        let mut text_string = String::new();
        let mut char_offsets = Vec::new();
        let mut hwp3_char_to_utf16_pos = vec![0u32; 10];
        let mut controls = Vec::new();
        let mut ctrl_data_records = Vec::new();
        let mut para_control_mask: u32 = 0;
        let mut para_title_marks: Vec<crate::model::paragraph::TitleMark> = Vec::new();
        let mut para_tab_extended: Vec<[u16; 7]> = Vec::new();
        let mut scan = Hwp3CharScan {
            text_string: &mut text_string,
            char_offsets: &mut char_offsets,
            hwp3_char_to_utf16_pos: &mut hwp3_char_to_utf16_pos,
            controls: &mut controls,
            ctrl_data_records: &mut ctrl_data_records,
            control_mask: &mut para_control_mask,
            title_marks: &mut para_title_marks,
            tab_extended: &mut para_tab_extended,
            use_decrypted_layout_contract: false,
        };

        parse_object_control_char(
            &mut body_cursor,
            &mut doc_char_shapes,
            &mut doc_para_shapes,
            &mut doc_border_fills,
            &mut doc_tab_defs,
            &mut pic_name_to_id,
            0,
            0,
            0,
            5,
            &para_info,
            0,
            0,
            &mut scan,
        )
        .unwrap();

        assert_eq!(
            controls.len(),
            1,
            "ch==5 마커 1개에 Control 이 1개만 push 돼야 함: {controls:?}"
        );
        assert_eq!(
            ctrl_data_records.len(),
            1,
            "ctrl_data_records 도 controls 와 같은 길이여야 함"
        );
        match &controls[0] {
            crate::model::control::Control::Field(f) => {
                assert_eq!(f.field_type, crate::model::control::FieldType::Unknown);
                assert_eq!(
                    f.command, "ABCD",
                    "필드 세부 정보 원본 바이트가 보존돼야 함"
                );
            }
            other => panic!("Control::Field 가 아님: {other:?}"),
        }
    }

    #[test]
    fn test_hwp3_bookmark_ch6_pushes_exactly_one_control() {
        // [#3524, #3050 동형] ch==6(책갈피, spec §10.2 표 36)는 개체 디스패치에서
        // raw 바이트를 넘기고 tail 에서 공통 Control::Bookmark 를 한 번만 만든다.
        // 종전처럼 디스패치에서 먼저 push 한 뒤 tail 캐치올(`else`)로 떨어지면
        // Control::Unknown 을 한 번 더 push 했다. 제어문자 마커 1개당 Control 이
        // 2개가 되어 이후 문자↔컨트롤 정렬이 밀리므로, 정확히 1개만 push 되고
        // 공통 IR 에 책갈피 이름이 보존되는지 검증한다.
        let mut bookmark_extra = [0u8; 34];
        // 0..32: hchar[16] 책갈피 이름 (널 패딩), 32..34: word 책갈피 종류
        bookmark_extra[..9].copy_from_slice(b"BOOKMARK1");
        bookmark_extra[32..34].copy_from_slice(&1u16.to_le_bytes());

        let mut body = Vec::new();
        body.extend_from_slice(&34u32.to_le_bytes()); // header_val1 = 자료구조 길이
        body.extend_from_slice(&6u16.to_le_bytes()); // ch2 (close)
        body.extend_from_slice(&bookmark_extra);

        let mut body_cursor = Cursor::new(body.as_slice());
        let mut doc_char_shapes = Vec::new();
        let mut doc_para_shapes = Vec::new();
        let mut doc_border_fills = Vec::new();
        let mut doc_tab_defs = Vec::new();
        let mut pic_name_to_id = std::collections::HashMap::new();
        let para_info = Hwp3ParaInfo {
            follow_prev_para_shape: 0,
            char_count: 10,
            line_count: 1,
            include_char_shape: 0,
            flags: 0,
            special_char_flags: 0,
            style_index: 0,
            rep_char_shape: Default::default(),
            para_shape: None,
        };
        let mut text_string = String::new();
        let mut char_offsets = Vec::new();
        let mut hwp3_char_to_utf16_pos = vec![0u32; 10];
        let mut controls = Vec::new();
        let mut ctrl_data_records = Vec::new();
        let mut para_control_mask: u32 = 0;
        let mut para_title_marks: Vec<crate::model::paragraph::TitleMark> = Vec::new();
        let mut para_tab_extended: Vec<[u16; 7]> = Vec::new();
        let mut scan = Hwp3CharScan {
            text_string: &mut text_string,
            char_offsets: &mut char_offsets,
            hwp3_char_to_utf16_pos: &mut hwp3_char_to_utf16_pos,
            controls: &mut controls,
            ctrl_data_records: &mut ctrl_data_records,
            control_mask: &mut para_control_mask,
            title_marks: &mut para_title_marks,
            tab_extended: &mut para_tab_extended,
            use_decrypted_layout_contract: false,
        };

        parse_object_control_char(
            &mut body_cursor,
            &mut doc_char_shapes,
            &mut doc_para_shapes,
            &mut doc_border_fills,
            &mut doc_tab_defs,
            &mut pic_name_to_id,
            0,
            0,
            0,
            6,
            &para_info,
            0,
            0,
            &mut scan,
        )
        .unwrap();

        assert_eq!(
            controls.len(),
            1,
            "ch==6 마커 1개에 Control 이 1개만 push 돼야 함: {controls:?}"
        );
        assert_eq!(
            ctrl_data_records.len(),
            1,
            "ctrl_data_records 도 controls 와 같은 길이여야 함"
        );
        match &controls[0] {
            crate::model::control::Control::Bookmark(bookmark) => {
                assert_eq!(bookmark.name, "BOOKMARK1", "책갈피 이름이 보존돼야 함");
            }
            other => panic!("Control::Bookmark 가 아님: {other:?}"),
        }
    }

    #[test]
    fn test_hwp3_ch15_hidden_comment_pushes_control() {
        // ch=15(숨은 설명)는 nested_paragraphs를 파싱만 하고 Control로 push하지 않던 버그(#3065) 회귀 테스트.
        // 페이로드: info_buf(8B, 0으로 채움) + 빈 문단 리스트 종료자(char_count=0, 총 43B).
        // header_val1(4B) + ch2(2B) + info_buf(8B) + 빈 문단 리스트 종료자(43B).
        let mut body: Vec<u8> = vec![0u8; 6 + 8];
        body.extend_from_slice(&[0u8; 43]);
        let mut cursor = Cursor::new(body.as_slice());

        let mut text_string = String::new();
        let mut char_offsets = Vec::new();
        let mut hwp3_char_to_utf16_pos = vec![0u32; 8];
        let mut controls = Vec::new();
        let mut ctrl_data_records = Vec::new();
        let mut para_control_mask: u32 = 0;
        let mut para_title_marks: Vec<crate::model::paragraph::TitleMark> = Vec::new();
        let mut para_tab_extended: Vec<[u16; 7]> = Vec::new();
        let mut scan = Hwp3CharScan {
            text_string: &mut text_string,
            char_offsets: &mut char_offsets,
            hwp3_char_to_utf16_pos: &mut hwp3_char_to_utf16_pos,
            controls: &mut controls,
            ctrl_data_records: &mut ctrl_data_records,
            control_mask: &mut para_control_mask,
            title_marks: &mut para_title_marks,
            tab_extended: &mut para_tab_extended,
            use_decrypted_layout_contract: false,
        };
        let mut char_shapes = Vec::new();
        let mut para_shapes = Vec::new();
        let mut border_fills = Vec::new();
        let mut tab_defs = Vec::new();
        let mut pic_name_to_id = std::collections::HashMap::new();
        let para_info = Hwp3ParaInfo {
            follow_prev_para_shape: 0,
            char_count: 4,
            line_count: 1,
            include_char_shape: 0,
            flags: 0,
            special_char_flags: 0,
            style_index: 0,
            rep_char_shape: crate::parser::hwp3::records::Hwp3CharShape::default(),
            para_shape: None,
        };

        parse_object_control_char(
            &mut cursor,
            &mut char_shapes,
            &mut para_shapes,
            &mut border_fills,
            &mut tab_defs,
            &mut pic_name_to_id,
            0,
            0,
            0,
            15,
            &para_info,
            0,
            0,
            &mut scan,
        )
        .expect("ch=15 dispatch should succeed");

        assert_eq!(controls.len(), 1);
        assert!(matches!(
            controls[0],
            crate::model::control::Control::HiddenComment(_)
        ));
    }

    #[test]
    fn test_hwp3_page_border_fill_is_always_page_basis() {
        use crate::model::page::{PageBorderBasis, PageBorderUiBasis};

        let doc_info = Hwp3DocInfo {
            border_margin_left: 10,
            border_margin_right: 20,
            border_margin_top: 30,
            border_margin_bottom: 40,
            ..Default::default()
        };
        let pbf = hwp3_page_border_fill(&doc_info, 7);

        assert_eq!(pbf.attr & 0x01, 0x01);
        assert_eq!(pbf.border_fill_id, 7);
        assert_eq!(pbf.spacing_left, 40);
        assert_eq!(pbf.spacing_right, 80);
        assert_eq!(pbf.spacing_top, 120);
        assert_eq!(pbf.spacing_bottom, 160);
        assert_eq!(pbf.basis, PageBorderBasis::BodyBased);
        assert_eq!(pbf.ui_basis, PageBorderUiBasis::Page);

        // [#5196] u16 여백 ×4 가 i16 을 넘어도 패닉하지 않는다.
        let huge = Hwp3DocInfo {
            border_margin_left: u16::MAX,
            border_margin_right: u16::MAX,
            border_margin_top: u16::MAX,
            border_margin_bottom: u16::MAX,
            ..Default::default()
        };
        let huge_pbf = hwp3_page_border_fill(&huge, 1);
        assert_eq!(huge_pbf.spacing_left, i16::MAX);
        assert_eq!(huge_pbf.spacing_right, i16::MAX);
        assert_eq!(huge_pbf.spacing_top, i16::MAX);
        assert_eq!(huge_pbf.spacing_bottom, i16::MAX);
    }

    #[test]
    fn issue_hwp3_hide_empty_line_wires_doc_info_flag() {
        // doc_info offset 122 "빈줄감춤" 이 파싱만 되고 SectionDef.hide_empty_line 으로
        // 배선되지 않던 문제의 회귀 방지.
        let on = Hwp3DocInfo {
            hide_empty_line: 1,
            ..Default::default()
        };
        assert!(hwp3_hide_empty_line(&on));

        let off = Hwp3DocInfo {
            hide_empty_line: 0,
            ..Default::default()
        };
        assert!(!hwp3_hide_empty_line(&off));
    }

    #[test]
    fn task2772_hwp3_endnote_separator_above_is_the_hancom_default() {
        // [Task #2772 → #7174] 종전에는 각주 여백(doc_info.footnote_line_margin)을
        // 미주 `separator_margin_top` 에 배선했다. 한/글 자신의 변환본이 그렇지 않다 —
        // `samples/SO-SUEOP.hwp` 는 각주 여백이 213 hunit(×4 = 852)인데 한/글 2020
        // 변환본의 미주는 852 가 아니라 **864** 이고, HWP5 의 "구분선 위" 슬롯은
        // `separator_margin_bottom` 이다(HWPX: endNotePr aboveLine="864").
        // HWP3 문서 정보에는 미주 전용 여백 필드가 없어 한/글이 기본값을 쓴다.
        let doc_info = Hwp3DocInfo {
            footnote_line_margin: 50,
            ..Default::default()
        };
        let shape = hwp3_default_endnote_shape(&doc_info);
        assert_eq!(shape.separator_margin_bottom, 864);
        assert_eq!(shape.separator_margin_top, 0);

        let default_shape = hwp3_default_endnote_shape(&Hwp3DocInfo::default());
        assert_eq!(default_shape.separator_margin_bottom, 864);
    }

    #[test]
    fn task1692_hwp3_color_index_maps_to_color_ref() {
        assert_eq!(hwp3_color_index_to_color_ref(0), 0x00000000);
        assert_eq!(hwp3_color_index_to_color_ref(1), 0x00FF0000);
        assert_eq!(hwp3_color_index_to_color_ref(2), 0x0000FF00);
        assert_eq!(hwp3_color_index_to_color_ref(3), 0x00FFFF00);
        assert_eq!(hwp3_color_index_to_color_ref(4), 0x000000FF);
        assert_eq!(hwp3_color_index_to_color_ref(5), 0x00FF00FF);
        assert_eq!(hwp3_color_index_to_color_ref(6), 0x0000FFFF);
        assert_eq!(hwp3_color_index_to_color_ref(7), 0x00FFFFFF);
        assert_eq!(hwp3_color_index_to_color_ref(255), 0x00000000);
    }

    #[test]
    fn hwp3_table_cell_shade_uses_the_declared_palette_color() {
        assert_eq!(hwp3_table_cell_shade_color(7, 100), 0x00FF_FFFF);
        assert_eq!(hwp3_table_cell_shade_color(0, 100), 0x0000_0000);
        assert_eq!(hwp3_table_cell_shade_color(6, 10), 0x00E6_FFFF);
    }

    /// [#4155] HWP3 글자 음영 = 팔레트 인덱스(offset 23) × 음영 비율(offset 25).
    ///
    /// 기대값은 추정이 아니라 **같은 원본을 한컴이 HWP5 로 저장한 값**이다
    /// (hwp3-sample16 15%, hwp3-sample5 6%, hwp3-sample11 40%).
    #[test]
    fn hwp3_char_shade_composes_palette_with_ratio() {
        // 비율 0 = 음영 없음. samples/SO-SUEOP.hwp 는 2,511건 전건이 이 경우다.
        assert_eq!(hwp3_char_shade_color(0, 0), None);
        assert_eq!(hwp3_char_shade_color(4, 0), None);

        // 검정 팔레트 × 비율 — 한컴 저장본 실측
        assert_eq!(hwp3_char_shade_color(0, 15), Some(0x00D8_D8D8));
        assert_eq!(hwp3_char_shade_color(0, 6), Some(0x00EF_EFEF));
        assert_eq!(hwp3_char_shade_color(0, 40), Some(0x0099_9999));

        // 경계: 100% 는 팔레트 색 그대로, 흰색(7)은 어느 비율이든 흰색
        assert_eq!(hwp3_char_shade_color(0, 100), Some(0x0000_0000));
        assert_eq!(hwp3_char_shade_color(7, 100), Some(0x00FF_FFFF));
        assert_eq!(hwp3_char_shade_color(7, 50), Some(0x00FF_FFFF));

        // 스펙 범위는 0~100% 다. 범위 밖 값은 100 으로 잠근다.
        assert_eq!(hwp3_char_shade_color(0, 200), Some(0x0000_0000));
    }

    /// [#4155] 비율 0 이면 IR 에 "음영 없음" sentinel 이 남아야 한다 — 검정이 아니다.
    #[test]
    fn convert_char_shape_maps_zero_ratio_to_no_shade_sentinel() {
        let no_shade = crate::parser::hwp3::records::Hwp3CharShape {
            shade_color: 0,
            shade_ratio: 0,
            ..Default::default()
        };
        assert_eq!(
            convert_char_shape(&no_shade).shade_color,
            crate::model::color::NONE,
            "비율 0 은 음영 없음이다. 검정(0)을 쓰면 한컴이 본문을 검정 막대로 덮는다"
        );

        let shaded = crate::parser::hwp3::records::Hwp3CharShape {
            shade_color: 0,
            shade_ratio: 15,
            ..Default::default()
        };
        assert_eq!(convert_char_shape(&shaded).shade_color, 0x00D8_D8D8);
    }

    /// [#4155] `CharShape::default()` 의 음영 sentinel 은 한컴/HWPX/HML 과 같아야 한다.
    #[test]
    fn char_shape_default_shade_is_the_no_color_sentinel() {
        assert_eq!(
            crate::model::style::CharShape::default().shade_color,
            0xFFFF_FFFF,
            "HWPX \"none\"·한/글 HML 4294967295·한컴 HWP5 가 모두 쓰는 값이다"
        );
    }

    #[test]
    fn task2984_hwp3_picture_image_effect_reads_brightness_contrast_effect() {
        // [#2984] offset 339=밝기, 340=명암, 341=그림효과(1=그레이스케일).
        let mut info_buf = vec![0u8; 348];
        info_buf[339] = (-40i8) as u8;
        info_buf[340] = 25u8;
        info_buf[341] = 1u8;
        let (brightness, contrast, effect) = hwp3_picture_image_effect(&info_buf);
        assert_eq!(brightness, -40);
        assert_eq!(contrast, 25);
        assert_eq!(effect, crate::model::image::ImageEffect::GrayScale);
    }

    #[test]
    fn task1692_convert_char_shape_preserves_text_color() {
        let hwp3_cs = crate::parser::hwp3::records::Hwp3CharShape {
            text_color: 1,
            ..Default::default()
        };
        let cs = convert_char_shape(&hwp3_cs);

        assert_eq!(cs.text_color, 0x00FF0000);
    }

    #[test]
    fn convert_char_shape_maps_superscript_and_subscript() {
        // attr 0x20=위첨자, 0x40=아래첨자. 종전엔 매핑이 빠져 항상 false.
        let sup = crate::parser::hwp3::records::Hwp3CharShape {
            attr: 0x20,
            ..Default::default()
        };
        let cs = convert_char_shape(&sup);
        assert!(cs.superscript);
        assert!(!cs.subscript);

        let sub = crate::parser::hwp3::records::Hwp3CharShape {
            attr: 0x40,
            ..Default::default()
        };
        let cs = convert_char_shape(&sub);
        assert!(cs.subscript);
        assert!(!cs.superscript);
    }

    #[test]
    fn hwp3_maps_encrypted_flag() {
        // doc_info.encrypted != 0 이면 FileHeader.encrypted 와 raw_data 플래그 비트가
        // 반영돼야 한다. 종전엔 배선이 없어 항상 false 였다.
        let mut header = crate::model::document::FileHeader {
            raw_data: Some(vec![0u8; crate::parser::header::FILE_HEADER_SIZE]),
            ..Default::default()
        };
        apply_hwp3_encrypted_flag(1, &mut header);
        assert!(header.encrypted);
        assert_eq!(header.raw_data.unwrap()[36] & 0x02, 0x02);
    }

    #[test]
    fn hwp3_maps_page_and_footnote_start_numbers() {
        // HWP3 doc_info 의 쪽 시작 번호 / 각주 시작 번호가 DocProperties 로 매핑돼야
        // 한다. 종전엔 HWP3 파서가 doc_properties 를 전혀 채우지 않아 0 이었다.
        // 정상 문서는 두 값이 1 이므로 0(미매핑) → 1(매핑) 로 red→green.
        let path = "samples/hwp3-sample.hwp";
        if !std::path::Path::new(path).exists() {
            return;
        }
        let mut data = Vec::new();
        File::open(path).unwrap().read_to_end(&mut data).unwrap();
        let doc = parse_hwp3(&data).expect("hwp3-sample parse failed");
        assert_eq!(
            doc.doc_properties.page_start_num, 1,
            "쪽 시작 번호가 doc_info 에서 매핑돼야 함(미매핑 시 0)"
        );
        assert_eq!(
            doc.doc_properties.footnote_start_num, 1,
            "각주 시작 번호가 doc_info 에서 매핑돼야 함(미매핑 시 0)"
        );
    }

    #[test]
    fn convert_char_shape_maps_font_blank() {
        // attr 0x80=글꼴에 어울리는 빈칸 사용. 종전엔 매핑이 빠져 항상 false.
        let hwp3_cs = crate::parser::hwp3::records::Hwp3CharShape {
            attr: 0x80,
            ..Default::default()
        };
        let cs = convert_char_shape(&hwp3_cs);
        assert!(cs.use_font_space);
    }

    /// [#2958] 글자 음영색의 8색 팔레트 매핑이 살아 있는지 본다.
    ///
    /// [#4155] 로 계약이 좁아졌다 — 팔레트 인덱스는 **음영 비율이 0 이 아닐 때만** 색이
    /// 된다. 종전 이 테스트는 비율 0(`Default`)으로 인덱스 1 을 넣고 파랑을 기대했는데,
    /// 그 계약이 곧 결함이었다: 비율 0 은 음영 없음이고, 실문서 다수인 인덱스 0/비율 0 이
    /// 검정 음영으로 저장돼 한컴이 본문을 검정 막대로 덮었다.
    #[test]
    fn task2958_convert_char_shape_preserves_shade_color() {
        let hwp3_cs = crate::parser::hwp3::records::Hwp3CharShape {
            shade_color: 1,
            shade_ratio: 100,
            ..Default::default()
        };
        let cs = convert_char_shape(&hwp3_cs);
        assert_eq!(
            cs.shade_color, 0x00FF0000,
            "비율 100% 면 팔레트 색(1=파랑) 그대로여야 한다"
        );

        // 같은 팔레트라도 비율 0 이면 음영이 아니다 (#4155)
        let unshaded = crate::parser::hwp3::records::Hwp3CharShape {
            shade_color: 1,
            shade_ratio: 0,
            ..Default::default()
        };
        assert_eq!(
            convert_char_shape(&unshaded).shade_color,
            crate::model::color::NONE
        );
    }

    #[test]
    fn task2765_hwp3_toc_mark_does_not_emit_hyphen() {
        // [#2765] HWP3 특수문자 코드 25(제목/표/그림차례 표시, §10.19)는 비가시 표식이므로
        // 하이픈 글리프('-')를 방출하면 안 된다. 종전에는 코드 24(하이픈)와 동일 arm 이라
        // 차례 표식마다 잉여 '-' 가 본문에 삽입되어, 한컴 HWP5 변환본 정답지와 어긋났다.
        //
        // hwp3-sample10.hwp 문단 0.456 은 앞에 차례 표식(코드 25)이 붙은 제목으로,
        // 정답지(hwp3-sample10-hwp5.hwp)의 텍스트는 "SAMPLE: SQL*LOADER SAMPLES PART I".
        let path = "samples/hwp3-sample10.hwp";
        if !std::path::Path::new(path).exists() {
            return; // 샘플 미커밋 환경(예: CI)에서는 skip.
        }
        let mut data = Vec::new();
        File::open(path).unwrap().read_to_end(&mut data).unwrap();
        let doc = parse_hwp3(&data).expect("sample10 parse failed");

        let all_texts: Vec<&str> = doc
            .sections
            .iter()
            .flat_map(|s| s.paragraphs.iter())
            .map(|p| p.text.as_str())
            .collect();

        // 정답지와 동일한 (하이픈 없는) 텍스트가 존재해야 한다.
        assert!(
            all_texts.contains(&"SAMPLE: SQL*LOADER SAMPLES PART I"),
            "차례 표식 뒤 제목이 정답지 텍스트와 일치해야 한다(하이픈 없음)"
        );
        // 잉여 하이픈이 붙은 오염 변형은 존재하면 안 된다.
        assert!(
            !all_texts.contains(&"-SAMPLE: SQL*LOADER SAMPLES PART I"),
            "코드 25 차례 표식이 하이픈 '-' 를 방출하면 안 된다"
        );
    }

    #[test]
    fn test_parse_sample_dump() {
        let mut data = Vec::new();
        let mut f = File::open("samples/hwp3-sample.hwp").unwrap();
        f.read_to_end(&mut data).unwrap();

        let _doc = match parse_hwp3(&data) {
            Ok(doc) => doc,
            Err(e) => {
                println!("Parse error: {:?}", e);
                panic!("Parse failed");
            }
        };
    }

    #[test]
    fn test_hwp3_save_as_hwp5_roundtrip() {
        // HWP3 파일 → DocumentCore → HWP5 직렬화 → 재로드 라운드트립 검증.
        // 검증 항목:
        //   1. 저장된 파일이 HWP5 CFB 포맷 (올바른 시그니처)
        //   2. 재로드 시 오류 없이 성공 (PAGE_DEF 등 필수 레코드 보존)
        //   3. 재로드 후 페이지 수 > 0 (내용이 있음)
        // 주의: HWP3 vpos 기반 레이아웃 → HWP5 리플로우는 페이지 수가 달라질 수 있으므로
        //       페이지 수 일치를 요구하지 않는다.
        use crate::document_core::DocumentCore;
        use crate::parser::{detect_format, FileFormat};
        use std::fs::File;
        use std::io::Read;

        let mut data = Vec::new();
        let mut f = match File::open("samples/hwp3-sample.hwp") {
            Ok(f) => f,
            Err(_) => return, // CI 환경 등 샘플 없으면 스킵
        };
        f.read_to_end(&mut data).unwrap();

        let mut core = DocumentCore::from_bytes(&data).expect("HWP3 load failed");

        let hwp5_bytes = core.export_hwp_with_adapter().expect("HWP5 export failed");

        // 저장된 파일이 HWP5 CFB 포맷인지 확인 (version=5 + CFB 시그니처)
        assert_eq!(
            detect_format(&hwp5_bytes),
            FileFormat::Hwp,
            "saved file must be HWP5 CFB"
        );

        // 재로드 성공 + 내용 있음
        let reloaded = DocumentCore::from_bytes(&hwp5_bytes).expect("HWP5 reload failed");
        assert!(
            reloaded.page_count() > 0,
            "reloaded document must have pages"
        );

        // BinData 보존 확인: 저장된 HWP5에 BIN*.* 스트림이 존재하는지 확인
        // serialize_bin_data의 attr=0 버그가 있으면 BIN*.* 스트림이 누락되어 이미지가 사라진다.
        {
            use crate::parser::cfb_reader::CfbReader;
            let cfb = CfbReader::open(&hwp5_bytes).expect("CFB open failed");
            let bin_streams: Vec<_> = cfb
                .list_streams()
                .into_iter()
                .filter(|n| n.contains("BIN"))
                .collect();
            assert!(
                !bin_streams.is_empty(),
                "saved HWP5 must have BinData/BIN* streams, got none (images lost)"
            );
        }
    }

    // [Task #2844] 스펙 §10.3 표 37: 날짜 형식(ch=7) 컨트롤은 식별 헤더 8바이트를
    // 포함해 전체 84바이트다. 문자 스캔 루프의 디스패치 매치가 ch=7을
    // parse_simple_control_char(6바이트만 소비)로 잘못 보내면, 그 뒤에 오는 실제
    // 본문 텍스트("AAA")가 날짜 형식 문자열의 잔여 바이트로 오인되어 사라진다.
    // 수정 후에는 ch=7이 parse_object_control_char(Task #877의 82바이트 스킵
    // 로직)로 라우팅되어 "AAA"가 온전히 파싱되어야 한다.
    #[test]
    fn task2844_hwp3_date_format_ctrl_does_not_swallow_following_text() {
        let mut body = Vec::new();

        // 문단 정보 (43바이트: follow_prev_para_shape != 0 이므로 para_shape 생략).
        body.push(1u8); // follow_prev_para_shape
        body.extend_from_slice(&7u16.to_le_bytes()); // char_count: ch7(4) + "AAA"(3)
        body.extend_from_slice(&0u16.to_le_bytes()); // line_count = 0 (LineInfo 생략)
        body.push(0u8); // include_char_shape = 0
        body.push(0u8); // flags
        body.extend_from_slice(&0u32.to_le_bytes()); // special_char_flags
        body.push(0u8); // style_index
        body.extend_from_slice(&[0u8; 31]); // rep_char_shape (31바이트)
        assert_eq!(body.len(), 43, "문단 정보 헤더 길이는 43바이트여야 함");

        // ch=7 컨트롤 레코드 (전체 84바이트): open(2, 외부 char 루프에서 소비) +
        // header_val1(4) + ch2(2) + 날짜 형식 문자열(76, 전부 0).
        body.extend_from_slice(&7u16.to_le_bytes()); // 여는 특수 문자 코드
        body.extend_from_slice(&84u32.to_le_bytes()); // header_val1 (예약 dword)
        body.extend_from_slice(&7u16.to_le_bytes()); // 닫는 특수 문자 코드
        body.extend_from_slice(&[0u8; 76]); // 날짜 형식 문자열 (모두 0)

        // 날짜 컨트롤 뒤에 바로 오는 실제 본문: "AAA" (3 hchar).
        for _ in 0..3 {
            body.extend_from_slice(&0x0041u16.to_le_bytes()); // 'A'
        }

        // 문단 리스트 종료를 나타내는 빈 문단 (char_count=0, 총 43바이트).
        body.push(0u8); // follow_prev_para_shape
        body.extend_from_slice(&0u16.to_le_bytes()); // char_count = 0
        body.extend_from_slice(&[0u8; 40]); // Hwp3ParaInfo::read가 요구하는 나머지 40바이트

        let mut body_cursor = Cursor::new(body.as_slice());
        let mut doc_char_shapes = Vec::new();
        let mut doc_para_shapes = Vec::new();
        let mut doc_border_fills = Vec::new();
        let mut doc_tab_defs = Vec::new();
        let mut pic_name_to_id = std::collections::HashMap::new();

        let paragraphs = parse_paragraph_list(
            &mut body_cursor,
            &mut doc_char_shapes,
            &mut doc_para_shapes,
            &mut doc_border_fills,
            &mut doc_tab_defs,
            &mut pic_name_to_id,
            0,
            1000,
            1000,
            false,
        )
        .expect("날짜 형식(ch=7) 컨트롤을 포함한 문단 파싱 실패");

        assert_eq!(
            paragraphs.len(),
            1,
            "빈 종료 문단을 제외하고 문단이 1개여야 함"
        );
        assert!(
            paragraphs[0].text.contains("AAA"),
            "날짜 형식(ch=7) 컨트롤 뒤의 \"AAA\" 본문이 유실됨 (바이트 언더리드로 흡수): {:?}",
            paragraphs[0].text
        );
    }

    /// 메일머지 표시(ch=22) 문단 바디를 만드는 헬퍼.
    /// 스펙 §10.16 표 57: open(2) + kchar array[20] 필드 이름 + close(2) = 24바이트.
    fn build_mail_merge_paragraph(name: &[u8]) -> Vec<u8> {
        let mut body = Vec::new();
        body.push(1u8); // follow_prev_para_shape (문단 모양 생략)
        body.extend_from_slice(&12u16.to_le_bytes()); // char_count: 24바이트 = 12 hchar
        body.extend_from_slice(&0u16.to_le_bytes()); // line_count = 0
        body.push(0u8); // include_char_shape
        body.push(0u8); // flags
        body.extend_from_slice(&0u32.to_le_bytes()); // special_char_flags
        body.push(0u8); // style_index
        body.extend_from_slice(&[0u8; 31]); // rep_char_shape
        assert_eq!(body.len(), 43);

        body.extend_from_slice(&22u16.to_le_bytes()); // 여는 특수 문자 코드
        let mut name_buf = [0u8; 20];
        name_buf[..name.len()].copy_from_slice(name);
        body.extend_from_slice(&name_buf); // 필드 이름 (파일 오프셋 2..22)
        body.extend_from_slice(&22u16.to_le_bytes()); // 닫는 특수 문자 코드

        // 문단 리스트 종료 (빈 문단, 43바이트)
        body.push(0u8);
        body.extend_from_slice(&0u16.to_le_bytes());
        body.extend_from_slice(&[0u8; 40]);
        body
    }

    // 스펙 §10.16 표 57: 메일머지 표시(ch=22)의 필드 이름은 여는 코드 바로 뒤
    // (파일 오프셋 2..22, 즉 추가로 읽은 22바이트 buf 의 [0..20])에 있다.
    // buf[2..22] 로 읽으면 이름 앞 2바이트가 유실되고 닫는 코드(0x0016)가
    // 이름에 혼입된다.
    #[test]
    fn hwp3_mail_merge_field_name_starts_at_offset_zero() {
        let body = build_mail_merge_paragraph(b"MERGEFIELD");
        let mut body_cursor = Cursor::new(body.as_slice());
        let mut doc_char_shapes = Vec::new();
        let mut doc_para_shapes = Vec::new();
        let mut doc_border_fills = Vec::new();
        let mut doc_tab_defs = Vec::new();
        let mut pic_name_to_id = std::collections::HashMap::new();

        let paragraphs = parse_paragraph_list(
            &mut body_cursor,
            &mut doc_char_shapes,
            &mut doc_para_shapes,
            &mut doc_border_fills,
            &mut doc_tab_defs,
            &mut pic_name_to_id,
            0,
            1000,
            1000,
            false,
        )
        .expect("메일머지(ch=22) 컨트롤을 포함한 문단 파싱 실패");

        assert_eq!(paragraphs.len(), 1);
        let field = paragraphs[0]
            .controls
            .iter()
            .find_map(|c| match c {
                crate::model::control::Control::Field(f) => Some(f),
                _ => None,
            })
            .expect("메일머지 Field 컨트롤이 생성되지 않음");
        assert_eq!(
            field.field_type,
            crate::model::control::FieldType::MailMerge
        );
        assert_eq!(
            field.command, "MERGEFIELD",
            "필드 이름이 오프셋 +2 로 어긋나게 읽힘 (앞 2바이트 유실)"
        );
    }

    // 스펙 §10.17 표 58: 글자겹침(ch=23)의 겹칠 글자는 오프셋 2..8 의
    // hchar array[3] (남는 부분 0 패딩)이다. 파서가 이를 IR CharOverlap.chars
    // 에 채워야 겹침 문자가 보존된다 (종전: 항상 빈 Vec → 겹칠 글자 전량 유실).
    #[test]
    fn hwp3_char_overlap_extracts_overlap_chars() {
        let mut body = Vec::new();
        body.push(1u8); // follow_prev_para_shape
        body.extend_from_slice(&5u16.to_le_bytes()); // char_count: 10바이트 = 5 hchar
        body.extend_from_slice(&0u16.to_le_bytes()); // line_count
        body.push(0u8); // include_char_shape
        body.push(0u8); // flags
        body.extend_from_slice(&0u32.to_le_bytes()); // special_char_flags
        body.push(0u8); // style_index
        body.extend_from_slice(&[0u8; 31]); // rep_char_shape
        assert_eq!(body.len(), 43);

        body.extend_from_slice(&23u16.to_le_bytes()); // 여는 특수 문자 코드
        body.extend_from_slice(&0x0041u16.to_le_bytes()); // 겹칠 글자 1: 'A'
        body.extend_from_slice(&0x0042u16.to_le_bytes()); // 겹칠 글자 2: 'B'
        body.extend_from_slice(&0u16.to_le_bytes()); // 겹칠 글자 3: 없음 (0 패딩)
        body.extend_from_slice(&23u16.to_le_bytes()); // 닫는 특수 문자 코드

        // 문단 리스트 종료 (빈 문단, 43바이트)
        body.push(0u8);
        body.extend_from_slice(&0u16.to_le_bytes());
        body.extend_from_slice(&[0u8; 40]);

        let mut body_cursor = Cursor::new(body.as_slice());
        let mut doc_char_shapes = Vec::new();
        let mut doc_para_shapes = Vec::new();
        let mut doc_border_fills = Vec::new();
        let mut doc_tab_defs = Vec::new();
        let mut pic_name_to_id = std::collections::HashMap::new();

        let paragraphs = parse_paragraph_list(
            &mut body_cursor,
            &mut doc_char_shapes,
            &mut doc_para_shapes,
            &mut doc_border_fills,
            &mut doc_tab_defs,
            &mut pic_name_to_id,
            0,
            1000,
            1000,
            false,
        )
        .expect("글자겹침(ch=23) 컨트롤을 포함한 문단 파싱 실패");

        assert_eq!(paragraphs.len(), 1);
        let overlap = paragraphs[0]
            .controls
            .iter()
            .find_map(|c| match c {
                crate::model::control::Control::CharOverlap(co) => Some(co),
                _ => None,
            })
            .expect("CharOverlap 컨트롤이 생성되지 않음");
        assert_eq!(
            overlap.chars,
            vec!['A', 'B'],
            "겹칠 글자(스펙 표 58 오프셋 2..8)가 IR 로 추출되지 않음"
        );
    }

    #[test]
    fn hwp3_floating_paragraph_reference_uses_password_contract_only_when_requested() {
        use crate::model::shape::{HorzRelTo, VertRelTo};

        assert_eq!(
            hwp3_object_reference_position(1, true),
            Some((HorzRelTo::Column, VertRelTo::Para)),
            "암호 HWP3 floating object offset은 paragraph left margin을 다시 더하지 않는다"
        );
        assert_eq!(
            hwp3_object_reference_position(1, false),
            Some((HorzRelTo::Para, VertRelTo::Para)),
            "일반 HWP3는 기존 Para 기준을 보존한다"
        );
        assert_eq!(
            hwp3_object_reference_position(0, false),
            Some((HorzRelTo::Para, VertRelTo::Para))
        );
        assert_eq!(
            hwp3_object_reference_position(2, false),
            Some((HorzRelTo::Page, VertRelTo::Page))
        );
        assert_eq!(
            hwp3_object_reference_position(3, false),
            Some((HorzRelTo::Paper, VertRelTo::Paper))
        );
    }
}
