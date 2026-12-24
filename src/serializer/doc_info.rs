//! DocInfo 스트림 직렬화
//!
//! `parse_doc_info()`의 역방향으로, DocInfo/DocProperties를
//! HWP 레코드 바이너리 스트림으로 변환한다.
//!
//! 직렬화 순서:
//! DOCUMENT_PROPERTIES → ID_MAPPINGS → BIN_DATA → FACE_NAME →
//! BORDER_FILL → CHAR_SHAPE → TAB_DEF → NUMBERING → PARA_SHAPE → STYLE

use super::byte_writer::{char_to_wchar, ByteWriter};
pub use super::char_shape::serialize_char_shape;
use super::record_writer::write_record;

use crate::model::bin_data::{BinData, BinDataCompression, BinDataStatus, BinDataType};
use crate::model::document::{DocInfo, DocProperties};
use crate::model::raw_provenance;
use crate::model::style::{
    BorderFill, BorderLineType, Bullet, CenterLine, FillType, Font, ImageFillMode, Numbering,
    ParaShape, Style, TabDef, NUMBERING_LEVELS,
};
use crate::parser::tags;
use std::borrow::Cow;

/// Borrowed field producers; all variable payload goes through ByteWriter.
enum Payload<'a> {
    DocumentProperties(&'a DocProperties),
    IdMappings(&'a DocInfo),
    BinData(&'a BinData),
    FaceName(&'a Font),
    BorderFill(&'a BorderFill),
    CharShape(&'a crate::model::style::CharShape, bool),
    TabDef(&'a TabDef),
    Numbering(&'a Numbering),
    Bullet(&'a Bullet),
    ParaShape(&'a ParaShape),
    Style(&'a Style),
}
impl super::byte_writer::BinaryProducer for Payload<'_> {
    fn write<W: std::io::Write>(&self, writer: &mut ByteWriter<W>) -> std::io::Result<()> {
        match self {
            Self::DocumentProperties(value) => {
                write_serialize_document_properties_from_model(value, writer)
            }
            Self::IdMappings(value) => write_serialize_id_mappings(value, writer),
            Self::BinData(value) => write_serialize_bin_data(value, writer),
            Self::FaceName(value) => write_serialize_face_name(value, writer),
            Self::BorderFill(value) => write_serialize_border_fill(value, writer),
            Self::CharShape(value, legacy) => {
                super::char_shape::write_char_shape(value, writer, *legacy)
            }
            Self::TabDef(value) => write_serialize_tab_def(value, writer),
            Self::Numbering(value) => write_serialize_numbering(value, writer),
            Self::Bullet(value) => write_serialize_bullet(value, writer),
            Self::ParaShape(value) => write_serialize_para_shape(value, writer),
            Self::Style(value) => write_serialize_style(value, writer),
        }
    }
}

/// DocInfo + DocProperties를 레코드 바이너리 스트림으로 직렬화
pub fn serialize_doc_info(doc_info: &DocInfo, doc_props: &DocProperties) -> Vec<u8> {
    match try_serialize_doc_info(doc_info, doc_props, None, &crate::storage::Unbounded) {
        Ok(bytes) => bytes,
        Err(never) => match never {},
    }
}

pub(crate) fn try_serialize_doc_info<S: crate::storage::Storage>(
    doc_info: &DocInfo,
    doc_props: &DocProperties,
    version: Option<&crate::model::document::HwpVersion>,
    storage: &S,
) -> Result<Vec<u8>, S::Error> {
    // 원본 스트림이 있고 변경되지 않았으면 그대로 반환 (완벽한 라운드트립).
    //
    // [#4493] "변경되지 않았음" 은 dirty 표식만으로 판정하지 않는다 — 공개 모델
    // 필드 직접 변경은 표식을 세우지 않으므로, 파싱 시점에 봉인한 (모델, raw)
    // 다이제스트 쌍과 현재 상태가 둘 다 일치할 때만 통과한다(불일치·raw 교체는
    // 아래 모델 writer 로 재생성). 봉인 계약은 model::raw_provenance 참조.
    if !doc_info.raw_stream_dirty && doc_info.raw_provenance_permits_reuse(doc_props) {
        if let Some(ref raw) = doc_info.raw_stream {
            let mut result = storage.copy_slice(raw)?;
            // 배포용 문서 해제 시 DISTRIBUTE_DOC_DATA 레코드 제거
            if doc_info.distribute_doc_data_removed {
                surgical_remove_records(&mut result, tags::HWPTAG_DISTRIBUTE_DOC_DATA);
            }
            return Ok(result);
        }
    }

    let mut stream = Vec::new();

    // [#4493] 레코드별 raw_data 지름길도 봉인 검증을 거친다 — 스트림이 재생성될
    // 때(공개 모델 직접 변경 등) 변경되지 않은 레코드만 원본 바이트를 재사용하고,
    // 변경된 레코드는 모델 writer 로 다시 쓴다. 봉인이 없는 합성 IR(record_seals
    // 부재)은 종전 계약(무조건 raw 우선)을 유지한다.
    let seals = doc_info.raw_provenance.as_ref().map(|s| &s.record_seals);

    // 1. DOCUMENT_PROPERTIES
    let props_data = match (doc_props.raw_data.as_ref(), seals) {
        (Some(raw), None) => Cow::Borrowed(raw.as_slice()),
        (Some(raw), Some(s)) if s.props == raw_provenance::record_digest(doc_props) => {
            Cow::Borrowed(raw.as_slice())
        }
        _ => Cow::Owned(storage.binary(&Payload::DocumentProperties(doc_props))?),
    };
    super::record_writer::try_append_record(
        &mut stream,
        tags::HWPTAG_DOCUMENT_PROPERTIES,
        0,
        &props_data,
        storage,
    )?;

    // 2. ID_MAPPINGS
    super::record_writer::try_append_record(
        &mut stream,
        tags::HWPTAG_ID_MAPPINGS,
        0,
        &storage.binary(&Payload::IdMappings(doc_info))?,
        storage,
    )?;

    // 레코드 봉인 게이트 — raw_data 가 있고 봉인이 허용할 때만 raw 재사용.
    fn sealed_raw<'a, T: serde::Serialize>(
        record: &'a T,
        raw: &'a Option<Vec<u8>>,
        seals: Option<&[[u8; 32]]>,
        idx: usize,
    ) -> Option<&'a Vec<u8>> {
        raw.as_ref()
            .filter(|_| raw_provenance::record_raw_permitted(seals, idx, record))
    }

    // 3~10: ID_MAPPINGS 하위 레코드 (모두 level 1)
    for (i, bin_data) in doc_info.bin_data_list.iter().enumerate() {
        let data = match sealed_raw(
            bin_data,
            &bin_data.raw_data,
            seals.map(|s| &s.bin_data[..]),
            i,
        ) {
            Some(raw) => Cow::Borrowed(raw.as_slice()),
            None => Cow::Owned(storage.binary(&Payload::BinData(bin_data))?),
        };
        super::record_writer::try_append_record(
            &mut stream,
            tags::HWPTAG_BIN_DATA,
            1,
            &data,
            storage,
        )?;
    }

    for (li, lang_fonts) in doc_info.font_faces.iter().enumerate() {
        let lang_seals = seals.and_then(|s| s.fonts.get(li)).map(|v| &v[..]);
        for (fi, font) in lang_fonts.iter().enumerate() {
            let data = match sealed_raw(font, &font.raw_data, lang_seals, fi) {
                Some(raw) => Cow::Borrowed(raw.as_slice()),
                None => Cow::Owned(storage.binary(&Payload::FaceName(font))?),
            };
            super::record_writer::try_append_record(
                &mut stream,
                tags::HWPTAG_FACE_NAME,
                1,
                &data,
                storage,
            )?;
        }
    }

    for (i, bf) in doc_info.border_fills.iter().enumerate() {
        let data = match sealed_raw(bf, &bf.raw_data, seals.map(|s| &s.border_fills[..]), i) {
            Some(raw) => Cow::Borrowed(raw.as_slice()),
            None => Cow::Owned(storage.binary(&Payload::BorderFill(bf))?),
        };
        super::record_writer::try_append_record(
            &mut stream,
            tags::HWPTAG_BORDER_FILL,
            1,
            &data,
            storage,
        )?;
    }

    let legacy_strike_bit_one =
        version.is_some_and(|v| (v.major, v.minor, v.build, v.revision) == (5, 0, 2, 4));
    for (i, cs) in doc_info.char_shapes.iter().enumerate() {
        let data = match sealed_raw(cs, &cs.raw_data, seals.map(|s| &s.char_shapes[..]), i) {
            Some(raw) => Cow::Borrowed(raw.as_slice()),
            None => Cow::Owned(storage.binary(&Payload::CharShape(cs, legacy_strike_bit_one))?),
        };
        super::record_writer::try_append_record(
            &mut stream,
            tags::HWPTAG_CHAR_SHAPE,
            1,
            &data,
            storage,
        )?;
    }

    for (i, td) in doc_info.tab_defs.iter().enumerate() {
        let data = match sealed_raw(td, &td.raw_data, seals.map(|s| &s.tab_defs[..]), i) {
            Some(raw) => Cow::Borrowed(raw.as_slice()),
            None => Cow::Owned(storage.binary(&Payload::TabDef(td))?),
        };
        super::record_writer::try_append_record(
            &mut stream,
            tags::HWPTAG_TAB_DEF,
            1,
            &data,
            storage,
        )?;
    }

    for (i, numbering) in doc_info.numberings.iter().enumerate() {
        let data = match sealed_raw(
            numbering,
            &numbering.raw_data,
            seals.map(|s| &s.numberings[..]),
            i,
        ) {
            Some(raw) => Cow::Borrowed(raw.as_slice()),
            None => Cow::Owned(storage.binary(&Payload::Numbering(numbering))?),
        };
        super::record_writer::try_append_record(
            &mut stream,
            tags::HWPTAG_NUMBERING,
            1,
            &data,
            storage,
        )?;
    }

    for (i, bullet) in doc_info.bullets.iter().enumerate() {
        let data = match sealed_raw(bullet, &bullet.raw_data, seals.map(|s| &s.bullets[..]), i) {
            Some(raw) => Cow::Borrowed(raw.as_slice()),
            None => Cow::Owned(storage.binary(&Payload::Bullet(bullet))?),
        };
        super::record_writer::try_append_record(
            &mut stream,
            tags::HWPTAG_BULLET,
            1,
            &data,
            storage,
        )?;
    }

    for (i, ps) in doc_info.para_shapes.iter().enumerate() {
        let data = match sealed_raw(ps, &ps.raw_data, seals.map(|s| &s.para_shapes[..]), i) {
            Some(raw) => Cow::Borrowed(raw.as_slice()),
            None => Cow::Owned(storage.binary(&Payload::ParaShape(ps))?),
        };
        super::record_writer::try_append_record(
            &mut stream,
            tags::HWPTAG_PARA_SHAPE,
            1,
            &data,
            storage,
        )?;
    }

    for (i, style) in doc_info.styles.iter().enumerate() {
        let data = match sealed_raw(style, &style.raw_data, seals.map(|s| &s.styles[..]), i) {
            Some(raw) => Cow::Borrowed(raw.as_slice()),
            None => Cow::Owned(storage.binary(&Payload::Style(style))?),
        };
        super::record_writer::try_append_record(
            &mut stream,
            tags::HWPTAG_STYLE,
            1,
            &data,
            storage,
        )?;
    }

    // 미지원 레코드 원본 보존
    for record in &doc_info.extra_records {
        super::record_writer::try_append_record(
            &mut stream,
            record.tag_id,
            record.level,
            &record.data,
            storage,
        )?;
    }

    Ok(stream)
}

// ============================================================
// 개별 레코드 직렬화
// ============================================================

pub fn serialize_document_properties(props: &DocProperties) -> Vec<u8> {
    // raw_data가 있으면 원본 바이트 사용 (라운드트립 보존)
    if let Some(ref raw) = props.raw_data {
        return raw.clone();
    }
    serialize_document_properties_from_model(props)
}

/// [#4493] raw_data 를 무시하고 모델 값으로 DOCUMENT_PROPERTIES 를 쓴다 —
/// 봉인 검증이 "모델이 바뀌었다" 고 판정한 경로 전용.
fn serialize_document_properties_from_model(props: &DocProperties) -> Vec<u8> {
    let mut w = ByteWriter::new();
    write_serialize_document_properties_from_model(props, &mut w).expect("Vec binary writer");
    w.into_bytes()
}

fn write_serialize_document_properties_from_model<W: std::io::Write>(
    props: &DocProperties,
    w: &mut ByteWriter<W>,
) -> std::io::Result<()> {
    w.write_u16(props.section_count)?;
    w.write_u16(props.page_start_num)?;
    w.write_u16(props.footnote_start_num)?;
    w.write_u16(props.endnote_start_num)?;
    w.write_u16(props.picture_start_num)?;
    w.write_u16(props.table_start_num)?;
    w.write_u16(props.equation_start_num)?;
    // 캐럿 위치 정보 (스펙: 전체 26바이트)
    w.write_u32(props.caret_list_id)?;
    w.write_u32(props.caret_para_id)?;
    w.write_u32(props.caret_char_pos)?;
    Ok(())
}

pub fn serialize_id_mappings(doc_info: &DocInfo) -> Vec<u8> {
    let mut w = ByteWriter::new();
    write_serialize_id_mappings(doc_info, &mut w).expect("Vec binary writer");
    w.into_bytes()
}

fn write_serialize_id_mappings<W: std::io::Write>(
    doc_info: &DocInfo,
    w: &mut ByteWriter<W>,
) -> std::io::Result<()> {
    // bin_data_count
    w.write_u32(doc_info.bin_data_list.len() as u32)?;

    // font_counts (7개 언어)
    for lang_idx in 0..7 {
        let count = if lang_idx < doc_info.font_faces.len() {
            doc_info.font_faces[lang_idx].len() as u32
        } else {
            0
        };
        w.write_u32(count)?;
    }

    // border_fill_count
    w.write_u32(doc_info.border_fills.len() as u32)?;
    // char_shape_count
    w.write_u32(doc_info.char_shapes.len() as u32)?;
    // tab_def_count
    w.write_u32(doc_info.tab_defs.len() as u32)?;
    // numbering_count
    w.write_u32(doc_info.numberings.len() as u32)?;
    // bullet_count (파싱된 bullets 배열 크기 우선, 없으면 보존값)
    let bullet_count = if doc_info.bullets.is_empty() {
        doc_info.bullet_count
    } else {
        doc_info.bullets.len() as u32
    };
    w.write_u32(bullet_count)?;
    // para_shape_count
    w.write_u32(doc_info.para_shapes.len() as u32)?;
    // style_count
    w.write_u32(doc_info.styles.len() as u32)?;
    // memo_shape_count (5.0.2.x 이후). 함께 쓰는 MEMO_SHAPE 레코드 수를 적는다. 읽어 둔 개수가
    // 레코드와 어긋난 문서를 그대로 쓰면 한/글이 열지 못한다.
    let memo_shape_count = doc_info
        .extra_records
        .iter()
        .filter(|record| record.tag_id == tags::HWPTAG_MEMO_SHAPE)
        .count();
    w.write_u32(memo_shape_count as u32)?;
    // 한컴의 18개 u32 테이블은 변경 추적 정의 및 작성자 개수도 보존한다.
    w.write_u32(doc_info.track_change_count)?;
    w.write_u32(doc_info.track_change_author_count)?;

    Ok(())
}

pub fn serialize_bin_data(bin_data: &BinData) -> Vec<u8> {
    let mut w = ByteWriter::new();
    write_serialize_bin_data(bin_data, &mut w).expect("Vec binary writer");
    w.into_bytes()
}

fn write_serialize_bin_data<W: std::io::Write>(
    bin_data: &BinData,
    w: &mut ByteWriter<W>,
) -> std::io::Result<()> {
    // Reconstructed records must declare the same kind, compression and
    // status as the typed body and the BinData stream writer. Keep reserved
    // bits; untouched original records are handled by the raw-record gate.
    let kind = match bin_data.data_type {
        BinDataType::Link => 0,
        BinDataType::Embedding => 1,
        BinDataType::Storage => 2,
    };
    let compression = match bin_data.compression {
        BinDataCompression::Default => 0,
        BinDataCompression::Compress => 1,
        BinDataCompression::NoCompress => 2,
    };
    let status = match bin_data.status {
        BinDataStatus::NotAccessed => 0,
        BinDataStatus::Success => 1,
        BinDataStatus::Error => 2,
        BinDataStatus::Ignored => 3,
    };
    w.write_u16((bin_data.attr & !0x033f) | kind | (compression << 4) | (status << 8))?;

    match bin_data.data_type {
        BinDataType::Link => {
            if let Some(ref abs_path) = bin_data.abs_path {
                w.write_hwp_string(abs_path)?;
            } else {
                w.write_hwp_string("")?;
            }
            if let Some(ref rel_path) = bin_data.rel_path {
                w.write_hwp_string(rel_path)?;
            } else {
                w.write_hwp_string("")?;
            }
        }
        BinDataType::Embedding | BinDataType::Storage => {
            w.write_u16(bin_data.storage_id)?;
            if let Some(ref ext) = bin_data.extension {
                w.write_hwp_string(ext)?;
            } else {
                w.write_hwp_string("")?;
            }
        }
    }

    Ok(())
}

/// [#4898] 한글 글꼴 이름 → HWP5 FACE_NAME 의 **기본 글꼴 이름**(default_name) 실측 대응표.
///
/// 한글은 HWP5 로 저장할 때 이 자리에 영문(PostScript) 기본 이름을 함께 싣는다. HWPX 에는
/// 대응 자리가 없어 HWPX→HWP 저장에서 이 값이 통째로 빠지고, 한글이 그 파일을 열 때 글꼴을
/// 이름만으로 찾는다 — 글꼴이 없어 대체가 일어나면 글자 폭이 달라져 줄 수·쪽수가 흔들린다
/// (한글 오라클 실측: 09254 FACE_NAME 33개가 오라클 37~65바이트 vs rhwp 19~23바이트,
/// 차이가 정확히 이 필드였다).
///
/// **표는 실측이다.** 코퍼스의 한컴 저장 `.hwp` 원본 796건에서 `(글꼴 이름, default_name)`
/// 36,351쌍을 모아, 이름별 최빈값이 60% 이상인 것만 담았다(2026-08-16 측정).
/// 한 이름에 값이 갈리는 경우(같은 글꼴의 구·신 PostScript 이름)는 최빈값을 쓴다:
/// `HY헤드라인M` HYHeadLine-Medium 1217 / HYHeadLine M 245 · `HY견고딕` HYGothic-Extra 351 /
/// HYgtrE 126 · `HY견명조` HYMyeongJo-Extra 200 / HYmjrE 68.
/// 라틴 글꼴은 한글도 이름을 그대로 싣는다(Arial→Arial).
const FONT_DEFAULT_NAMES: &[(&str, &str)] = &[
    ("#견고딕", "#Gyeongothic"),
    ("#견명조", "#Gyeonmyeongjo"),
    ("#그래픽", "#Graphic"),
    ("#디나루", "#Dinaru"),
    ("#세고딕", "#Segothic"),
    ("#세나루", "#Senaru"),
    ("#세명조", "#Semyeongjo"),
    ("#신그래픽", "#Singraphic"),
    ("#신디나루", "#Sindinaru"),
    ("#신명조", "#Sinmyeongjo"),
    ("#신문견고", "#Sinmungyeongo"),
    ("#신문태고", "#Sinmuntaego"),
    ("#신문태명", "#Sinmuntaemyeong"),
    ("#신세고딕", "#Sinsegothic"),
    ("#신중명조", "#Sin Jungmyeongjo"),
    ("#신태명조", "#Sintaemyeongjo"),
    ("#중고딕", "#Junggothic"),
    ("#중명조", "#Jungmyeongjo"),
    ("#태고딕", "#Taegothic"),
    ("#태그래픽", "#Taegraphic"),
    ("#태명조", "#Taemyeongjo"),
    ("#태신명조", "#Taesinmyeongjo"),
    ("-윤고딕340", "YDIYGO340"),
    ("08서울남산체 B", "08SeoulNamsan B"),
    ("08서울남산체 EB", "08SeoulNamsan EB"),
    ("08서울남산체 M", "08SeoulNamsan M"),
    ("08서울한강체 L", "08SeoulHangang L"),
    ("08서울한강체 M", "08SeoulHangang M"),
    ("AmeriGarmnd BT", "AmeriGarmnd BT"),
    ("Arial", "Arial"),
    ("Arial Black", "Arial Black"),
    ("Arial Narrow", "Arial Narrow"),
    ("Arial Unicode MS", "Arial Unicode MS"),
    ("Calibri", "Calibri"),
    ("Century", "Century"),
    ("Courier New", "Courier New"),
    ("Garamond", "Garamond"),
    ("HCI Acacia", "HCI Acacia"),
    ("HCI Bellflower", "HCI Bellflower"),
    ("HCI Hollyhock", "HCI Hollyhock"),
    ("HCI Morning Glory", "HCI Morning Glory"),
    ("HCI Poppy", "HCI Poppy"),
    ("HCI Tulip", "HCI Tulip"),
    ("HY강B", "HYkanB"),
    ("HY강M", "HYkanM"),
    ("HY견고딕", "HYGothic-Extra"),
    ("HY견명조", "HYMyeongJo-Extra"),
    ("HY궁서", "HYgsrB"),
    ("HY그래픽", "HYgprM"),
    ("HY그래픽M", "HYGraphic-Medium"),
    ("HY동녘M", "HYdnkM"),
    ("HY백송B", "HYbsrB"),
    ("HY수평선B", "HYsupB"),
    ("HY수평선M", "HYsupM"),
    ("HY신명조", "HYSinMyeongJo-Medium"),
    ("HY엽서M", "HYPost-Medium"),
    ("HY울릉도B", "HYwulB"),
    ("HY울릉도M", "HYwulM"),
    ("HY중고딕", "HYGothic-Medium"),
    ("HY헤드라인M", "HYHeadLine-Medium"),
    ("Hobo BT", "Hobo BT"),
    ("KoPubWorld돋움체 Bold", "KoPubWorldDotum Bold"),
    ("KoPub돋움체 Bold", "KoPubDotum Bold"),
    ("KoPub돋움체 Light", "KoPubDotum Light"),
    ("KoPub돋움체 Medium", "KoPubDotum Medium"),
    ("KoPub바탕체 Bold", "KoPubBatang Bold"),
    ("KoPub바탕체 Light", "KoPubBatang Light"),
    ("KoPub바탕체 Medium", "KoPubBatang Medium"),
    ("MS PMincho", "MS PMincho"),
    ("Noto Sans CJK KR Bold", "Noto Sans CJK KR Bold"),
    ("Noto Sans CJK KR DemiLight", "Noto Sans CJK KR DemiLight"),
    ("Noto Sans CJK KR Medium", "Noto Sans CJK KR Medium"),
    ("SimSun", "SimSun"),
    ("Tahoma", "Tahoma"),
    ("Times New Roman", "Times New Roman"),
    ("Trebuchet MS", "Trebuchet MS"),
    ("Verdana", "Verdana"),
    ("가는안상수체", "가는안상수체"),
    ("가는한", "Ganeunhan"),
    ("경기천년바탕 Regular", "GyeonggiBatang Regular"),
    ("고딕", "Gothic"),
    ("굴림", "Gulim"),
    ("굴림체", "GulimChe"),
    ("궁서", "Gungsuh"),
    ("궁서체", "GungsuhChe"),
    ("나눔고딕", "NanumGothic"),
    ("나눔고딕 ExtraBold", "NanumGothicExtraBold"),
    ("나눔명조", "NanumMyeongjo"),
    ("나눔명조 ExtraBold", "NanumMyeongjoExtraBold"),
    ("돋움", "Dotum"),
    ("돋움체", "DotumChe"),
    ("맑은 고딕", "Malgun Gothic"),
    ("맑은 고딕 Semilight", "Malgun Gothic Semilight"),
    ("명조", "Myeongjo"),
    ("문체부 궁체 정자체", "MGungJeong"),
    ("문체부 돋음체", "MDotum"),
    ("문체부 바탕체", "MBatang"),
    ("문체부 쓰기 흘림체", "MSugiHeulim"),
    ("문체부 제목 돋음체", "MJemokGothic"),
    ("바탕", "Batang"),
    ("바탕체", "BatangChe"),
    ("산세리프", "Sans Serif"),
    ("새굴림", "New Gulim"),
    ("시스템", "System"),
    ("신명 견고딕", "Sinmyeong Gyeongothic"),
    ("신명 견명조", "Sinmyeong Gyeonmyeongjo"),
    ("신명 궁서", "Sinmyeong Gungseo"),
    ("신명 디나루", "Sinmyeong Dinaru"),
    ("신명 세나루", "Sinmyeong Senaru"),
    ("신명 세명조", "Sinmyeong Semyeongjo"),
    ("신명 순명조", "Sinmyeong Sunmyeongjo"),
    ("신명 신그래픽", "Sinmyeong Singraphic"),
    ("신명 신명조", "Sinmyeong Sinmyeongjo"),
    ("신명 신문명조", "Sinmyeong Sinmunmyeongjo"),
    ("신명 신신명조", "Sinmyeong Sinsinmyeongjo"),
    ("신명 중고딕", "Sinmyeong Junggothic"),
    ("신명 중명조", "Sinmyeong Jungmyeongjo"),
    ("신명 태고딕", "Sinmyeong Taegothic"),
    ("신명 태그래픽", "Sinmyeong Taegraphic"),
    ("신명 태명조", "Sinmyeong Taemyeongjo"),
    ("신명조 간자", "Sinmyeongjo Chinese"),
    ("신명조 약자", "Sinmyeongjo Jananese"),
    ("양재 다운명조M", "YJ Daunmyeongjo M"),
    ("양재 튼튼B", "YJ Teunteun B"),
    ("옥수수", "Corn"),
    ("중고딕 간자", "Junggothic Chinese"),
    ("태 가는 헤드라인D", "Tae Headline D Narrow"),
    ("태 가는 헤드라인T", "Tae Headline T Narrow"),
    ("태 나무", "태 나무"),
    ("태 헤드라인T", "Tae Headline T"),
    ("필기", "Pilgi"),
    ("한양견고딕", "HY Gyeongothic"),
    ("한양견명조", "HY Gyeonmyeongjo"),
    ("한양궁서", "HY Gungseo"),
    ("한양그래픽", "HY Graphic"),
    ("한양신명조", "HY Sinmyeongjo"),
    ("한양신명조V", "HY Sinmyeongjo V"),
    ("한양중고딕", "HY Junggothic"),
    ("한양중고딕V", "HY Junggothic V"),
    ("한양해서", "HYhaeseo"),
    ("한컴 백제 M", "Haan Baekje M"),
    ("한컴 윤고딕 250", "Haan YGodic 250"),
    ("한컴 쿨재즈 B", "Haan Cooljazz B"),
    ("한컴돋움", "Haansoft Dotum"),
    ("한컴바탕", "Haansoft Batang"),
    ("한컴산뜻돋움", "Han Santteut Dotum Regular"),
    ("함초롬돋움", "HCR Dotum"),
    ("함초롬돋움 확장", "HCR Dotum Ext"),
    ("함초롬바탕", "HCR Batang"),
    ("휴먼고딕", "휴먼고딕"),
    ("휴먼둥근헤드라인", "Headline R"),
    ("휴먼명조", "휴먼명조"),
    ("휴먼모음T", "MoeumT R"),
    ("휴먼아미체", "Ami R"),
    ("휴먼엑스포", "Expo M"),
    ("휴먼옛체", "Yet R"),
];

/// 글꼴 이름에 대응하는 기본 글꼴 이름(실측표). 없으면 `None`.
fn measured_default_font_name(name: &str) -> Option<&'static str> {
    FONT_DEFAULT_NAMES
        .iter()
        .find(|(korean, _)| *korean == name)
        .map(|(_, default)| *default)
}

pub fn serialize_face_name(font: &Font) -> Vec<u8> {
    let mut w = ByteWriter::new();
    write_serialize_face_name(font, &mut w).expect("Vec binary writer");
    w.into_bytes()
}

fn write_serialize_face_name<W: std::io::Write>(
    font: &Font,
    w: &mut ByteWriter<W>,
) -> std::io::Result<()> {
    // 대체 글꼴 이름: HWP5 파서는 alt_name 과 subst_font 에 함께 담고, HWPX 파서는
    // subst_font(<hh:substFont face=...>)만 채우고 alt_name 은 None 으로 두므로,
    // 여기서 두 출처를 합쳐야 HWPX→HWP5 저장에서 대체 글꼴이 살아남는다.
    // (종전엔 alt_name 만 봐서 HWPX 출처 대체 글꼴이 통째로 유실됐다.)
    let alt_name = font.alt_name.as_deref().or_else(|| {
        font.subst_font
            .as_ref()
            .map(|s| s.face.as_str())
            .filter(|face| !face.is_empty())
    });

    // attr 바이트 재구성
    // [#4898] 기본 글꼴 이름: HWPX 에는 이 자리가 없어 HWPX 출처 문서는 늘 비어 있었다.
    // 한글은 자기 글꼴 엔진의 대응을 여기 실어 두므로, 실측표로 같은 값을 채워 준다.
    let default_name = font
        .default_name
        .as_deref()
        .or_else(|| measured_default_font_name(&font.name));

    let mut attr = font.alt_type & 0x03;
    if alt_name.is_some() {
        attr |= 0x80;
    }
    if font.type_info.is_some() {
        attr |= 0x40;
    }
    if default_name.is_some() {
        attr |= 0x20;
    }
    w.write_u8(attr)?;

    w.write_hwp_string(&font.name)?;

    if let Some(alt_name) = alt_name {
        let alt_type = font
            .subst_font
            .as_ref()
            .filter(|substitute| substitute.face == alt_name)
            .map_or(font.alt_type & 0x03, |substitute| substitute.font_type);
        w.write_u8(alt_type)?;
        w.write_hwp_string(alt_name)?;
    }
    if let Some(type_info) = font.type_info {
        w.write_bytes(&type_info)?;
    }
    if let Some(default_name) = default_name {
        w.write_hwp_string(default_name)?;
    }

    Ok(())
}

fn border_line_type_to_u8(lt: BorderLineType) -> u8 {
    match lt {
        BorderLineType::None => 0,
        BorderLineType::Solid => 1,
        BorderLineType::Dash => 2,
        BorderLineType::Dot => 3,
        BorderLineType::DashDot => 4,
        BorderLineType::DashDotDot => 5,
        BorderLineType::LongDash => 6,
        BorderLineType::Circle => 7,
        BorderLineType::Double => 8,
        BorderLineType::ThinThickDouble => 9,
        BorderLineType::ThickThinDouble => 10,
        BorderLineType::ThinThickThinTriple => 11,
        BorderLineType::Wave => 12,
        BorderLineType::DoubleWave => 13,
        BorderLineType::Thick3D => 14,
        BorderLineType::Thick3DReverse => 15,
        BorderLineType::Thin3D => 16,
        BorderLineType::Thin3DReverse => 17,
    }
}

pub(super) fn image_fill_mode_to_u8(mode: ImageFillMode) -> u8 {
    match mode {
        ImageFillMode::TileAll => 0,
        ImageFillMode::TileHorzTop => 1,
        ImageFillMode::TileHorzBottom => 2,
        ImageFillMode::TileVertLeft => 3,
        ImageFillMode::TileVertRight => 4,
        ImageFillMode::FitToSize | ImageFillMode::Total => 5,
        ImageFillMode::Center => 6,
        ImageFillMode::CenterTop => 7,
        ImageFillMode::CenterBottom => 8,
        ImageFillMode::LeftCenter => 9,
        ImageFillMode::LeftTop => 10,
        ImageFillMode::LeftBottom => 11,
        ImageFillMode::RightCenter => 12,
        ImageFillMode::RightTop => 13,
        ImageFillMode::RightBottom => 14,
        ImageFillMode::None | ImageFillMode::Zoom => 15,
    }
}

pub fn serialize_border_fill(bf: &BorderFill) -> Vec<u8> {
    let mut w = ByteWriter::new();
    write_serialize_border_fill(bf, &mut w).expect("Vec binary writer");
    w.into_bytes()
}

fn write_serialize_border_fill<W: std::io::Write>(
    bf: &BorderFill,
    w: &mut ByteWriter<W>,
) -> std::io::Result<()> {
    let mut attr = bf.attr;
    let center_line = if bf.center_line != CenterLine::None {
        bf.center_line
    } else {
        CenterLine::from_hwp_attr(attr)
    };
    if center_line != CenterLine::None {
        attr &= !((0x07 << 2)
            | (0x07 << 5)
            | (0x03 << 8)
            | (1 << 10)
            | (1 << 11)
            | (1 << 12)
            | (1 << 13));
        attr |= center_line.hwp_binary_attr_bits();
    } else {
        // 표 경계선 설정과 같은 비트를 쓰는 꺾인 BackSlash 문맥은 보존한다.
        // HWPX의 독립 속성을 일반 대각선의 해제로 해석하지 않는다.
        if bf.break_cell_separate_line {
            attr |= 1 << 10;
        } else if attr & (0x07 << 5) == 0 {
            attr &= !(1 << 10);
        }
    }
    w.write_u16(attr)?;

    // 4방향 테두리 (인터리브: 종류 + 굵기 + 색상)
    for border in &bf.borders {
        w.write_u8(border_line_type_to_u8(border.line_type))?;
        w.write_u8(border.width)?;
        w.write_color_ref(border.color)?;
    }

    // 대각선
    w.write_u8(bf.diagonal.diagonal_type)?;
    w.write_u8(bf.diagonal.width)?;
    w.write_color_ref(bf.diagonal.color)?;

    // 채우기
    serialize_fill(w, &bf.fill)?;

    Ok(())
}

fn serialize_fill<W: std::io::Write>(
    w: &mut ByteWriter<W>,
    fill: &crate::model::style::Fill,
) -> std::io::Result<()> {
    // HWP 5 표 28의 단색·무늬와 그림은 독립 비트다. parse_fill과 같은
    // 순서로 그림 앞에 바탕을 쓰고, 채우기를 지운 뒤 남은 색은 쓰지 않는다.
    let fill_type_val: u32 = match fill.fill_type {
        FillType::None => 0,
        FillType::Solid => 1,
        FillType::Image if fill.solid.is_some() => 3,
        FillType::Image => 2,
        FillType::Gradient => 4,
    };
    w.write_u32(fill_type_val)?;
    if fill_type_val & 0x01 != 0 {
        if let Some(ref solid) = fill.solid {
            w.write_color_ref(solid.background_color)?;
            w.write_color_ref(solid.pattern_color)?;
            w.write_i32(solid.pattern_type)?;
        }
    }

    match fill.fill_type {
        FillType::Solid => {
            // 추가 채우기 속성: size(u32) = 0, 이어서 미확인 바이트로 alpha(u8).
            // hwplib 및 parse_fill(additional_size 만큼 skip 후 종류별 1바이트를
            // alpha 로 읽음)과 정합. 종전엔 size=1·0x00 을 내보내 skip 이 alpha
            // 자리를 먹고 alpha 가 항상 0 으로 되읽혔다.
            w.write_u32(0)?;
            w.write_u8(fill.alpha)?;
        }
        FillType::Gradient => {
            if let Some(ref grad) = fill.gradient {
                w.write_u8(grad.gradient_type as u8)?;
                w.write_u32(grad.angle as u32)?;
                w.write_u32(grad.center_x as u32)?;
                w.write_u32(grad.center_y as u32)?;
                w.write_u32(grad.blur as u32)?;
                w.write_u32(grad.colors.len() as u32)?;
                if grad.colors.len() > 2 {
                    for &pos in &grad.positions {
                        w.write_i32(pos)?;
                    }
                }
                for &color in &grad.colors {
                    w.write_color_ref(color)?;
                }
            }
            w.write_u32(1)?;
            w.write_u8(fill.gradient.as_ref().map(|g| g.step_center).unwrap_or(0))?;
            w.write_u8(fill.alpha)?;
        }
        FillType::Image => {
            if let Some(ref img) = fill.image {
                w.write_u8(image_fill_mode_to_u8(img.fill_mode))?;
                w.write_i8(img.brightness)?;
                w.write_i8(img.contrast)?;
                w.write_u8(img.effect)?;
                w.write_u16(img.bin_data_id)?;
            }
            // 추가 속성 크기 뒤에 채움 종류마다 한 바이트씩 쓴다.
            // 복합 채움의 alpha는 winBrush 값이며 그림에는 별도 투명도가 없다.
            w.write_u32(0)?;
            w.write_u8(fill.alpha)?;
            if fill.solid.is_some() {
                w.write_u8(0)?;
            }
        }
        FillType::None => {
            // 추가 채우기 속성: size(u32) = 0
            w.write_u32(0)?;
        }
    }
    Ok(())
}

pub fn serialize_tab_def(td: &TabDef) -> Vec<u8> {
    let mut w = ByteWriter::new();
    write_serialize_tab_def(td, &mut w).expect("Vec binary writer");
    w.into_bytes()
}

fn write_serialize_tab_def<W: std::io::Write>(
    td: &TabDef,
    w: &mut ByteWriter<W>,
) -> std::io::Result<()> {
    // auto tab 비트(bit0=left, bit1=right)를 불리언에서 재인코딩한다. 파서는 이 두
    // 불리언을 attr 하위 2비트로만 복원하므로(parser/doc_info.rs), HWPX 유래/IR 생성
    // TabDef(attr=0 이고 불리언만 세팅)를 그대로 쓰면 자동 탭 설정이 저장 시 유실된다.
    let attr = (td.attr & !0x03) | (td.auto_tab_left as u32) | ((td.auto_tab_right as u32) << 1);
    w.write_u32(attr)?;
    w.write_u32(td.tabs.len() as u32)?;
    for tab in &td.tabs {
        w.write_u32(tab.position)?;
        w.write_u8(tab.tab_type)?;
        w.write_u8(tab.fill_type)?;
        w.write_zeros(2)?; // 예약
    }
    Ok(())
}

fn serialize_numbering(numbering: &Numbering) -> Vec<u8> {
    let mut w = ByteWriter::new();
    write_serialize_numbering(numbering, &mut w).expect("Vec binary writer");
    w.into_bytes()
}

fn write_serialize_numbering<W: std::io::Write>(
    numbering: &Numbering,
    w: &mut ByteWriter<W>,
) -> std::io::Result<()> {
    // 수준별(1~7) 문단 머리 정보 + 번호 형식 문자열
    for level in 0..7 {
        write_numbering_level(numbering, level, w)?;
    }

    // 시작 번호
    w.write_u16(numbering.start_number)?;

    // 수준별 시작 번호 (5.0.2.5 이상)
    for level in 0..7 {
        w.write_u32(numbering.level_start_numbers[level])?;
    }

    // 8~10수준: 한/글 5.1 이상처럼 머리 정보·형식 문자열 3회, 시작 번호 3회를 덧붙인다.
    for level in 7..NUMBERING_LEVELS {
        write_numbering_level(numbering, level, w)?;
    }
    for level in 7..NUMBERING_LEVELS {
        w.write_u32(numbering.level_start_numbers[level])?;
    }

    Ok(())
}

fn write_numbering_level<W: std::io::Write>(
    numbering: &Numbering,
    level: usize,
    w: &mut ByteWriter<W>,
) -> std::io::Result<()> {
    let head = &numbering.heads[level];
    // number_format(문단 번호 형식)을 attr 비트 5~9 로 재인코딩한다. 파서는 number_format
    // 을 (attr>>5)&0x1F 로만 복원하므로(parser/doc_info.rs), IR 로 생성된 번호(WASM
    // create_numbering)처럼 attr=0 이고 number_format 만 세팅된 경우 이를 반영하지 않으면
    // 저장·재로드 시 모든 수준이 DIGIT(0)로 유실된다. serialize_para_shape 의 attr1 재인코딩과 동형.
    let attr = (head.attr & !(0x1f << 5)) | ((head.number_format as u32 & 0x1f) << 5);
    w.write_u32(attr)?;
    w.write_i16(head.width_adjust)?;
    w.write_i16(head.text_distance)?;
    w.write_u32(head.char_shape_id)?;

    // 번호 형식 문자열
    let fmt_str = &numbering.level_formats[level];
    w.write_u16(fmt_str.encode_utf16().count() as u16)?;
    for ch in fmt_str.encode_utf16() {
        w.write_u16(ch)?;
    }
    Ok(())
}

/// HWPTAG_BULLET 직렬화 (표 44: 글머리표)
///
/// 문단 머리 정보는 12바이트(attr 4 + width_adjust 2 + text_distance 2 +
/// char_shape_id 4)다. char_shape_id 4바이트를 누락하면 재파싱 시
/// bullet_char 오프셋이 어긋나 글머리표 문자가 NUL 로 손상된다 (#1793).
fn serialize_bullet(bullet: &Bullet) -> Vec<u8> {
    let mut w = ByteWriter::new();
    write_serialize_bullet(bullet, &mut w).expect("Vec binary writer");
    w.into_bytes()
}

fn write_serialize_bullet<W: std::io::Write>(
    bullet: &Bullet,
    w: &mut ByteWriter<W>,
) -> std::io::Result<()> {
    // 문단 머리 정보 (12바이트)
    w.write_u32(bullet.attr)?;
    w.write_i16(bullet.width_adjust)?;
    w.write_i16(bullet.text_distance)?;
    w.write_u32(bullet.char_shape_id)?;

    // 글머리표 문자 (WCHAR)
    w.write_u16(char_to_wchar(bullet.bullet_char))?;

    // 이미지 글머리표 여부 (INT32)
    let hwpx_image = bullet
        .raw_para_head
        .is_some()
        .then(|| bullet.image_reference())
        .flatten();
    w.write_i32(if hwpx_image.is_some() {
        1
    } else {
        bullet.image_bullet
    })?;

    // 이미지 글머리 데이터 (4바이트)
    let mut image_data = bullet.image_data;
    if let Some(id) = hwpx_image {
        image_data[3] = u8::try_from(id).map_err(|_| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidInput,
                "그림 글머리표 BinData 순번이 HWP 범위를 초과합니다",
            )
        })?;
    }
    for &byte in &image_data {
        w.write_u8(byte)?;
    }

    // 체크 글머리표 문자 (WCHAR)
    if bullet.check_bullet_char != '\0'
        || bullet.raw_data.as_ref().is_some_and(|raw| raw.len() >= 25)
    {
        w.write_u8(
            bullet
                .raw_data
                .as_ref()
                .filter(|raw| raw.len() >= 25)
                .and_then(|raw| raw.get(22))
                .copied()
                .unwrap_or(0),
        )?;
    }
    w.write_u16(char_to_wchar(bullet.check_bullet_char))?;

    Ok(())
}

/// 모델 줄간격의 HWP5 구 필드(attr1 종류, `line_spacing`)와 5.0.2.5 필드(attr3 종류,
/// `line_spacing_v2`). «최소»는 새 필드에만 있고 구 필드는 한/글처럼 비율 100 을 둔다.
fn line_spacing_fields(ps: &ParaShape) -> (u32, i32, u32, u32) {
    use crate::model::style::LineSpacingType;
    let value = ps.line_spacing.max(0) as u32;
    match ps.line_spacing_type {
        LineSpacingType::Percent => (0, ps.line_spacing, 0, value),
        LineSpacingType::Fixed => (1, ps.line_spacing, 1, value),
        LineSpacingType::SpaceOnly => (2, ps.line_spacing, 2, value),
        LineSpacingType::Minimum => (0, 100, 3, value),
    }
}

pub fn serialize_para_shape(ps: &ParaShape) -> Vec<u8> {
    let mut w = ByteWriter::new();
    write_serialize_para_shape(ps, &mut w).expect("Vec binary writer");
    w.into_bytes()
}

fn write_serialize_para_shape<W: std::io::Write>(
    ps: &ParaShape,
    w: &mut ByteWriter<W>,
) -> std::io::Result<()> {
    // attr1: 원본 비트를 기반으로, 모델링된 필드 반영
    let mut attr1 = ps.attr1;
    // [#8352] 줄간격은 구 필드(attr1 bit 0-1 + `line_spacing`)와 5.0.2.5 필드(attr3 bit 0-4 +
    // `line_spacing_v2`) 두 곳에 둔다. 한/글은 새 필드를 읽고, 한/글 저장본은 비율·고정·여백만은
    // 두 필드가 같고 «최소»만 구 필드가 비율 100 자리표시다(코퍼스 문단 모양 52,409개 예외 0).
    // 원본 attr3·v2 를 그대로 쓰면 줄간격을 바꾼 문단 모양을 한/글이 옛 값으로 읽는다.
    let (old_type, old_value, new_type, new_value) = line_spacing_fields(ps);
    // bits 0-1: line_spacing_type
    attr1 &= !0x03;
    attr1 |= old_type;
    // bits 2-4: alignment
    attr1 &= !(0x07 << 2);
    attr1 |= (match ps.alignment {
        crate::model::style::Alignment::Justify => 0u32,
        crate::model::style::Alignment::Left => 1,
        crate::model::style::Alignment::Right => 2,
        crate::model::style::Alignment::Center => 3,
        crate::model::style::Alignment::Distribute => 4,
        crate::model::style::Alignment::Split => 5,
    }) << 2;
    // bits 23-24: head_type
    attr1 &= !(0x03 << 23);
    attr1 |= (match ps.head_type {
        crate::model::style::HeadType::None => 0u32,
        crate::model::style::HeadType::Outline => 1,
        crate::model::style::HeadType::Number => 2,
        crate::model::style::HeadType::Bullet => 3,
    }) << 23;
    // bits 25-27: para_level
    // [#2734] 3비트 필드라 6 에서 포화시킨다. 한컴 실측 규약(개요 8~10수준 문단모양 138건이
    // 모두 attr1 비트 6 + 말미 4바이트 7/8/9)과 동일하다. 종전 `& 0x07` 은 para_level 이
    // 7 이상일 때 8→0, 9→1 로 엉뚱한 수준을 박는다.
    attr1 &= !(0x07 << 25);
    attr1 |= (ps.para_level.min(6) as u32) << 25;
    // [#5327] HWPX 원문 값이 있으면 HWP5 bits 5-6에 라틴 줄나눔 단위를 쓴다.
    // 원문 필드가 없는 HWP5 문단 모양은 attr1의 비트를 보존한다.
    if let Some(blw) = ps.break_latin_word.as_deref() {
        let code = crate::model::style::latin_break_unit_from_hwpx(blw);
        attr1 = (attr1 & !(0x03 << 5)) | (code << 5);
    }
    w.write_u32(attr1)?;
    w.write_i32(ps.margin_left)?;
    w.write_i32(ps.margin_right)?;
    w.write_i32(ps.indent)?;
    w.write_i32(ps.spacing_before)?;
    w.write_i32(ps.spacing_after)?;
    w.write_i32(old_value)?;
    w.write_u16(ps.tab_def_id)?;
    w.write_u16(ps.numbering_id)?;
    w.write_u16(ps.border_fill_id)?;
    for &spacing in &ps.border_spacing {
        w.write_i16(spacing)?;
    }
    // 속성2 (5.0.1.7 이상)
    w.write_u32(ps.attr2)?;
    // 속성3 - 줄 간격 종류 확장 (5.0.2.5 이상)
    w.write_u32((ps.attr3 & !0x1f) | new_type)?;
    // 줄 간격 (5.0.2.5 이상)
    w.write_u32(new_value)?;
    // 한컴 편집기가 현재 HWP5 저장 시 붙이는 PARA_SHAPE 말미 4바이트.
    //
    // 공개 스펙 표 43은 전체 길이를 54바이트로 적지만, 한컴이 HWPX를 HWP로
    // 내보낸 정답지들은 PARA_SHAPE를 58바이트로 저장한다. 이 tail이 없으면
    // 한컴 편집기가 일부 masterpage/header 글상자 내부 줄나눔 폭을 다르게
    // 해석해 페이지 번호가 다음 줄로 밀리는 사례가 있다.
    //
    // [#2734] 이 4바이트의 정체는 개요 수준(0~9 = 1수준~10수준)이다. samples 코퍼스의
    // 58바이트 레코드 11,913건에서 tail 과 attr1 bit25~27 이 전수 정합하며(포화 138건 제외),
    // tail != 0 인 872건이 종전 0 리터럴에 덮여 사라졌다. 길이 계약은 그대로 두고 값만 채운다.
    w.write_u32(ps.para_level.min(9) as u32)?;
    Ok(())
}

pub fn serialize_style(style: &Style) -> Vec<u8> {
    let mut w = ByteWriter::new();
    write_serialize_style(style, &mut w).expect("Vec binary writer");
    w.into_bytes()
}

fn write_serialize_style<W: std::io::Write>(
    style: &Style,
    w: &mut ByteWriter<W>,
) -> std::io::Result<()> {
    w.write_hwp_string(&style.local_name)?;
    w.write_hwp_string(&style.english_name)?;
    w.write_u8(style.style_type)?;
    w.write_u8(style.next_style_id)?;
    // [Task #1058 후속] HWP5 spec 표 47 정합 — lang_id (INT16) 추가.
    // 누락 시 ps_id/cs_id 가 2 byte 앞당겨져 한컴이 잘못된 ParaShape 적용 →
    // 신규 각주 추가 시 본문 paragraph 의 ParaShape (60.0 pt 여백 + 160% 줄간격) 부여.
    let lang_id = if style.lang_id == 0 {
        1042
    } else {
        style.lang_id
    };
    w.write_i16(lang_id)?;
    w.write_u16(style.para_shape_id)?;
    w.write_u16(style.char_shape_id)?;
    // [Task #1058 후속] 한컴 정답지 STYLE record 마지막 2 byte zero — 스펙 미문서화 영역.
    // footnote-01.hwp 의 모든 STYLE record 가 끝에 0x0000 (UINT16) 보유.
    // 누락 시 record size mismatch + DocInfo record 순서 shift.
    w.write_u16(0)?;
    Ok(())
}

// ============================================================
// Surgical Insert/Remove: raw_stream 원본 보존 + 새 레코드 삽입/제거
// ============================================================

/// raw_stream 내 레코드 위치 정보
struct RecordPos {
    tag_id: u16,
    #[allow(dead_code)]
    level: u16,
    data_size: u32,
    /// 레코드 헤더 시작 오프셋
    header_offset: usize,
    /// 레코드 데이터 시작 오프셋
    data_offset: usize,
    /// 레코드 총 바이트 수 (헤더 + [확장크기] + 데이터)
    total_bytes: usize,
}

/// Allocation-free forward scan; malformed tails remain outside the record set.
#[derive(Clone)]
struct RecordScanner<'a> {
    stream: &'a [u8],
    offset: usize,
}
impl RecordScanner<'_> {
    fn iter(&self) -> Self {
        self.clone()
    }
}
impl Iterator for RecordScanner<'_> {
    type Item = RecordPos;
    fn next(&mut self) -> Option<RecordPos> {
        let start = self.offset;
        let header_end = start.checked_add(4)?;
        let bytes = self.stream.get(start..header_end)?;
        let header = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        let mut size = header >> 20;
        let data_offset = if size == 0xfff {
            let end = header_end.checked_add(4)?;
            let bytes = self.stream.get(header_end..end)?;
            size = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
            end
        } else {
            header_end
        };
        let end = data_offset.checked_add(size as usize)?;
        if end > self.stream.len() {
            return None;
        }
        self.offset = end;
        Some(RecordPos {
            tag_id: (header & 0x3ff) as u16,
            level: ((header >> 10) & 0x3ff) as u16,
            data_size: size,
            header_offset: start,
            data_offset,
            total_bytes: end - start,
        })
    }
}
fn scan_records(stream: &[u8]) -> RecordScanner<'_> {
    RecordScanner { stream, offset: 0 }
}

