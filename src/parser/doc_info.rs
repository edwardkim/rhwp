//! DocInfo 스트림 파싱
//!
//! DocInfo 스트림에서 참조 테이블(스타일 객체 목록)을 구축한다.
//! BodyText의 각 요소가 ID(인덱스)로 이 테이블을 참조한다.
//!
//! 파싱 순서:
//! DOCUMENT_PROPERTIES → ID_MAPPINGS → BIN_DATA → FACE_NAME →
//! BORDER_FILL → CHAR_SHAPE → TAB_DEF → PARA_SHAPE → STYLE

use super::byte_reader::ByteReader;
use super::record::Record;
use super::tags;

use crate::model::bin_data::{BinData, BinDataCompression, BinDataStatus, BinDataType};
use crate::model::document::{DocInfo, DocProperties, RawRecord};
use crate::model::style::{
    Alignment, BorderFill, BorderLine, BorderLineType, Bullet, CenterLine, CharShape, DiagonalLine,
    Fill, FillType, Font, GradientFill, ImageFill, ImageFillMode, LineSpacingType, Numbering,
    NumberingHead, ParaShape, SolidFill, Style, TabDef, TabItem, UnderlineType, NUMBERING_LEVELS,
};

/// DocInfo 파싱 에러
#[derive(Debug)]
pub enum DocInfoError {
    RecordError(String),
    ParseError(String),
    IoError(String),
}

impl std::fmt::Display for DocInfoError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DocInfoError::RecordError(e) => write!(f, "DocInfo 레코드 오류: {}", e),
            DocInfoError::ParseError(e) => write!(f, "DocInfo 파싱 오류: {}", e),
            DocInfoError::IoError(e) => write!(f, "DocInfo IO 오류: {}", e),
        }
    }
}

impl std::error::Error for DocInfoError {}

/// ID 매핑 테이블 (각 타입별 개수)
#[derive(Debug, Default)]
struct IdMappings {
    bin_data_count: u32,
    font_counts: [u32; 7], // 한글, 영문, 한자, 일본어, 기타, 기호, 사용자
    border_fill_count: u32,
    char_shape_count: u32,
    tab_def_count: u32,
    numbering_count: u32,
    bullet_count: u32,
    para_shape_count: u32,
    style_count: u32,
    memo_shape_count: u32,
    track_change_count: u32,
    track_change_author_count: u32,
}

/// DocInfo 스트림 파싱
///
/// 압축 해제된 DocInfo 레코드 바이트를 파싱하여 DocInfo, DocProperties를 반환.
pub fn parse_doc_info(data: &[u8]) -> Result<(DocInfo, DocProperties), DocInfoError> {
    let records = Record::read_all(data).map_err(|e| DocInfoError::RecordError(e.to_string()))?;

    let mut doc_info = DocInfo::default();
    let mut doc_props = DocProperties::default();
    let mut id_mappings = IdMappings::default();

    // FACE_NAME 언어 카테고리 추적
    let mut current_lang = 0usize;
    let mut lang_counts_consumed = [0u32; 7];

    // 7개 언어 카테고리 초기화
    doc_info.font_faces = vec![Vec::new(); 7];

    for record in &records {
        match record.tag_id {
            tags::HWPTAG_DOCUMENT_PROPERTIES => {
                doc_props = parse_document_properties(&record.data)?;
            }
            tags::HWPTAG_ID_MAPPINGS => {
                id_mappings = parse_id_mappings(&record.data)?;
                doc_info.bullet_count = id_mappings.bullet_count;
                doc_info.memo_shape_count = id_mappings.memo_shape_count;
                doc_info.track_change_count = id_mappings.track_change_count;
                doc_info.track_change_author_count = id_mappings.track_change_author_count;
            }
            tags::HWPTAG_BIN_DATA => {
                let mut bin_data = parse_bin_data(&record.data)?;
                bin_data.raw_data = Some(record.data.clone());
                doc_info.bin_data_list.push(bin_data);
            }
            tags::HWPTAG_FACE_NAME => {
                let mut font = parse_face_name(&record.data)?;
                font.raw_data = Some(record.data.clone());

                // 현재 언어 카테고리 결정
                while current_lang < 7
                    && lang_counts_consumed[current_lang] >= id_mappings.font_counts[current_lang]
                {
                    current_lang += 1;
                }

                if current_lang < 7 {
                    doc_info.font_faces[current_lang].push(font);
                    lang_counts_consumed[current_lang] += 1;
                }
            }
            tags::HWPTAG_BORDER_FILL => {
                let mut bf = parse_border_fill(&record.data)?;
                bf.raw_data = Some(record.data.clone());
                doc_info.border_fills.push(bf);
            }
            tags::HWPTAG_CHAR_SHAPE => {
                let mut cs = parse_char_shape(&record.data)?;
                cs.raw_data = Some(record.data.clone());
                doc_info.char_shapes.push(cs);
            }
            tags::HWPTAG_TAB_DEF => {
                let mut td = parse_tab_def(&record.data)?;
                td.raw_data = Some(record.data.clone());
                doc_info.tab_defs.push(td);
            }
            tags::HWPTAG_NUMBERING => {
                let mut numbering = parse_numbering(&record.data)?;
                numbering.raw_data = Some(record.data.clone());
                doc_info.numberings.push(numbering);
            }
            tags::HWPTAG_BULLET => {
                let mut bullet = parse_bullet(&record.data)?;
                bullet.raw_data = Some(record.data.clone());
                doc_info.bullets.push(bullet);
            }
            tags::HWPTAG_PARA_SHAPE => {
                let mut ps = parse_para_shape(&record.data, &doc_info.bullets)?;
                ps.raw_data = Some(record.data.clone());
                doc_info.para_shapes.push(ps);
            }
            tags::HWPTAG_STYLE => {
                let mut style = parse_style(&record.data)?;
                style.raw_data = Some(record.data.clone());
                doc_info.styles.push(style);
            }
            // 미지원 태그: 원시 데이터 보존 (라운드트립용)
            _ => {
                // [Issue #6208] 보존은 그대로 두고 인쇄 방식만 **파생**으로 읽는다.
                if record.tag_id == tags::HWPTAG_DOC_DATA {
                    if let Some(pm) = parse_doc_data_print_method(&record.data) {
                        doc_info.print_method = Some(pm);
                    }
                }
                doc_info.extra_records.push(RawRecord {
                    tag_id: record.tag_id,
                    level: record.level,
                    data: record.data.clone(),
                });
            }
        }
    }

    Ok((doc_info, doc_props))
}

// ============================================================
// 개별 레코드 파서
// ============================================================

/// [Issue #6208] `HWPTAG_DOC_DATA` 에서 인쇄 방식(모아 찍기 등)을 읽는다.
///
/// 레코드는 `(u32 key, u32 value)` 8바이트 쌍의 평평한 목록이다(실측 80바이트 = 10쌍).
/// **키 순서는 문서마다 다르므로 인덱스가 아니라 키로 찾는다.** 항목이 없으면 `None`.
///
/// 같은 목록에 `ZoomX`/`ZoomY`(값 100 두 개) 등 다른 인쇄 설정도 함께 들어 있으며,
/// HWPX 는 같은 값을 `settings.xml` 의
/// `<config:config-item name="PrintMethod">` 로 싣는다.
fn parse_doc_data_print_method(data: &[u8]) -> Option<u32> {
    doc_data_value(data, crate::model::document::HWP5_DOC_DATA_KEY_PRINT_METHOD)
}

/// [Issue #10423] `HWPTAG_DOC_DATA` 의 `(u32 key, u32 value)` 목록에서 `key` 의 값을 찾는다.
/// 항목이 없으면 `None`.
pub(crate) fn doc_data_value(data: &[u8], key: u32) -> Option<u32> {
    data.chunks_exact(8)
        .find(|kv| u32::from_le_bytes([kv[0], kv[1], kv[2], kv[3]]) == key)
        .map(|kv| u32::from_le_bytes([kv[4], kv[5], kv[6], kv[7]]))
}

/// `HWPTAG_DOCUMENT_PROPERTIES` 본디 크기(구역 수·시작 번호 6개·캐럿 3개).
const DOCUMENT_PROPERTIES_LEN: usize = 26;
/// 한글 2024 가 열기 암호를 걸어 저장한 문서는 문서 속성 26바이트 앞에 256바이트가 더 붙는다.
const HANGUL2024_PASSWORD_PREFIX_LEN: usize = 256;

