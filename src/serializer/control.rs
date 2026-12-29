//! 컨트롤 직렬화 (표, 도형, 그림, 머리말/꼬리말, 각주/미주 등)
//!
//! `parser::body_text::parse_ctrl_header` + `parser::control::parse_control`의 역방향.
//! 각 Control enum variant를 CTRL_HEADER 레코드(+자식 레코드)로 변환한다.

use super::body_text::serialize_paragraph_list;
use super::byte_writer::{char_to_wchar, ByteWriter};

use crate::model::control::*;
use crate::model::document::SectionDef;
use crate::model::footnote::FootnoteShape;
use crate::model::footnote::{Endnote, Footnote};
use crate::model::header_footer::{Footer, Header, HeaderFooterApply, MasterPage};
use crate::model::image::{ImageEffect, Picture};
use crate::model::page::{ColumnDef, ColumnDirection, ColumnType, PageBorderFill, PageDef};
use crate::model::paragraph::Paragraph;
use crate::model::shape::{
    Caption, CaptionDirection, CaptionVertAlign, CommonObjAttr, DrawingObjAttr, DropCapStyle,
    HorzAlign, HorzRelTo, OleShape, ShapeComponentAttr, ShapeObject, SizeCriterion, TextFlow,
    TextWrap, VertAlign, VertRelTo,
};
use crate::model::style::{Fill, FillType};
use crate::model::table::{Cell, Table, TablePageBreak, VerticalAlign};
use crate::parser::record::Record;
use crate::parser::tags;

/// Control을 CTRL_HEADER 레코드(+자식)로 직렬화
///
/// `ctrl_data_record`: 원본의 CTRL_DATA 레코드 데이터 (라운드트립 보존용).
/// 그림 개체에서는 최상위 SHAPE_COMPONENT의 자식이며, 헤더의 데이터는 개체가 보존한다.
pub fn serialize_control(
    ctrl: &Control,
    level: u16,
    ctrl_data_record: Option<&[u8]>,
    records: &mut Vec<Record>,
) {
    let insert_pos = records.len(); // CTRL_HEADER가 쓰이는 위치 기억

    match ctrl {
        Control::SectionDef(sd) => serialize_section_def(sd, level, ctrl_data_record, records),
        Control::ColumnDef(cd) => serialize_column_def(cd, level, records),
        Control::Table(table) => serialize_table(table, level, records),
        Control::Header(header) => serialize_header_control(header, level, records),
        Control::Footer(footer) => serialize_footer_control(footer, level, records),
        Control::Footnote(fn_) => serialize_footnote(fn_, level, records),
        Control::Endnote(en) => serialize_endnote(en, level, records),
        Control::HiddenComment(comment) => serialize_hidden_comment(comment, level, records),
        Control::AutoNumber(an) => {
            records.push(make_ctrl_record(
                tags::CTRL_AUTO_NUMBER,
                level,
                &serialize_auto_number(an),
            ));
        }
        Control::NewNumber(nn) => {
            records.push(make_ctrl_record(
                tags::CTRL_NEW_NUMBER,
                level,
                &serialize_new_number(nn),
            ));
        }
        Control::PageNumberPos(pnp) => {
            records.push(make_ctrl_record(
                tags::CTRL_PAGE_NUM_POS,
                level,
                &serialize_page_num_pos(pnp),
            ));
        }
        Control::PageHide(ph) => {
            records.push(make_ctrl_record(
                tags::CTRL_PAGE_HIDE,
                level,
                &serialize_page_hide(ph),
            ));
        }
        // 쪽 번호 시작 쪽 — payload 는 u32 하나뿐이다(실측 102건 전부 8바이트).
        Control::PageNumCtrl(pnc) => {
            records.push(make_ctrl_record(
                tags::CTRL_PAGE_NUM_CTRL,
                level,
                &pnc.page_starts_on.to_hwp5().to_le_bytes(),
            ));
        }
        Control::IndexMark(im) => {
            records.push(make_ctrl_record(
                tags::CTRL_INDEX_MARK,
                level,
                &serialize_index_mark_payload(im),
            ));
        }
        Control::Bookmark(bm) => {
            records.push(make_ctrl_record(tags::CTRL_BOOKMARK, level, &[]));
            if ctrl_data_record.is_none() {
                if let Some(data) = serialize_bookmark_ctrl_data(bm) {
                    records.push(Record {
                        tag_id: tags::HWPTAG_CTRL_DATA,
                        level: level + 1,
                        size: data.len() as u32,
                        data,
                    });
                }
            }
        }
        Control::Picture(pic) => serialize_picture_control(pic, level, ctrl_data_record, records),
        Control::Shape(shape) => serialize_shape_control(shape, level, ctrl_data_record, records),
        Control::CharOverlap(co) => {
            records.push(make_ctrl_record(
                tags::CTRL_TCPS,
                level,
                &serialize_char_overlap(co),
            ));
        }
        Control::Equation(eq) => {
            match serialize_equation_control(
                eq,
                level,
                ctrl_data_record,
                records,
                &crate::storage::Unbounded,
            ) {
                Ok(()) => return,
                Err(never) => match never {},
            }
        }
        Control::Field(f) => {
            // 필드 컨트롤 직렬화 (표 154)
            // ctrl_id(4) + 속성(4) + 기타속성(1) + command_len(2) + command(가변) + id(4)
            //
            // field_id is the explicit field-begin identity, not Form order.
            // Replacing it at save time breaks cloned field references (#3587).
            let field_id = f.field_id;
            let ctrl_id = if matches!(f.field_type, FieldType::Memo) {
                tags::FIELD_UNKNOWN
            } else {
                f.ctrl_id
            };
            let properties = if matches!(f.field_type, FieldType::Memo) {
                f.properties | 0x8000
            } else {
                f.properties
            };
            let cmd_utf16: Vec<u16> = f.command.encode_utf16().collect();
            let cmd_len = cmd_utf16.len();
            let mut data = Vec::with_capacity(4 + 4 + 1 + 2 + cmd_len * 2 + 4);
            data.extend_from_slice(&ctrl_id.to_le_bytes());
            data.extend_from_slice(&properties.to_le_bytes());
            data.push(f.extra_properties);
            data.extend_from_slice(&(cmd_len as u16).to_le_bytes());
            for ch in &cmd_utf16 {
                data.extend_from_slice(&ch.to_le_bytes());
            }
            data.extend_from_slice(&field_id.to_le_bytes());
            data.extend_from_slice(&f.memo_index.to_le_bytes());
            records.push(Record {
                tag_id: tags::HWPTAG_CTRL_HEADER,
                level,
                size: data.len() as u32,
                data,
            });
            // [Task #852 Stage 2.5] ClickHere 필드의 CTRL_DATA 자식 레코드 (0x57, 26 bytes).
            // 정답지 (samples/form-01.hwp) reverse engineering 구조:
            //   0..2   0x021b (헤더 magic)
            //   2..6   0x00000001
            //   6..8   0x4000 (HWP5 CTRL_DATA flag — 정답지 관찰)
            //   8..10  0x0001
            //   10..12 u16 LE wchar_count (필드 이름 길이)
            //   12..   UTF-16 LE 필드 이름 (예: "myMsg01")
            //
            // ctrl_data_name (HWPX `<hp:fieldBegin name="...">`) 우선, 비어있으면 생성 안 함.
            //
            // [#5838] 책갈피도 같은 자리를 쓴다. HWPX `<hp:fieldBegin type="BOOKMARK"
            // name="_top">` 은 rhwp 에서 `Field{field_type: Bookmark}` 가 되어 이 경로로
            // 오는데, 종전에는 ClickHere 만 CTRL_DATA 를 냈으므로 **책갈피 이름이 저장에서
            // 통째로 사라졌다**(이름 없는 책갈피는 상호참조·하이퍼링크의 대상이 못 된다).
            //
            // 정답지 `mydocs/pr/assets/issue7445/aift74/aift.hwp`(한컴 저작)는 같은 문서의 `%bmk` 컨트롤 아래에
            // `ParameterSet ps_id=0x021b · item id=0x4000(String) = "_top"` 을 싣는다 —
            // 위 ClickHere 구조와 **같은 바이트 모양**이다. 스펙(§4.2.10.11)도 책갈피는
            // "책갈피 이름 밖에 없다"고 못박으므로 item ID 를 새로 발명할 필요가 없다
            // (#4396 이 되돌린 것은 MEMO·수식의 이름 없는 named param 들이고, 이 건은
            // 그 반대 — 스펙과 정답지가 둘 다 있는 유일한 item ID 다).
            if matches!(f.field_type, FieldType::ClickHere | FieldType::Bookmark)
                && ctrl_data_record.is_none()
            {
                if let Some(name) = &f.ctrl_data_name {
                    if !name.is_empty() {
                        let name_utf16: Vec<u16> = name.encode_utf16().collect();
                        let nlen = name_utf16.len();
                        let mut cdata = Vec::with_capacity(12 + nlen * 2);
                        cdata.extend_from_slice(&0x021bu16.to_le_bytes());
                        cdata.extend_from_slice(&0x00000001u32.to_le_bytes());
                        cdata.extend_from_slice(&0x4000u16.to_le_bytes());
                        cdata.extend_from_slice(&0x0001u16.to_le_bytes());
                        cdata.extend_from_slice(&(nlen as u16).to_le_bytes());
                        for ch in &name_utf16 {
                            cdata.extend_from_slice(&ch.to_le_bytes());
                        }
                        records.push(Record {
                            tag_id: tags::HWPTAG_CTRL_DATA,
                            level: level + 1,
                            size: cdata.len() as u32,
                            data: cdata,
                        });
                    }
                }
            }
            // [#4396] `f.parameters`(HWPX `<hp:parameters>` 트리, HWPX 파서가 채움)에
            // `command`/`memo_index` 외 항목이 있으면 HWP5 로는 옮길 자리가 없다 —
            // `pdf/hwpspec-2024.pdf` §4.2.8(HWPTAG_CTRL_DATA, 표 61: "필드 이름이나
            // 하이퍼링크 정보를 저장" — 파라미터 셋을 감싸기만 할 뿐 필드별 item ID
            // 스키마는 스펙에 없다), §4.2.10.11(책갈피는 "책갈피이름 밖에 없다"),
            // §4.2.10.15(필드 CTRL_HEADER 는 command/id 뿐)를 확인한 결과다. 스펙에
            // 없는 값을 임의로 써넣는 대신(#4396 리뷰에서 되돌림 — 실제로
            // `hwpx_to_hwp.rs`의 0x4000+idx 순차 할당과 충돌 가능성도 있었다) 조용히
            // 버리지 않고 경고만 낸다.
            if let Some(warning) = field_parameter_loss_warning(f) {
                eprintln!("[hwp5] {warning}");
            }
        }
        // [Task #852 Stage 2.4] 양식 개체 직렬화 — CTRL_HEADER + HWPTAG_FORM_OBJECT
        Control::Form(form) => serialize_form_control(form, level, records),
        // [#4397] 덧말('tdut') — CTRL_HEADER 에 스펙 표 151 payload 를 온전히 싣는다.
        // #4677 은 짝(제어문자↔헤더)만 맞춰 한글의 본문 폐기를 막았고, 여기서
        // 내용(mainText/subText/위치/크기비율/옵션/스타일/정렬)까지 옮겨 왕복
        // 소실을 없앤다. 파서측 parse_ruby(parser/control.rs)와 레이아웃 동일.
        Control::Ruby(ruby) => {
            let mut w = ByteWriter::new();
            w.write_hwp_string(&ruby.main_text).unwrap();
            w.write_hwp_string(&ruby.ruby_text).unwrap();
            w.write_u32(u32::from(ruby.pos_type)).unwrap();
            w.write_u32(u32::from(ruby.sz_ratio)).unwrap();
            w.write_u32(ruby.option).unwrap();
            w.write_u32(u32::from(ruby.style_id_ref)).unwrap();
            w.write_u32(u32::from(ruby.align)).unwrap();
            records.push(make_ctrl_record(
                tags::CTRL_CHAR_OVERLAP,
                level,
                &w.into_bytes(),
            ));
        }
        // 미구현 컨트롤은 최소한의 CTRL_HEADER만 생성
        Control::Hyperlink(_) | Control::Unknown(_) => {
            let ctrl_id = match ctrl {
                Control::Unknown(u) => u.ctrl_id,
                _ => 0,
            };
            if ctrl_id != 0 {
                let mut data = Vec::new();
                data.extend_from_slice(&ctrl_id.to_le_bytes());
                records.push(Record {
                    tag_id: tags::HWPTAG_CTRL_HEADER,
                    level,
                    size: data.len() as u32,
                    data,
                });
            }
        }
    }

    // CTRL_DATA 레코드 복원: 일반 컨트롤은 CTRL_HEADER 바로 다음에 삽입한다.
    // Picture/Shape 컨트롤은 각 serializer가 SHAPE_COMPONENT 자식(level+2)으로 배치한다.
    if let Some(data) = ctrl_data_record {
        if !matches!(ctrl, Control::Picture(_) | Control::Shape(_)) {
            let ctrl_data_pos = insert_pos + 1; // CTRL_HEADER 바로 다음
            records.insert(
                ctrl_data_pos,
                Record {
                    tag_id: tags::HWPTAG_CTRL_DATA,
                    level: level + 1,
                    size: data.len() as u32,
                    data: data.to_vec(),
                },
            );
        }
    }
}

/// The listed record producers reserve owned storage. Other variants still
/// retain their legacy producer pending the remaining allocation audit.
pub(crate) fn try_serialize_control<S: crate::storage::Storage>(
    ctrl: &Control,
    level: u16,
    ctrl_data_record: Option<&[u8]>,
    records: &mut Vec<Record>,
    storage: &S,
) -> Result<(), S::Error> {
    let insert_pos = records.len();
    match ctrl {
        Control::Equation(eq) => {
            return serialize_equation_control(eq, level, ctrl_data_record, records, storage);
        }
        Control::Table(table) => try_serialize_table(table, level, records, storage)?,
        Control::Picture(picture) => {
            return try_serialize_picture_control(
                picture,
                level,
                ctrl_data_record,
                records,
                storage,
            );
        }
        Control::Shape(shape) => {
            return try_serialize_shape_control(shape, level, ctrl_data_record, records, storage);
        }
        Control::SectionDef(section) => {
            try_serialize_section_def(section, level, ctrl_data_record, records, storage)?
        }
        Control::ColumnDef(column) => try_serialize_column_def(column, level, records, storage)?,
        _ => {
            storage.bytes(0)?;
            serialize_control(ctrl, level, ctrl_data_record, records);
            return storage.bytes(0);
        }
    }
    if let Some(data) = ctrl_data_record {
        let data = storage.copy_slice(data)?;
        storage.reserve(records, 1)?;
        records.insert(
            insert_pos + 1,
            Record {
                tag_id: tags::HWPTAG_CTRL_DATA,
                level: level + 1,
                size: data.len() as u32,
                data,
            },
        );
    }
    storage.bytes(0)
}