/// 태그 ID → ID_MAPPINGS 내 필드 오프셋 (바이트)
fn tag_to_id_mappings_offset(tag_id: u16) -> Option<usize> {
    match tag_id {
        tags::HWPTAG_BIN_DATA => Some(0),
        // FACE_NAME은 언어별로 다름 (4~28) → 별도 처리 필요
        tags::HWPTAG_BORDER_FILL => Some(32),
        tags::HWPTAG_CHAR_SHAPE => Some(36),
        tags::HWPTAG_TAB_DEF => Some(40),
        tags::HWPTAG_NUMBERING => Some(44),
        // BULLET => Some(48),
        tags::HWPTAG_PARA_SHAPE => Some(52),
        tags::HWPTAG_STYLE => Some(56),
        _ => None,
    }
}

/// DocInfo raw_stream에 새 레코드를 삽입하고 ID_MAPPINGS 카운트를 갱신한다.
///
/// 원본 스트림의 기존 레코드는 바이트 단위로 완벽히 보존된다.
/// 새 레코드는 동일 tag_id의 마지막 레코드 뒤에 삽입된다.
pub fn surgical_insert_record(
    raw_stream: &mut Vec<u8>,
    tag_id: u16,
    level: u16,
    data: &[u8],
) -> Result<(), String> {
    use super::record_writer::write_record;

    let positions = scan_records(raw_stream);

    // 삽입 위치: 동일 tag_id의 마지막 레코드 뒤
    let insert_offset = if let Some(last) = positions.iter().filter(|r| r.tag_id == tag_id).last() {
        last.header_offset + last.total_bytes
    } else {
        // 동일 tag_id 레코드가 없으면 tag_id 순서에 맞는 위치에 삽입
        if let Some(next) = positions.iter().find(|r| r.tag_id > tag_id) {
            next.header_offset
        } else {
            raw_stream.len()
        }
    };

    // ID_MAPPINGS 위치를 삽입 전에 저장
    let id_mappings_info = positions
        .iter()
        .find(|r| r.tag_id == tags::HWPTAG_ID_MAPPINGS)
        .map(|r| (r.data_offset, r.data_size));

    // 새 레코드 바이트 생성 및 삽입
    let new_record = write_record(tag_id, level, data);
    let new_len = new_record.len();
    raw_stream.splice(insert_offset..insert_offset, new_record.into_iter());

    // ID_MAPPINGS 카운트 갱신
    if let Some((mut data_off, data_size)) = id_mappings_info {
        if insert_offset <= data_off {
            data_off += new_len;
        }
        if let Some(field_off) = tag_to_id_mappings_offset(tag_id) {
            let abs = data_off + field_off;
            if abs + 4 <= raw_stream.len() && field_off + 4 <= data_size as usize {
                let cur = u32::from_le_bytes([
                    raw_stream[abs],
                    raw_stream[abs + 1],
                    raw_stream[abs + 2],
                    raw_stream[abs + 3],
                ]);
                raw_stream[abs..abs + 4].copy_from_slice(&(cur + 1).to_le_bytes());
            }
        }
    }

    Ok(())
}