/// `HWPTAG_DOCUMENT_PROPERTIES` 레코드 안에서 구역 수(첫 필드)가 시작하는 자리.
///
/// 한글 2024 열기 암호 저장본(`samples/hwp3-sample16-hwp5-2024-password-123456.hwp`)은
/// 레코드가 282바이트이고 뒤 26바이트가 문서 속성이다. 앞 256바이트를 문서 속성으로 읽으면
/// 구역 수 48830·쪽 시작 번호 48830·각주 시작 번호 36542 가 되고, 저장할 때 구역 수와 캐럿을
/// 그 256바이트 위에 덮어쓴다. 파서와 저장기가 이 자리를 함께 쓴다.
pub(crate) fn document_properties_fields_offset(record_len: usize) -> usize {
    if record_len == HANGUL2024_PASSWORD_PREFIX_LEN + DOCUMENT_PROPERTIES_LEN {
        HANGUL2024_PASSWORD_PREFIX_LEN
    } else {
        0
    }
}

fn parse_document_properties(data: &[u8]) -> Result<DocProperties, DocInfoError> {
    // 레코드 원본(`raw_data`)은 앞 256바이트까지 그대로 둔다.
    let mut r = ByteReader::new(&data[document_properties_fields_offset(data.len())..]);
    Ok(DocProperties {
        raw_data: Some(data.to_vec()),
        section_count: r.read_u16().unwrap_or(1),
        page_start_num: r.read_u16().unwrap_or(1),
        footnote_start_num: r.read_u16().unwrap_or(1),
        endnote_start_num: r.read_u16().unwrap_or(1),
        picture_start_num: r.read_u16().unwrap_or(1),
        table_start_num: r.read_u16().unwrap_or(1),
        equation_start_num: r.read_u16().unwrap_or(1),
        caret_list_id: if r.remaining() >= 4 {
            r.read_u32().unwrap_or(0)
        } else {
            0
        },
        caret_para_id: if r.remaining() >= 4 {
            r.read_u32().unwrap_or(0)
        } else {
            0
        },
        caret_char_pos: if r.remaining() >= 4 {
            r.read_u32().unwrap_or(0)
        } else {
            0
        },
    })
}

fn parse_id_mappings(data: &[u8]) -> Result<IdMappings, DocInfoError> {
    let mut r = ByteReader::new(data);
    let mut m = IdMappings::default();

    m.bin_data_count = r.read_u32().unwrap_or(0);
    for i in 0..7 {
        m.font_counts[i] = r.read_u32().unwrap_or(0);
    }
    m.border_fill_count = r.read_u32().unwrap_or(0);
    m.char_shape_count = r.read_u32().unwrap_or(0);
    m.tab_def_count = r.read_u32().unwrap_or(0);
    m.numbering_count = r.read_u32().unwrap_or(0);
    m.bullet_count = r.read_u32().unwrap_or(0);
    m.para_shape_count = r.read_u32().unwrap_or(0);
    m.style_count = r.read_u32().unwrap_or(0);
    // 16번째 필드: MemoShape 개수 (5.0.2.x 이후, 없으면 0)
    m.memo_shape_count = if r.remaining() >= 4 {
        r.read_u32().unwrap_or(0)
    } else {
        0
    };

    m.track_change_count = r.read_u32().unwrap_or(0);
    m.track_change_author_count = r.read_u32().unwrap_or(0);

    Ok(m)
}

fn parse_bin_data(data: &[u8]) -> Result<BinData, DocInfoError> {
    let mut r = ByteReader::new(data);
    let attr = r
        .read_u16()
        .map_err(|e| DocInfoError::IoError(e.to_string()))?;

    let data_type = match attr & 0x000F {
        0 => BinDataType::Link,
        1 => BinDataType::Embedding,
        2 => BinDataType::Storage,
        _ => BinDataType::Link,
    };

    let compression = match (attr >> 4) & 0x0003 {
        0 => BinDataCompression::Default,
        1 => BinDataCompression::Compress,
        2 => BinDataCompression::NoCompress,
        _ => BinDataCompression::Default,
    };

    let status = match (attr >> 8) & 0x0003 {
        0 => BinDataStatus::NotAccessed,
        1 => BinDataStatus::Success,
        2 => BinDataStatus::Error,
        3 => BinDataStatus::Ignored,
        _ => BinDataStatus::NotAccessed,
    };

    let mut bin = BinData {
        raw_data: None,
        attr,
        data_type: data_type.clone(),
        compression,
        status,
        abs_path: None,
        rel_path: None,
        storage_id: 0,
        extension: None,
    };

    match data_type {
        BinDataType::Link => {
            bin.abs_path = r.read_hwp_string().ok();
            bin.rel_path = r.read_hwp_string().ok();
        }
        BinDataType::Embedding | BinDataType::Storage => {
            bin.storage_id = r.read_u16().unwrap_or(0);
            bin.extension = r.read_hwp_string().ok();
        }
    }

    Ok(bin)
}

pub(crate) fn parse_face_name(data: &[u8]) -> Result<Font, DocInfoError> {
    let mut r = ByteReader::new(data);
    let attr = r.read_u8().unwrap_or(0);

    let name = r
        .read_hwp_string()
        .map_err(|e| DocInfoError::IoError(e.to_string()))?;

    let subst_font = if attr & 0x80 != 0 {
        let font_type = r.read_u8().unwrap_or(0);
        r.read_hwp_string()
            .ok()
            .map(|face| crate::model::style::SubstFont {
                face,
                font_type,
                ..Default::default()
            })
    } else {
        None
    };
    // HWP table 19's alternative face has its own type byte. Normalize it at
    // this producer so layout, paint and HWPX save consume the same fallback.
    // Keep the existing alt_name API; HWP3 uses that field for source identity.
    let alt_name = subst_font.as_ref().map(|font| font.face.clone());

    let type_info = if attr & 0x40 != 0 {
        let mut bytes = [0u8; 10];
        let mut ok = true;
        for b in &mut bytes {
            if let Ok(value) = r.read_u8() {
                *b = value;
            } else {
                ok = false;
                break;
            }
        }
        ok.then_some(bytes)
    } else {
        None
    };

    let default_name = if attr & 0x20 != 0 {
        r.read_hwp_string().ok()
    } else {
        None
    };

    Ok(Font {
        raw_data: None,
        name,
        alt_type: attr & 0x03,
        is_embedded: false,
        bin_item_id_ref: String::new(),
        resolved_bin_data_id: None,
        alt_name,
        type_info,
        default_name,
        subst_font,
        native_program: None,
    })
}

fn parse_border_fill(data: &[u8]) -> Result<BorderFill, DocInfoError> {
    let mut r = ByteReader::new(data);
    let attr = r.read_u16().unwrap_or(0);

    // HWP 실제 바이너리: 인터리브 형식 (각 테두리별 종류+굵기+색상 반복)
    // 순서: 좌, 우, 상, 하 × (종류 1바이트 + 굵기 1바이트 + 색상 4바이트)
    let mut borders = [BorderLine::default(); 4];

    for i in 0..4 {
        let line_type_val = r.read_u8().unwrap_or(0);
        borders[i].width = r.read_u8().unwrap_or(0);
        borders[i].color = r.read_color_ref().unwrap_or(0);
        borders[i].line_type = match line_type_val {
            0 => BorderLineType::None,
            1 => BorderLineType::Solid,
            2 => BorderLineType::Dash,
            3 => BorderLineType::Dot,
            4 => BorderLineType::DashDot,
            5 => BorderLineType::DashDotDot,
            6 => BorderLineType::LongDash,
            7 => BorderLineType::Circle,
            8 => BorderLineType::Double,
            9 => BorderLineType::ThinThickDouble,
            10 => BorderLineType::ThickThinDouble,
            11 => BorderLineType::ThinThickThinTriple,
            12 => BorderLineType::Wave,
            13 => BorderLineType::DoubleWave,
            14 => BorderLineType::Thick3D,
            15 => BorderLineType::Thick3DReverse,
            16 => BorderLineType::Thin3D,
            17 => BorderLineType::Thin3DReverse,
            _ => BorderLineType::Solid,
        };
    }

    // 대각선
    let diagonal = DiagonalLine {
        diagonal_type: r.read_u8().unwrap_or(0),
        width: r.read_u8().unwrap_or(0),
        color: r.read_color_ref().unwrap_or(0),
    };

    // 채우기
    let fill = parse_fill(&mut r);

    Ok(BorderFill {
        raw_data: None,
        attr,
        borders,
        diagonal,
        center_line: CenterLine::from_hwp_attr(attr),
        fill,
        three_d: false,
        // bit13의 중심선 문맥에서는 bit10이 방향 표현에 사용된다.
        break_cell_separate_line: attr & (1 << 10) != 0 && attr & (1 << 13) == 0,
    })
}