struct ListHeaderFields {
    para_count: u16,
    list_attr: u32,
    text_width: u32,
    text_height: u32,
    text_ref: u8,
    num_ref: u8,
    ext_flags: u16,
    /// 바탕쪽 속성(byte 22-25): bit 0 겹치게 하기, bit 1 인쇄할 때 맨 위로 보내기.
    master_attr: u32,
}
enum ControlPayload<'a> {
    Section(&'a SectionDef),
    Column(&'a ColumnDef),
    Page(&'a PageDef),
    Footnote(&'a FootnoteShape),
    PageBorder(&'a PageBorderFill),
    HeaderFooterList(ListHeaderFields),
    Common(&'a CommonObjAttr),
    Table(&'a Table, &'a [i16]),
    Cell(&'a Cell),
    CellExtra(&'a Cell),
    Caption(&'a Caption),
    Picture(&'a Picture),
    Component(u32, &'a ShapeComponentAttr, bool),
    Drawing(u32, &'a DrawingObjAttr, bool),
    Detail(&'a ShapeObject),
    TextBox(&'a crate::model::shape::TextBox),
}
impl super::byte_writer::BinaryProducer for ControlPayload<'_> {
    fn write<W: std::io::Write>(&self, writer: &mut ByteWriter<W>) -> std::io::Result<()> {
        match self {
            Self::Section(value) => write_section_def(value, writer),
            Self::Column(value) => write_column_def(value, writer),
            Self::Page(value) => write_serialize_page_def(value, writer),
            Self::Footnote(value) => write_serialize_footnote_shape(value, writer),
            Self::PageBorder(value) => write_serialize_page_border_fill(value, writer),
            Self::HeaderFooterList(value) => write_header_footer_list_header(value, writer),
            Self::Common(value) => write_serialize_common_obj_attr(value, writer),
            Self::Table(value, row_sizes) => write_serialize_table_record(value, row_sizes, writer),
            Self::Cell(value) => write_cell_list(value, writer),
            Self::CellExtra(value) => write_cell_list_extra(value, writer),
            Self::Caption(value) => write_caption_list(value, writer),
            Self::Picture(value) => write_picture_data(value, writer),
            Self::Component(id, value, top) => write_shape_component_base(writer, *id, value, *top),
            Self::Drawing(id, value, top) => {
                write_drawing_shape_component(writer, *id, value, *top)
            }
            Self::Detail(value) => write_shape_detail(value, writer),
            Self::TextBox(value) => write_text_box_header(value, writer),
        }
    }
}
fn plain_control_payload(payload: ControlPayload<'_>) -> Vec<u8> {
    match crate::storage::Storage::binary(&crate::storage::Unbounded, &payload) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

/// [#4396] `field.parameters`(HWPX `<hp:parameters>` 트리) 중 HWP5 로 옮길 자리가 없는
/// 항목이 있으면 경고 문자열을 만든다. `command`(CTRL_HEADER 의 command)와
/// `Number`(memo_index)는 이미 HWP5 쪽 슬롯이 있으므로 손실이 아니다 — 그 둘을 뺀
/// 나머지가 하나라도 있으면 `Some`.
///
/// 순수 판정 함수로 분리해 단위 테스트가 실제 stderr 를 가로채지 않고도 이 조건을
/// 검증할 수 있게 한다. 호출부(`serialize_control`)가 실제 경고를 `eprintln!` 한다.
fn field_parameter_loss_warning(field: &Field) -> Option<String> {
    let lost: Vec<String> = field
        .parameters
        .items
        .iter()
        .filter(|p| !matches!(parameter_name(p), Some("Command") | Some("Number")))
        .map(|p| parameter_name(p).unwrap_or("<이름 없음>").to_string())
        .collect();
    if lost.is_empty() {
        return None;
    }
    Some(format!(
        "필드({:?}) 파라미터 {}개 손실 — HWP5 CTRL_DATA에 규정된 슬롯 없음(#4396): {}",
        field.field_type,
        lost.len(),
        lost.join(", ")
    ))
}

/// `Parameter` 5종 공통으로 `name` 속성을 꺼낸다(경고 메시지 조립용).
fn parameter_name(p: &Parameter) -> Option<&str> {
    match p {
        Parameter::Boolean { name, .. }
        | Parameter::Integer { name, .. }
        | Parameter::Float { name, .. }
        | Parameter::String { name, .. } => name.as_deref(),
        Parameter::List(list) => list.name.as_deref(),
    }
}

// ============================================================
// CTRL_HEADER 레코드 생성 헬퍼
// ============================================================

/// ctrl_id + ctrl_data로 CTRL_HEADER 레코드 생성
fn make_ctrl_record(ctrl_id: u32, level: u16, ctrl_data: &[u8]) -> Record {
    match try_make_ctrl_record(ctrl_id, level, ctrl_data, &crate::storage::Unbounded) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}
fn try_make_ctrl_record<S: crate::storage::Storage>(
    ctrl_id: u32,
    level: u16,
    ctrl_data: &[u8],
    storage: &S,
) -> Result<Record, S::Error> {
    let mut data = storage.vec(ctrl_data.len().saturating_add(4))?;
    data.extend_from_slice(&ctrl_id.to_le_bytes());
    data.extend_from_slice(ctrl_data);
    Ok(Record {
        tag_id: tags::HWPTAG_CTRL_HEADER,
        level,
        size: data.len() as u32,
        data,
    })
}

// ============================================================
// 구역 정의 ('secd')
// ============================================================

fn serialize_section_def(
    sd: &SectionDef,
    level: u16,
    ctrl_data_record: Option<&[u8]>,
    records: &mut Vec<Record>,
) {
    match try_serialize_section_def(
        sd,
        level,
        ctrl_data_record,
        records,
        &crate::storage::Unbounded,
    ) {
        Ok(()) => (),
        Err(never) => match never {},
    }
}
fn try_serialize_section_def<S: crate::storage::Storage>(
    sd: &SectionDef,
    level: u16,
    ctrl_data_record: Option<&[u8]>,
    records: &mut Vec<Record>,
    storage: &S,
) -> Result<(), S::Error> {
    let header = storage.binary(&ControlPayload::Section(sd))?;
    storage.push(
        records,
        try_make_ctrl_record(tags::CTRL_SECTION_DEF, level, &header, storage)?,
    )?;

    // PAGE_DEF
    storage.push(
        records,
        Record {
            tag_id: tags::HWPTAG_PAGE_DEF,
            level: level + 1,
            size: 0,
            data: storage.binary(&ControlPayload::Page(&sd.page_def))?,
        },
    )?;

    // FOOTNOTE_SHAPE (각주)
    storage.push(
        records,
        Record {
            tag_id: tags::HWPTAG_FOOTNOTE_SHAPE,
            level: level + 1,
            size: 0,
            data: storage.binary(&ControlPayload::Footnote(&sd.footnote_shape))?,
        },
    )?;

    // FOOTNOTE_SHAPE (미주)
    storage.push(
        records,
        Record {
            tag_id: tags::HWPTAG_FOOTNOTE_SHAPE,
            level: level + 1,
            size: 0,
            data: storage.binary(&ControlPayload::Footnote(&sd.endnote_shape))?,
        },
    )?;

    // PAGE_BORDER_FILL (첫 번째)
    storage.push(
        records,
        Record {
            tag_id: tags::HWPTAG_PAGE_BORDER_FILL,
            level: level + 1,
            size: 0,
            data: storage.binary(&ControlPayload::PageBorder(&sd.page_border_fill))?,
        },
    )?;

    // 추가 PAGE_BORDER_FILL (2번째, 3번째 등)
    for pbf in &sd.extra_page_border_fills {
        storage.push(
            records,
            Record {
                tag_id: tags::HWPTAG_PAGE_BORDER_FILL,
                level: level + 1,
                size: 0,
                data: storage.binary(&ControlPayload::PageBorder(pbf))?,
            },
        )?;
    }

    // 기타 자식 레코드 복원 (바탕쪽 LIST_HEADER + 문단 등)
    let mut nested_ctrl_header_seen = false;
    for raw in &sd.extra_child_records {
        let is_exact_owned_ctrl_data = ctrl_data_record.is_some_and(|data| {
            !nested_ctrl_header_seen
                && raw.tag_id == tags::HWPTAG_CTRL_DATA
                && raw.level == level.saturating_add(1)
                && raw.data.as_slice() == data
        });
        if is_exact_owned_ctrl_data {
            // 과거 parser 또는 외부 생성 IR이 같은 직접 자식 CTRL_DATA를
            // Paragraph.ctrl_data_records와 extra_child_records에 동시에 보유해도,
            // 아래 공용 복원 경로가 CTRL_HEADER 직후에 한 번만 출력하도록 한다.
            continue;
        }
        if raw.tag_id == tags::HWPTAG_CTRL_HEADER {
            // 이 경계 뒤의 CTRL_DATA는 중첩 raw 구조의 일부일 수 있으므로
            // payload가 같아도 원래 위치에서 보존한다.
            nested_ctrl_header_seen = true;
        }
        storage.push(
            records,
            Record {
                tag_id: raw.tag_id,
                level: raw.level,
                size: raw.data.len() as u32,
                data: storage.copy_slice(&raw.data)?,
            },
        )?;
    }

    // HWPX 출처 바탕쪽은 raw child record가 없으므로 MasterPage 모델에서 HWP5 LIST_HEADER
    // + 문단 목록을 materialize한다. HWP 출처는 raw 바탕쪽 LIST_HEADER가 있으면 중복 출력하지 않는다.
    let has_raw_master_page_records = sd
        .extra_child_records
        .iter()
        .any(|raw| raw.tag_id == tags::HWPTAG_LIST_HEADER && raw.level == level + 1);
    if !has_raw_master_page_records {
        // 한컴은 기본 바탕쪽 목록을 양 쪽·짝수 쪽·홀수 쪽 차례로 저장한다(구역 정의 bit 29·30·31 차례).
        let mut base: Vec<_> = sd
            .master_pages
            .iter()
            .filter(|mp| !mp.is_extension)
            .collect();
        base.sort_by_key(|mp| master_page_kind_flag(mp.apply_to));
        for master_page in base {
            try_serialize_master_page(master_page, level + 1, records, storage)?;
        }
    }
    Ok(())
}
/// 구역 정의 속성의 바탕쪽 종류 비트(bit 29 양 쪽, 30 짝수 쪽, 31 홀수 쪽). 한컴 12.30 저장본에서 확인했다.
const MASTER_PAGE_KIND_FLAGS: u32 = 0xe000_0000;
fn master_page_kind_flag(apply_to: HeaderFooterApply) -> u32 {
    match apply_to {
        HeaderFooterApply::Both => 0x2000_0000,
        HeaderFooterApply::Even => 0x4000_0000,
        HeaderFooterApply::Odd => 0x8000_0000,
    }
}

fn write_section_def<W: std::io::Write>(
    sd: &SectionDef,
    w: &mut ByteWriter<W>,
) -> std::io::Result<()> {
    // HWPX 파서(parse_start_num, pageStartsOn)는 page_num_type 필드만 세팅하고
    // flags bit 20-21은 동기화하지 않는다. HWP5는 page_num_type을 별도 필드로
    // 갖지 않고 flags bit 20-21로만 표현하므로, 여기서 반영하지 않으면 HWPX
    // 출처 문서를 HWP5로 저장할 때 홀/짝 쪽번호 시작 설정이 유실된다.
    let mut flags = (sd.flags & !0x0030_0000)
        | ((u32::from(crate::model::document::hwp_page_num_type(sd.page_num_type)) & 0x03) << 20);
    // 모델이 저장하는 기본 바탕쪽은 한컴처럼 bit 29·30·31에 양 쪽·짝수 쪽·홀수 쪽이 있는지 적는다.
    // 한컴 12.30은 이 비트가 목록과 맞지 않는 HWP를 손상된 파일로 거절한다. 원본 레코드를 다시 쓰는
    // 바탕쪽은 원본의 비트를 그대로 둔다.
    if !sd
        .extra_child_records
        .iter()
        .any(|raw| raw.tag_id == tags::HWPTAG_LIST_HEADER)
    {
        flags = (flags & !MASTER_PAGE_KIND_FLAGS)
            | sd.master_pages
                .iter()
                .filter(|master| !master.is_extension)
                .fold(0, |bits, master| {
                    bits | master_page_kind_flag(master.apply_to)
                });
    }
    w.write_u32(flags)?;
    w.write_i16(sd.column_spacing)?;
    w.write_i16(sd.line_grid)?;
    w.write_i16(sd.char_grid)?;
    w.write_u32(sd.default_tab_spacing)?;
    w.write_u16(sd.outline_numbering_id)?;
    w.write_u16(sd.page_num)?;
    w.write_u16(sd.picture_num)?;
    w.write_u16(sd.table_num)?;
    w.write_u16(sd.equation_num)?;
    // [Task #1058] HWP5 spec 표 129 정합 — SectionDef payload 26 byte (위 24 + 2 Language):
    //   UINT16 대표Language (5.0.1.5 이상)
    // 한컴 정답지는 26 byte payload + 8 byte zero (확장 영역) = 34 byte payload + 4 byte ctrl_id = 38 byte CTRL_HEADER.
    // 원본 추가 바이트 복원 (라운드트립용)
    // HWPX 출처: 한컴 default 10 byte (Language 0 + zero 8)
    let mut extra = if sd.raw_ctrl_extra.is_empty() {
        vec![0u8; 10]
    } else {
        sd.raw_ctrl_extra.clone()
    };
    // 추가 바이트의 7·8번째는 메모 모양 번호다. 모양을 가리키는 구역만 그 자리를 쓰고, 0이면 원본을 그대로 둔다.
    if sd.memo_shape_id != 0 {
        let at = crate::parser::body_text::MEMO_SHAPE_ID_AT;
        if extra.len() < at + 2 {
            extra.resize(at + 2, 0);
        }
        extra[at..at + 2].copy_from_slice(&sd.memo_shape_id.to_le_bytes());
    }
    w.write_bytes(&extra)?;
    // 대표Language 다음 UINT16(구역 끝 바탕쪽 목록 수)은 구역을 다 쓴 뒤 실제로 쓴 목록 수로 채운다
    // (serializer::body_text::set_tail_master_count).

    Ok(())
}

pub(crate) fn serialize_master_page(
    master_page: &MasterPage,
    level: u16,
    records: &mut Vec<Record>,
) {
    match try_serialize_master_page(master_page, level, records, &crate::storage::Unbounded) {
        Ok(()) => (),
        Err(never) => match never {},
    }
}
pub(crate) fn try_serialize_master_page<S: crate::storage::Storage>(
    master_page: &MasterPage,
    level: u16,
    records: &mut Vec<Record>,
    storage: &S,
) -> Result<(), S::Error> {
    let data = if !master_page.raw_list_header.is_empty() {
        let mut data = storage.copy_slice(&master_page.raw_list_header)?;
        // 원본 목록은 보존하되 지정 쪽이 바뀌면 같은 소유 필드만 갱신한다.
        if let Some(kind) = master_page
            .optional_page_number
            .and_then(|number| number.checked_add(3))
        {
            if let Some(slot) = data.get_mut(18..20) {
                slot.copy_from_slice(&kind.to_le_bytes());
            }
        }
        data
    } else {
        let (ext_flags, master_attr) = master_page_list_kind(master_page);
        storage.binary(&ControlPayload::HeaderFooterList(ListHeaderFields {
            para_count: master_page.paragraphs.len() as u16,
            list_attr: 0,
            text_width: master_page.text_width,
            text_height: master_page.text_height,
            text_ref: master_page.text_ref,
            num_ref: master_page.num_ref,
            ext_flags,
            master_attr,
        }))?
    };

    storage.push(
        records,
        Record {
            tag_id: tags::HWPTAG_LIST_HEADER,
            level,
            size: data.len() as u32,
            data,
        },
    )?;
    super::body_text::try_serialize_paragraph_list(&master_page.paragraphs, level, records, storage)
}

/// 바탕쪽 LIST_HEADER의 종류 값(byte 18-19)과 속성(byte 22-25). 한컴 12.30 저장본처럼 종류는 기본
/// 바탕쪽 0, 구역 마지막 쪽 3, 구역 안 n째 쪽 n + 3이고, 속성은 bit 0 겹치게 하기·bit 1 맨 위로 보내기다.
pub(crate) fn master_page_list_kind(master_page: &MasterPage) -> (u16, u32) {
    let kind = if master_page.is_extension {
        master_page
            .optional_page_number
            .and_then(|number| number.checked_add(3))
            .unwrap_or(3)
    } else {
        0
    };
    let overlap = master_page.is_extension && !master_page.replace_base;
    (
        kind,
        u32::from(overlap) | (u32::from(master_page.page_front) << 1),
    )
}

fn serialize_page_def(pd: &PageDef) -> Vec<u8> {
    plain_control_payload(ControlPayload::Page(pd))
}

fn write_serialize_page_def<W: std::io::Write>(
    pd: &PageDef,
    w: &mut ByteWriter<W>,
) -> std::io::Result<()> {
    w.write_u32(pd.width)?;
    w.write_u32(pd.height)?;
    w.write_u32(pd.margin_left)?;
    w.write_u32(pd.margin_right)?;
    w.write_u32(pd.margin_top)?;
    w.write_u32(pd.margin_bottom)?;
    w.write_u32(pd.margin_header)?;
    w.write_u32(pd.margin_footer)?;
    w.write_u32(pd.margin_gutter)?;
    // [#1166] 용지 방향(landscape)은 attr bit0 (parse: body_text.rs `attr & 0x01`).
    // HWPX 출처 문서는 pd.landscape 만 설정되고 attr bit0 은 0 이므로, 직렬화 시
    // landscape 를 attr bit0 에 동기화해야 HWP5 저장본이 가로 방향을 보존한다.
    let attr = if pd.landscape {
        pd.attr | 0x01
    } else {
        pd.attr & !0x01
    };
    w.write_u32(attr)?;
    Ok(())
}

fn serialize_footnote_shape(fs: &FootnoteShape) -> Vec<u8> {
    plain_control_payload(ControlPayload::Footnote(fs))
}

fn write_serialize_footnote_shape<W: std::io::Write>(
    fs: &FootnoteShape,
    w: &mut ByteWriter<W>,
) -> std::io::Result<()> {
    w.write_u32(fs.attr)?;
    w.write_u16(char_to_wchar(fs.user_char))?;
    w.write_u16(char_to_wchar(fs.prefix_char))?;
    w.write_u16(char_to_wchar(fs.suffix_char))?;
    w.write_u16(fs.start_number)?;
    // [#7862, #9049] 길이는 플래그와 독립적인 i32다. -1(5cm), 0(없음),
    // 양수 길이를 그대로 보존하고 상위 2바이트를 여백으로 덮어쓰지 않는다.
    w.write_i32(fs.separator_length)?;
    // "구분선 위" 는 다음 i16 이다. HWPX 출처 모양은 `aboveLine` 을
    // `separator_margin_top` 에 두므로 정규화 접근자로 쓴다(HWP5 출처는 원값 그대로).
    w.write_i16(fs.separator_above_margin_hu())?;
    w.write_i16(fs.note_spacing)?;
    // 한컴 UI의 주석 사이 여백(HWPX betweenNotes).
    w.write_u16(fs.raw_unknown)?;
    w.write_u8(fs.separator_line_type)?;
    w.write_u8(fs.separator_line_width)?;
    w.write_color_ref(fs.separator_color)?;
    Ok(())
}

fn serialize_page_border_fill(pbf: &PageBorderFill) -> Vec<u8> {
    plain_control_payload(ControlPayload::PageBorder(pbf))
}

fn write_serialize_page_border_fill<W: std::io::Write>(
    pbf: &PageBorderFill,
    w: &mut ByteWriter<W>,
) -> std::io::Result<()> {
    w.write_u32(pbf.attr)?;
    w.write_i16(pbf.spacing_left)?;
    w.write_i16(pbf.spacing_right)?;
    w.write_i16(pbf.spacing_top)?;
    w.write_i16(pbf.spacing_bottom)?;
    w.write_u16(pbf.border_fill_id)?;
    Ok(())
}

// ============================================================
// 단 정의 ('cold')
// ============================================================

fn serialize_column_def(cd: &ColumnDef, level: u16, records: &mut Vec<Record>) {
    match try_serialize_column_def(cd, level, records, &crate::storage::Unbounded) {
        Ok(()) => (),
        Err(never) => match never {},
    }
}
fn try_serialize_column_def<S: crate::storage::Storage>(
    cd: &ColumnDef,
    level: u16,
    records: &mut Vec<Record>,
    storage: &S,
) -> Result<(), S::Error> {
    let data = storage.binary(&ControlPayload::Column(cd))?;
    storage.push(
        records,
        try_make_ctrl_record(tags::CTRL_COLUMN_DEF, level, &data, storage)?,
    )
}
fn write_column_def<W: std::io::Write>(
    cd: &ColumnDef,
    w: &mut ByteWriter<W>,
) -> std::io::Result<()> {
    // [#7523] 파서는 bit 12 가 꺼져 있으면 단 수만큼 너비·간격 쌍을 읽는다. 단별 너비가
    // 모자라면(너비 동일을 끈 채 단 수만 정한 편집) 렌더러처럼 같은 너비로 기록한다.
    // [#8406] bit 12 는 아래 바이트 배치와 같아야 한다. 한/글은 1단이어도 bit 12 가 꺼져 있으면
    // 너비·간격 쌍으로 읽으므로, 쌍 없이 bit 12 만 끈 1단(PDF 편집 가져오기)은 단 너비 0 으로
    // 읽혀 글자마다 줄을 바꿨다(한/글 2024 Print 1쪽 → 5쪽). 너비가 있으면 1단도 쌍으로 쓴다.
    let count = cd.column_count as usize;
    let same_width = cd.same_width || cd.widths.len() < count;

    // 표 141: 속성 bit 0-15 (원본이 있으면 그대로, 없으면 재구성)
    let attr: u16 = if cd.raw_attr != 0 {
        // bit 12 는 아래 바이트 배치와 같아야 한다.
        if same_width {
            cd.raw_attr | (1 << 12)
        } else {
            cd.raw_attr & !(1 << 12)
        }
    } else {
        let mut a: u16 = match cd.column_type {
            ColumnType::Normal => 0,
            ColumnType::Distribute => 1,
            ColumnType::Parallel => 2,
        };
        // bit 2-9: 단 개수
        a |= (cd.column_count as u16 & 0xFF) << 2;
        // bit 10-11: 단 방향
        a |= match cd.direction {
            ColumnDirection::LeftToRight => 0,
            ColumnDirection::RightToLeft => 1 << 10,
            ColumnDirection::Mirror => 2 << 10,
        };
        // bit 12: 단 너비 동일
        if same_width {
            a |= 1 << 12;
        }
        a
    };

    w.write_u16(attr)?;

    // hwplib 기준: same_width 여부에 따라 바이트 순서가 다름
    if !same_width && count > 0 {
        // same_width=false: [attr2(2)] [col0_width(2) col0_gap(2)] ...
        w.write_u16(0)?; // attr2
        for i in 0..count {
            w.write_i16(cd.widths[i])?;
            let gap = cd.gaps.get(i).copied().unwrap_or(0);
            w.write_i16(gap)?;
        }
    } else {
        // 너비 동일 또는 기본 단 정의(0단): [gap(2)] [attr2(2)]
        w.write_i16(cd.spacing)?;
        w.write_u16(0)?; // attr2
    }

    w.write_u8(cd.separator_type)?;
    w.write_u8(cd.separator_width)?;
    w.write_color_ref(cd.separator_color)?;

    Ok(())
}

// ============================================================
// 표 ('tbl ')
// ============================================================

fn serialize_table(table: &Table, level: u16, records: &mut Vec<Record>) {
    match try_serialize_table(table, level, records, &crate::storage::Unbounded) {
        Ok(()) => (),
        Err(never) => match never {},
    }
}
fn try_serialize_table<S: crate::storage::Storage>(
    table: &Table,
    level: u16,
    records: &mut Vec<Record>,
    storage: &S,
) -> Result<(), S::Error> {
    // CTRL_HEADER: raw_ctrl_data는 CommonObjAttr 전체 (attr 포함)
    // Task 271에서 파싱 변경: ctrl_data 전체 = CommonObjAttr
    //
    // [#1916] raw_ctrl_data 부재 시(HWPX 파스 IR·편집기 신설 표 등) 종전에는
    // 빈 데이터를 방출해 재파스 CommonObjAttr 전체(treat_as_char/wrap/
    // flowWithText 등)가 기본값으로 붕괴했다. 다른 GSO 컨트롤과 동일하게
    // IR 의 common 으로 합성한다 (attr=0 이면 pack_common_attr_bits 경유 —
    // flow_with_text bit 13 포함). HWP5 파스본(raw 보존)·어댑터 경로(Stage 2
    // 합성)는 raw_ctrl_data 가 채워져 있어 동작 불변.
    // [#4495] raw 재사용은 봉인 검증을 거친다 — 공개 모델에서 `common` 을 직접
    // 바꾸면(봉인 불일치) raw 대신 IR 합성으로 쓴다. 봉인 None(합성 IR·봉인
    // 이전)은 종전 계약(raw 우선) 유지. raw 를 직접 갱신하는 기존 명령
    // (refresh_raw_ctrl_size 의 dual-write)은 `common` 이 봉인과 같아 통과한다.
    let raw_permitted = table
        .raw_ctrl_seal
        .is_none_or(|sealed| sealed == crate::model::raw_provenance::record_digest(&table.common));
    let composed_common;
    let ctrl_data: &[u8] = if !table.raw_ctrl_data.is_empty() && raw_permitted {
        &table.raw_ctrl_data
    } else {
        // #8114. 새 단일 칸 표에서만 비어 있는 공통 크기를 셀 크기로 채운다.
        let mut common = std::borrow::Cow::Borrowed(&table.common);
        if let [cell] = table.cells.as_slice() {
            if table.row_count == 1
                && table.col_count == 1
                && table.common.attr == 0
                && table.common.width == 0
                && table.common.height == 0
                && table.raw_ctrl_data.is_empty()
                && cell.width > 0
                && cell.height > 0
            {
                let generated = common.to_mut();
                generated.width = cell.width;
                generated.height = cell.height;
            }
        }
        composed_common = storage.binary(&ControlPayload::Common(&common))?;
        &composed_common
    };
    // [일곱 번째 계약] 개체 공통 속성 attr **bit 29 = 캡션 존재 플래그**. 한글 2022 는
    // 이 비트로 CTRL_HEADER 직후(TABLE 레코드 이전) 캡션 LIST_HEADER 유무를 판정한다 —
    // 비트와 실제 캡션이 어긋나면 레코드 스트림을 오독해 문서 전체 개방을 거부한다
    // (HWP3 변환본 크롤 스윕 COM 이등분: 40429 표 attr bit29 로 확정, 양방향 반증).
    // HWP3 어댑터·HWPX 출처는 캡션을 방출하면서도 이 비트를 안 켰다. 방출 직전 강제한다.
    let ctrl_data = try_apply_caption_attr_bit(ctrl_data, table.caption.is_some(), storage)?;
    storage.push(
        records,
        try_make_ctrl_record(tags::CTRL_TABLE, level, &ctrl_data, storage)?,
    )?;

    // 캡션 (TABLE 이전, level+1)
    if let Some(ref caption) = table.caption {
        try_serialize_caption(caption, level + 1, records, storage)?;
    }

    // A newly constructed table has no original TABLE record. Its row cache
    // is derived from actual cell starts, including rows covered by spans.
    let synthesized_sizes = if table.raw_ctrl_data.is_empty() && !table.cells.is_empty() {
        let mut counts = storage.vec(table.row_count as usize)?;
        counts.resize(table.row_count as usize, 0u16);
        for cell in &table.cells {
            if let Some(count) = counts.get_mut(cell.row as usize) {
                *count = count.saturating_add(1);
            }
        }
        Some(storage.collect(counts.into_iter().map(|count| count as i16))?)
    } else {
        None
    };
    let row_sizes = synthesized_sizes.as_deref().unwrap_or(&table.row_sizes);
    // HWPTAG_TABLE 레코드
    storage.push(
        records,
        Record {
            tag_id: tags::HWPTAG_TABLE,
            level: level + 1,
            size: 0,
            data: storage.binary(&ControlPayload::Table(table, row_sizes))?,
        },
    )?;

    // 셀 목록
    for cell in &table.cells {
        try_serialize_cell(cell, level + 1, records, storage)?;
    }
    Ok(())
}

/// HWPTAG_TABLE attr — 원본 비트는 보존하고, IR 이 가진 bit 0-1(쪽 경계에서 나눔)·
/// bit 2(제목 줄 자동 반복)만 IR 값으로 맞춘다. 원본 attr 를 통째로 재사용하면
/// `setTableProperties` 로 바꾼 두 값이 저장·재파싱 뒤 원래 값으로 돌아간다.
/// bit 0-1 은 파서가 원본에서 읽은 값과 IR 이 다를 때만 덮는다(비표준 값 3 무손실).
/// 원본이 없으면(0) IR 에서 재구성하는 것과 같다.
fn table_record_attr(table: &Table) -> u32 {
    let raw = table.raw_table_record_attr;
    let raw_page_break = match raw & 0x03 {
        1 | 3 => TablePageBreak::CellBreak,
        2 => TablePageBreak::RowBreak,
        _ => TablePageBreak::None,
    };
    let mut attr = raw;
    if raw_page_break != table.page_break {
        let bits = match table.page_break {
            TablePageBreak::None => 0x00,
            TablePageBreak::CellBreak => 0x01,
            TablePageBreak::RowBreak => 0x02,
        };
        attr = (attr & !0x03) | bits;
    }
    if table.repeat_header {
        attr |= 0x04;
    } else {
        attr &= !0x04;
    }
    attr
}

fn serialize_table_record(table: &Table) -> Vec<u8> {
    plain_control_payload(ControlPayload::Table(table, &table.row_sizes))
}

fn write_serialize_table_record<W: std::io::Write>(
    table: &Table,
    row_sizes: &[i16],
    w: &mut ByteWriter<W>,
) -> std::io::Result<()> {
    w.write_u32(table_record_attr(table))?;

    w.write_u16(table.row_count)?;
    w.write_u16(table.col_count)?;
    w.write_i16(table.cell_spacing)?;

    // 안쪽 여백
    w.write_i16(table.padding.left)?;
    w.write_i16(table.padding.right)?;
    w.write_i16(table.padding.top)?;
    w.write_i16(table.padding.bottom)?;

    // 행별 셀 수 (HWP 스펙: UINT16[NRows])
    for &count in row_sizes {
        w.write_i16(count)?;
    }

    w.write_u16(table.border_fill_id)?;

    // 영역 속성: UINT16 nZones + TableZone[nZones].
    //
    // `셀 테두리/배경 - 하나의 셀처럼 적용`은 개별 셀이 아니라 TABLE cellzone
    // overlay로 저장되어야 한컴에서 선택 영역 전체 대각선으로 표시된다.
    w.write_u16(table.zones.len() as u16)?;
    for zone in &table.zones {
        w.write_u16(zone.start_row)?;
        w.write_u16(zone.start_col)?;
        w.write_u16(zone.end_row)?;
        w.write_u16(zone.end_col)?;
        w.write_u16(zone.border_fill_id)?;
    }

    // 원본 추가 바이트 복원 (라운드트립용)
    if !table.raw_table_record_extra.is_empty() {
        w.write_bytes(&table.raw_table_record_extra)?;
    }

    Ok(())
}

fn serialize_cell(cell: &Cell, level: u16, records: &mut Vec<Record>) {
    match try_serialize_cell(cell, level, records, &crate::storage::Unbounded) {
        Ok(()) => (),
        Err(never) => match never {},
    }
}
fn try_serialize_cell<S: crate::storage::Storage>(
    cell: &Cell,
    level: u16,
    records: &mut Vec<Record>,
    storage: &S,
) -> Result<(), S::Error> {
    let data = storage.binary(&ControlPayload::Cell(cell))?;
    storage.push(
        records,
        Record {
            tag_id: tags::HWPTAG_LIST_HEADER,
            level,
            size: 0,
            data,
        },
    )?;
    super::body_text::try_serialize_paragraph_list(&cell.paragraphs, level, records, storage)
}
fn write_cell_list<W: std::io::Write>(cell: &Cell, w: &mut ByteWriter<W>) -> std::io::Result<()> {
    // LIST_HEADER 공통 (6 + 2 = 8바이트)
    let n_paragraphs = cell.paragraphs.len() as u16;
    w.write_u16(n_paragraphs)?;

    // list_attr 재구성 (text_direction + vertical_align)
    let v_align_code: u32 = match cell.vertical_align {
        VerticalAlign::Top => 0,
        VerticalAlign::Center => 1,
        VerticalAlign::Bottom => 2,
    };
    // [#4898] 줄바꿈 방식(bit 19~20)을 함께 되돌린다 — 빼먹으면 SQUEEZE 셀이 BREAK 로
    // 굳어 한글이 줄을 다시 나눈다(줄 수 → 셀 높이 → 표 높이 → 쪽수).
    let list_attr: u32 = ((cell.text_direction as u32) << 16)
        | (((cell.line_wrap as u32) & 0x03) << 19)
        | (v_align_code << 21);
    w.write_u32(list_attr)?;
    // 파싱한 HWP5 셀은 raw_list_extra에 LIST_HEADER 확장 바이트를 보존한다.
    // 이 경우 width_ref=0도 유효한 원본값이므로 그대로 기록한다. 반대로 새로
    // 만든 셀은 한컴 호환 47바이트 LIST_HEADER 계약을 위해 기본값 0x0400을 쓴다.
    let list_header_width_ref = if cell.list_header_width_ref == 0 && cell.raw_list_extra.is_empty()
    {
        0x0400
    } else {
        cell.list_header_width_ref
    };
    w.write_u16(list_header_width_ref)?;

    // 셀 속성
    w.write_u16(cell.col)?;
    w.write_u16(cell.row)?;
    w.write_u16(cell.col_span)?;
    w.write_u16(cell.row_span)?;
    w.write_u32(cell.width)?;
    w.write_u32(cell.height)?;
    w.write_i16(cell.padding.left)?;
    w.write_i16(cell.padding.right)?;
    w.write_i16(cell.padding.top)?;
    w.write_i16(cell.padding.bottom)?;
    w.write_u16(cell.border_fill_id)?;

    // 원본 추가 바이트 복원. HWPX/신규 생성 셀에는 원본이 없으므로
    // 한컴 저장본의 셀 LIST_HEADER 47바이트 contract에 맞춰 폭 참조를 보강한다.
    // [#1808] 모델의 field_name 과 raw_list_extra 인코딩이 일치하면 원본 보존,
    // 불일치(HWPX 출처 셀 필드, 편집기 변경)면 한컴 계약대로 재구성한다.
    if !cell.raw_list_extra.is_empty() && raw_cell_field_name_matches(cell) {
        w.write_bytes(&cell.raw_list_extra)?;
    } else {
        write_cell_list_extra(cell, w)?;
    }

    Ok(())
}

/// Compare the parser's lossy UTF-16 surface without creating a temporary String.
fn raw_cell_field_name_matches(cell: &Cell) -> bool {
    let Some(units) = crate::parser::control::cell_field_name_units(&cell.raw_list_extra) else {
        return cell.field_name.is_none();
    };
    let Some(name) = cell.field_name.as_deref() else {
        return false;
    };
    char::decode_utf16(units)
        .map(|scalar| scalar.unwrap_or(char::REPLACEMENT_CHARACTER))
        .eq(name.chars())
}

/// [#1808] 셀 LIST_HEADER 추가 바이트(34바이트 이후) 재구성 — 한컴 계약.
///
/// 필드 없는 셀: width(4) + 0×9 = 13바이트.
/// 필드 셀 (한컴 원본 admrul_0039/0045 대조로 확정한 레이아웃):
///   [0..4]   width (u32 LE)
///   [4..8]   ff 1b 02 01 (필드 속성 마커)
///   [8..12]  00 ×4
///   [12..15] 40 01 00
///   [15..17] name_len (u16 LE)
///   [17..]   UTF-16LE 필드 이름
///   [+8]     00 ×8
/// 파서 대칭: parser::control::parse_cell_field_name (offset 15/17).
fn build_cell_list_extra(cell: &Cell) -> Vec<u8> {
    plain_control_payload(ControlPayload::CellExtra(cell))
}
fn write_cell_list_extra<W: std::io::Write>(
    cell: &Cell,
    w: &mut ByteWriter<W>,
) -> std::io::Result<()> {
    let width_bytes: [u8; 4] = if cell.raw_list_extra.len() >= 4 {
        cell.raw_list_extra[0..4].try_into().unwrap()
    } else {
        cell.width.to_le_bytes()
    };
    w.write_bytes(&width_bytes)?;
    if let Some(name) = cell.field_name.as_deref().filter(|name| !name.is_empty()) {
        w.write_bytes(&[0xff, 0x1b, 0x02, 0x01, 0x00, 0x00, 0x00, 0x00])?;
        w.write_bytes(&[0x40, 0x01, 0x00])?;
        w.write_u16(name.encode_utf16().count() as u16)?;
        for unit in name.encode_utf16() {
            w.write_u16(unit)?;
        }
        w.write_zeros(8)?;
    } else {
        w.write_zeros(9)?;
    }
    Ok(())
}

fn serialize_caption(caption: &Caption, level: u16, records: &mut Vec<Record>) {
    match try_serialize_caption(caption, level, records, &crate::storage::Unbounded) {
        Ok(()) => (),
        Err(never) => match never {},
    }
}
fn try_serialize_caption<S: crate::storage::Storage>(
    caption: &Caption,
    level: u16,
    records: &mut Vec<Record>,
    storage: &S,
) -> Result<(), S::Error> {
    let data = storage.binary(&ControlPayload::Caption(caption))?;
    storage.push(
        records,
        Record {
            tag_id: tags::HWPTAG_LIST_HEADER,
            level,
            size: 0,
            data,
        },
    )?;
    super::body_text::try_serialize_paragraph_list(&caption.paragraphs, level, records, storage)
}
fn write_caption_list<W: std::io::Write>(
    caption: &Caption,
    w: &mut ByteWriter<W>,
) -> std::io::Result<()> {
    // LIST_HEADER 공통 (8바이트: n_para + list_attr + width_ref)
    let n_paragraphs = caption.paragraphs.len() as u16;
    w.write_u16(n_paragraphs)?;
    // list_attr: bit 19~20 = 줄바꿈 방식, bit 21~22 = 세로 정렬 (Left/Right 캡션용)
    let vert_align_bits: u32 = match caption.vert_align {
        CaptionVertAlign::Top => 0,
        CaptionVertAlign::Center => 1,
        CaptionVertAlign::Bottom => 2,
    };
    let list_attr: u32 = (u32::from(caption.line_wrap) & 0x03) << 19 | vert_align_bits << 21;
    w.write_u32(list_attr)?;
    w.write_u16(0)?; // width_ref

    // 캡션 데이터
    let dir_val: u32 = match caption.direction {
        CaptionDirection::Left => 0,
        CaptionDirection::Right => 1,
        CaptionDirection::Top => 2,
        CaptionDirection::Bottom => 3,
    };
    let mut caption_attr = dir_val;
    if caption.include_margin {
        caption_attr |= 0x04;
    }
    w.write_u32(caption_attr)?;
    w.write_u32(caption.width)?;
    w.write_i16(caption.spacing)?;
    w.write_u32(caption.max_width)?;
    // 예약 필드 8바이트 (한컴 호환성: 원본 파일은 30바이트 LIST_HEADER)
    w.write_u32(0)?;
    w.write_u32(0)?;

    Ok(())
}

// ============================================================
// 머리말/꼬리말 ('head'/'foot')
// ============================================================

fn serialize_header_control(header: &Header, level: u16, records: &mut Vec<Record>) {
    let attr: u32 = if header.raw_attr != 0 {
        header.raw_attr
    } else {
        match header.apply_to {
            HeaderFooterApply::Both => 0,
            HeaderFooterApply::Even => 1,
            HeaderFooterApply::Odd => 2,
        }
    };
    let mut w = ByteWriter::new();
    w.write_u32(attr).unwrap();
    if !header.raw_ctrl_extra.is_empty() {
        w.write_bytes(&header.raw_ctrl_extra).unwrap();
    }
    records.push(make_ctrl_record(tags::CTRL_HEADER, level, w.as_bytes()));

    // LIST_HEADER + 문단
    serialize_header_footer_list_header_with_paragraphs(
        &header.paragraphs,
        HeaderFooterListLayout {
            list_attr: header.list_attr,
            text_width: header.text_width,
            text_height: header.text_height,
            text_ref: header.text_ref,
            num_ref: header.num_ref,
        },
        level + 1,
        records,
    );
}

fn serialize_footer_control(footer: &Footer, level: u16, records: &mut Vec<Record>) {
    let attr: u32 = if footer.raw_attr != 0 {
        footer.raw_attr
    } else {
        match footer.apply_to {
            HeaderFooterApply::Both => 0,
            HeaderFooterApply::Even => 1,
            HeaderFooterApply::Odd => 2,
        }
    };
    let mut w = ByteWriter::new();
    w.write_u32(attr).unwrap();
    if !footer.raw_ctrl_extra.is_empty() {
        w.write_bytes(&footer.raw_ctrl_extra).unwrap();
    }
    records.push(make_ctrl_record(tags::CTRL_FOOTER, level, w.as_bytes()));

    serialize_header_footer_list_header_with_paragraphs(
        &footer.paragraphs,
        HeaderFooterListLayout {
            list_attr: footer.list_attr,
            text_width: footer.text_width,
            text_height: footer.text_height,
            text_ref: footer.text_ref,
            num_ref: footer.num_ref,
        },
        level + 1,
        records,
    );
}

// ============================================================
// 각주/미주 ('fn  '/'en  ')
// ============================================================

fn serialize_footnote(fn_: &Footnote, level: u16, records: &mut Vec<Record>) {
    // [Task #1050] hwplib::ForControlFootnote::ctrlHeader 정합 — size=20 형식
    //   number(UInt4) + before(WChar) + after(WChar) + numberShape(UInt4) + instanceId(UInt4)
    let mut w = ByteWriter::new();
    w.write_u32(fn_.number as u32).unwrap();
    w.write_u16(fn_.before_decoration_letter).unwrap();
    // after_decoration_letter 를 IR 값 그대로 방출한다. 종전엔 0 을 ')'(0x0029)로
    // 치환해, 닫는 장식이 없는(0) HWP5 각주가 저장 시 ')' 로 오염됐다. 생성 경로
    // (insert_footnote_native, HWPX 파서)는 항상 0x0029/실제값을 명시 설정하므로
    // 이 치환은 불필요하고, before_decoration_letter 방출과도 비대칭이었다.
    w.write_u16(fn_.after_decoration_letter).unwrap();
    w.write_u32(fn_.number_shape).unwrap();
    w.write_u32(fn_.instance_id).unwrap();
    records.push(make_ctrl_record(tags::CTRL_FOOTNOTE, level, w.as_bytes()));

    serialize_footnote_endnote_list_header(
        &fn_.paragraphs,
        fn_.list_header_property,
        level + 1,
        records,
    );
}

fn serialize_endnote(en: &Endnote, level: u16, records: &mut Vec<Record>) {
    // [Task #1050] Footnote 와 동일 구조
    let mut w = ByteWriter::new();
    w.write_u32(en.number as u32).unwrap();
    w.write_u16(en.before_decoration_letter).unwrap();
    // after_decoration_letter 를 IR 값 그대로 방출(footnote 와 동일 근거).
    w.write_u16(en.after_decoration_letter).unwrap();
    w.write_u32(en.number_shape).unwrap();
    w.write_u32(en.instance_id).unwrap();
    records.push(make_ctrl_record(tags::CTRL_ENDNOTE, level, w.as_bytes()));

    serialize_footnote_endnote_list_header(
        &en.paragraphs,
        en.list_header_property,
        level + 1,
        records,
    );
}

/// [Task #1050] CTRL_FOOTNOTE / CTRL_ENDNOTE 의 LIST_HEADER 직렬화 (size=16 형식).
/// 형식: paraCount(SInt4) + property(UInt4) + 8 byte zero padding.
/// 참조: `hwplib::ForListHeaderForFootnodeEndnote`.
fn serialize_footnote_endnote_list_header(
    paragraphs: &[Paragraph],
    property: u32,
    level: u16,
    records: &mut Vec<Record>,
) {
    let mut w = ByteWriter::new();
    w.write_i32(paragraphs.len() as i32).unwrap();
    w.write_u32(property).unwrap();
    w.write_bytes(&[0u8; 8]).unwrap(); // 8 byte zero padding
    records.push(Record {
        tag_id: tags::HWPTAG_LIST_HEADER,
        level,
        size: 0,
        data: w.into_bytes(),
    });

    // 문단 목록 (LIST_HEADER 와 같은 레벨)
    serialize_paragraph_list(paragraphs, level, records);
}

// ============================================================
// 숨은 설명 ('tcmt')
// ============================================================

fn serialize_hidden_comment(comment: &HiddenComment, level: u16, records: &mut Vec<Record>) {
    records.push(make_ctrl_record(tags::CTRL_HIDDEN_COMMENT, level, &[]));
    // 새 숨은 설명은 8바이트 공통부로 쓴다. 한컴이 남긴 확장은
    // 그 설명이 소유하고 문단 수만 다시 계산한다.
    let mut data = (comment.paragraphs.len() as u32).to_le_bytes().to_vec();
    data.extend_from_slice(&comment.list_attr.to_le_bytes());
    if let Some(extension) = &comment.list_header_extension {
        data.extend_from_slice(extension);
    }
    records.push(Record {
        tag_id: tags::HWPTAG_LIST_HEADER,
        level: level + 1,
        size: 0,
        data,
    });
    serialize_paragraph_list(&comment.paragraphs, level + 1, records);
}

// ============================================================
// 단순 컨트롤
// ============================================================

fn serialize_auto_number(an: &AutoNumber) -> Vec<u8> {
    let type_val: u32 = match an.number_type {
        AutoNumberType::Page => 0,
        AutoNumberType::Footnote => 1,
        AutoNumberType::Endnote => 2,
        AutoNumberType::Picture => 3,
        AutoNumberType::Table => 4,
        AutoNumberType::Equation => 5,
        AutoNumberType::TotalPage => 6,
    };
    let mut attr: u32 = type_val & 0x0F;
    attr |= ((an.format as u32) & 0xFF) << 4; // bit 4~11: 번호 모양
    if an.superscript {
        attr |= 0x1000; // bit 12: 위 첨자
    }
    let mut data = Vec::new();
    data.extend_from_slice(&attr.to_le_bytes());
    // number가 0이면 assigned_number를 사용 (캡션 등 새로 생성된 AutoNumber)
    let num = if an.number > 0 {
        an.number
    } else {
        an.assigned_number
    };
    data.extend_from_slice(&num.to_le_bytes());
    data.extend_from_slice(&char_to_wchar(an.user_symbol).to_le_bytes());
    data.extend_from_slice(&char_to_wchar(an.prefix_char).to_le_bytes());
    data.extend_from_slice(&char_to_wchar(an.suffix_char).to_le_bytes());
    data
}

fn serialize_new_number(nn: &NewNumber) -> Vec<u8> {
    let type_val: u32 = match nn.number_type {
        AutoNumberType::Page => 0,
        AutoNumberType::Footnote => 1,
        AutoNumberType::Endnote => 2,
        AutoNumberType::Picture => 3,
        AutoNumberType::Table => 4,
        AutoNumberType::Equation => 5,
        AutoNumberType::TotalPage => 6,
    };
    let attr: u32 = type_val & 0x0F;
    let mut data = Vec::new();
    data.extend_from_slice(&attr.to_le_bytes());
    data.extend_from_slice(&nn.number.to_le_bytes());
    data
}

fn serialize_page_num_pos(pnp: &PageNumberPos) -> Vec<u8> {
    let attr: u32 = (pnp.format as u32 & 0xFF) | ((pnp.position as u32 & 0x0F) << 8);
    let mut data = Vec::new();
    data.extend_from_slice(&attr.to_le_bytes());
    data.extend_from_slice(&char_to_wchar(pnp.user_symbol).to_le_bytes());
    data.extend_from_slice(&char_to_wchar(pnp.prefix_char).to_le_bytes());
    data.extend_from_slice(&char_to_wchar(pnp.suffix_char).to_le_bytes());
    data.extend_from_slice(&char_to_wchar(pnp.dash_char).to_le_bytes());
    data
}

fn serialize_page_hide(ph: &PageHide) -> Vec<u8> {
    let mut attr: u32 = 0;
    if ph.hide_header {
        attr |= 0x01;
    }
    if ph.hide_footer {
        attr |= 0x02;
    }
    if ph.hide_master_page {
        attr |= 0x04;
    }
    if ph.hide_border {
        attr |= 0x08;
    }
    if ph.hide_fill {
        attr |= 0x10;
    }
    if ph.hide_page_num {
        attr |= 0x20;
    }
    attr.to_le_bytes().to_vec()
}

/// 찾아보기 표식 payload — 책갈피와 달리 키가 CTRL_HEADER 안에 들어간다.
///
/// 실측(06926): `ctrl_id` 뒤에 곧바로 `WORD+WCHAR[]` 두 벌과 예약 4바이트가 오고,
/// 뒤따르는 CTRL_DATA 레코드는 없다.
fn serialize_index_mark_payload(im: &IndexMark) -> Vec<u8> {
    let mut w = ByteWriter::new();
    for key in [&im.first_key, &im.second_key] {
        let utf16: Vec<u16> = key.encode_utf16().collect();
        w.write_u16(utf16.len() as u16).unwrap();
        for ch in utf16 {
            w.write_u16(ch).unwrap();
        }
    }
    // 예약 4바이트 — 실측 전부 0.
    w.write_u32(0).unwrap();
    w.into_bytes()
}

fn serialize_bookmark_ctrl_data(bm: &Bookmark) -> Option<Vec<u8>> {
    if bm.name.is_empty() {
        return None;
    }

    let mut w = ByteWriter::new();
    w.write_u16(0x021b).unwrap(); // ParameterSet id
    w.write_u16(1).unwrap(); // item count
    w.write_u16(0).unwrap(); // dummy
    w.write_u16(0x4000).unwrap(); // item id: bookmark name
    w.write_u16(0x0001).unwrap(); // string

    let utf16: Vec<u16> = bm.name.encode_utf16().collect();
    w.write_u16(utf16.len() as u16).unwrap();
    for ch in utf16 {
        w.write_u16(ch).unwrap();
    }

    Some(w.into_bytes())
}

/// 글자 겹침 직렬화 (HWP 스펙 표 152)
///
/// [#3143] 미검증 `as` 캐스팅 방어:
/// - 겹칠 글자는 `encode_utf16()` 으로 서로게이트 쌍을 포함해 인코딩하고,
///   카운트는 파서(parse_char_overlap)와 대칭인 UTF-16 코드유닛 수로 기록한다.
///   (기존 `ch as u16` 은 비BMP 문자를 하위 16비트로 절단했다.)
/// - 카운트 필드(u16/u8)는 타입 한계로 상한을 두고 기록 배열도 함께 절단해
///   카운트와 실제 데이터가 항상 일치하도록 보장한다.
fn serialize_char_overlap(co: &CharOverlap) -> Vec<u8> {
    let mut w = ByteWriter::new();

    // 겹칠 글자: WCHAR(UTF-16LE) 배열, 서로게이트 쌍 포함. HWP 밖에서 온 겹침은
    // 한컴 저장본처럼 표지(테두리 글자·전각 공백)를 앞에 둔다.
    let prefix = (!co.hwp_wire_chars).then(|| co.hwp_prefix()).flatten();
    let mut utf16: Vec<u16> = Vec::with_capacity(co.chars.len() + 1);
    let mut buf = [0u16; 2];
    for ch in prefix.into_iter().chain(co.chars.iter().copied()) {
        utf16.extend_from_slice(ch.encode_utf16(&mut buf));
    }
    // u16 카운트 필드 wraparound 방지 (스펙상 최대 9글자라 실사용에선 도달하지 않음)
    utf16.truncate(u16::MAX as usize);
    // 절단 끝이 홀로 남은 상위 서로게이트면 함께 제거
    if matches!(utf16.last(), Some(&last) if (0xD800..=0xDBFF).contains(&last)) {
        utf16.pop();
    }
    w.write_u16(utf16.len() as u16).unwrap();
    for unit in utf16 {
        w.write_u16(unit).unwrap();
    }

    w.write_u8(co.border_type).unwrap();
    w.write_i8(co.inner_char_size).unwrap();
    w.write_u8(co.expansion).unwrap();

    // charshape 카운트: u8 wraparound 방지 — 카운트와 기록 개수를 함께 상한 절단
    let n_ids = co.char_shape_ids.len().min(u8::MAX as usize);
    w.write_u8(n_ids as u8).unwrap();
    for &id in &co.char_shape_ids[..n_ids] {
        w.write_u32(id).unwrap();
    }
    w.into_bytes()
}

// ============================================================
// 그림 ('gso ' + Picture)
// ============================================================

fn serialize_picture_control(
    pic: &Picture,
    level: u16,
    ctrl_data_record: Option<&[u8]>,
    records: &mut Vec<Record>,
) {
    match try_serialize_picture_control(
        pic,
        level,
        ctrl_data_record,
        records,
        &crate::storage::Unbounded,
    ) {
        Ok(()) => (),
        Err(never) => match never {},
    }
}

// #8114. 기본 모델에 크기와 내장 이미지 픽셀 수만 채워 만든 그림에는
// 프레임이 없다. 명시적으로 저장된 좌표와 자르기, 변환 행렬은 그대로 둔다.
fn embedded_picture_frame(pic: &Picture) -> Option<Picture> {
    let shape = &pic.shape_attr;
    let (width, height) = pic.img_dim;
    let frame = &pic.common;
    if pic.image_attr.bin_data_id == 0
        || pic.image_attr.external_path.is_some()
        || frame.attr != 0
        || frame.width == 0
        || frame.height == 0
        || frame.width > i32::MAX as u32
        || frame.height > i32::MAX as u32
        || width == 0
        || height == 0
        || width > i32::MAX as u32 / 75
        || height > i32::MAX as u32 / 75
        || shape.local_file_version != 0
        || shape.original_width != 0
        || shape.original_height != 0
        || shape.current_width != 0
        || shape.current_height != 0
        || !shape.raw_rendering.is_empty()
        || !pic.raw_picture_extra.is_empty()
        || pic.hwpx_zero_img_rect
        || pic.border_x != [0; 4]
        || pic.border_y != [0; 4]
        || [pic.crop.left, pic.crop.top, pic.crop.right, pic.crop.bottom] != [0; 4]
    {
        return None;
    }
    let geometry =
        Picture::from_embedded_image(frame.clone(), pic.image_attr.bin_data_id, width, height);
    let mut saved = pic.clone();
    saved.shape_attr = geometry.shape_attr;
    saved.border_x = geometry.border_x;
    saved.border_y = geometry.border_y;
    saved.crop = geometry.crop;
    saved.img_dim = geometry.img_dim;
    Some(saved)
}

fn try_serialize_picture_control<S: crate::storage::Storage>(
    pic: &Picture,
    level: u16,
    ctrl_data_record: Option<&[u8]>,
    records: &mut Vec<Record>,
    storage: &S,
) -> Result<(), S::Error> {
    let generated = embedded_picture_frame(pic);
    let pic = generated.as_ref().unwrap_or(pic);
    let drop_cap = pic.common.drop_cap_style.hwp5_ctrl_data();
    let (header_data, component_data) = shape_ctrl_data(
        &pic.common,
        ctrl_data_record,
        drop_cap.as_ref().map(|p| p.as_slice()),
    );
    let mut header = storage.binary(&ControlPayload::Common(&pic.common))?;
    set_caption_attr_bit(&mut header, pic.caption.is_some());
    let record = try_make_ctrl_record(tags::CTRL_GEN_SHAPE, level, &header, storage)?;
    storage.push(records, record)?;
    try_ctrl_data_record(header_data, level + 1, records, storage)?;
    if let Some(caption) = &pic.caption {
        try_serialize_caption(caption, level + 1, records, storage)?;
    }
    try_payload_record(
        ControlPayload::Component(tags::SHAPE_PICTURE_ID, &pic.shape_attr, true),
        tags::HWPTAG_SHAPE_COMPONENT,
        level + 1,
        records,
        storage,
    )?;
    try_ctrl_data_record(component_data, level + 2, records, storage)?;
    try_payload_record(
        ControlPayload::Picture(pic),
        tags::HWPTAG_SHAPE_COMPONENT_PICTURE,
        level + 2,
        records,
        storage,
    )
}

fn try_payload_record<S: crate::storage::Storage>(
    payload: ControlPayload<'_>,
    tag_id: u16,
    level: u16,
    records: &mut Vec<Record>,
    storage: &S,
) -> Result<(), S::Error> {
    let data = storage.binary(&payload)?;
    storage.push(
        records,
        Record {
            tag_id,
            level,
            size: 0,
            data,
        },
    )
}

fn try_ctrl_data_record<S: crate::storage::Storage>(
    data: Option<&[u8]>,
    level: u16,
    records: &mut Vec<Record>,
    storage: &S,
) -> Result<(), S::Error> {
    if let Some(data) = data {
        let data = storage.copy_slice(data)?;
        storage.push(
            records,
            Record {
                tag_id: tags::HWPTAG_CTRL_DATA,
                level,
                size: data.len() as u32,
                data,
            },
        )?;
    }
    Ok(())
}

fn serialize_picture_data(pic: &Picture) -> Vec<u8> {
    plain_control_payload(ControlPayload::Picture(pic))
}

fn write_picture_data<W: std::io::Write>(
    pic: &Picture,
    w: &mut ByteWriter<W>,
) -> std::io::Result<()> {
    w.write_color_ref(pic.border_color)?;
    w.write_i32(pic.border_width)?;
    // 테두리 속성 워드(선 종류/끝모양 등, 표 87). 파서는 pic.border_attr.attr 로
    // 읽지만 종전엔 0 을 고정 방출해 스타일 테두리가 저장 시 유실됐다.
    w.write_u32(pic.border_attr.attr)?; // border_attr

    for &x in &pic.border_x {
        w.write_i32(x)?;
    }
    for &y in &pic.border_y {
        w.write_i32(y)?;
    }

    // 자르기 정보
    w.write_i32(pic.crop.left)?;
    w.write_i32(pic.crop.top)?;
    w.write_i32(pic.crop.right)?;
    w.write_i32(pic.crop.bottom)?;

    // 안쪽 여백
    w.write_i16(pic.padding.left)?;
    w.write_i16(pic.padding.right)?;
    w.write_i16(pic.padding.top)?;
    w.write_i16(pic.padding.bottom)?;

    // HWP5는 명암→밝기 순서로 저장한다. parser와 대칭인 의미 IR 변환이다.
    w.write_i8(pic.image_attr.contrast)?;
    w.write_i8(pic.image_attr.brightness)?;
    let effect_val: u8 = match pic.image_attr.effect {
        ImageEffect::RealPic => 0,
        ImageEffect::GrayScale => 1,
        ImageEffect::BlackWhite => 2,
        ImageEffect::Pattern8x8 => 3,
    };
    w.write_u8(effect_val)?;
    w.write_u16(pic.image_attr.bin_data_id)?;

    // 원본 추가 바이트 복원 (라운드트립 보존)
    if !pic.raw_picture_extra.is_empty() {
        write_picture_extra(pic, w)?;
    } else {
        // border_opacity(1) + instance_id(4) + image_effect(4) = 9바이트
        w.write_u8(pic.border_opacity)?;
        w.write_u32(pic.instance_id)?;
        if let Some(radius) = pic.effects.soft_edge_radius {
            write_picture_soft_edge(radius, w)?;
        } else {
            w.write_u32(0)?; // image_effect_extra
        }
        // 원본 이미지 크기(HWPUNIT) + 플래그(1): 한컴 호환 추가 9바이트
        // [#1929] IR img_dim(HWPX hp:imgDim 대응)이 있으면 우선 기록 —
        // 종전 crop 폴백만으로는 HWPX→HWP5 왕복에서 imgDim 소실.
        let (dim_w, dim_h) = if pic.img_dim != (0, 0) {
            pic.img_dim
        } else {
            (pic.crop.right as u32, pic.crop.bottom as u32)
        };
        w.write_u32(dim_w)?; // original width
        w.write_u32(dim_h)?; // original height
        w.write_u8(pic.image_attr.transparency_alpha_byte())?;
    }

    Ok(())
}

fn write_picture_extra<W: std::io::Write>(
    pic: &Picture,
    w: &mut ByteWriter<W>,
) -> std::io::Result<()> {
    let extra = &pic.raw_picture_extra;
    let transparency = pic.image_attr.transparency_alpha_byte();
    let layout = crate::model::image::picture_extra_layout(extra);
    let old_radius = crate::model::image::picture_soft_edge_radius(extra);
    let plain_tail = matches!(extra.len(), 9 | 17 | 18) && extra.get(5..9) == Some(&[0, 0, 0, 0]);
    if old_radius.is_some() || (plain_tail && pic.effects.soft_edge_radius.is_some()) {
        // 확인한 단독 효과만 현재 모델에서 갱신한다. 알 수 없는 복합 효과의
        // 가변 바이트를 재구성하거나 원본 크기와 반경을 혼동하지 않는다.
        let start = if old_radius.is_some() { 13 } else { 9 };
        w.write_bytes(&extra[..5])?;
        if let Some(radius) = pic.effects.soft_edge_radius {
            write_picture_soft_edge(radius, w)?;
        } else {
            w.write_u32(0)?;
        }
        if let Some(alpha) = layout.alpha_offset {
            w.write_bytes(&extra[start..alpha])?;
            w.write_u8(transparency)?;
            w.write_bytes(&extra[alpha + 1..])?;
        } else {
            w.write_bytes(&extra[start..])?;
            // 생략된 alpha는 기본 불투명이다. 투명도를 실제로 편집한 경우만
            // 새 꼬리를 붙이며 원본의 누락된 크기를 임의로 materialize하지 않는다.
            if pic.image_attr.clamped_transparency() > 0 {
                if extra.len() == start {
                    // crop 끝점은 전체 원본 크기가 아니다. 알려지지 않은
                    // imgDim은 0으로 유지해 실제 bitmap의 기존 기준을 보존한다.
                    w.write_u32(pic.img_dim.0)?;
                    w.write_u32(pic.img_dim.1)?;
                }
                w.write_u8(transparency)?;
            }
        }
        return Ok(());
    }
    if let Some(alpha_offset) = layout.alpha_offset {
        w.write_bytes(&extra[..alpha_offset])?;
        w.write_u8(transparency)?;
        w.write_bytes(&extra[alpha_offset + 1..])?;
    } else if extra.len() > 18 {
        // 그림 효과 정보가 있고 투명도 바이트가 생략된 꼬리: 원본 크기 뒤에 붙인다.
        w.write_bytes(extra)?;
        if transparency > 0 {
            w.write_u8(transparency)?;
        }
    } else {
        w.write_bytes(extra)?;
        if transparency > 0 {
            let width = if pic.shape_attr.original_width > 0 {
                pic.shape_attr.original_width
            } else {
                pic.crop.right.max(0) as u32
            };
            let height = if pic.shape_attr.original_height > 0 {
                pic.shape_attr.original_height
            } else {
                pic.crop.bottom.max(0) as u32
            };
            w.write_u32(width)?;
            w.write_u32(height)?;
            w.write_u8(transparency)?;
        }
    }
    Ok(())
}

fn write_picture_soft_edge<W: std::io::Write>(
    radius: f64,
    w: &mut ByteWriter<W>,
) -> std::io::Result<()> {
    let radius = radius as f32;
    if !radius.is_finite() || radius < 0.0 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "부드러운 가장자리 반경이 HWP5 f32 범위를 벗어납니다",
        ));
    }
    w.write_u32(4)?;
    w.write_bytes(&radius.to_le_bytes())
}

// ============================================================
// 도형 ('gso ' + Shape)
// ============================================================

/// 원본의 레코드 소유권을 보존한다. 첫 글자 장식을 편집한 경우에만
/// 한/글의 두 장식 슬롯을 갱신하며, 다른 용도의 ParameterSet은 덮어쓰지 않는다.
fn shape_ctrl_data<'a>(
    common: &'a CommonObjAttr,
    component: Option<&'a [u8]>,
    drop_cap: Option<&'a [u8]>,
) -> (Option<&'a [u8]>, Option<&'a [u8]>) {
    let header = common.hwp5_header_ctrl_data.as_deref();
    let original_style = [header, component]
        .into_iter()
        .flatten()
        .find(|data| DropCapStyle::from_hwp5_ctrl_data(data).is_some());
    if original_style == drop_cap {
        return (header, component);
    }
    let update_style = |slot: Option<&'a [u8]>| match slot {
        Some(data) if DropCapStyle::from_hwp5_ctrl_data(data).is_none() => Some(data),
        _ => drop_cap,
    };
    (update_style(header), update_style(component))
}

fn serialize_shape_control(
    shape: &ShapeObject,
    level: u16,
    ctrl_data_record: Option<&[u8]>,
    records: &mut Vec<Record>,
) {
    // Preserve the original absence of CTRL_DATA for the shared primitive
    // producer: synthesized rectangles emit both top-level and child records.
    if !matches!(shape, ShapeObject::Group(_) | ShapeObject::Ole(_)) {
        match try_serialize_shape_control(
            shape,
            level,
            ctrl_data_record,
            records,
            &crate::storage::Unbounded,
        ) {
            Ok(()) => (),
            Err(never) => match never {},
        }
        return;
    }
    let drop_cap = shape.common().drop_cap_style.hwp5_ctrl_data();
    let (header_data, component_data) = shape_ctrl_data(
        shape.common(),
        ctrl_data_record,
        drop_cap.as_ref().map(|p| p.as_slice()),
    );

    let emit_header_data = |records: &mut Vec<Record>| {
        if let Some(data) = header_data {
            records.push(Record {
                tag_id: tags::HWPTAG_CTRL_DATA,
                level: level + 1,
                size: data.len() as u32,
                data: data.to_vec(),
            });
        }
    };

    // CTRL_DATA를 SHAPE_COMPONENT 자식으로 배치하는 헬퍼
    let emit_ctrl_data = |records: &mut Vec<Record>| {
        if let Some(data) = component_data {
            records.push(Record {
                tag_id: tags::HWPTAG_CTRL_DATA,
                level: level + 2,
                size: data.len() as u32,
                data: data.to_vec(),
            });
        }
    };

    // [#2715] 캡션(SHAPE_COMPONENT 앞, level+1) 방출 헬퍼.
    //
    // 파서는 `SHAPE_COMPONENT` **앞**의 LIST_HEADER 를 캡션으로 읽는데
    // (`parser/control/shape.rs:134-147`), 종전 도형 arm 은 어느 것도 방출하지
    // 않아 그리기 도형·묶음·차트 캡션이 HWP5 저장에서 전량 소실됐다 (표 `:492`·
    // 그림 `:998` 만 방출 중이었다). 한컴 저장본도 `$rec`(사각형)·`$con`(묶음)에
    // `$pic`(그림)과 **동일한 30B LIST_HEADER** 를 SHAPE_COMPONENT 앞에 쓴다
    // (`samples/3-09월_교육_통합_2023.hwp`, `samples/draw-group.hwp` 실측).
    //
    // 호출 위치는 반드시 `emit_header_data` **뒤**여야 한다 —
    // `parse_caption` 은 `records[1..]` 전체를 캡션 문단으로 넘기므로, 캡션과
    // SHAPE_COMPONENT 사이에 CTRL_DATA 가 끼면 문단 파싱이 오염된다.
    //
    // OLE arm 은 제외한다: `#1283` 의 196B base-only 계약 영역이고
    // (`tests/issue_1251_ole_chart_contents.rs` 가 고정), 캡션 보유 OLE 한컴
    // 실물 샘플을 확보하지 못해 방출 위치를 실측 검증할 수 없다.
    let emit_caption = |caption: &Option<Caption>, records: &mut Vec<Record>| {
        if let Some(caption) = caption {
            serialize_caption(caption, level + 1, records);
        }
    };

    match shape {
        ShapeObject::Group(group) => {
            records.push(make_ctrl_record(
                tags::CTRL_GEN_SHAPE,
                level,
                &apply_caption_attr_bit(
                    &serialize_common_obj_attr(&group.common),
                    group.caption.is_some(),
                ),
            ));
            emit_header_data(records);
            emit_caption(&group.caption, records);
            // 그룹 컨테이너: SHAPE_COMPONENT + 자식 수 + 자식 ctrl_id 목록 (한컴 호환)
            records.push(Record {
                tag_id: tags::HWPTAG_SHAPE_COMPONENT,
                level: level + 1,
                size: 0,
                data: group_container_component_data(group, true),
            });
            emit_ctrl_data(records);
            // 자식 개체 직렬화 (CTRL_HEADER 없이 SHAPE_COMPONENT + 도형별 태그)
            let child_comp_level = level + 2;
            let child_type_level = level + 3;
            for child in &group.children {
                serialize_group_child(child, child_comp_level, child_type_level, records);
            }
        }
        ShapeObject::Ole(ole) => {
            // [일곱 번째 계약 확장] gso 도형도 캡션 존재를 attr bit29 에 반영해야 한다
            // (apply_caption_attr_bit 참조). 미반영 시 캡션 달린 OLE/도형이 든 변환본을
            // 한글 2022 가 거부한다(크롤 빈티지 15456 OLE COM 이등분 실측).
            records.push(make_ctrl_record(
                tags::CTRL_GEN_SHAPE,
                level,
                &apply_caption_attr_bit(
                    &serialize_common_obj_attr(&ole.common),
                    ole.caption.is_some(),
                ),
            ));
            emit_header_data(records);
            // 캡션 (SHAPE_COMPONENT 앞, level+1)
            if let Some(ref caption) = ole.caption {
                serialize_caption(caption, level + 1, records);
            }
            let drawing = ole_drawing_with_shape_component_contract(ole, true);
            records.push(Record {
                tag_id: tags::HWPTAG_SHAPE_COMPONENT,
                level: level + 1,
                size: 0,
                // [#2696] OLE 의 SHAPE_COMPONENT 는 의도적으로 base-only 다.
                // 한컴 저장본(samples/143E433F503322BD33.hwp)의 `$ole` SHAPE_COMPONENT
                // 실측 크기가 196B(base) 이고, 테두리/채우기/그림자 꼬리를 붙인
                // 252B 는 같은 파일의 도형 레코드 쪽이다. #1283 이 한컴 읽기 오류를
                // 잡으며 확정한 계약이므로 Chart arm 과 달리 확장하지 않는다.
                data: serialize_shape_component(tags::SHAPE_OLE_ID, &drawing.shape_attr, true),
            });
            emit_ctrl_data(records);
            serialize_text_box_if_present(&drawing, level + 2, records);
            records.push(Record {
                tag_id: tags::HWPTAG_SHAPE_COMPONENT_OLE,
                level: level + 2,
                size: 0,
                data: serialize_ole_data(ole),
            });
        }
        _ => match try_serialize_shape_control(
            shape,
            level,
            ctrl_data_record,
            records,
            &crate::storage::Unbounded,
        ) {
            Ok(()) => (),
            Err(never) => match never {},
        },
    }
}

fn try_serialize_shape_control<S: crate::storage::Storage>(
    shape: &ShapeObject,
    level: u16,
    ctrl_data_record: Option<&[u8]>,
    records: &mut Vec<Record>,
    storage: &S,
) -> Result<(), S::Error> {
    let (common, drawing, caption, component_id, detail_tag) = match shape {
        ShapeObject::Rectangle(v) if v.text_art_record.is_some() => (
            &v.common,
            &v.drawing,
            &v.drawing.caption,
            tags::SHAPE_TEXT_ART_ID,
            tags::HWPTAG_SHAPE_COMPONENT_TEXTART,
        ),
        ShapeObject::Line(v) => (
            &v.common,
            &v.drawing,
            &v.drawing.caption,
            if v.connector.is_some() {
                tags::SHAPE_CONNECTOR_ID
            } else {
                tags::SHAPE_LINE_ID
            },
            tags::HWPTAG_SHAPE_COMPONENT_LINE,
        ),
        ShapeObject::Rectangle(v) => (
            &v.common,
            &v.drawing,
            &v.drawing.caption,
            tags::SHAPE_RECT_ID,
            tags::HWPTAG_SHAPE_COMPONENT_RECTANGLE,
        ),
        ShapeObject::Ellipse(v) => (
            &v.common,
            &v.drawing,
            &v.drawing.caption,
            tags::SHAPE_ELLIPSE_ID,
            tags::HWPTAG_SHAPE_COMPONENT_ELLIPSE,
        ),
        ShapeObject::Polygon(v) => (
            &v.common,
            &v.drawing,
            &v.drawing.caption,
            tags::SHAPE_POLYGON_ID,
            tags::HWPTAG_SHAPE_COMPONENT_POLYGON,
        ),
        ShapeObject::Arc(v) => (
            &v.common,
            &v.drawing,
            &v.drawing.caption,
            tags::SHAPE_ARC_ID,
            tags::HWPTAG_SHAPE_COMPONENT_ARC,
        ),
        ShapeObject::Curve(v) => (
            &v.common,
            &v.drawing,
            &v.drawing.caption,
            tags::SHAPE_CURVE_ID,
            tags::HWPTAG_SHAPE_COMPONENT_CURVE,
        ),
        ShapeObject::Chart(v) => (
            &v.common,
            &v.drawing,
            &v.caption,
            v.drawing.shape_attr.ctrl_id,
            tags::HWPTAG_CHART_DATA,
        ),
        ShapeObject::Picture(v) => {
            return try_serialize_picture_control(v, level, ctrl_data_record, records, storage)
        }
        ShapeObject::Group(_) | ShapeObject::Ole(_) => {
            // Not produced by PDF lowering. Their legacy scratch remains unaudited.
            storage.bytes(0)?;
            serialize_shape_control(shape, level, ctrl_data_record, records);
            return storage.bytes(0);
        }
    };
    let drop_cap = common.drop_cap_style.hwp5_ctrl_data();
    let (header_data, data) = shape_ctrl_data(
        common,
        ctrl_data_record,
        drop_cap.as_ref().map(|p| p.as_slice()),
    );
    let logical_margin = common.margin;
    let physical_margin = crate::model::shape::shadow::hwp_margin(shape);
    let shadowed;
    let common = if physical_margin != common.margin {
        shadowed = crate::model::shape::CommonObjAttr {
            margin: physical_margin,
            ..common.clone()
        };
        &shadowed
    } else {
        common
    };
    let mut header = storage.binary(&ControlPayload::Common(common))?;
    set_caption_attr_bit(&mut header, caption.is_some());
    let record = try_make_ctrl_record(tags::CTRL_GEN_SHAPE, level, &header, storage)?;
    if physical_margin != logical_margin {
        super::shadow_margin_metadata::record(&record, logical_margin, storage)?;
    }
    storage.push(records, record)?;
    try_ctrl_data_record(header_data, level + 1, records, storage)?;
    if let Some(caption) = caption {
        try_serialize_caption(caption, level + 1, records, storage)?;
    }
    try_payload_record(
        ControlPayload::Drawing(component_id, drawing, true),
        tags::HWPTAG_SHAPE_COMPONENT,
        level + 1,
        records,
        storage,
    )?;
    try_ctrl_data_record(data, level + 2, records, storage)?;
    try_serialize_text_box_if_present(drawing, level + 2, records, storage)?;
    try_payload_record(
        ControlPayload::Detail(shape),
        detail_tag,
        level + 2,
        records,
        storage,
    )
}

fn write_shape_detail<W: std::io::Write>(
    shape: &ShapeObject,
    w: &mut ByteWriter<W>,
) -> std::io::Result<()> {
    match shape {
        ShapeObject::Line(line) => {
            w.write_i32(line.start.x)?;
            w.write_i32(line.start.y)?;
            w.write_i32(line.end.x)?;
            w.write_i32(line.end.y)?;
            if let Some(ref conn) = line.connector {
                // 연결선 확장 데이터
                w.write_u32(conn.link_type as u32)?;
                w.write_u32(conn.start_subject_id)?;
                w.write_u32(conn.start_subject_index)?;
                w.write_u32(conn.end_subject_id)?;
                w.write_u32(conn.end_subject_index)?;
                w.write_u32(conn.control_points.len() as u32)?;
                for cp in &conn.control_points {
                    w.write_i32(cp.x)?;
                    w.write_i32(cp.y)?;
                    w.write_u16(cp.point_type)?;
                }
                // [#3570] 한컴은 제어점 뒤에 0 4바이트를 더 쓴다(전수 20건 모두
                // `00000000`). 종전에는 raw_trailing 이 비면 아무것도 쓰지 않아
                // 레코드가 4바이트 짧았다. 다각형(위)과 같은 관례로 채운다.
                if conn.raw_trailing.is_empty() {
                    w.write_u32(0)?;
                } else {
                    w.write_bytes(&conn.raw_trailing)?;
                }
            } else {
                w.write_i32(if line.started_right_or_bottom { 1 } else { 0 })?;
            }
        }
        ShapeObject::Rectangle(rect) => {
            if let Some(text_art) = &rect.text_art_record {
                return w.write_bytes(text_art);
            }
            w.write_u8(rect.round_rate)?;
            for i in 0..4 {
                w.write_i32(rect.x_coords[i])?;
                w.write_i32(rect.y_coords[i])?;
            }
        }
        ShapeObject::Ellipse(ellipse) => {
            w.write_u32(ellipse.attr)?;
            w.write_i32(ellipse.center.x)?;
            w.write_i32(ellipse.center.y)?;
            w.write_i32(ellipse.axis1.x)?;
            w.write_i32(ellipse.axis1.y)?;
            w.write_i32(ellipse.axis2.x)?;
            w.write_i32(ellipse.axis2.y)?;
            w.write_i32(ellipse.start1.x)?;
            w.write_i32(ellipse.start1.y)?;
            w.write_i32(ellipse.end1.x)?;
            w.write_i32(ellipse.end1.y)?;
            w.write_i32(ellipse.start2.x)?;
            w.write_i32(ellipse.start2.y)?;
            w.write_i32(ellipse.end2.x)?;
            w.write_i32(ellipse.end2.y)?;
        }
        ShapeObject::Polygon(poly) => {
            w.write_i32(poly.points.len() as i32)?;
            for p in &poly.points {
                w.write_i32(p.x)?;
                w.write_i32(p.y)?;
            }
            if poly.raw_trailing.is_empty() {
                w.write_u32(0)?;
            } else {
                w.write_bytes(&poly.raw_trailing)?;
            }
        }
        ShapeObject::Arc(arc) => {
            w.write_u8(arc.arc_type)?;
            w.write_i32(arc.center.x)?;
            w.write_i32(arc.center.y)?;
            w.write_i32(arc.axis1.x)?;
            w.write_i32(arc.axis1.y)?;
            w.write_i32(arc.axis2.x)?;
            w.write_i32(arc.axis2.y)?;
        }
        ShapeObject::Curve(curve) => {
            w.write_i32(curve.points.len() as i32)?;
            for p in &curve.points {
                w.write_i32(p.x)?;
                w.write_i32(p.y)?;
            }
            for &t in &curve.segment_types {
                w.write_u8(t)?;
            }
            // hwplib: sr.skip(4) — 4바이트 패딩
            w.write_u32(0)?;
        }
        ShapeObject::Chart(chart) => {
            w.write_bytes(&chart.raw_chart_data)?;
        }
        _ => {
            return Err(std::io::Error::other(
                "shape has no primitive detail producer",
            ))
        }
    }
    Ok(())
}

/// 그룹('$con') SHAPE_COMPONENT 데이터: 공통 component + 자식 수(u16) +
/// 자식 ctrl_id 목록(u32[]) + instance_id (한컴 호환). 최상위/중첩 그룹 공용.
fn group_container_component_data(
    group: &crate::model::shape::GroupShape,
    top_level: bool,
) -> Vec<u8> {
    use crate::parser::tags;

    let mut data =
        serialize_shape_component(tags::SHAPE_CONTAINER_ID, &group.shape_attr, top_level); // '$con'
    let mut w = ByteWriter::new();
    w.write_u16(group.children.len() as u16).unwrap();
    for child in &group.children {
        let child_ctrl_id = match child {
            // [#3565] 연결선 자식은 실제 레코드가 '$col' 로 나간다
            // (serialize_group_child 의 connector 분기). 목록도 같은 판정을
            // 써야 부모 선언과 자식 실체가 어긋나지 않는다.
            ShapeObject::Line(line) => {
                if line.connector.is_some() {
                    tags::SHAPE_CONNECTOR_ID
                } else {
                    tags::SHAPE_LINE_ID
                }
            }
            ShapeObject::Rectangle(rect) => rectangle_component_id(rect),
            ShapeObject::Ellipse(_) => tags::SHAPE_ELLIPSE_ID,
            ShapeObject::Arc(_) => tags::SHAPE_ARC_ID,
            ShapeObject::Polygon(_) => tags::SHAPE_POLYGON_ID,
            ShapeObject::Curve(_) => tags::SHAPE_CURVE_ID,
            // [#3565] 중첩 그룹 자식의 실제 레코드는 '$con' 이다
            // (serialize_group_child 의 Group arm). 'gso ' 로 선언하면
            // 한컴이 자식 트리를 세우지 못해 문서를 열지 못한다.
            ShapeObject::Group(_) => tags::SHAPE_CONTAINER_ID,
            ShapeObject::Picture(_) => tags::SHAPE_PICTURE_ID,
            ShapeObject::Chart(c) => c.drawing.shape_attr.ctrl_id,
            ShapeObject::Ole(o) => {
                if o.drawing.shape_attr.ctrl_id != 0 {
                    o.drawing.shape_attr.ctrl_id
                } else {
                    tags::SHAPE_OLE_ID
                }
            }
        };
        w.write_u32(child_ctrl_id).unwrap();
    }
    w.write_u32(group.common.instance_id).unwrap();
    data.extend_from_slice(&w.into_bytes());
    data
}

/// 글맵시는 사각형 자리로 읽었어도 글맵시로 쓴다.
fn rectangle_component_id(rect: &crate::model::shape::RectangleShape) -> u32 {
    if rect.text_art_record.is_some() {
        tags::SHAPE_TEXT_ART_ID
    } else {
        tags::SHAPE_RECT_ID
    }
}

/// 그룹 자식 개체 직렬화 (CTRL_HEADER 없이 SHAPE_COMPONENT + 도형별 태그)
fn serialize_group_child(
    child: &ShapeObject,
    comp_level: u16, // SHAPE_COMPONENT level
    type_level: u16, // 도형별 태그 level
    records: &mut Vec<Record>,
) {
    let start = records.len();
    serialize_group_child_records(child, comp_level, type_level, records);
    // [#8225] 자식 도형의 CTRL_DATA 는 그 SHAPE_COMPONENT 바로 뒤(자식 레벨)에 둔다 — 파서가 읽은 자리
    if let Some(data) = child.shape_attr().ctrl_data.as_ref() {
        if records
            .get(start)
            .is_some_and(|r| r.tag_id == tags::HWPTAG_SHAPE_COMPONENT && r.level == comp_level)
        {
            records.insert(
                start + 1,
                Record {
                    tag_id: tags::HWPTAG_CTRL_DATA,
                    level: comp_level + 1,
                    size: data.len() as u32,
                    data: data.clone(),
                },
            );
        }
    }
}

fn serialize_group_child_records(
    child: &ShapeObject,
    comp_level: u16, // SHAPE_COMPONENT level
    type_level: u16, // 도형별 태그 level
    records: &mut Vec<Record>,
) {
    use crate::parser::tags;

    match child {
        ShapeObject::Line(line) => {
            let sc_ctrl_id = if line.connector.is_some() {
                tags::SHAPE_CONNECTOR_ID
            } else {
                tags::SHAPE_LINE_ID
            };
            records.push(Record {
                tag_id: tags::HWPTAG_SHAPE_COMPONENT,
                level: comp_level,
                size: 0,
                data: serialize_drawing_shape_component(sc_ctrl_id, &line.drawing, false),
            });
            serialize_text_box_if_present(&line.drawing, type_level, records);
            let mut w = ByteWriter::new();
            w.write_i32(line.start.x).unwrap();
            w.write_i32(line.start.y).unwrap();
            w.write_i32(line.end.x).unwrap();
            w.write_i32(line.end.y).unwrap();
            if let Some(ref conn) = line.connector {
                w.write_u32(conn.link_type as u32).unwrap();
                w.write_u32(conn.start_subject_id).unwrap();
                w.write_u32(conn.start_subject_index).unwrap();
                w.write_u32(conn.end_subject_id).unwrap();
                w.write_u32(conn.end_subject_index).unwrap();
                w.write_u32(conn.control_points.len() as u32).unwrap();
                for cp in &conn.control_points {
                    w.write_i32(cp.x).unwrap();
                    w.write_i32(cp.y).unwrap();
                    w.write_u16(cp.point_type).unwrap();
                }
                // [#3570] 한컴은 제어점 뒤에 0 4바이트를 더 쓴다(전수 20건 모두
                // `00000000`). 종전에는 raw_trailing 이 비면 아무것도 쓰지 않아
                // 레코드가 4바이트 짧았다. 다각형(위)과 같은 관례로 채운다.
                if conn.raw_trailing.is_empty() {
                    w.write_u32(0).unwrap();
                } else {
                    w.write_bytes(&conn.raw_trailing).unwrap();
                }
            } else {
                w.write_i32(if line.started_right_or_bottom { 1 } else { 0 })
                    .unwrap();
            }
            records.push(Record {
                tag_id: tags::HWPTAG_SHAPE_COMPONENT_LINE,
                level: type_level,
                size: 0,
                data: w.into_bytes(),
            });
        }
        ShapeObject::Rectangle(rect) => {
            records.push(Record {
                tag_id: tags::HWPTAG_SHAPE_COMPONENT,
                level: comp_level,
                size: 0,
                data: serialize_drawing_shape_component(
                    rectangle_component_id(rect),
                    &rect.drawing,
                    false,
                ),
            });
            serialize_text_box_if_present(&rect.drawing, type_level, records);
            let mut w = ByteWriter::new();
            write_shape_detail(child, &mut w).unwrap();
            records.push(Record {
                tag_id: if rect.text_art_record.is_some() {
                    tags::HWPTAG_SHAPE_COMPONENT_TEXTART
                } else {
                    tags::HWPTAG_SHAPE_COMPONENT_RECTANGLE
                },
                level: type_level,
                size: 0,
                data: w.into_bytes(),
            });
        }
        ShapeObject::Ellipse(ellipse) => {
            records.push(Record {
                tag_id: tags::HWPTAG_SHAPE_COMPONENT,
                level: comp_level,
                size: 0,
                data: serialize_drawing_shape_component(
                    tags::SHAPE_ELLIPSE_ID,
                    &ellipse.drawing,
                    false,
                ),
            });
            serialize_text_box_if_present(&ellipse.drawing, type_level, records);
            let mut w = ByteWriter::new();
            w.write_u32(ellipse.attr).unwrap();
            w.write_i32(ellipse.center.x).unwrap();
            w.write_i32(ellipse.center.y).unwrap();
            w.write_i32(ellipse.axis1.x).unwrap();
            w.write_i32(ellipse.axis1.y).unwrap();
            w.write_i32(ellipse.axis2.x).unwrap();
            w.write_i32(ellipse.axis2.y).unwrap();
            w.write_i32(ellipse.start1.x).unwrap();
            w.write_i32(ellipse.start1.y).unwrap();
            w.write_i32(ellipse.end1.x).unwrap();
            w.write_i32(ellipse.end1.y).unwrap();
            w.write_i32(ellipse.start2.x).unwrap();
            w.write_i32(ellipse.start2.y).unwrap();
            w.write_i32(ellipse.end2.x).unwrap();
            w.write_i32(ellipse.end2.y).unwrap();
            records.push(Record {
                tag_id: tags::HWPTAG_SHAPE_COMPONENT_ELLIPSE,
                level: type_level,
                size: 0,
                data: w.into_bytes(),
            });
        }
        ShapeObject::Arc(arc) => {
            records.push(Record {
                tag_id: tags::HWPTAG_SHAPE_COMPONENT,
                level: comp_level,
                size: 0,
                data: serialize_drawing_shape_component(tags::SHAPE_ARC_ID, &arc.drawing, false),
            });
            serialize_text_box_if_present(&arc.drawing, type_level, records);
            let mut w = ByteWriter::new();
            w.write_u8(arc.arc_type).unwrap();
            w.write_i32(arc.center.x).unwrap();
            w.write_i32(arc.center.y).unwrap();
            w.write_i32(arc.axis1.x).unwrap();
            w.write_i32(arc.axis1.y).unwrap();
            w.write_i32(arc.axis2.x).unwrap();
            w.write_i32(arc.axis2.y).unwrap();
            records.push(Record {
                tag_id: tags::HWPTAG_SHAPE_COMPONENT_ARC,
                level: type_level,
                size: 0,
                data: w.into_bytes(),
            });
        }
        ShapeObject::Polygon(poly) => {
            records.push(Record {
                tag_id: tags::HWPTAG_SHAPE_COMPONENT,
                level: comp_level,
                size: 0,
                data: serialize_drawing_shape_component(
                    tags::SHAPE_POLYGON_ID,
                    &poly.drawing,
                    false,
                ),
            });
            serialize_text_box_if_present(&poly.drawing, type_level, records);
            let mut w = ByteWriter::new();
            w.write_i32(poly.points.len() as i32).unwrap();
            for p in &poly.points {
                w.write_i32(p.x).unwrap();
                w.write_i32(p.y).unwrap();
            }
            if poly.raw_trailing.is_empty() {
                w.write_u32(0).unwrap();
            } else {
                w.write_bytes(&poly.raw_trailing).unwrap();
            }
            records.push(Record {
                tag_id: tags::HWPTAG_SHAPE_COMPONENT_POLYGON,
                level: type_level,
                size: 0,
                data: w.into_bytes(),
            });
        }
        ShapeObject::Curve(curve) => {
            records.push(Record {
                tag_id: tags::HWPTAG_SHAPE_COMPONENT,
                level: comp_level,
                size: 0,
                data: serialize_drawing_shape_component(
                    tags::SHAPE_CURVE_ID,
                    &curve.drawing,
                    false,
                ),
            });
            serialize_text_box_if_present(&curve.drawing, type_level, records);
            let mut w = ByteWriter::new();
            w.write_i32(curve.points.len() as i32).unwrap();
            for p in &curve.points {
                w.write_i32(p.x).unwrap();
                w.write_i32(p.y).unwrap();
            }
            for &t in &curve.segment_types {
                w.write_u8(t).unwrap();
            }
            w.write_u32(0).unwrap();
            records.push(Record {
                tag_id: tags::HWPTAG_SHAPE_COMPONENT_CURVE,
                level: type_level,
                size: 0,
                data: w.into_bytes(),
            });
        }
        ShapeObject::Group(group) => {
            // [Task #1771] 중첩 그룹: 파서(parse_container_children)·한컴 계약은
            // "자식 경계 = SHAPE_COMPONENT @ child_level ('$con') + 손자들이 더 깊은
            // level" 이다. 기존 CONTAINER(0x56) 단독 방출은 경계로 인식되지 않아
            // 재파스 시 하위 전체가 소실됐다 (3067999: children 710→12).
            records.push(Record {
                tag_id: tags::HWPTAG_SHAPE_COMPONENT,
                level: comp_level,
                size: 0,
                data: group_container_component_data(group, false),
            });
            for nested_child in &group.children {
                serialize_group_child(nested_child, comp_level + 1, comp_level + 2, records);
            }
        }
        ShapeObject::Picture(pic) => {
            records.push(Record {
                tag_id: tags::HWPTAG_SHAPE_COMPONENT,
                level: comp_level,
                size: 0,
                data: serialize_shape_component(tags::SHAPE_PICTURE_ID, &pic.shape_attr, false),
            });
            records.push(Record {
                tag_id: tags::HWPTAG_SHAPE_COMPONENT_PICTURE,
                level: type_level,
                size: 0,
                data: serialize_picture_data(pic),
            });
        }
        ShapeObject::Chart(chart) => {
            // Task #195 단계 2: 그룹 내 차트는 raw_chart_data로 라운드트립
            records.push(Record {
                tag_id: tags::HWPTAG_SHAPE_COMPONENT,
                level: comp_level,
                size: 0,
                data: serialize_drawing_shape_component(
                    chart.drawing.shape_attr.ctrl_id,
                    &chart.drawing,
                    false,
                ),
            });
            serialize_text_box_if_present(&chart.drawing, type_level, records);
            records.push(Record {
                tag_id: tags::HWPTAG_CHART_DATA,
                level: type_level,
                size: 0,
                data: chart.raw_chart_data.clone(),
            });
        }
        ShapeObject::Ole(ole) => {
            let drawing = ole_drawing_with_shape_component_contract(ole, false);
            records.push(Record {
                tag_id: tags::HWPTAG_SHAPE_COMPONENT,
                level: comp_level,
                size: 0,
                // [#2696] 최상위 OLE arm 과 동일하게 base-only 를 유지한다(#1283 계약).
                data: serialize_shape_component(tags::SHAPE_OLE_ID, &drawing.shape_attr, false),
            });
            serialize_text_box_if_present(&drawing, type_level, records);
            records.push(Record {
                tag_id: tags::HWPTAG_SHAPE_COMPONENT_OLE,
                level: type_level,
                size: 0,
                data: serialize_ole_data(ole),
            });
        }
    }
}

fn serialize_ole_data(ole: &OleShape) -> Vec<u8> {
    // [#4495] payload 모델 필드(extent_x/extent_y/bin_data_id)를 직접 바꾸면
    // (봉인 불일치) raw 대신 모델 값으로 쓴다. 봉인 None 은 종전 계약 유지.
    let raw_permitted = ole
        .raw_tag_seal
        .is_none_or(|sealed| sealed == crate::model::raw_provenance::ole_payload_digest(ole));
    if !ole.raw_tag_data.is_empty() && raw_permitted {
        return ole.raw_tag_data.clone();
    }

    // [#9893] 파서(`parse_ole_shape`)가 읽는 26바이트 배치로 쓴다: 속성, extent,
    // BinData ID(UINT16), 테두리 색·두께·속성. 종전엔 BinData ID 를 UINT32 로 써
    // 테두리 자리가 0 이 됐다. 속성은 개체 종류·기준선 등 모델 필드에서 만든다.
    let property = ole.hwp5_property();
    let border = &ole.drawing.border_line;
    let mut w = ByteWriter::new();
    w.write_u32(property).unwrap();
    w.write_i32(ole.extent_x).unwrap();
    w.write_i32(ole.extent_y).unwrap();
    // HWP BinData ID 는 UINT16 이다(DocInfo BinData 목록 번호).
    w.write_u16(ole.bin_data_id as u16).unwrap();
    w.write_u32(border.color).unwrap();
    w.write_i32(border.width).unwrap();
    w.write_u32(border.attr).unwrap();
    w.into_bytes()
}

fn ole_drawing_with_shape_component_contract(ole: &OleShape, top_level: bool) -> DrawingObjAttr {
    let mut drawing = ole.drawing.clone();
    let extent_w = if ole.extent_x > 0 {
        ole.extent_x as u32
    } else if drawing.shape_attr.current_width > 0 {
        drawing.shape_attr.current_width
    } else if drawing.shape_attr.original_width > 0 {
        drawing.shape_attr.original_width
    } else {
        7200
    };
    let extent_h = if ole.extent_y > 0 {
        ole.extent_y as u32
    } else if drawing.shape_attr.current_height > 0 {
        drawing.shape_attr.current_height
    } else if drawing.shape_attr.original_height > 0 {
        drawing.shape_attr.original_height
    } else {
        7200
    };

    let attr = &mut drawing.shape_attr;
    if attr.ctrl_id == 0 {
        attr.ctrl_id = tags::SHAPE_OLE_ID;
        attr.is_two_ctrl_id = top_level;
    } else if top_level && !attr.is_two_ctrl_id {
        attr.is_two_ctrl_id = true;
    }
    if attr.local_file_version == 0 {
        attr.local_file_version = 1;
    }
    if attr.original_width == 0 {
        attr.original_width = extent_w;
    }
    if attr.original_height == 0 {
        attr.original_height = extent_h;
    }
    if attr.current_width == 0 {
        attr.current_width = attr.original_width;
    }
    if attr.current_height == 0 {
        attr.current_height = attr.original_height;
    }
    drawing
}

/// DrawingObjAttr의 text_box가 있으면 LIST_HEADER + 문단 목록 직렬화
fn serialize_text_box_if_present(drawing: &DrawingObjAttr, level: u16, records: &mut Vec<Record>) {
    match try_serialize_text_box_if_present(drawing, level, records, &crate::storage::Unbounded) {
        Ok(()) => (),
        Err(never) => match never {},
    }
}

fn try_serialize_text_box_if_present<S: crate::storage::Storage>(
    drawing: &DrawingObjAttr,
    level: u16,
    records: &mut Vec<Record>,
    storage: &S,
) -> Result<(), S::Error> {
    if let Some(text_box) = &drawing.text_box {
        try_payload_record(
            ControlPayload::TextBox(text_box),
            tags::HWPTAG_LIST_HEADER,
            level,
            records,
            storage,
        )?;
        super::body_text::try_serialize_paragraph_list(
            &text_box.paragraphs,
            level,
            records,
            storage,
        )?;
    }
    Ok(())
}

fn write_text_box_header<W: std::io::Write>(
    text_box: &crate::model::shape::TextBox,
    w: &mut ByteWriter<W>,
) -> std::io::Result<()> {
    // LIST_HEADER
    // para_count: 스펙은 INT16이지만 실제 HWP 파일에서는 UINT32로 저장됨
    w.write_u32(text_box.paragraphs.len() as u32)?;
    // TextBox의 세로 정렬은 semantic 값이 정본이다. 그 밖의 raw 비트는 보존한다.
    // 같은 payload writer를 써서 Storage 한도와 I/O 오류 전달도 유지한다.
    let v_align_code: u32 = match text_box.vertical_align {
        VerticalAlign::Top => 0,
        VerticalAlign::Center => 1,
        VerticalAlign::Bottom => 2,
    };
    w.write_u32((text_box.list_attr & !(0b11 << 5)) | (v_align_code << 5))?;
    // 여백 + 최대 폭 (글상자 고유 데이터)
    w.write_i16(text_box.margin_left)?;
    w.write_i16(text_box.margin_right)?;
    w.write_i16(text_box.margin_top)?;
    w.write_i16(text_box.margin_bottom)?;
    w.write_u32(text_box.max_width)?;
    // 원본 추가 바이트 복원 (라운드트립 보존)
    // [Task #1058] hwplib::ForTextBox::listHeader 정합 — TextBox LIST_HEADER 의
    // 마지막 13 byte 필드 contract:
    //   sw.writeZero(8);                 // 8 byte zero padding
    //   sw.writeSInt4(editableAtFormMode); // 4 byte (0 = false)
    //   sw.writeUInt1(fieldNameFlag);     // 1 byte (0 = no fieldName)
    // 한컴은 이 contract 가 누락되면 글상자 안 paragraph 를 본문 list 로 인식하여
    // 신규 paragraph (각주) 추가 시 다단계 목록 번호 "1.1.1.1.1.1" 자동 부여.
    // HWP 출처 IR 은 raw_list_header_extra 에 보존 → HWPX 출처 (raw 부재) 는 default 적용.
    if !text_box.raw_list_header_extra.is_empty() {
        w.write_bytes(&text_box.raw_list_header_extra)?;
    } else {
        // HWPX 출처: 한컴 default 13 byte (zero 8 + editable 0 + fieldName flag 0)
        w.write_bytes(&[0u8; 13])?;
    }
    Ok(())
}

// ============================================================
// 공통 직렬화 헬퍼
// ============================================================

/// CommonObjAttr 직렬화
/// [#5592] `pack_common_attr_bits` 가 의미 필드에서 재구성하는 비트 전체.
///
/// 이 마스크 안은 IR enum/bool 필드가 정본이고, 밖(예: bit 1·27·31, 캡션 bit 29 —
/// 방출 직전 `apply_caption_attr_bit` 가 강제, 잠금 bit 30 — pack 미방출이라 raw 보존)
/// 은 파스 시점 raw 를 보존한다. [#8335] 번호 범주 bit 26-27 은 `numbering_type` 이 정본이다 —
/// 종전엔 bit 26 만 별도 플래그로, bit 27 은 raw(표는 adapter 가 TABLE 일 때만) 로 남겨
/// HWPX 출처 `PICTURE` 표가 범주 없음, `NONE` 그림이 그림 범주로 저장됐다.
const COMMON_ATTR_SEMANTIC_MASK: u32 = 0x01            // treat_as_char
    | (1 << 2)                                          // affect_line_spacing
    | (0x03 << 3)                                       // vert_rel_to
    | (0x07 << 5)                                       // vert_align
    | (0x03 << 8)                                       // horz_rel_to
    | (0x07 << 10)                                      // horz_align
    | (1 << 13)                                         // flow_with_text
    | (1 << 14)                                         // allow_overlap
    | (0x07 << 15)                                      // width_criterion
    | (0x03 << 18)                                      // height_criterion
    | (1 << 20)                                         // size_protect
    | (0x07 << 21)                                      // text_wrap
    | (0x03 << 24)                                      // text_flow
    | crate::model::shape::ObjectNumberingType::HWP5_ATTR_MASK // numbering_type (bit 26-27)
    | (1 << 28); // hwp5_gen_shape_attr_bit28

fn serialize_common_obj_attr(common: &CommonObjAttr) -> Vec<u8> {
    plain_control_payload(ControlPayload::Common(common))
}

fn write_serialize_common_obj_attr<W: std::io::Write>(
    common: &CommonObjAttr,
    w: &mut ByteWriter<W>,
) -> std::io::Result<()> {
    // [#5592] raw attr 를 통째로 우선하면 IR enum 필드(text_wrap·vert_rel_to·
    // treat_as_char 등)의 수정이 HWP5 저장에서 전량 유실된다 — #4495 봉인이
    // "common 직접 수정 → IR 합성" 을 약속해도, 합성기가 파스 시점 캐시(attr)를
    // 다시 우선해 약속이 깨졌다(종전엔 sync_anchor_bits/sync_text_wrap_bits 를
    // 부른 편집 커맨드만 살아남았다). HWPX 직렬화기와 같은 원칙으로 통일한다:
    // **알려진 의미 비트는 IR 이 정본, 미지 비트만 raw 를 보존한다.** 파서가
    // 같은 비트를 그대로 해독하므로 무수정 문서는 병합 결과가 raw 와 동일하다
    // (범위 밖 원시값 — 예: text_wrap 4~7 — 만 파서 폴백값으로 정규화된다).
    let attr = if common.attr != 0 {
        (common.attr & !COMMON_ATTR_SEMANTIC_MASK)
            | (pack_common_attr_bits(common) & COMMON_ATTR_SEMANTIC_MASK)
    } else {
        pack_common_attr_bits(common)
    };
    w.write_u32(attr)?;
    w.write_u32(common.vertical_offset)?;
    w.write_u32(common.horizontal_offset)?;
    w.write_u32(common.width)?;
    w.write_u32(common.height)?;
    w.write_i32(common.z_order)?;
    w.write_i16(common.margin.left)?;
    w.write_i16(common.margin.right)?;
    w.write_i16(common.margin.top)?;
    w.write_i16(common.margin.bottom)?;
    w.write_u32(common.instance_id)?;
    // 쪽나눔 방지 (INT32)
    w.write_i32(common.prevent_page_break)?;
    // 설명문 (항상 길이 포함, 빈 문자열이면 0)
    w.write_hwp_string(&common.description)?;
    // 원본 추가 바이트 복원 (라운드트립 보존)
    if !common.raw_extra.is_empty() {
        w.write_bytes(&common.raw_extra)?;
    }
    Ok(())
}

/// 개체 공통 속성 attr 의 캡션 존재 플래그(bit 29) 를 실제 캡션 유무와 일치시킨다.
///
/// 한글 2022 는 CTRL_HEADER 직후에 캡션 LIST_HEADER 가 오는지를 **이 비트로** 판정한다.
/// 비트와 실제 캡션이 어긋나면(캡션 있는데 0, 없는데 1) 레코드 스트림을 오독해 문서
/// 전체 개방을 거부한다 — HWP3/HWPX 출처 표에서 캡션은 방출하면서 비트를 안 켜 발생했다.
fn apply_caption_attr_bit(ctrl_data: &[u8], has_caption: bool) -> Vec<u8> {
    match try_apply_caption_attr_bit(ctrl_data, has_caption, &crate::storage::Unbounded) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}
fn try_apply_caption_attr_bit<S: crate::storage::Storage>(
    ctrl_data: &[u8],
    has_caption: bool,
    storage: &S,
) -> Result<Vec<u8>, S::Error> {
    let mut out = storage.copy_slice(ctrl_data)?;
    set_caption_attr_bit(&mut out, has_caption);
    Ok(out)
}
fn set_caption_attr_bit(out: &mut [u8], has_caption: bool) {
    const CAPTION_ATTR_BIT: u32 = 1 << 29;
    if out.len() >= 4 {
        let mut attr = u32::from_le_bytes([out[0], out[1], out[2], out[3]]);
        if has_caption {
            attr |= CAPTION_ATTR_BIT;
        } else {
            attr &= !CAPTION_ATTR_BIT;
        }
        out[0..4].copy_from_slice(&attr.to_le_bytes());
    }
}

/// `CommonObjAttr` 의 enum 필드들로부터 attr u32 비트를 합성한다.
///
/// [#4400] `document_core/converters/common_obj_attr_writer.rs` 에서 이 파일로 이동했다
/// (`sync_anchor_bits`도 같은 이유로 함께 옮겼다 — 아래 참고). CTRL_HEADER attr 비트
/// 레이아웃을 아는 것은 본질적으로 직렬화 로직이고, 이 파일의 `serialize_common_obj_attr`
/// (및 `document_core::converters::common_obj_attr_writer::serialize_common_obj_attr`
/// 어댑터)가 유일한 소비 목적이다 — 직렬화기가 도리어 `document_core` 를 참조하는
/// 역방향 의존을 없앤다. `document_core` 쪽에서 필요한 호출(패스스루 무효화에 준하는
/// attr 동기화)은 이 pub(crate) 함수와 `sync_anchor_bits`를 그대로 가져다 쓴다.
///
/// 비트 레이아웃 (parser/control/shape.rs 의 역방향):
/// - bit 0: treat_as_char
/// - bit 2: affect_line_spacing (줄 간격에 영향 — [#2784], 스펙 표 70)
/// - bit 3-4: vert_rel_to (Paper=0, Page=1, Para=2)
/// - bit 5-7: vert_align
/// - bit 8-9: horz_rel_to
/// - bit 10-12: horz_align
/// - bit 13: flow_with_text (HWPX object contract)
/// - bit 14: allow_overlap (HWPX object contract)
/// - bit 15-17: width_criterion
/// - bit 18-19: height_criterion
/// - bit 21-23: text_wrap
/// - bit 24-25: text_flow
/// - bit 20: size protect when VertRelTo is Para
/// - bit 26-27: numbering_type (개체 번호 범주, [#8294]·[#8335])
/// - bit 28: HWPX GenShape numbering category high bit 후보
pub(crate) fn pack_common_attr_bits(common: &CommonObjAttr) -> u32 {
    let mut a: u32 = 0;
    if common.treat_as_char {
        a |= 0x01;
    }
    // [#2784] affectLSpacing — 개체 공통 속성 attr bit 2 (스펙 표 70).
    if common.affect_line_spacing {
        a |= 1 << 2;
    }
    a |= (vert_rel_to_to_bits(common.vert_rel_to) & 0x03) << 3;
    a |= (vert_align_to_bits(common.vert_align) & 0x07) << 5;
    a |= (horz_rel_to_to_bits(common.horz_rel_to) & 0x03) << 8;
    a |= (horz_align_to_bits(common.horz_align) & 0x07) << 10;
    if common.flow_with_text {
        a |= 1 << 13;
    }
    if common.allow_overlap {
        a |= 1 << 14;
    }
    if common.size_protect {
        a |= 1 << 20;
    }
    a |= (width_criterion_to_bits(common.width_criterion) & 0x07) << 15;
    a |= (height_criterion_to_bits(common.height_criterion) & 0x03) << 18;
    a |= (text_wrap_to_bits(common.text_wrap) & 0x07) << 21;
    a |= (text_flow_to_bits(common.text_flow) & 0x03) << 24;
    a |= common.numbering_type.hwp5_attr_bits();
    if common.hwp5_gen_shape_attr_bit28 {
        a |= 1 << 28;
    }
    a
}

/// tac/rel_to 마이그레이션 후 stale packed `attr` 동기화.
///
/// [#4400] `document_core/converters/common_obj_attr_writer.rs` 에서 `pack_common_attr_bits`와
/// 함께 이 파일로 이동했다 — 같은 CTRL_HEADER attr 비트 지식(같은 마스크 상수, 같은
/// `vert_rel_to_to_bits`/`horz_rel_to_to_bits`)을 다루는 동종 로직을 한쪽만 옮기면
/// `document_core`에 직렬화 지식이 남고, 그걸 지탱하려고 헬퍼를 `pub(crate)`로 넓혀야
/// 했다(gestell 자기검증에서 지적된 "총체적 독립성 미달"). 이 함수까지 옮기면 그 넓힘이
/// 필요 없어진다 — 아래 두 헬퍼를 다시 private으로 좁힌 이유다.
///
/// 배경 (Issue #3781 실측): `insert_picture_native` 가 `attr` 비트를 seed 하고
/// `migrate_picture_floating_to_inline` 은 **enum 필드만** 갱신한다. 직렬화는
/// `attr != 0` 이면 packed 값을 우선하므로(라운드트립 보존 계약), 마이그레이션된
/// 그림이 HWP 바이너리 왕복에서 floating(Paper) 앵커로 되살아나
/// `treatAsChar=1 + vertRelTo=PAPER` 모순 산출물이 된다 (한글 렌더 깨짐).
/// 앵커 관련 비트(tac bit0 · vert_rel 3-4 · horz_rel 8-9)만 enum 에서 재기입하고,
/// criterion/wrap/flow 등 나머지 비트는 보존한다 (전체 재패킹은 enum 미동기
/// 필드의 정보 손실 위험).
pub(crate) fn sync_anchor_bits(common: &mut CommonObjAttr) {
    if common.attr == 0 {
        return; // 직렬화가 pack_common_attr_bits 로 전량 재패킹 — 손댈 것 없음.
    }
    let mut a = common.attr;
    a &= !(0x01 | (0x03 << 3) | (0x03 << 8));
    if common.treat_as_char {
        a |= 0x01;
    }
    a |= (vert_rel_to_to_bits(common.vert_rel_to) & 0x03) << 3;
    a |= (horz_rel_to_to_bits(common.horz_rel_to) & 0x03) << 8;
    common.attr = a;
}

/// 배치(`text_wrap`)를 packed `attr` 에 되쓴다 — `sync_anchor_bits` 와 같은 이유다.
///
/// 배치를 바꾸는 편집(`ShapeObjCtrlSendBehindText` 계열)이 enum 만 갱신하면 저장에서
/// **묻힌다** — `attr != 0` 이면 직렬화가 packed 값을 우선하기 때문이다. 한글 저장본과
/// 견줘 보고서야 드러났다(오라클은 `attr` 과 `text_wrap` 이 함께 움직이는데 이쪽은 둘 다
/// 그대로였다). 건드리는 것은 **비트 21‥23 뿐**이다.
pub(crate) fn sync_text_wrap_bits(common: &mut CommonObjAttr) {
    if common.attr == 0 {
        return; // 직렬화가 전량 재패킹한다.
    }
    let mut a = common.attr;
    a &= !(0x07 << 21);
    a |= (text_wrap_to_bits(common.text_wrap) & 0x07) << 21;
    common.attr = a;
}

fn vert_rel_to_to_bits(v: VertRelTo) -> u32 {
    match v {
        VertRelTo::Paper => 0,
        VertRelTo::Page => 1,
        VertRelTo::Para => 2,
    }
}

fn vert_align_to_bits(v: VertAlign) -> u32 {
    match v {
        VertAlign::Top => 0,
        VertAlign::Center => 1,
        VertAlign::Bottom => 2,
        VertAlign::Inside => 3,
        VertAlign::Outside => 4,
    }
}

fn horz_rel_to_to_bits(v: HorzRelTo) -> u32 {
    match v {
        HorzRelTo::Paper => 0,
        HorzRelTo::Page => 1,
        HorzRelTo::Column => 2,
        HorzRelTo::Para => 3,
    }
}

fn horz_align_to_bits(v: HorzAlign) -> u32 {
    match v {
        HorzAlign::Left => 0,
        HorzAlign::Center => 1,
        HorzAlign::Right => 2,
        HorzAlign::Inside => 3,
        HorzAlign::Outside => 4,
    }
}

fn width_criterion_to_bits(v: SizeCriterion) -> u32 {
    match v {
        SizeCriterion::Paper => 0,
        SizeCriterion::Page => 1,
        SizeCriterion::Column => 2,
        SizeCriterion::Para => 3,
        SizeCriterion::Absolute => 4,
    }
}

fn height_criterion_to_bits(v: SizeCriterion) -> u32 {
    match v {
        SizeCriterion::Paper => 0,
        SizeCriterion::Page => 1,
        // height 는 Absolute 만 의미 있음 (parser bit 18-19, 2비트만 사용)
        _ => 2,
    }
}

fn text_wrap_to_bits(v: TextWrap) -> u32 {
    // hwplib 기준: 0=어울림(Square), 1=자리차지(TopAndBottom), 2=글뒤로(BehindText), 3=글앞으로(InFrontOfText)
    // Tight/Through 는 HWP 5.0 에 직접 매핑이 없어 Square 로 폴백.
    match v {
        TextWrap::Square => 0,
        TextWrap::Tight => 0,
        TextWrap::Through => 0,
        TextWrap::TopAndBottom => 1,
        TextWrap::BehindText => 2,
        TextWrap::InFrontOfText => 3,
    }
}

fn text_flow_to_bits(v: TextFlow) -> u32 {
    match v {
        TextFlow::BothSides => 0,
        TextFlow::LeftOnly => 1,
        TextFlow::RightOnly => 2,
        TextFlow::LargestOnly => 3,
    }
}

/// SHAPE_COMPONENT 데이터 직렬화 (ShapeComponentAttr만 — Picture, Group용)
///
/// 구조: ctrl_id(×1 or ×2) + ShapeComponentAttr + rendering_info
fn serialize_shape_component(
    default_ctrl_id: u32,
    attr: &ShapeComponentAttr,
    top_level: bool,
) -> Vec<u8> {
    plain_control_payload(ControlPayload::Component(default_ctrl_id, attr, top_level))
}

/// SHAPE_COMPONENT 데이터 직렬화 (DrawingObjAttr 전체 — 도형용)
///
/// 구조: ctrl_id(×1 or ×2) + ShapeComponentAttr + rendering_info + border_line + fill + shadow
fn serialize_drawing_shape_component(
    default_ctrl_id: u32,
    drawing: &DrawingObjAttr,
    top_level: bool,
) -> Vec<u8> {
    plain_control_payload(ControlPayload::Drawing(default_ctrl_id, drawing, top_level))
}

fn write_drawing_shape_component<W: std::io::Write>(
    w: &mut ByteWriter<W>,
    default_ctrl_id: u32,
    drawing: &DrawingObjAttr,
    top_level: bool,
) -> std::io::Result<()> {
    write_shape_component_base(w, default_ctrl_id, &drawing.shape_attr, top_level)?;

    // 테두리 선 정보 (13바이트: color 4 + width 4 + attr 4 + outline 1)
    w.write_color_ref(drawing.border_line.color)?;
    w.write_i32(drawing.border_line.width)?;
    w.write_u32(drawing.border_line.attr)?;
    w.write_u8(drawing.border_line.outline_style)?;

    // 채우기 정보
    serialize_shape_fill(w, &drawing.fill)?;

    // 그림자 정보 (16바이트)
    w.write_u32(drawing.shadow_type)?;
    w.write_color_ref(drawing.shadow_color)?;
    w.write_i32(drawing.shadow_offset_x)?;
    w.write_i32(drawing.shadow_offset_y)?;

    // 인스턴스 ID (4바이트) + 선 투명도 (1바이트) + 그림자 투명도 (1바이트)
    w.write_u32(drawing.inst_id)?;
    w.write_u8(drawing.border_line.alpha)?;
    w.write_u8(drawing.shadow_alpha)?;

    Ok(())
}

/// ShapeComponentAttr 공통 기록 (ctrl_id + 속성 + 렌더링 행렬)
fn write_shape_component_base<W: std::io::Write>(
    w: &mut ByteWriter<W>,
    default_ctrl_id: u32,
    attr: &ShapeComponentAttr,
    top_level: bool,
) -> std::io::Result<()> {
    // ctrl_id: 원본에서 보존된 값 사용, 없으면 기본값
    let actual_id = if attr.ctrl_id != 0 {
        attr.ctrl_id
    } else {
        default_ctrl_id
    };
    let is_two = if attr.ctrl_id != 0 {
        attr.is_two_ctrl_id
    } else {
        top_level
    };

    w.write_u32(actual_id)?;
    if is_two {
        w.write_u32(actual_id)?;
    }

    // ShapeComponentAttr
    w.write_i32(attr.offset_x)?;
    w.write_i32(attr.offset_y)?;
    w.write_u16(attr.group_level)?;
    w.write_u16(attr.local_file_version)?;
    w.write_u32(attr.original_width)?;
    w.write_u32(attr.original_height)?;
    w.write_u32(attr.current_width)?;
    w.write_u32(attr.current_height)?;

    // flip: 원본 전체 값 사용 (상위 비트 보존)
    let flip = if attr.flip != 0 {
        attr.flip
    } else {
        let mut f: u32 = 0;
        if attr.horz_flip {
            f |= 0x01;
        }
        if attr.vert_flip {
            f |= 0x02;
        }
        f
    };
    w.write_u32(flip)?;

    // 편집은 저장 행렬을 비우므로, 행렬이 남아 있으면 읽은 각도 값을 그대로 돌려준다.
    let stored_angle = if attr.rotation_angle == 0 && !attr.raw_rendering.is_empty() {
        attr.idle_rotation_angle
    } else {
        attr.rotation_angle
    };
    w.write_i16(stored_angle)?;
    w.write_i32(attr.rotation_center.x)?;
    w.write_i32(attr.rotation_center.y)?;

    write_shape_rendering(w, attr)?;
    Ok(())
}

/// HWP와 HWPX가 같은 저장 변환을 소비한다. 원본 행렬은 그대로 보존하고,
/// 편집으로 raw 캐시가 사라진 개체는 기존 HWP 계약으로 회전·축척을 발행한다.
pub(crate) fn shape_rendering_bytes(attr: &ShapeComponentAttr) -> Vec<u8> {
    let mut writer = ByteWriter::new();
    write_shape_rendering(&mut writer, attr).expect("Vec binary writer");
    writer.into_bytes()
}

pub(crate) fn try_shape_rendering_bytes<S: crate::storage::Storage>(
    attr: &ShapeComponentAttr,
    storage: &S,
) -> Result<Vec<u8>, S::Error> {
    struct Rendering<'a>(&'a ShapeComponentAttr);
    impl super::byte_writer::BinaryProducer for Rendering<'_> {
        fn write<W: std::io::Write>(&self, out: &mut ByteWriter<W>) -> std::io::Result<()> {
            write_shape_rendering(out, self.0)
        }
    }
    storage.binary(&Rendering(attr))
}

fn write_shape_rendering<W: std::io::Write>(
    w: &mut ByteWriter<W>,
    attr: &ShapeComponentAttr,
) -> std::io::Result<()> {
    if !attr.raw_rendering.is_empty() {
        w.write_bytes(&attr.raw_rendering)?;
    } else {
        let (translation, pairs) = super::shape_rendering::generated(attr);
        w.write_u16(pairs.len() as u16)?;
        for matrix in std::iter::once(translation).chain(
            pairs
                .into_iter()
                .flat_map(|(scale, rotation)| [scale, rotation]),
        ) {
            for value in matrix {
                w.write_f64(value)?;
            }
        }
    }
    Ok(())
}

fn write_matrix<W: std::io::Write>(w: &mut ByteWriter<W>, matrix: [f64; 6]) -> std::io::Result<()> {
    for value in matrix {
        w.write_f64(value)?;
    }
    Ok(())
}

/// 편집으로 합성한 행렬을 HWP 저장 rendering 블록으로 만든다.
pub(crate) fn serialize_affine_rendering(attr: &ShapeComponentAttr) -> Vec<u8> {
    let mut writer = ByteWriter::new();
    write_parsed_rendering_matrix(&mut writer, attr).expect("Vec binary writer");
    writer.into_bytes()
}

fn write_parsed_rendering_matrix<W: std::io::Write>(
    w: &mut ByteWriter<W>,
    attr: &ShapeComponentAttr,
) -> std::io::Result<()> {
    // HWP parser composes rendering info as:
    // result = translation x rotation x scale
    //
    // Store the parsed affine transform so reload reconstructs exactly:
    // [sx, b, tx; c, sy, ty] = [1,0,tx;0,1,ty] x I x [sx,b,0;c,sy,0]
    //
    // [#6874] 쌍 개수는 그룹 깊이 + 1 이다. 종전에는 깊이와 무관하게 1 을 써서, 명시
    // 변환을 가진 묶음 자식의 레코드가 한/글 저장본보다 96바이트씩 짧았다.
    w.write_u16(attr.group_level.saturating_add(1))?;
    write_matrix(w, [1.0, 0.0, attr.render_tx, 0.0, 1.0, attr.render_ty])?;
    write_matrix(
        w,
        [
            attr.render_sx,
            attr.render_b,
            0.0,
            attr.render_c,
            attr.render_sy,
            0.0,
        ],
    )?;
    write_matrix(w, [1.0, 0.0, 0.0, 0.0, 1.0, 0.0])?;
    for _ in 0..attr.group_level {
        write_matrix(w, [1.0, 0.0, 0.0, 0.0, 1.0, 0.0])?;
        write_matrix(w, [1.0, 0.0, 0.0, 0.0, 1.0, 0.0])?;
    }
    Ok(())
}

/// 도형 채우기 직렬화 (SHAPE_COMPONENT 내부 — parse_fill과 동일한 형식)
fn serialize_shape_fill<W: std::io::Write>(
    w: &mut ByteWriter<W>,
    fill: &Fill,
) -> std::io::Result<()> {
    let fill_type_val: u32 = match fill.fill_type {
        FillType::None => 0,
        FillType::Solid => 1,
        FillType::Image => 2,
        FillType::Gradient => 4,
    };
    w.write_u32(fill_type_val)?;

    if fill_type_val == 0 {
        // 채우기 없음: 4바이트 추가 (additional_size = 0)
        w.write_u32(0)?;
        return Ok(());
    }

    // bit 0: 단색 채우기
    if fill_type_val & 0x01 != 0 {
        if let Some(ref solid) = fill.solid {
            w.write_color_ref(solid.background_color)?;
            w.write_color_ref(solid.pattern_color)?;
            w.write_i32(solid.pattern_type)?;
        }
    }

    // bit 2: 그라데이션 채우기 (parse_fill 형식: kind=u8, angle/cx/cy/blur/count=u32)
    if fill_type_val & 0x04 != 0 {
        if let Some(ref grad) = fill.gradient {
            w.write_u8(grad.gradient_type as u8)?;
            w.write_u32(grad.angle as u32)?;
            w.write_u32(grad.center_x as u32)?;
            w.write_u32(grad.center_y as u32)?;
            w.write_u32(grad.blur as u32)?;
            w.write_u32(grad.colors.len() as u32)?;
            // change_points: count > 2일 때만 기록
            if grad.colors.len() > 2 {
                for &pos in &grad.positions {
                    w.write_i32(pos)?;
                }
            }
            for &color in &grad.colors {
                w.write_color_ref(color)?;
            }
        }
    }

    // bit 1: 이미지 채우기
    if fill_type_val & 0x02 != 0 {
        if let Some(ref img) = fill.image {
            let mode_val = super::doc_info::image_fill_mode_to_u8(img.fill_mode);
            w.write_u8(mode_val)?;
            w.write_i8(img.brightness)?;
            w.write_i8(img.contrast)?;
            w.write_u8(img.effect)?;
            w.write_u16(img.bin_data_id)?;
        }
    }

    // 추가 속성. 그라데이션은 HWP5 fill contract상 blurring center 1바이트를 가진다.
    if fill_type_val & 0x04 != 0 {
        w.write_u32(1)?;
        w.write_u8(fill.gradient.as_ref().map(|g| g.step_center).unwrap_or(0))?;
    } else {
        w.write_u32(0)?;
    }

    // alpha 바이트 (채우기 종류별 각 1바이트)
    if fill_type_val & 0x01 != 0 {
        w.write_u8(fill.alpha)?;
    }
    if fill_type_val & 0x04 != 0 {
        w.write_u8(fill.alpha)?;
    }
    if fill_type_val & 0x02 != 0 {
        w.write_u8(fill.alpha)?;
    }
    Ok(())
}

/// 머리말·꼬리말의 목록 머리 속성
struct HeaderFooterListLayout {
    list_attr: u32,
    text_width: u32,
    text_height: u32,
    text_ref: u8,
    num_ref: u8,
}

fn serialize_header_footer_list_header_with_paragraphs(
    paragraphs: &[crate::model::paragraph::Paragraph],
    layout: HeaderFooterListLayout,
    level: u16,
    records: &mut Vec<Record>,
) {
    records.push(Record {
        tag_id: tags::HWPTAG_LIST_HEADER,
        level,
        size: 0,
        data: build_header_footer_list_header(
            paragraphs.len() as u16,
            layout.list_attr,
            layout.text_width,
            layout.text_height,
            layout.text_ref,
            layout.num_ref,
            0,
        ),
    });

    // HWP5 header/footer sub-list paragraphs are siblings of the LIST_HEADER
    // record, not one level deeper. Hancom 2020 treats the deeper
    // PARA_HEADER/PARA_TEXT pair as a damaged/modified BodyText contract.
    serialize_paragraph_list(paragraphs, level, records);
}

fn build_header_footer_list_header(
    para_count: u16,
    list_attr: u32,
    text_width: u32,
    text_height: u32,
    text_ref: u8,
    num_ref: u8,
    ext_flags: u16,
) -> Vec<u8> {
    plain_control_payload(ControlPayload::HeaderFooterList(ListHeaderFields {
        para_count,
        list_attr,
        text_width,
        text_height,
        text_ref,
        num_ref,
        ext_flags,
        master_attr: 0,
    }))
}

fn write_header_footer_list_header<W: std::io::Write>(
    input: &ListHeaderFields,
    w: &mut ByteWriter<W>,
) -> std::io::Result<()> {
    w.write_u16(input.para_count)?;
    w.write_u32(input.list_attr)?;
    w.write_u16(0)?;
    w.write_u32(input.text_width)?;
    w.write_u32(input.text_height)?;
    w.write_u8(input.text_ref)?;
    w.write_u8(input.num_ref)?;
    w.write_u16(input.ext_flags)?;
    w.write_u16(0)?;
    w.write_u32(input.master_attr)?;
    w.write_bytes(&[0u8; 8])?;
    Ok(())
}

// ============================================================
// 수식 ('eqed')
// ============================================================

/// 수식 컨트롤 직렬화
///
/// raw_ctrl_data를 보존하여 라운드트립 무손실 직렬화.
fn serialize_equation_control<S: crate::storage::Storage>(
    eq: &Equation,
    level: u16,
    ctrl_data_record: Option<&[u8]>,
    records: &mut Vec<Record>,
    storage: &S,
) -> Result<(), S::Error> {
    // CTRL_HEADER with CommonObjAttr (또는 원본 ctrl_data)
    // [#4495] 표 CTRL_HEADER 와 동일한 봉인 검증 — `common` 직접 변경 시 raw 대신
    // IR 합성으로 쓴다.
    let raw_permitted = eq
        .raw_ctrl_seal
        .is_none_or(|sealed| sealed == crate::model::raw_provenance::record_digest(&eq.common));
    let mut ctrl_data = if eq.raw_ctrl_data.len() < 4 || !raw_permitted {
        storage.binary(&ControlPayload::Common(&eq.common))?
    } else {
        storage.copy_slice(&eq.raw_ctrl_data)?
    };
    set_caption_attr_bit(&mut ctrl_data, eq.caption.is_some());
    storage.push(
        records,
        try_make_ctrl_record(tags::CTRL_EQUATION, level, &ctrl_data, storage)?,
    )?;
    if let Some(caption) = &eq.caption {
        try_serialize_caption(caption, level + 1, records, storage)?;
    }

    try_ctrl_data_record(ctrl_data_record, level + 1, records, storage)?;

    // HWPTAG_EQEDIT 자식 레코드
    let mut w = ByteWriter::new();
    // attr: u32
    // [#2727] 종전 상수 0 하드코딩 → IR 보존값 방출. bit0(수식 범위, HWPX lineMode)
    // 이 저장마다 CHAR 로 초기화되던 손실 제거.
    w.write_u32(eq.attr).unwrap();
    // script: HWP string (length-prefixed UTF-16LE)
    w.write_hwp_string(&eq.script).unwrap();
    // font_size: u32
    w.write_u32(eq.font_size).unwrap();
    // color: u32
    w.write_u32(eq.color).unwrap();
    // baseline: i16
    w.write_i16(eq.baseline).unwrap();
    // [Task #1061] unknown: u16 — HWP5 spec 표 105 누락 영역, hwplib 정합
    w.write_u16(eq.unknown).unwrap();
    // 생략된 선택 문자열은 빈 HWPX 속성으로 바꾸지 않고 같은 HWP5 출처로 저장한다.
    if !eq.uses_implicit_legacy_font() {
        w.write_hwp_string(&eq.version_info).unwrap();
        w.write_hwp_string(&eq.font_name).unwrap();
    }

    storage.push(
        records,
        Record {
            tag_id: tags::HWPTAG_EQEDIT,
            level: level + 1,
            size: 0,
            data: w.into_bytes(),
        },
    )
}

// ============================================================
// [Task #852 Stage 2.4] 양식 개체 ('form')
// ============================================================

// 한 섹션 내 Form 컨트롤의 등장순 0-base 카운터.
// `serialize_section` 시작 시 0으로 reset, 각 Form 직렬화 후 +1.
// 정답지 form-01.hwp 의 5 form 이 TabOrder/order 0..4 로 단조증가하는 패턴 재현.
thread_local! {
    static FORM_ORDER_COUNTER: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

pub(super) fn reset_form_order_counter() {
    FORM_ORDER_COUNTER.with(|c| c.set(0));
}

fn next_form_order() -> u32 {
    FORM_ORDER_COUNTER.with(|c| {
        let o = c.get();
        c.set(o + 1);
        o
    })
}

/// 양식 개체 직렬화 — CTRL_HEADER (46 bytes) + HWPTAG_FORM_OBJECT 자식
///
/// 정답지 `samples/form-01.hwp` reverse engineering 결과를 기반으로 작성.
/// 자세한 구조는 `mydocs/plans/task_m100_852_stage24.md` 참조.
fn serialize_form_control(form: &FormObject, level: u16, records: &mut Vec<Record>) {
    let order = next_form_order();

    // 1) CTRL_HEADER "form" — 46 bytes 고정
    //
    // 구조:
    //   0..4   ctrl_id "form" (LE: "mrof")
    //   4..8   attr = 0x002a6211 (HWP5 common ctrl property flag, 정답지 고정값)
    //   8..12  y_offset = 0 (i32)
    //   12..16 x_offset = 0 (i32)
    //   16..20 width  (u32, HWPUNIT)
    //   20..24 height (u32, HWPUNIT)
    //   24..28 order  (u32, z-order/TabOrder-1, 0-base)
    //   28..36 zero (8 bytes)
    //   36..40 instance_id (u32, 0x7dcd59d6 + order)
    //   40..46 zero (6 bytes)
    // [#6266] 이 헤더의 0..40 바이트 배치는 `parse_common_obj_attr` 이 읽는
    // `CommonObjAttr` 와 정확히 같다(24..28=z_order, 28..36=바깥 여백,
    // 36..40=instance_id). 그래서 원본에서 읽은 배치를 여기서 되쓴다 — 종전처럼
    // 고정값만 쓰면 왕복에서 배치가 소실된다. 배치를 갖지 않는 원본(HWPX 유래
    // 등)에서는 정답지 고정값으로 떨어져 종전 산출을 유지한다.
    let c = &form.common;
    // 원본이 HWP5 form 헤더를 갖고 있었는지의 판별자는 `attr` 이다 — 그 헤더에서
    // 읽었다면 attr 은 0 이 아니다. z_order·instance_id 는 **0 도 원본 값**일 수
    // 있으므로 값 자체가 아니라 이 판별자로 갈라야 왕복이 무손실이다.
    let from_hwp5_header = c.attr != 0;
    let attr = if from_hwp5_header {
        c.attr
    } else {
        0x002a_6211
    };
    let z_order = if from_hwp5_header {
        c.z_order
    } else {
        order as i32
    };
    // The document writer assigns missing legacy Form identities against the
    // whole document before emitting records. This low-level writer preserves
    // the supplied identity, including an original HWP identity of zero.
    let instance_id = c.instance_id;
    let mut hdr = Vec::with_capacity(46);
    hdr.extend_from_slice(b"mrof"); // ctrl_id "form" little-endian
    hdr.extend_from_slice(&attr.to_le_bytes());
    hdr.extend_from_slice(&c.vertical_offset.to_le_bytes());
    hdr.extend_from_slice(&c.horizontal_offset.to_le_bytes());
    hdr.extend_from_slice(&form.width.to_le_bytes());
    hdr.extend_from_slice(&form.height.to_le_bytes());
    hdr.extend_from_slice(&z_order.to_le_bytes());
    hdr.extend_from_slice(&c.margin.left.to_le_bytes());
    hdr.extend_from_slice(&c.margin.right.to_le_bytes());
    hdr.extend_from_slice(&c.margin.top.to_le_bytes());
    hdr.extend_from_slice(&c.margin.bottom.to_le_bytes());
    hdr.extend_from_slice(&instance_id.to_le_bytes());
    hdr.extend_from_slice(&[0u8; 6]);
    debug_assert_eq!(hdr.len(), 46);
    records.push(Record {
        tag_id: tags::HWPTAG_CTRL_HEADER,
        level,
        size: hdr.len() as u32,
        data: hdr,
    });

    // 2) HWPTAG_FORM_OBJECT 자식 (level + 1)
    //
    // 구조:
    //   0..4   type_id (ASCII "tbp+"/"tbc+"/"boc+"/"tbr+"/"tde+")
    //   4..8   type_id 중복 (magic marker)
    //   8..12  wchar_count (u32)
    //   12..14 wchar_count (u16, 8..12 와 동일 값)
    //   14..   UTF-16 LE 속성 문자열 (wchar_count chars)
    let type_id: &[u8; 4] = match form.form_type {
        FormType::PushButton => b"tbp+",
        FormType::CheckBox => b"tbc+",
        FormType::ComboBox => b"boc+",
        FormType::RadioButton => b"tbr+",
        FormType::Edit => b"tde+",
    };
    let prop_str = build_form_prop_str(form, order);
    let wchars: Vec<u16> = prop_str.encode_utf16().collect();
    let wlen = wchars.len();

    let mut fo = Vec::with_capacity(14 + wlen * 2);
    fo.extend_from_slice(type_id);
    fo.extend_from_slice(type_id);
    fo.extend_from_slice(&(wlen as u32).to_le_bytes());
    fo.extend_from_slice(&(wlen as u16).to_le_bytes());
    for w in &wchars {
        fo.extend_from_slice(&w.to_le_bytes());
    }
    records.push(Record {
        tag_id: tags::HWPTAG_FORM_OBJECT,
        level: level + 1,
        size: fo.len() as u32,
        data: fo,
    });
}

/// 정답지 fall-back BorderType (FormObject.properties 에 키가 없을 때).
pub(super) fn default_border_type(ft: FormType) -> i32 {
    match ft {
        FormType::PushButton => 4,
        FormType::CheckBox => 0,
        FormType::RadioButton => 0,
        FormType::ComboBox => 5,
        FormType::Edit => 5,
    }
}

/// `FormObject.properties` 에서 키를 정수로 읽거나 fallback 반환.
fn prop_int(form: &FormObject, key: &str, fallback: i32) -> i32 {
    form.properties
        .get(key)
        .and_then(|v| v.parse::<i32>().ok())
        .unwrap_or(fallback)
}

/// 정답지 포맷 속성 문자열 합성.
///
/// 정답지 reverse engineering 결과 구조 (set:N 의 N 은 chars 수):
/// ```text
/// CommonSet:set:{N1}:{common_body} CharShapeSet:set:{N2}:{char_body} {TypeSet}:set:{N3}:{type_body}
/// ```
///
/// 자세한 키 순서는 mydocs/plans/task_m100_852_stage24.md 참조.
fn build_form_prop_str(form: &FormObject, order: u32) -> String {
    let common = build_common_set(form, order);
    let char_shape = build_char_shape_set_for(form);
    let (type_name, type_body) = build_type_set(form);

    format!(
        "CommonSet:set:{}:{} CharShapeSet:set:{}:{} {}:set:{}:{} ",
        common.chars().count(),
        common,
        char_shape.chars().count(),
        char_shape,
        type_name,
        type_body.chars().count(),
        type_body,
    )
}

fn build_common_set(form: &FormObject, order: u32) -> String {
    let name = &form.name;
    let group = form
        .properties
        .get("GroupName")
        .cloned()
        .unwrap_or_default();
    let command = form.properties.get("Command").cloned().unwrap_or_default();
    let border_type = prop_int(form, "BorderType", default_border_type(form.form_type));
    let draw_frame = prop_int(form, "DrawFrame", 1);
    let tab_stop = prop_int(form, "TabStop", 1);
    let editable = prop_int(form, "Editable", 1);
    let printable = prop_int(form, "Printable", 1);
    // HWPX `tabOrder` (1-base, 정답지와 동일) 우선, 없으면 카운터+1.
    let tab_order = prop_int(form, "TabOrder", (order + 1) as i32);
    format!(
        "Name:wstring:{}:{} ForeColor:int:{} BackColor:int:{} GroupName:wstring:{}:{} \
         TabStop:bool:{} TabOrder:int:{} Enabled:bool:{} BorderType:int:{} DrawFrame:bool:{} \
         Command:wstring:{}:{} Editable:bool:{} Printable:bool:{} ",
        name.chars().count(),
        name,
        form.fore_color,
        form.back_color,
        group.chars().count(),
        group,
        tab_stop,
        tab_order,
        if form.enabled { 1 } else { 0 },
        border_type,
        draw_frame,
        command.chars().count(),
        command,
        editable,
        printable,
    )
}

fn build_char_shape_set_for(form: &FormObject) -> String {
    // HWPX `<hp:formCharPr charPrIDRef="..." followContext="..." autoSz="..." wordWrap="..."/>`
    // 보존 속성 우선. 없으면 정답지 기본값 (ComboBox 만 AutoSize=1).
    let char_shape_id = prop_int(form, "CharShapeID", 0);
    let follow_context = prop_int(form, "FollowContext", 0);
    let auto_size = prop_int(
        form,
        "AutoSize",
        if matches!(form.form_type, FormType::ComboBox) {
            1
        } else {
            0
        },
    );
    let word_wrap = prop_int(form, "WordWrap", 0);
    format!(
        "CharShapeID:int:{} FollowContext:bool:{} AutoSize:bool:{} WordWrap:bool:{} ",
        char_shape_id, follow_context, auto_size, word_wrap,
    )
}

fn build_type_set(form: &FormObject) -> (&'static str, String) {
    match form.form_type {
        FormType::PushButton => (
            "ButtonSet",
            format!(
                "Caption:wstring:{}:{} ",
                form.caption.chars().count(),
                form.caption,
            ),
        ),
        FormType::CheckBox => (
            "ButtonSet",
            format!(
                "Caption:wstring:{}:{} Value:int:{} TriState:bool:{} BackStyle:int:{} ",
                form.caption.chars().count(),
                form.caption,
                form.value,
                prop_int(form, "TriState", 0),
                prop_int(form, "BackStyle", 1),
            ),
        ),
        FormType::RadioButton => {
            let group = form
                .properties
                .get("RadioGroupName")
                .cloned()
                .unwrap_or_default();
            (
                "ButtonSet",
                format!(
                    "Caption:wstring:{}:{} RadioGroupName:wstring:{}:{} Value:int:{} \
                     TriState:bool:{} BackStyle:int:{} ",
                    form.caption.chars().count(),
                    form.caption,
                    group.chars().count(),
                    group,
                    form.value,
                    prop_int(form, "TriState", 0),
                    prop_int(form, "BackStyle", 1),
                ),
            )
        }
        FormType::ComboBox => {
            // HWPX `<hp:listItem value="...">` 의 첫 항목이 정답지의 ComboBox Text.
            // HWPX parser 가 form.properties["listItem0"] 로 보존. form.text 우선,
            // 비어있으면 listItem0 fallback.
            let text = if form.text.is_empty() {
                form.properties
                    .get("listItem0")
                    .cloned()
                    .unwrap_or_default()
            } else {
                form.text.clone()
            };
            (
                "ComboBoxSet",
                format!(
                    "ListBoxRows:int:{} Text:wstring:{}:{} ListBoxWidth:int:{} EditEnable:bool:{} ",
                    prop_int(form, "ListBoxRows", 4),
                    text.chars().count(),
                    text,
                    prop_int(form, "ListBoxWidth", 0),
                    prop_int(form, "EditEnable", 1),
                ),
            )
        }
        FormType::Edit => {
            let password = form
                .properties
                .get("PasswordChar")
                .cloned()
                .unwrap_or_default();
            (
                "EditSet",
                format!(
                    "Text:wstring:{}:{} MultiLine:bool:{} PasswordChar:wstring:{}:{} \
                     MaxLength:int:{} ScrollBars:int:{} TabKeyBehavior:int:{} Number:bool:{} \
                     ReadOnly:bool:{} AlignText:int:{} ",
                    form.text.chars().count(),
                    form.text,
                    prop_int(form, "MultiLine", 0),
                    password.chars().count(),
                    password,
                    prop_int(form, "MaxLength", 2147483647),
                    prop_int(form, "ScrollBars", 0),
                    prop_int(form, "TabKeyBehavior", 0),
                    prop_int(form, "Number", 0),
                    prop_int(form, "ReadOnly", 0),
                    prop_int(form, "AlignText", 0),
                ),
            )
        }
    }
}

#[cfg(test)]
mod tests;