/// 동일한 FACE_NAME 레코드를 7개 언어 카테고리 각각의 끝에 삽입한다.
///
/// FACE_NAME 레코드는 언어별로 연속 배치된다:
///   [lang0_font0, lang0_font1, ..., lang1_font0, lang1_font1, ..., lang6_fontN]
/// 각 언어 섹션의 끝에 한 레코드씩 삽입하고 ID_MAPPINGS 카운트를 갱신한다.
pub fn surgical_insert_font_all_langs(raw_stream: &mut Vec<u8>, data: &[u8]) -> Result<(), String> {
    use super::record_writer::write_record;

    let positions = scan_records(raw_stream);

    // ID_MAPPINGS에서 언어별 카운트 읽기
    let id_mappings = positions
        .iter()
        .find(|r| r.tag_id == tags::HWPTAG_ID_MAPPINGS)
        .ok_or_else(|| "ID_MAPPINGS not found".to_string())?;
    let idm_data_off = id_mappings.data_offset;
    let idm_data_size = id_mappings.data_size as usize;

    let mut lang_counts = [0u32; 7];
    for lang in 0..7 {
        let off = idm_data_off + 4 + lang * 4;
        if off + 4 <= raw_stream.len() && 4 + lang * 4 + 4 <= idm_data_size {
            lang_counts[lang] = u32::from_le_bytes([
                raw_stream[off],
                raw_stream[off + 1],
                raw_stream[off + 2],
                raw_stream[off + 3],
            ]);
        }
    }

    // Seven language boundaries need only seven fixed slots. Walk the
    // source records once rather than retaining a per-record index/ref Vec.
    let mut wanted = [0u64; 7];
    let mut cumulative = 0u64;
    for (slot, count) in wanted.iter_mut().zip(lang_counts) {
        cumulative += u64::from(count);
        *slot = cumulative;
    }
    let mut insert_points = [None; 7];
    let mut ordinal = 0u64;
    let mut last_face = None;
    let mut last_bin = None;
    for record in positions.iter() {
        let end = record.header_offset + record.total_bytes;
        if record.tag_id == tags::HWPTAG_BIN_DATA {
            last_bin = Some(end);
        }
        if record.tag_id == tags::HWPTAG_FACE_NAME {
            ordinal += 1;
            last_face = Some(end);
            for (point, wanted) in insert_points.iter_mut().zip(wanted) {
                if wanted != 0 && wanted == ordinal {
                    *point = Some(end);
                }
            }
        }
    }
    let fallback = last_face
        .or(last_bin)
        .unwrap_or(id_mappings.header_offset + id_mappings.total_bytes);
    let insert_points = insert_points.map(|point| point.unwrap_or(fallback));

    // 뒤에서부터 삽입 (앞쪽 오프셋이 변하지 않도록)
    let new_record = write_record(tags::HWPTAG_FACE_NAME, 1, data);
    for &point in insert_points.iter().rev() {
        raw_stream.splice(point..point, new_record.iter().cloned());
    }

    // ID_MAPPINGS 재스캔 후 7개 언어 카운트 각각 +1
    let positions = scan_records(raw_stream);
    if let Some(idm) = positions
        .iter()
        .find(|r| r.tag_id == tags::HWPTAG_ID_MAPPINGS)
    {
        for lang in 0..7usize {
            let field_off = 4 + lang * 4;
            let abs = idm.data_offset + field_off;
            if abs + 4 <= raw_stream.len() && field_off + 4 <= idm.data_size as usize {
                let cur = u32::from_le_bytes([
                    raw_stream[abs],
                    raw_stream[abs + 1],
                    raw_stream[abs + 2],
                    raw_stream[abs + 3],
                ]);
                raw_stream[abs..abs + 4].copy_from_slice(&(cur + 1).to_le_bytes());
            }
        }
    }

    Ok(())
}