pub(crate) fn parse_fill(r: &mut ByteReader) -> Fill {
    let fill_type_val = r.read_u32().unwrap_or(0);

    // fill_type_val은 비트마스크: bit0=Solid, bit1=Image, bit2=Gradient

    let mut fill = Fill {
        fill_type: FillType::None,
        solid: None,
        gradient: None,
        image: None,
        alpha: 0,
    };

    if fill_type_val == 0 {
        // 채우기 없음: hwplib 레퍼런스에서 4바이트 추가 skip
        let _ = r.skip(4);
        return fill;
    }

    // bit 0: 단색 채우기
    if fill_type_val & 0x01 != 0 {
        fill.fill_type = FillType::Solid;
        fill.solid = Some(SolidFill {
            background_color: r.read_color_ref().unwrap_or(0xFFFFFF),
            pattern_color: r.read_color_ref().unwrap_or(0),
            pattern_type: r.read_i32().unwrap_or(-1),
        });
    }

    // bit 2: 그라데이션 채우기
    // 참고: HWP 스펙 문서에 필드 크기 오류 있음 (레퍼런스 구현 기준 수정)
    // - kind: u8 (스펙은 INT16), angle/center_x/center_y/step/count: u32 (스펙은 INT16)
    if fill_type_val & 0x04 != 0 {
        fill.fill_type = FillType::Gradient; // Gradient가 Solid보다 우선
        let gtype = r.read_u8().unwrap_or(1) as i16;
        let angle = r.read_u32().unwrap_or(0) as i16;
        let cx = r.read_u32().unwrap_or(50) as i16;
        let cy = r.read_u32().unwrap_or(50) as i16;
        let blur = r.read_u32().unwrap_or(0) as i16;
        let count = r.read_u32().unwrap_or(2).min(64) as usize;

        // change_points: count > 2일 때만 count개의 i32 읽음
        let mut positions = Vec::new();
        if count > 2 {
            for _ in 0..count {
                positions.push(r.read_i32().unwrap_or(0));
            }
        }

        // 색상 배열: count개의 ColorRef
        let mut colors = Vec::with_capacity(count);
        for _ in 0..count {
            colors.push(r.read_color_ref().unwrap_or(0));
        }

        fill.gradient = Some(GradientFill {
            gradient_type: gtype,
            angle,
            center_x: cx,
            center_y: cy,
            blur,
            step_center: 0,
            colors,
            positions,
        });
    }

    // bit 1: 이미지 채우기
    if fill_type_val & 0x02 != 0 {
        fill.fill_type = FillType::Image;
        let mode_val = r.read_u8().unwrap_or(0);
        fill.image = Some(ImageFill {
            fill_mode: match mode_val {
                0 => ImageFillMode::TileAll,
                1 => ImageFillMode::TileHorzTop,
                2 => ImageFillMode::TileHorzBottom,
                3 => ImageFillMode::TileVertLeft,
                4 => ImageFillMode::TileVertRight,
                5 => ImageFillMode::FitToSize,
                6 => ImageFillMode::Center,
                7 => ImageFillMode::CenterTop,
                8 => ImageFillMode::CenterBottom,
                9 => ImageFillMode::LeftCenter,
                10 => ImageFillMode::LeftTop,
                11 => ImageFillMode::LeftBottom,
                12 => ImageFillMode::RightCenter,
                13 => ImageFillMode::RightTop,
                14 => ImageFillMode::RightBottom,
                15 => ImageFillMode::None,
                _ => ImageFillMode::TileAll,
            },
            brightness: r.read_i8().unwrap_or(0),
            contrast: r.read_i8().unwrap_or(0),
            effect: r.read_u8().unwrap_or(0),
            bin_data_id: r.read_u16().unwrap_or(0),
        });
    }

    // 추가 속성 (hwplib ForFillInfo.additionalProperty 참조)
    // DWORD size: 그라데이션이면 1 (blurring center 1바이트), 아니면 0
    let additional_size = r.read_u32().unwrap_or(0) as usize;
    if additional_size > 0 {
        if fill_type_val & 0x04 != 0 {
            // 그라데이션 번짐 정도 중심 (blurring center)
            if let Some(ref mut grad) = fill.gradient {
                grad.step_center = r.read_u8().unwrap_or(0);
            } else {
                let _ = r.read_u8();
            }
        } else {
            let _ = r.skip(additional_size);
        }
    }

    // 미확인 바이트 (hwplib ForFillInfo.unknownBytes 참조)
    // 각 채우기 종류별 1바이트: 채우기 투명도 (alpha)
    // 여러 종류가 동시에 켜져 있으면 각각 1바이트씩 읽으나, 첫 번째를 alpha로 사용
    if fill_type_val & 0x01 != 0 {
        fill.alpha = r.read_u8().unwrap_or(0);
    }
    if fill_type_val & 0x04 != 0 {
        let a = r.read_u8().unwrap_or(0);
        if fill.alpha == 0 {
            fill.alpha = a;
        }
    }
    if fill_type_val & 0x02 != 0 {
        let a = r.read_u8().unwrap_or(0);
        if fill.alpha == 0 {
            fill.alpha = a;
        }
    }

    fill
}

/// [#8423] 파일 버전 5.0.2.4의 글자 모양 취소선 비트 값 1은 취소선이 아니다.
///
/// 같은 70바이트 레코드·같은 `attr`(bit 18-20 = 1, bit 26-29 = 0)를 한/글 2020
/// (11.0.0.9136)이 HWPX로 변환한 결과가 파일 버전에 따라 갈린다.
/// - 5.0.2.4(7.5.12.629·631 저장) 2건: `strikeout shape="NONE"`. 30396 권고문의 독립
///   Print에도 표 숫자 위 선이 없다.
/// - 5.0.2.2(7.0.1.215)·5.0.2.5(7.5.12.674·754) 3건, 5.1.1.0(2024) 1건: `shape="SOLID"`,
///   5.0.2.5 문서의 Print에는 실제 취소선이 있다.
///
/// 확인한 5.0.2.4 경계만 해제하고 원본 `attr`·`raw_data`는 보존한다. 다른 버전과
/// 2 이상의 비트 값은 근거가 없어 기존 판정을 유지한다.
pub(crate) fn apply_v5024_strike_bits(
    char_shapes: &mut [CharShape],
    version: &crate::parser::header::HwpVersion,
) {
    let hangul_2007_5024 = (
        version.major,
        version.minor,
        version.build,
        version.revision,
    ) == (5, 0, 2, 4);
    if !hangul_2007_5024 {
        return;
    }
    for cs in char_shapes {
        if (cs.attr >> 18) & 0x07 == 1 {
            cs.strikethrough = false;
        }
    }
}