/// DocInfo raw_stream에서 특정 tag_id의 모든 레코드를 제거한다.
///
/// convert_to_editable()에서 DISTRIBUTE_DOC_DATA 제거 시 사용.
pub fn surgical_remove_records(raw_stream: &mut Vec<u8>, tag_id: u16) -> usize {
    let original_len = raw_stream.len();
    let mut read = 0;
    let mut write = 0;
    let mut removed = 0;
    while let Some(record) = scan_records(&raw_stream[read..]).next() {
        let end = read + record.total_bytes;
        if record.tag_id == tag_id {
            removed += 1;
        } else {
            raw_stream.copy_within(read..end, write);
            write += record.total_bytes;
        }
        read = end;
    }
    // Preserve the same unparsed/truncated tail as the former reverse drains.
    raw_stream.copy_within(read..original_len, write);
    raw_stream.truncate(write + original_len - read);
    removed
}

/// DocInfo 스트림 내 `DOCUMENT_PROPERTIES` 의 구역 개수만 in-place 로 확정한다 (#6156).
///
/// 한글은 `DOCUMENT_PROPERTIES.section_count` 를 `BodyText/SectionN` 탐색의 상한으로
/// 읽는다. 선언값이 실제 스트림 수보다 크면 없는 구역을 찾다가 문서를 손상으로
/// 판정하고, `forceopen` 으로도 열리지 않는다. 그래서 이 값의 권위는 모델이 아니라
/// **실제로 방출한 스트림 수**다.
///
/// 스트림 전체를 재직렬화하지 않는 이유는 [`surgical_update_caret`] 과 같다 — raw
/// 통과(스트림·레코드 양쪽) 경로에서도 다른 바이트를 그대로 두어야 한다.
pub fn surgical_update_section_count(
    doc_info_stream: &mut [u8],
    section_count: u16,
) -> Result<(), String> {
    let positions = scan_records(doc_info_stream);

    let doc_props_pos = positions
        .iter()
        .find(|r| r.tag_id == tags::HWPTAG_DOCUMENT_PROPERTIES)
        .ok_or_else(|| "DOCUMENT_PROPERTIES 레코드를 찾을 수 없음".to_string())?;

    if doc_props_pos.data_size < 2 {
        return Err(format!(
            "DOCUMENT_PROPERTIES 데이터 크기 부족: {} < 2",
            doc_props_pos.data_size
        ));
    }

    let data_off = doc_props_pos.data_offset
        + crate::parser::doc_info::document_properties_fields_offset(
            doc_props_pos.data_size as usize,
        );
    doc_info_stream[data_off..data_off + 2].copy_from_slice(&section_count.to_le_bytes());

    Ok(())
}