fn parse_char_shape(data: &[u8]) -> Result<CharShape, DocInfoError> {
    let mut r = ByteReader::new(data);

    // 폰트 ID (7개 언어)
    let mut font_ids = [0u16; 7];
    for id in font_ids.iter_mut() {
        *id = r.read_u16().unwrap_or(0);
    }

    // 장평 (7개 언어)
    let mut ratios = [100u8; 7];
    for ratio in ratios.iter_mut() {
        *ratio = r.read_u8().unwrap_or(100);
    }

    // 자간 (7개 언어)
    let mut spacings = [0i8; 7];
    for spacing in spacings.iter_mut() {
        *spacing = r.read_i8().unwrap_or(0);
    }

    // 상대 크기 (7개 언어)
    let mut relative_sizes = [100u8; 7];
    for size in relative_sizes.iter_mut() {
        *size = r.read_u8().unwrap_or(100);
    }

    // 글자 위치 (7개 언어)
    let mut char_offsets = [0i8; 7];
    for offset in char_offsets.iter_mut() {
        *offset = r.read_i8().unwrap_or(0);
    }

    let base_size = r.read_i32().unwrap_or(1000); // 기본 10pt (1000 = 10pt * 100)
    let attr = r.read_u32().unwrap_or(0);

    // 그림자 간격 (i8 x 2)
    let shadow_offset_x = r.read_i8().unwrap_or(0);
    let shadow_offset_y = r.read_i8().unwrap_or(0);

    let text_color = r.read_color_ref().unwrap_or(0);
    let underline_color = r.read_color_ref().unwrap_or(0);
    // 읽기 실패 시 "음영 없음". 종전 0xFFFFFF(흰색)도 렌더에선 같지만 저장값이 달랐다 (#4155)
    let shade_color = r.read_color_ref().unwrap_or(crate::model::color::NONE);
    let shadow_color = r.read_color_ref().unwrap_or(0xB2B2B2);

    // 5.0.2.1 이후: 글자 테두리/배경 ID
    let border_fill_id = if r.remaining() >= 2 {
        r.read_u16().unwrap_or(0)
    } else {
        0
    };

    // 5.0.3.0 이후에 저장되는 COLORREF의 0은 검정이다.
    let stored_strike_color = r.read_color_ref().ok();

    // 속성 비트 해석
    let italic = (attr & 0x01) != 0;
    let bold = (attr & 0x02) != 0;

    // hwplib 기준 비트 위치: 8-10=outline, 11-12=shadow, 13=emboss, 14=engrave
    let outline_type = ((attr >> 8) & 0x07) as u8;
    let shadow_type = ((attr >> 11) & 0x03) as u8;
    let emboss = (attr & (1 << 13)) != 0;
    let engrave = (attr & (1 << 14)) != 0;

    // HWP 스펙 표 37: bit 15 = 위첨자, bit 16 = 아래첨자 (개별 플래그)
    let superscript = (attr & (1 << 15)) != 0;
    let subscript = (attr & (1 << 16)) != 0;
    // 밑줄 모양 (bit 4-7, 표 27 선 종류)
    let underline_shape = ((attr >> 4) & 0x0F) as u8;
    // 강조점 종류 (bit 21-24)
    let emphasis_dot = ((attr >> 21) & 0x0F) as u8;
    // 취소선 모양 (bit 26-29, 표 27 선 종류)
    let strike_shape = ((attr >> 26) & 0x0F) as u8;
    // 취소선 여부 (bit 18-20). 비트만으로는 판정할 수 없어 모양 id를 함께 본다.
    let strikethrough =
        (attr >> 18) & 0x07 != 0 && CharShape::is_character_line_shape_id(strike_shape);
    let strike_color = stored_strike_color.unwrap_or(if strikethrough { text_color } else { 0 });
    // #10416 한/글 2024는 CENTER를 위치 2에 기록한다. 같은 위치에 일반 취소선을
    // 복제하기도 하고 선이 없으면 모양 15를 쓴다. 복제본을 별도 밑줄로 노출하면
    // 취소선을 꺼도 선이 남는다. 모양과 색이 독립적인 경우에만 두 속성을 보존한다.
    let position = (attr >> 2) & 3;
    let mirrored_strike = strikethrough
        && (attr >> 18) & 0x07 == 1
        && strike_shape == underline_shape
        && stored_strike_color.is_none_or(|color| color == underline_color);
    let underline_type = if position == 2
        && CharShape::is_character_line_shape_id(underline_shape)
        && !mirrored_strike
    {
        UnderlineType::Center
    } else {
        crate::serializer::hwpx::char_shape_tables::underline_type_from_bits(position)
    };
    // 커닝 여부 (bit 30)
    let kerning = (attr & (1 << 30)) != 0;
    // 글꼴에 어울리는 빈칸 사용 여부 (bit 25)
    let use_font_space = (attr & (1 << 25)) != 0;

    Ok(CharShape {
        text_paint: None,
        raw_data: None,
        font_ids,
        ratios,
        spacings,
        relative_sizes,
        char_offsets,
        base_size,
        attr,
        italic,
        bold,
        underline_type,
        outline_type,
        shadow_type,
        shadow_offset_x,
        shadow_offset_y,
        text_color,
        underline_color,
        shade_color,
        shadow_color,
        border_fill_id,
        strike_color,
        strikethrough,
        subscript,
        superscript,
        emboss,
        engrave,
        emphasis_dot,
        underline_shape,
        strike_shape,
        kerning,
        use_font_space,
    })
}

fn parse_tab_def(data: &[u8]) -> Result<TabDef, DocInfoError> {
    let mut r = ByteReader::new(data);
    let attr = r.read_u32().unwrap_or(0);
    // tab_count 는 파일에서 온 u32 다. 남은 바이트로 실제 담을 수 있는 개수
    // (탭당 4+1+1+2=8바이트)로 상한을 둔다. 종전엔 상한이 없어 아래 루프의
    // remaining()<8 가드가 돌기도 전에 Vec::with_capacity 가 최대 ~34GB 예약을
    // 시도해 OOM abort 로 이어졌다. 정상 파일에선 값이 그대로라 동작 불변.
    let tab_count = (r.read_u32().unwrap_or(0) as usize).min(r.remaining() / 8);

    let mut tabs = Vec::with_capacity(tab_count);
    for _ in 0..tab_count {
        if r.remaining() < 8 {
            break;
        }
        tabs.push(TabItem {
            position: r.read_u32().unwrap_or(0),
            hwpx_case_position_char: false,
            tab_type: r.read_u8().unwrap_or(0),
            fill_type: r.read_u8().unwrap_or(0),
        });
        let _ = r.skip(2); // 예약
    }

    Ok(TabDef {
        raw_data: None,
        attr,
        tabs,
        auto_tab_left: (attr & 0x01) != 0,
        auto_tab_right: (attr & 0x02) != 0,
    })
}

fn parse_para_shape(data: &[u8], bullets: &[Bullet]) -> Result<ParaShape, DocInfoError> {
    let mut r = ByteReader::new(data);
    let mut attr1 = r.read_u32().unwrap_or(0);
    let margin_left = r.read_i32().unwrap_or(0);
    let margin_right = r.read_i32().unwrap_or(0);
    let indent = r.read_i32().unwrap_or(0);
    let spacing_before = r.read_i32().unwrap_or(0);
    let spacing_after = r.read_i32().unwrap_or(0);
    let line_spacing = r.read_i32().unwrap_or(160); // 기본 160%

    // attr1에서 줄간격/정렬 타입 추출 (표 46: 문단 모양 속성1)
    // bit 0~1: 줄 간격 종류
    let line_spacing_type = match attr1 & 0x03 {
        0 => LineSpacingType::Percent,
        1 => LineSpacingType::Fixed,
        2 => LineSpacingType::SpaceOnly,
        3 => LineSpacingType::Minimum,
        _ => LineSpacingType::Percent,
    };

    // bit 2~4: 정렬 방식
    let alignment = match (attr1 >> 2) & 0x07 {
        0 => Alignment::Justify,
        1 => Alignment::Left,
        2 => Alignment::Right,
        3 => Alignment::Center,
        4 => Alignment::Distribute,
        5 => Alignment::Split,
        _ => Alignment::Justify,
    };

    let tab_def_id = r.read_u16().unwrap_or(0);
    let numbering_id = r.read_u16().unwrap_or(0);
    let border_fill_id = r.read_u16().unwrap_or(0);

    let mut border_spacing = [0i16; 4];
    for spacing in border_spacing.iter_mut() {
        *spacing = r.read_i16().unwrap_or(0);
    }

    // 속성2 (5.0.1.7 이상)
    let mut attr2 = if r.remaining() >= 4 {
        r.read_u32().unwrap_or(0)
    } else {
        0
    };

    // #2777 이전 rhwp HWPX 파서는 breakSetting의 keep 계열을 attr2 6-8에
    // 저장했고 HWP5 직렬화는 이를 그대로 기록했다. #9656의 한컴 HWP/HWPX
    // 짝은 체크 글머리표에서 bit 7이 checked임을 확인한다. 해당 글머리표의
    // 체크 문자가 있을 때는 이를 보존하고, 나머지 구규약만 attr1로 이관한다.
    // bit 5는 정본 autoSpaceKrNum으로 유지한다.
    let checkable_bullet = (attr1 >> 23) & 3 == 3
        && numbering_id
            .checked_sub(1)
            .and_then(|id| bullets.get(usize::from(id)))
            .is_some_and(|bullet| bullet.check_bullet_char != '\0');
    let legacy_mask = (1 << 6) | (1 << 8) | if checkable_bullet { 0 } else { 1 << 7 };
    let legacy_break_setting = attr2 & legacy_mask;
    if legacy_break_setting != 0 {
        attr1 |= legacy_break_setting << 11;
        attr2 &= !legacy_mask;
    }

    // 속성3 - 줄 간격 종류 확장 (5.0.2.5 이상)
    let attr3 = if r.remaining() >= 4 {
        r.read_u32().unwrap_or(0)
    } else {
        0
    };

    // 줄 간격 (5.0.2.5 이상)
    let line_spacing_v2 = if r.remaining() >= 4 {
        r.read_u32().unwrap_or(0)
    } else {
        0
    };
    // [#8352] 한/글은 «최소» 줄간격을 5.0.2.5 필드(attr3 종류 3 + `line_spacing_v2`)에만 두고
    // 구 필드에는 비율 100 을 자리표시로 남긴다. 다른 종류는 두 필드가 같다.
    let (line_spacing_type, line_spacing) = if attr3 & 0x1f == 3 {
        (
            LineSpacingType::Minimum,
            i32::try_from(line_spacing_v2).unwrap_or(i32::MAX),
        )
    } else {
        (line_spacing_type, line_spacing)
    };

    // [#2734] 말미 4바이트(payload offset 54~57) = 개요 수준(0~9 = 1수준~10수준).
    // attr1 bit25~27 은 3비트라 한컴이 6 에서 포화시키므로 8~10수준은 이 필드에만 남는다.
    // 종전엔 읽지 않아 8·9·10수준 문단이 모두 7수준(para_level=6)으로 붕괴했다.
    let outline_level_tail = if r.remaining() >= 4 {
        r.read_u32().unwrap_or(0)
    } else {
        0
    };

    let head_type = match (attr1 >> 23) & 0x03 {
        1 => crate::model::style::HeadType::Outline,
        2 => crate::model::style::HeadType::Number,
        3 => crate::model::style::HeadType::Bullet,
        _ => crate::model::style::HeadType::None,
    };
    // [#2734] 두 출처 중 큰 쪽을 취한다. samples 코퍼스 58바이트 레코드 11,913건 전수에서
    // 두 값이 어긋나는 경우는 (a) tail 7~9 / attr1 6(포화) 138건, (b) tail 0 / attr1 1~6 인
    // 단일 파일 9건뿐이라, max 가 (a)에서 8~10수준을 복원하면서 (b)의 기존 동작을 보존한다.
    // tail 이 없는 42/46/54바이트 레코드는 outline_level_tail=0 이라 종전과 동일하다.
    let para_level = (((attr1 >> 25) & 0x07) as u8).max(outline_level_tail.min(9) as u8);

    Ok(ParaShape {
        raw_data: None,
        attr1,
        margin_left,
        margin_right,
        indent,
        spacing_before,
        spacing_after,
        line_spacing,
        alignment,
        line_spacing_type,
        tab_def_id,
        numbering_id,
        border_fill_id,
        border_spacing,
        attr2,
        attr3,
        line_spacing_v2,
        head_type,
        para_level,
        // HWP5 는 breakLatinWord 를 attr1 비트로 갖지만 HWPX 원문 보존 필드는 미사용
        // (None → 직렬화 KEEP_WORD 기본, 기존 동작 유지). (#1986)
        break_latin_word: None,
        // HWP5 원본에는 HWPX 표기 구분이 없다 — switch 형태로 방출한다 (#4898).
        hwpx_plain_para_margin: false,
        hwpx_plain_para_margin_physical: false,
        hwpx_case_line_spacing_char: false,
        hwpx_default_horizontal_margins: None,
    })
}

/// HWPTAG_NUMBERING 파싱 (스펙 표 40: 문단 번호)
fn parse_numbering(data: &[u8]) -> Result<Numbering, DocInfoError> {
    let mut r = ByteReader::new(data);
    let mut numbering = Numbering::default();
    numbering.level_start_numbers = [1; NUMBERING_LEVELS];

    // 수준별(1~7) 문단 머리 정보 + 번호 형식 문자열
    for level in 0..7 {
        read_numbering_level(&mut r, &mut numbering, level);
    }

    // 시작 번호
    numbering.start_number = r.read_u16().unwrap_or(1);

    // 수준별 시작번호 (5.0.2.5 이상, 7회 반복).
    // 5.0.2.5 미만 레코드는 시작 번호에서 끝난다. 한/글은 그 시작 번호를 1수준 시작번호로 쓰고
    // 나머지 수준은 1부터 센다 (#10073).
    if r.remaining() >= 4 {
        for level in 0..7 {
            numbering.level_start_numbers[level] = r.read_u32().unwrap_or(1);
        }
    } else if numbering.start_number > 0 {
        numbering.level_start_numbers[0] = u32::from(numbering.start_number);
    }

    // 한/글 5.1 이상은 8~10수준을 같은 꼴(머리 정보·형식 문자열 3회, 시작 번호 3회)로 덧붙인다.
    // 없는 레코드(5.0.x)의 8~10수준은 형식 없는 빈 수준이다.
    if !r.is_empty() {
        for level in 7..NUMBERING_LEVELS {
            read_numbering_level(&mut r, &mut numbering, level);
        }
        for level in 7..NUMBERING_LEVELS {
            numbering.level_start_numbers[level] = r.read_u32().unwrap_or(1);
        }
    }

    Ok(numbering)
}

/// 번호 정의 한 수준의 문단 머리 정보(표 41: 12바이트)와 번호 형식 문자열.
fn read_numbering_level(r: &mut ByteReader, numbering: &mut Numbering, level: usize) {
    let attr = r.read_u32().unwrap_or(0);
    let width_adjust = r.read_i16().unwrap_or(0);
    let text_distance = r.read_i16().unwrap_or(0);
    let char_shape_id = r.read_u32().unwrap_or(0);

    // 1~10수준 모두 번호 형식의 다섯 비트(甲 = 16 포함)를 보존한다.
    let number_format = ((attr >> 5) & 0x1F) as u8;
    numbering.heads[level] = NumberingHead {
        attr,
        width_adjust,
        text_distance,
        char_shape_id,
        number_format,
    };

    // 번호 형식 문자열 (가변 길이)
    let format_len = r.read_u16().unwrap_or(0) as usize;
    if format_len > 0 {
        let mut format_str = String::new();
        for _ in 0..format_len {
            let ch = r.read_u16().unwrap_or(0);
            if ch > 0 {
                if let Some(c) = char::from_u32(ch as u32) {
                    format_str.push(c);
                }
            }
        }
        numbering.level_formats[level] = format_str;
    }
}

/// HWPTAG_BULLET 파싱 (표 44: 글머리표)
fn parse_bullet(data: &[u8]) -> Result<Bullet, DocInfoError> {
    let mut r = ByteReader::new(data);

    // 문단 머리 정보 (12바이트): attr(4) + width_adjust(2) + text_distance(2) + char_shape_id(4)
    let attr = r.read_u32().unwrap_or(0);
    let width_adjust = r.read_i16().unwrap_or(0);
    let text_distance = r.read_i16().unwrap_or(0);
    let char_shape_id = r.read_u32().unwrap_or(0);

    // 글머리표 문자 (WCHAR, 2바이트)
    let bullet_char_u16 = r.read_u16().unwrap_or(0x2022); // 기본: ●(U+2022)
    let bullet_char = char::from_u32(bullet_char_u16 as u32).unwrap_or('●');

    // 이미지 글머리표 여부 (INT32, 4바이트)
    let image_bullet = r.read_i32().unwrap_or(0);

    // 이미지 글머리 데이터 (4바이트)
    let mut image_data = [0u8; 4];
    for byte in &mut image_data {
        *byte = r.read_u8().unwrap_or(0);
    }

    // 체크 글머리표 문자 (WCHAR, 2바이트)
    // Recent Hancom records store the second byte of the image ID before
    // checkedChar. Keep compatibility with older 24-byte rhwp records.
    if data.len() >= 25 {
        let _ = r.read_u8();
    }
    let check_char_u16 = r.read_u16().unwrap_or(0);
    let check_bullet_char = char::from_u32(check_char_u16 as u32).unwrap_or('\0');

    Ok(Bullet {
        raw_data: None,
        attr,
        width_adjust,
        text_distance,
        char_shape_id,
        bullet_char,
        image_bullet,
        hwpx_image_without_ref: false,
        image_data,
        check_bullet_char,
        raw_para_head: None,
    })
}