/// Return precisely the bytes overwritten by a caret stamp, even when the
/// on-disk record uses an extended header or follows another record.
pub(crate) fn raw_caret_range(raw_stream: &[u8]) -> Result<std::ops::Range<usize>, String> {
    let positions = scan_records(raw_stream);

    let doc_props_pos = positions
        .iter()
        .find(|r| r.tag_id == tags::HWPTAG_DOCUMENT_PROPERTIES)
        .ok_or_else(|| "DOCUMENT_PROPERTIES 레코드를 찾을 수 없음".to_string())?;

    let data_off = doc_props_pos.data_offset
        + crate::parser::doc_info::document_properties_fields_offset(
            doc_props_pos.data_size as usize,
        );
    if doc_props_pos.data_size < 26 {
        return Err(format!(
            "DOCUMENT_PROPERTIES 데이터 크기 부족: {} < 26",
            doc_props_pos.data_size
        ));
    }

    Ok(data_off + 14..data_off + 26)
}

/// DocInfo raw_stream 내 DOCUMENT_PROPERTIES 레코드의 캐럿 위치만 갱신한다.
///
/// raw_stream 전체를 재직렬화하지 않고, 캐럿 위치 3필드(12바이트)만 in-place 수정.
/// DocProperties 레코드 구조:
///   offset 0-1:  section_count (u16)
///   offset 2-13: page/footnote/endnote/picture/table/equation_start_num (u16 × 6)
///   offset 14-17: caret_list_id (u32)
///   offset 18-21: caret_para_id (u32)
///   offset 22-25: caret_char_pos (u32)
pub fn surgical_update_caret(
    raw_stream: &mut Vec<u8>,
    caret_list_id: u32,
    caret_para_id: u32,
    caret_char_pos: u32,
) -> Result<(), String> {
    let range = raw_caret_range(raw_stream)?;
    let caret = &mut raw_stream[range];
    caret[0..4].copy_from_slice(&caret_list_id.to_le_bytes());
    caret[4..8].copy_from_slice(&caret_para_id.to_le_bytes());
    caret[8..12].copy_from_slice(&caret_char_pos.to_le_bytes());
    Ok(())
}

#[cfg(test)]
mod tests;