fn parse_style(data: &[u8]) -> Result<Style, DocInfoError> {
    let mut r = ByteReader::new(data);

    let local_name = r
        .read_hwp_string()
        .map_err(|e| DocInfoError::IoError(e.to_string()))?;
    let english_name = r
        .read_hwp_string()
        .map_err(|e| DocInfoError::IoError(e.to_string()))?;

    let style_type = r.read_u8().unwrap_or(0);
    let next_style_id = r.read_u8().unwrap_or(0);
    // [Task #1058 후속] HWP5 spec 표 47 정합 — lang_id (INT16, default 1042=한국어)
    let lang_id = r.read_i16().unwrap_or(1042);
    let para_shape_id = r.read_u16().unwrap_or(0);
    let char_shape_id = r.read_u16().unwrap_or(0);
    // [Task #1058 후속] 끝 UINT16 (스펙 미문서화) — 한컴 정답지 STYLE 의 마지막 2 byte zero 흡수.
    let _trailing = r.read_u16().unwrap_or(0);

    Ok(Style {
        raw_data: None,
        local_name,
        english_name,
        style_type,
        next_style_id,
        lang_id,
        para_shape_id,
        char_shape_id,
        lock_form: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_tab_def_bounds_hostile_tab_count() {
        // 악의적 tab_count(0xFFFFFFFF)가 Vec::with_capacity 로 ~34GB 예약을
        // 시도해 OOM abort 되면 안 된다. 남은 바이트 기준으로 상한이 걸려
        // 빈 탭 목록으로 정상 반환해야 한다.
        let data = [0u8, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0xFF];
        let tab_def = parse_tab_def(&data).expect("악성 입력도 graceful 하게 처리");
        assert!(
            tab_def.tabs.is_empty(),
            "남은 바이트가 없으므로 탭은 비어야 함"
        );
    }

    #[test]
    fn face_name_roundtrips_subst_font_as_alt_name() {
        use crate::model::style::SubstFont;
        // HWPX 파서는 대체 글꼴을 subst_font 로 채우고 alt_name 은 None 으로 둔다.
        // HWP5 FACE_NAME 은 alt_name 한 곳에만 담으므로, 직렬화가 두 출처를 합치지
        // 않으면 HWPX→HWP5 저장에서 대체 글꼴이 통째로 사라진다.
        let font = crate::model::style::Font {
            name: "굴림".to_string(),
            alt_name: None,
            subst_font: Some(SubstFont {
                face: "맑은 고딕".to_string(),
                font_type: 1,
                ..Default::default()
            }),
            ..Default::default()
        };

        let bytes = crate::serializer::doc_info::serialize_face_name(&font);
        assert_eq!(
            bytes[0] & 0x80,
            0x80,
            "대체 글꼴 있으면 attr bit7 이 서야 함"
        );

        let parsed = parse_face_name(&bytes).expect("FACE_NAME 재파싱");
        assert_eq!(
            parsed.alt_name.as_deref(),
            Some("맑은 고딕"),
            "subst_font 의 대체 글꼴이 HWP5 왕복에서 보존돼야 함"
        );
    }

    // 레코드 바이트 생성 헬퍼
    fn make_record(tag_id: u16, level: u16, data: &[u8]) -> Vec<u8> {
        let size = data.len() as u32;
        let header = (tag_id as u32) | ((level as u32) << 10) | (size << 20);
        let mut bytes = header.to_le_bytes().to_vec();
        bytes.extend_from_slice(data);
        bytes
    }

    fn make_hwp_string(s: &str) -> Vec<u8> {
        let utf16: Vec<u16> = s.encode_utf16().collect();
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&(utf16.len() as u16).to_le_bytes());
        for c in &utf16 {
            bytes.extend_from_slice(&c.to_le_bytes());
        }
        bytes
    }

    #[test]
    fn test_parse_document_properties() {
        let mut data = Vec::new();
        data.extend_from_slice(&2u16.to_le_bytes()); // section_count
        data.extend_from_slice(&1u16.to_le_bytes()); // page_start_num
        data.extend_from_slice(&1u16.to_le_bytes()); // footnote
        data.extend_from_slice(&1u16.to_le_bytes()); // endnote
        data.extend_from_slice(&1u16.to_le_bytes()); // picture
        data.extend_from_slice(&1u16.to_le_bytes()); // table
        data.extend_from_slice(&1u16.to_le_bytes()); // equation

        let props = parse_document_properties(&data).unwrap();
        assert_eq!(props.section_count, 2);
    }

    #[test]
    fn test_parse_face_name() {
        let mut data = Vec::new();
        data.push(0x00); // attr
        data.extend(make_hwp_string("함초롬바탕"));

        let font = parse_face_name(&data).unwrap();
        assert_eq!(font.name, "함초롬바탕");
        assert_eq!(font.alt_type, 0);
        assert!(font.alt_name.is_none());
    }

    #[test]
    fn test_parse_face_name_with_alt() {
        let mut data = Vec::new();
        data.push(0x80); // attr: alt_name 있음
        data.extend(make_hwp_string("맑은 고딕"));
        data.push(1); // alternate font type
        data.extend(make_hwp_string("Malgun Gothic"));

        let font = parse_face_name(&data).unwrap();
        assert_eq!(font.name, "맑은 고딕");
        assert_eq!(font.alt_name, Some("Malgun Gothic".to_string()));
    }

    #[test]
    fn test_parse_face_name_with_type_info_and_default_name() {
        let mut data = Vec::new();
        data.push(0x61); // TTF + type_info + default font
        data.extend(make_hwp_string("굴림"));
        data.extend([2, 11, 6, 0, 0, 1, 1, 1, 1, 1]);
        data.extend(make_hwp_string("Gulim"));

        let font = parse_face_name(&data).unwrap();
        assert_eq!(font.name, "굴림");
        assert_eq!(font.alt_type, 1);
        assert_eq!(font.type_info, Some([2, 11, 6, 0, 0, 1, 1, 1, 1, 1]));
        assert_eq!(font.default_name, Some("Gulim".to_string()));
    }

    #[test]
    fn test_parse_style() {
        let mut data = Vec::new();
        data.extend(make_hwp_string("바탕글"));
        data.extend(make_hwp_string("Normal"));
        data.push(0); // style_type (paragraph)
        data.push(0); // next_style_id
        data.extend_from_slice(&0u16.to_le_bytes()); // para_shape_id
        data.extend_from_slice(&0u16.to_le_bytes()); // char_shape_id

        let style = parse_style(&data).unwrap();
        assert_eq!(style.local_name, "바탕글");
        assert_eq!(style.english_name, "Normal");
        assert_eq!(style.style_type, 0);
    }

    #[test]
    fn test_parse_bin_data_embedding() {
        let mut data = Vec::new();
        let attr: u16 = 0x0101; // Embedding, Default compression, Success status
        data.extend_from_slice(&attr.to_le_bytes());
        data.extend_from_slice(&1u16.to_le_bytes()); // storage_id
        data.extend(make_hwp_string("jpg"));

        let bin = parse_bin_data(&data).unwrap();
        assert!(matches!(bin.data_type, BinDataType::Embedding));
        assert_eq!(bin.storage_id, 1);
        assert_eq!(bin.extension, Some("jpg".to_string()));
    }

    #[test]
    fn test_parse_char_shape_basic() {
        let mut data = Vec::new();
        // font_ids (7 × u16)
        for _ in 0..7 {
            data.extend_from_slice(&0u16.to_le_bytes());
        }
        // ratios (7 × u8)
        for _ in 0..7 {
            data.push(100);
        }
        // spacings (7 × i8)
        for _ in 0..7 {
            data.push(0);
        }
        // relative_sizes (7 × u8)
        for _ in 0..7 {
            data.push(100);
        }
        // char_offsets (7 × i8)
        for _ in 0..7 {
            data.push(0);
        }
        // base_size
        data.extend_from_slice(&1000i32.to_le_bytes()); // 10pt
                                                        // attr: bold | italic
        data.extend_from_slice(&0x03u32.to_le_bytes());
        // shadow offsets
        data.push(0);
        data.push(0);
        // colors
        data.extend_from_slice(&0x00000000u32.to_le_bytes()); // text_color (black)
        data.extend_from_slice(&0x00000000u32.to_le_bytes()); // underline_color
        data.extend_from_slice(&0x00FFFFFFu32.to_le_bytes()); // shade_color
        data.extend_from_slice(&0x00B2B2B2u32.to_le_bytes()); // shadow_color

        let cs = parse_char_shape(&data).unwrap();
        assert_eq!(cs.base_size, 1000);
        assert!(cs.bold);
        assert!(cs.italic);
        assert_eq!(cs.text_color, 0);
    }

    #[test]
    fn test_parse_char_shape_use_font_space() {
        fn make_data(attr: u32) -> Vec<u8> {
            let mut data = Vec::new();
            for _ in 0..7 {
                data.extend_from_slice(&0u16.to_le_bytes());
            }
            for _ in 0..7 {
                data.push(100);
            }
            for _ in 0..7 {
                data.push(0i8 as u8);
            }
            for _ in 0..7 {
                data.push(100);
            }
            for _ in 0..7 {
                data.push(0i8 as u8);
            }
            data.extend_from_slice(&1000i32.to_le_bytes());
            data.extend_from_slice(&attr.to_le_bytes());
            data.push(0); // shadow_offset_x
            data.push(0); // shadow_offset_y
            data.extend_from_slice(&0u32.to_le_bytes()); // text_color
            data.extend_from_slice(&0u32.to_le_bytes()); // underline_color
            data.extend_from_slice(&0x00FFFFFFu32.to_le_bytes()); // shade_color
            data.extend_from_slice(&0x00B2B2B2u32.to_le_bytes()); // shadow_color
            data
        }

        // bit 25 미설정 → use_font_space=false
        let cs = parse_char_shape(&make_data(0)).unwrap();
        assert!(!cs.use_font_space);

        // bit 25 설정 → use_font_space=true
        let cs = parse_char_shape(&make_data(1 << 25)).unwrap();
        assert!(cs.use_font_space);

        // bit 30 (kerning) 과 bit 25 동시 설정
        let cs = parse_char_shape(&make_data((1 << 30) | (1 << 25))).unwrap();
        assert!(cs.kerning);
        assert!(cs.use_font_space);
    }

    #[test]
    fn test_parse_char_shape_strikethrough() {
        fn make_data(strike_bits: u32, strike_shape: u32) -> Vec<u8> {
            let attr = (strike_bits << 18) | (strike_shape << 26);
            let mut data = Vec::new();
            for _ in 0..7 {
                data.extend_from_slice(&0u16.to_le_bytes());
            }
            for _ in 0..7 {
                data.push(100);
            }
            for _ in 0..7 {
                data.push(0i8 as u8);
            }
            for _ in 0..7 {
                data.push(100);
            }
            for _ in 0..7 {
                data.push(0i8 as u8);
            }
            data.extend_from_slice(&1000i32.to_le_bytes());
            data.extend_from_slice(&attr.to_le_bytes());
            data.push(0); // shadow_offset_x
            data.push(0); // shadow_offset_y
            data.extend_from_slice(&0u32.to_le_bytes()); // text_color
            data.extend_from_slice(&0u32.to_le_bytes()); // underline_color
            data.extend_from_slice(&0x00FFFFFFu32.to_le_bytes()); // shade_color
            data.extend_from_slice(&0x00B2B2B2u32.to_le_bytes()); // shadow_color
            data
        }

        // 취소선 없는 평범한 본문
        assert!(!parse_char_shape(&make_data(0, 0)).unwrap().strikethrough);

        // 한컴이 취소선 없는 문자에 넣는 기본값: 비트는 1, 모양은 placeholder
        assert!(!parse_char_shape(&make_data(1, 15)).unwrap().strikethrough);
        assert!(!parse_char_shape(&make_data(1, 13)).unwrap().strikethrough);

        // 실제 취소선 — 비트가 1이어도 모양이 선 종류면 취소선이다
        let cs = parse_char_shape(&make_data(1, 0)).unwrap();
        assert!(cs.strikethrough);
        assert_eq!(cs.strike_shape, 0);
        assert!(parse_char_shape(&make_data(1, 12)).unwrap().strikethrough);
        assert!(parse_char_shape(&make_data(3, 1)).unwrap().strikethrough);

        // 비트가 0이면 모양과 무관하게 취소선이 아니다
        assert!(!parse_char_shape(&make_data(0, 1)).unwrap().strikethrough);
    }

    #[test]
    fn test_parse_para_shape_basic() {
        let mut data = Vec::new();
        // attr1: Justify (0) + Percent spacing (0)
        data.extend_from_slice(&0x00u32.to_le_bytes());
        data.extend_from_slice(&0i32.to_le_bytes()); // margin_left
        data.extend_from_slice(&0i32.to_le_bytes()); // margin_right
        data.extend_from_slice(&0i32.to_le_bytes()); // indent
        data.extend_from_slice(&0i32.to_le_bytes()); // spacing_before
        data.extend_from_slice(&0i32.to_le_bytes()); // spacing_after
        data.extend_from_slice(&160i32.to_le_bytes()); // line_spacing (160%)
        data.extend_from_slice(&0u16.to_le_bytes()); // tab_def_id
        data.extend_from_slice(&0u16.to_le_bytes()); // numbering_id
        data.extend_from_slice(&0u16.to_le_bytes()); // border_fill_id
                                                     // border_spacing (4 × i16)
        for _ in 0..4 {
            data.extend_from_slice(&0i16.to_le_bytes());
        }

        let ps = parse_para_shape(&data, &[]).unwrap();
        assert_eq!(ps.line_spacing, 160);
        assert!(matches!(ps.alignment, Alignment::Justify));
        assert!(matches!(ps.line_spacing_type, LineSpacingType::Percent));
    }

    /// [#2734] PARA_SHAPE 레코드 바이트 생성 헬퍼.
    ///
    /// `tail` 이 Some 이면 58바이트(말미 개요 수준 4바이트 포함), None 이면 54바이트.
    fn make_para_shape_bytes(attr1: u32, tail: Option<u32>) -> Vec<u8> {
        let mut data = Vec::new();
        data.extend_from_slice(&attr1.to_le_bytes());
        for _ in 0..6 {
            data.extend_from_slice(&0i32.to_le_bytes()); // 여백/들여쓰기/간격/줄간격
        }
        for _ in 0..3 {
            data.extend_from_slice(&0u16.to_le_bytes()); // tab_def/numbering/border_fill id
        }
        for _ in 0..4 {
            data.extend_from_slice(&0i16.to_le_bytes()); // border_spacing
        }
        data.extend_from_slice(&0u32.to_le_bytes()); // attr2
        data.extend_from_slice(&0u32.to_le_bytes()); // attr3
        data.extend_from_slice(&0u32.to_le_bytes()); // line_spacing_v2
        if let Some(t) = tail {
            data.extend_from_slice(&t.to_le_bytes());
        }
        data
    }

    #[test]
    fn para_shape_migrates_identifiable_legacy_break_bits_without_repurposing_bit5() {
        let mut data = make_para_shape_bytes(0, None);
        let legacy_attr2: u32 = (1 << 5) | (1 << 6) | (1 << 8);
        data[42..46].copy_from_slice(&legacy_attr2.to_le_bytes());

        let ps = parse_para_shape(&data, &[]).expect("parse legacy para shape");
        assert_eq!(
            ps.attr1 & ((1 << 17) | (1 << 19)),
            (1 << 17) | (1 << 19),
            "식별 가능한 구 keepWithNext/pageBreakBefore는 attr1로 이관해야 한다"
        );
        assert_eq!(
            ps.attr2 & ((1 << 6) | (1 << 7) | (1 << 8)),
            0,
            "이관한 구규약 비트는 소거해야 한다"
        );
        assert_eq!(
            ps.attr2 & (1 << 5),
            1 << 5,
            "모호한 bit 5는 정본 autoSpaceKrNum으로 유지해야 한다"
        );
    }

    #[test]
    fn para_shape_recovers_outline_level_8_to_10_from_tail() {
        // [#2734] attr1 bit25~27 은 3비트라 한컴이 6 에서 포화시키고 실제 개요 수준은
        // 말미 4바이트에 쓴다. 종전엔 tail 을 읽지 않아 8·9·10수준이 모두 7수준으로 붕괴했다.
        for (tail, expected) in [(7u32, 7u8), (8, 8), (9, 9)] {
            let data = make_para_shape_bytes(6u32 << 25, Some(tail));
            assert_eq!(data.len(), 58);
            let ps = parse_para_shape(&data, &[]).unwrap();
            assert_eq!(
                ps.para_level, expected,
                "tail={tail} 이면 개요 수준 {expected} 로 복원돼야 함(attr1 은 6 에서 포화)"
            );
        }

        // 1~7수준 구간은 두 출처가 일치한다 — 값이 그대로여야 한다.
        for lvl in 0u32..=6 {
            let data = make_para_shape_bytes(lvl << 25, Some(lvl));
            let ps = parse_para_shape(&data, &[]).unwrap();
            assert_eq!(ps.para_level, lvl as u8, "tail=attr1={lvl} 인 정합 레코드");
        }

        // 실측 예외(단일 파일 9건): tail=0 인데 attr1 이 수준을 갖는 형태.
        // 종전 동작(attr1 값)이 그대로 유지돼야 회귀가 아니다.
        for lvl in 1u32..=6 {
            let data = make_para_shape_bytes(lvl << 25, Some(0));
            let ps = parse_para_shape(&data, &[]).unwrap();
            assert_eq!(ps.para_level, lvl as u8, "tail=0/attr1={lvl} → attr1 유지");
        }

        // tail 이 없는 54바이트 레코드는 종전과 동일하게 attr1 만 본다.
        let data = make_para_shape_bytes(3u32 << 25, None);
        assert_eq!(data.len(), 54);
        assert_eq!(parse_para_shape(&data, &[]).unwrap().para_level, 3);
    }

    #[test]
    fn para_shape_edit_path_keeps_outline_level_in_tail() {
        // [#2734] 실제 손실 경로 재현: 개요 수준이 있는 한컴 레코드를 읽어 raw_data 없이
        // 다시 직렬화하는 경로(find_or_create_para_shape → ParaShapeMods::apply_to 가
        // raw_data=None 으로 만든 새 ParaShape)에서 말미 4바이트가 살아남아야 한다.
        // 종전엔 0 리터럴이라 한컴이 읽는 개요 수준 필드가 매번 1수준으로 리셋됐다.
        for lvl in 1u32..=6 {
            let original = make_para_shape_bytes(lvl << 25, Some(lvl));
            let ps = parse_para_shape(&original, &[]).unwrap();
            let resaved = crate::serializer::doc_info::serialize_para_shape(&ps);
            assert_eq!(
                &resaved[54..58],
                &original[54..58],
                "개요 {lvl} 수준 레코드 재직렬화 시 말미 4바이트가 보존돼야 함"
            );
        }
    }

    #[test]
    fn para_shape_outline_level_roundtrips_0_to_9() {
        // [#2734] 개요 수준 전 범위(1~10수준)가 직렬화→재파싱을 통과해야 한다.
        // 종전엔 직렬화가 말미 4바이트를 0 리터럴로 써서 모든 수준이 0(1수준)으로 리셋됐다.
        for lvl in 0u8..=9 {
            let mut ps = parse_para_shape(&make_para_shape_bytes(0, Some(0)), &[]).unwrap();
            ps.para_level = lvl;
            let bytes = crate::serializer::doc_info::serialize_para_shape(&ps);
            assert_eq!(bytes.len(), 58, "58바이트 길이 계약(#1110)은 유지");
            let back = parse_para_shape(&bytes, &[]).unwrap();
            assert_eq!(back.para_level, lvl, "개요 수준 {lvl} 왕복 보존");
        }
    }

    #[test]
    fn test_parse_doc_info_minimal() {
        // 최소 DocInfo: DOCUMENT_PROPERTIES + ID_MAPPINGS
        let mut doc_info_data = Vec::new();

        // DOCUMENT_PROPERTIES
        let mut props_data = Vec::new();
        props_data.extend_from_slice(&1u16.to_le_bytes()); // section_count
        for _ in 0..6 {
            props_data.extend_from_slice(&1u16.to_le_bytes());
        }
        doc_info_data.extend(make_record(
            tags::HWPTAG_DOCUMENT_PROPERTIES,
            0,
            &props_data,
        ));

        // ID_MAPPINGS (모두 0)
        let id_data = vec![0u8; 60]; // 15 × u32
        doc_info_data.extend(make_record(tags::HWPTAG_ID_MAPPINGS, 0, &id_data));

        let (info, props) = parse_doc_info(&doc_info_data).unwrap();
        assert_eq!(props.section_count, 1);
        assert!(info.font_faces[0].is_empty());
        assert!(info.char_shapes.is_empty());
        assert!(info.styles.is_empty());
    }

    #[test]
    fn test_parse_doc_info_with_font() {
        let mut doc_info_data = Vec::new();

        // DOCUMENT_PROPERTIES
        let props_data = vec![0u8; 14];
        doc_info_data.extend(make_record(
            tags::HWPTAG_DOCUMENT_PROPERTIES,
            0,
            &props_data,
        ));

        // ID_MAPPINGS: 한글 폰트 1개
        let mut id_data = vec![0u8; 60];
        // font_counts[0] (한글) = 1 (offset 4)
        id_data[4..8].copy_from_slice(&1u32.to_le_bytes());
        doc_info_data.extend(make_record(tags::HWPTAG_ID_MAPPINGS, 0, &id_data));

        // FACE_NAME
        let mut face_data = Vec::new();
        face_data.push(0x00);
        face_data.extend(make_hwp_string("나눔고딕"));
        doc_info_data.extend(make_record(tags::HWPTAG_FACE_NAME, 0, &face_data));

        let (info, _) = parse_doc_info(&doc_info_data).unwrap();
        assert_eq!(info.font_faces[0].len(), 1);
        assert_eq!(info.font_faces[0][0].name, "나눔고딕");
    }

    #[test]
    fn test_parse_border_fill_interleaved() {
        // HWP 실제 바이너리: 인터리브 형식 (종류+굵기+색상 × 4방향)
        // 모든 테두리: Solid(1), 굵기 인덱스 3(0.2mm), 검정
        let mut data = Vec::new();
        // attr (u16)
        data.extend_from_slice(&0x0000u16.to_le_bytes());
        // 4방향 테두리 (각: 종류 u8 + 굵기 u8 + 색상 COLORREF)
        for _ in 0..4 {
            data.push(1); // 종류: Solid (HWP 스펙: 1=실선)
            data.push(3); // 굵기: 인덱스 3 (0.2mm)
            data.extend_from_slice(&0x00000000u32.to_le_bytes()); // 색상: 검정
        }
        // 대각선: type=0, width=0, color=0
        data.push(0);
        data.push(0);
        data.extend_from_slice(&0x00000000u32.to_le_bytes());
        // 채우기: fill_type = None (0)
        data.extend_from_slice(&0x00000000u32.to_le_bytes());

        let bf = parse_border_fill(&data).unwrap();
        for i in 0..4 {
            assert_eq!(
                bf.borders[i].line_type,
                BorderLineType::Solid,
                "border[{}] should be Solid",
                i
            );
            assert_eq!(bf.borders[i].width, 3, "border[{}] width should be 3", i);
            assert_eq!(
                bf.borders[i].color, 0,
                "border[{}] color should be black",
                i
            );
        }
    }

    #[test]
    fn test_parse_border_fill_none_type() {
        // 종류 0 = 선 없음 (None)
        let mut data = Vec::new();
        data.extend_from_slice(&0x0000u16.to_le_bytes());
        for _ in 0..4 {
            data.push(0); // 종류: None (0)
            data.push(1); // 굵기: 인덱스 1
            data.extend_from_slice(&0x00000000u32.to_le_bytes());
        }
        data.push(0);
        data.push(0);
        data.extend_from_slice(&0x00000000u32.to_le_bytes());
        data.extend_from_slice(&0x00000000u32.to_le_bytes());

        let bf = parse_border_fill(&data).unwrap();
        for i in 0..4 {
            assert_eq!(
                bf.borders[i].line_type,
                BorderLineType::None,
                "border[{}] should be None",
                i
            );
        }
    }

    #[test]
    fn test_parse_border_fill_mixed_types() {
        // 4방향 각각 다른 종류 (인터리브):
        // HWP 스펙: 0=None, 1=Solid, 2=Dash, 3=Dot, 8=Double
        // 좌=Solid(1)/굵기0/빨강, 우=Dash(2)/굵기4/초록, 상=Dot(3)/굵기7/파랑, 하=Double(8)/굵기10/검정
        let mut data = Vec::new();
        // attr (u16)
        data.extend_from_slice(&0x0000u16.to_le_bytes());
        // 좌: Solid(1), 굵기 0, 빨강
        data.push(1);
        data.push(0);
        data.extend_from_slice(&0x000000FFu32.to_le_bytes());
        // 우: Dash(2), 굵기 4, 초록
        data.push(2);
        data.push(4);
        data.extend_from_slice(&0x0000FF00u32.to_le_bytes());
        // 상: Dot(3), 굵기 7, 파랑
        data.push(3);
        data.push(7);
        data.extend_from_slice(&0x00FF0000u32.to_le_bytes());
        // 하: Double(8), 굵기 10, 검정
        data.push(8);
        data.push(10);
        data.extend_from_slice(&0x00000000u32.to_le_bytes());
        // 대각선
        data.push(0);
        data.push(0);
        data.extend_from_slice(&0x00000000u32.to_le_bytes());
        // 채우기: fill_type = None (0)
        data.extend_from_slice(&0x00000000u32.to_le_bytes());

        let bf = parse_border_fill(&data).unwrap();
        assert_eq!(bf.borders[0].line_type, BorderLineType::Solid);
        assert_eq!(bf.borders[1].line_type, BorderLineType::Dash);
        assert_eq!(bf.borders[2].line_type, BorderLineType::Dot);
        assert_eq!(bf.borders[3].line_type, BorderLineType::Double);

        assert_eq!(bf.borders[0].width, 0);
        assert_eq!(bf.borders[1].width, 4);
        assert_eq!(bf.borders[2].width, 7);
        assert_eq!(bf.borders[3].width, 10);

        assert_eq!(bf.borders[0].color, 0x000000FF); // 빨강
        assert_eq!(bf.borders[1].color, 0x0000FF00); // 초록
        assert_eq!(bf.borders[2].color, 0x00FF0000); // 파랑
        assert_eq!(bf.borders[3].color, 0x00000000); // 검정
    }
}
