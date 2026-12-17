//! BodyText 섹션 파싱
//!
//! BodyText/Section{N} 스트림의 레코드를 파싱하여 Section(문단 목록)으로 변환.
//! 레코드의 level 필드로 부모-자식 관계를 결정한다.
//!
//! 레코드 트리 구조 예시:
//! ```text
//! PARA_HEADER (level 0)
//!   PARA_TEXT (level 1)
//!   PARA_CHAR_SHAPE (level 1)
//!   PARA_LINE_SEG (level 1)
//!   CTRL_HEADER (level 1)  ← secd, cold, tbl, 등
//!     PAGE_DEF (level 2)
//!     FOOTNOTE_SHAPE (level 2)
//!     ...
//! ```

mod master_page_scope;

use super::byte_reader::ByteReader;
use super::record::Record;
use super::tags;

mod drawing_text_structure;

use crate::model::control::{Control, UnknownControl};
use crate::model::document::{RawRecord, Section, SectionDef};
use crate::model::footnote::FootnoteShape;
use crate::model::header_footer::{HeaderFooterApply, MasterPage};
use crate::model::page::{
    BindingMethod, ColumnDef, ColumnDirection, ColumnType, PageBorderFill, PageDef,
};
use crate::model::paragraph::{
    CharShapeRef, ColumnBreakType, FieldRange, LineSeg, OrphanFieldEnd, Paragraph, RangeTag,
    TitleMark,
};

/// `PARA_TEXT` 한 레코드에서 뽑아낸 문단 본문 축 정보.
struct ParaTextParts {
    text: String,
    literal_figure_spaces: Vec<usize>,
    /// 짝 없는 서로게이트의 문자 인덱스와 원래 코드 단위(#10343).
    unpaired_surrogates: Vec<(usize, u16)>,
    char_offsets: Vec<u32>,
    field_ranges: Vec<FieldRange>,
    tab_extended: Vec<[u16; 7]>,
    title_marks: Vec<TitleMark>,
    orphan_field_ends: Vec<OrphanFieldEnd>,
    /// [#5174] PARA_TEXT 에 묶음 빈칸 **제어코드**(0x001E)가 실제로 있었는가.
    ///
    /// 리터럴 `a0 00` 과 갈라야 저장에서 원본 표기를 되돌릴 수 있다. PARA_HEADER 의
    /// `control_mask` 비트 30 을 그대로 믿으면 안 된다 — 한컴 원본에도 제어코드는 있는데
    /// 비트가 없는 문단이 있다(한글 2022 오라클 실측 9경로).
    nb_space_control: bool,
    nb_space_control_indices: Vec<usize>,
}

/// BodyText 파싱 에러
#[derive(Debug)]
pub enum BodyTextError {
    RecordError(String),
    ParseError(String),
    /// An owned drawing text area is incomplete; never replace its section with an empty one.
    DrawingTextStructure(String),
    /// A hidden change range cannot be projected without corrupting ownership.
    ChangeTrackingStructure(String),
}

impl std::fmt::Display for BodyTextError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BodyTextError::RecordError(e) => write!(f, "BodyText 레코드 오류: {}", e),
            BodyTextError::DrawingTextStructure(e) => {
                write!(f, "그리기 내부 영역 구조 오류: {}", e)
            }
            BodyTextError::ChangeTrackingStructure(e) => {
                write!(f, "변경 추적 표시 구조 오류: {}", e)
            }
            BodyTextError::ParseError(e) => write!(f, "BodyText 파싱 오류: {}", e),
        }
    }
}

impl std::error::Error for BodyTextError {}

/// 섹션 레코드 데이터를 파싱하여 Section으로 변환
///
/// data: 압축 해제된(배포용은 복호화+해제된) 레코드 바이트 스트림
pub fn parse_body_text_section(data: &[u8]) -> Result<Section, BodyTextError> {
    parse_section_with_previous(data, &mut [])
}

pub(super) fn parse_section_with_previous(
    data: &[u8],
    previous: &mut [Section],
) -> Result<Section, BodyTextError> {
    let records = Record::read_all(data).map_err(|e| BodyTextError::RecordError(e.to_string()))?;
    super::shadow_margin_scope::bind_records(&records);
    drawing_text_structure::validate(&records)?;

    // 본문 뒤 level 1 LIST_HEADER/MEMO_LIST는 독립된 저장 범위다.
    let tail_start = records
        .iter()
        .rposition(|r| r.tag_id == tags::HWPTAG_PARA_HEADER && r.level == 0)
        .and_then(|last| {
            records[last + 1..]
                .iter()
                .position(|r| {
                    r.level == 1
                        && matches!(r.tag_id, tags::HWPTAG_LIST_HEADER | tags::HWPTAG_MEMO_LIST)
                })
                .map(|offset| last + 1 + offset)
        });
    let body_end = tail_start.unwrap_or(records.len());
    let mut section = Section::default();
    let mut idx = 0;

    while idx < body_end {
        if records[idx].tag_id == tags::HWPTAG_PARA_HEADER {
            let base_level = records[idx].level;
            let start = idx;
            idx += 1;

            // 자식 레코드 수집 (level > base_level)
            while idx < body_end && records[idx].level > base_level {
                idx += 1;
            }

            let para_records = &records[start..idx];
            let paragraph = parse_paragraph(para_records)?;

            // 구역 정의 추출
            for ctrl in &paragraph.controls {
                if let Control::SectionDef(sd) = ctrl {
                    section.section_def = (**sd).clone();
                }
            }

            section.paragraphs.push(paragraph);
        } else {
            idx += 1;
        }
    }

    link_orphan_field_ends(&mut section.paragraphs);

    if let Some(start) = tail_start {
        let tail = &records[start..];
        let saved = crate::model::section_tail::SectionTail {
            records: tail
                .iter()
                .map(|record| RawRecord {
                    tag_id: record.tag_id,
                    level: record.level,
                    data: record.data.clone(),
                })
                .collect(),
            ..Default::default()
        };
        let mut offset = 0;
        for (memo, group) in saved.record_groups() {
            let end = offset + group.len();
            if memo {
                let number = u32::from_le_bytes(group[0].data[..4].try_into().unwrap());
                let mut body = Some(parse_paragraph_list(&tail[offset + 2..end]));
                for owner in previous.iter_mut().chain(std::iter::once(&mut section)) {
                    if assign_memo_paragraphs(&mut owner.paragraphs, number, &mut body) {
                        break;
                    }
                }
            } else {
                section
                    .section_def
                    .master_pages
                    .extend(master_page_scope::parse_extended_master_pages(group));
            }
            offset = end;
        }
        section.trailing_lists = Some(saved);
    }

    Ok(section)
}

/// Attach one memo body to the first matching memo field that has none.
fn assign_memo_paragraphs(
    paragraphs: &mut [Paragraph],
    number: u32,
    body: &mut Option<Vec<Paragraph>>,
) -> bool {
    for para in paragraphs {
        for ctrl in &mut para.controls {
            match ctrl {
                Control::Field(field)
                    if field_is_memo(field) && memo_field_number(field) == number =>
                {
                    if field.memo_paragraphs.is_empty() {
                        if let Some(body) = body.take() {
                            field.memo_paragraphs = body;
                            return true;
                        }
                    }
                }
                Control::Table(table) => {
                    for cell in &mut table.cells {
                        if assign_memo_paragraphs(&mut cell.paragraphs, number, body) {
                            return true;
                        }
                    }
                }
                Control::Shape(shape) => {
                    if assign_memo_in_shape(shape, number, body) {
                        return true;
                    }
                }
                Control::Header(header) => {
                    if assign_memo_paragraphs(&mut header.paragraphs, number, body) {
                        return true;
                    }
                }
                Control::Footer(footer) => {
                    if assign_memo_paragraphs(&mut footer.paragraphs, number, body) {
                        return true;
                    }
                }
                Control::Footnote(note) => {
                    if assign_memo_paragraphs(&mut note.paragraphs, number, body) {
                        return true;
                    }
                }
                Control::Endnote(note) => {
                    if assign_memo_paragraphs(&mut note.paragraphs, number, body) {
                        return true;
                    }
                }
                _ => {}
            }
        }
    }
    false
}

pub(crate) fn field_is_memo(field: &crate::model::control::Field) -> bool {
    field.field_type == crate::model::control::FieldType::Memo || field.command.starts_with("MEMO/")
}

pub(crate) fn memo_field_number(field: &crate::model::control::Field) -> u32 {
    if field.memo_index != 0 {
        return field.memo_index;
    }
    field
        .command
        .split('/')
        .nth(2)
        .and_then(|token| token.parse().ok())
        .unwrap_or(0)
}

fn assign_memo_in_shape(
    shape: &mut crate::model::shape::ShapeObject,
    number: u32,
    body: &mut Option<Vec<Paragraph>>,
) -> bool {
    use crate::model::shape::ShapeObject;
    if let Some(drawing) = shape.drawing_mut() {
        if let Some(text_box) = &mut drawing.text_box {
            if assign_memo_paragraphs(&mut text_box.paragraphs, number, body) {
                return true;
            }
        }
    }
    if let ShapeObject::Group(group) = shape {
        for child in &mut group.children {
            if assign_memo_in_shape(child, number, body) {
                return true;
            }
        }
    }
    false
}

/// 다단락 필드의 종료 마커에 짝 `fieldBegin` 의 id 를 채운다.
///
/// PARA_TEXT 의 종료 마커에는 짝 id 가 없어서(`04 00 6b 6c 63 09 01 00 …` — ctrl_id
/// 자리에 필드 종류만) 문단 단위 파싱만으로는 알 수 없다. 섹션을 순서대로 훑으며
/// 아직 닫히지 않은 필드를 쌓아 두고 연결한다.
///
/// 매달린 참조(`beginIDRef="0"`)를 그대로 내보내면 **한글이 파일을 열지 못한다**
/// (01752 실측). 짝을 못 찾은 종료 마커는 8유닛 슬롯만 지키고 id 는 0 으로 남긴다.
fn link_orphan_field_ends(paragraphs: &mut [Paragraph]) {
    // (필드 인스턴스 id, HWP5 ctrl_id, 메모 번호)
    let mut open_fields: Vec<(u32, u32, u32)> = Vec::new();
    link_orphan_field_ends_with(paragraphs, &mut open_fields);
}

/// [`link_orphan_field_ends`] 의 본체 — 열린 필드 스택을 밖에서 넘겨 이어 쓴다.
///
/// **짝을 이미 채운 종료 마커에서도 스택을 pop 한다.** HWP5 종료 마커에는 짝 id 가 없어
/// 순서만이 짝이므로, 이미 이은 마커를 건너뛰면 그 짝이 스택에 남아 뒤에 오는 마커가
/// **엉뚱한 필드를 닫는다**. 채우기만 조건부로 한다.
fn link_orphan_field_ends_with(
    paragraphs: &mut [Paragraph],
    open_fields: &mut Vec<(u32, u32, u32)>,
) {
    for para in paragraphs.iter_mut() {
        // 이 문단의 종료 마커는 **앞서 열린** 필드를 닫는다.
        for ofe in para.orphan_field_ends.iter_mut() {
            let Some((id, ctrl_id, memo_index)) = open_fields.pop() else {
                continue;
            };
            if ofe.begin_id_ref == 0 {
                ofe.begin_id_ref = id;
            }
            // Non-memo multi-paragraph fields need this to write their closing
            // marker at all; HWPX already carries beginIDRef, so it must be set
            // even when the id was present.
            if ofe.begin_ctrl_id == 0 {
                ofe.begin_ctrl_id = ctrl_id;
            }
            if memo_index != 0 && ofe.memo_index == 0 {
                ofe.memo_index = memo_index;
            }
        }

        // 이 문단에서 열리고 여기서 닫히지 않은 필드를 쌓는다.
        for (i, ctrl) in para.controls.iter().enumerate() {
            let Control::Field(field) = ctrl else {
                continue;
            };
            let closed_here = para.field_ranges.iter().any(|fr| fr.control_idx == i);
            if !closed_here && field.field_id != 0 {
                // 메모의 진짜 여는 글자는 `%%me`이고, 저장할 때는 한컴의
                // 메모 전용 종료 표식(번호 포함)을 써야 한다.
                let memo_index = if field_is_memo(field) {
                    memo_field_number(field)
                } else {
                    0
                };
                let ctrl_id = if memo_index != 0 {
                    tags::FIELD_MEMO
                } else {
                    field.ctrl_id
                };
                open_fields.push((field.field_id, ctrl_id, memo_index));
            }
        }
    }
}

/// [#6868 잔여] 구역 경계를 넘는 누름틀의 종료 마커를 잇는다.
///
/// [`link_orphan_field_ends`] 는 `BodyText/SectionN` 하나를 파싱한 끝에 걸리므로 열린
/// 필드 스택이 구역과 함께 버려진다. 그런데 누름틀은 구역 경계를 넘는다 — 재난안전실
/// 36455713 은 `Section0` 에서 연 `%clk` 을 `Section1` 에서 닫는다. 그 종료 마커는
/// `begin_id_ref` 가 0 으로 남고, HWPX 직렬화기의 `emit_orphan_field_end` 가 `#5252`
/// 가드로 그것을 **버린다** — 그 가드는 "0 이면 그 문서 어디에도 짝이 없다"를 전제로
/// 하는데, 구역을 넘으면 그 전제가 거짓이다(짝은 앞 구역에 멀쩡히 있다).
///
/// 최상위 문단 목록만 하나의 스택으로 다시 훑는다. 중첩 목록(셀·각주·글상자)은
/// 자기 안에서 이미 짝을 지었고 필드가 그 경계를 넘지 못한다.
///
/// 진짜로 짝이 없는 종료 마커는 여전히 `begin_id_ref == 0` 으로 남아 `#5252` 가드가
/// 그대로 버린다 — 07276·02899 의 본문 폐기 방지는 유지된다.
pub fn link_orphan_field_ends_across_sections(sections: &mut [crate::model::document::Section]) {
    let mut open_fields: Vec<(u32, u32, u32)> = Vec::new();
    for section in sections.iter_mut() {
        link_orphan_field_ends_with(&mut section.paragraphs, &mut open_fields);
    }
}

/// [#4827] 문단↔표↔셀 상호재귀 깊이 상한.
///
/// 셀 안의 문단이 다시 표를 품는 사이클(`parse_paragraph`→`parse_ctrl_header`→
/// `parse_control`→`parse_table_control`→`parse_cell`→`parse_paragraph_list`→
/// `parse_paragraph`)에 상한이 없으면, 손상 문서가 스택을 고갈시켜 SIGSEGV(패닉과 달리
/// `catch_unwind` 로 못 잡음) 를 낸다. 레코드 레벨은 10비트(≤1023)라 표 중첩이 최대 ~341겹까지
/// 파일로 도달 가능하고, 그 깊이가 스레드 기본 스택 한계 근처라 크래시/완주가 비결정적으로 갈린다
/// (#4822 §2). 이 재귀 계열은 머리말/꼬리말·각주/미주·글상자·캡션까지 **전부 `parse_paragraph` 를
/// 경유**하므로, 그 진입 깊이를 스레드-로컬로 세어 한 곳에서 전 경로를 막는다(파라미터를 여러
/// 호출부에 관통시키지 않는다). HWPX `MAX_HWPX_SECTION_DEPTH`(#4759)·HWP3(#4285)·HWP5 묶음
/// 개체(#4761)·HML 의 형제 가드와 같은 취지·같은 값이다. 실문서의 표 중첩은 이에 한참 못 미친다.
pub(crate) const MAX_HWP5_SECTION_DEPTH: u32 = 64;

/// 짝을 잃은 UTF-16 서로게이트 한 짝을 받는 글자 (#6873).
///
/// `PARA_TEXT` 는 UTF-16 코드 단위 배열이라 상위/하위 서로게이트가 **혼자** 실린 문서가
/// 있다. Rust `char` 도 XML 도 그 값을 담지 못한다 — 한글은 HWPX 로 저장할 때 그 자리를
/// `□` 로 적는다(engine 2020 정본 실측). 종전에는 파서가 통째로 버려 h2x 에서 글자가
/// 사라졌다.
const UNPAIRED_SURROGATE_CHAR: char = '\u{25A1}';

thread_local! {
    static HWP5_SECTION_DEPTH: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    static RHWP_LINE_SEG_TAGS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// 이 구역의 `PARA_LINE_SEG` tag bit 31 을 rhwp 합성 줄 표지로 읽는 범위(#8939).
///
/// rhwp 저장 표지(`model::line_seg_tags`)가 이 구역 바이트를 인증할 때만 연다. 그 밖의
/// 구역에서 bit 31 은 한/글이 저장 줄에 싣는 「구현 편의 property」이며 IR 의 합성 표지가
/// 아니므로 `parse_paragraph` 가 지운다. 범위는 Drop 으로 닫혀 오류 전파에도 새지 않는다.
pub(crate) struct RhwpLineSegTagScope {
    previous: bool,
}

impl RhwpLineSegTagScope {
    pub(crate) fn enter() -> Self {
        let previous = RHWP_LINE_SEG_TAGS.with(|flag| flag.replace(true));
        Self { previous }
    }
}

impl Drop for RhwpLineSegTagScope {
    fn drop(&mut self) {
        RHWP_LINE_SEG_TAGS.with(|flag| flag.set(self.previous));
    }
}

/// `parse_paragraph` 진입 시 재귀 깊이를 +1 하고 이탈(Drop, 오류 전파·조기 반환 포함) 시
/// 되돌리는 RAII 가드. 상한 초과면 스택을 고갈시키기 전에 오류로 거부한다.
struct SectionDepthGuard;

impl SectionDepthGuard {
    fn enter() -> Result<SectionDepthGuard, BodyTextError> {
        HWP5_SECTION_DEPTH.with(|d| {
            if d.get() >= MAX_HWP5_SECTION_DEPTH {
                return Err(BodyTextError::ParseError(format!(
                    "문단 중첩이 {MAX_HWP5_SECTION_DEPTH} 단계를 초과했습니다(표·셀 상호재귀 상한)"
                )));
            }
            d.set(d.get() + 1);
            Ok(SectionDepthGuard)
        })
    }
}

impl Drop for SectionDepthGuard {
    fn drop(&mut self) {
        HWP5_SECTION_DEPTH.with(|d| d.set(d.get().saturating_sub(1)));
    }
}

/// 문단 레코드 그룹에서 Paragraph 구성
///
/// records[0] = PARA_HEADER, records[1..] = 자식 레코드
pub fn parse_paragraph(records: &[Record]) -> Result<Paragraph, BodyTextError> {
    // [#4827] 문단↔표↔셀 상호재귀 깊이 상한 — 위 `SectionDepthGuard` 참고. 진입 즉시 +1,
    // 반환(오류·조기 반환 포함) 시 -1. 상한 초과 시 `parse_paragraph_list` 의 `if let Ok(..)`
    // 가 해당 하위 트리만 절단하고 나머지는 정상 파싱한다.
    let _depth_guard = SectionDepthGuard::enter()?;

    if records.is_empty() || records[0].tag_id != tags::HWPTAG_PARA_HEADER {
        return Err(BodyTextError::ParseError("PARA_HEADER 레코드 없음".into()));
    }

    let mut para = parse_para_header(&records[0].data);
    let base_level = records[0].level;

    let mut i = 1;
    while i < records.len() {
        let record = &records[i];

        // 직접 자식만 처리 (level == base_level + 1)
        if record.level != base_level + 1 {
            i += 1;
            continue;
        }

        match record.tag_id {
            tags::HWPTAG_PARA_TEXT => {
                let parts = parse_para_text(&record.data);
                para.text = parts.text;
                para.literal_figure_spaces = parts.literal_figure_spaces;
                para.unpaired_surrogates = parts.unpaired_surrogates;
                if para.text.chars().filter(|&ch| ch == '\u{2007}').count()
                    > para.literal_figure_spaces.len()
                {
                    para.control_mask |= 1u32 << 0x001F;
                }
                para.char_offsets = parts.char_offsets;
                para.nb_space_control_indices = Some(parts.nb_space_control_indices);
                para.field_ranges = parts.field_ranges;
                para.tab_extended = parts.tab_extended;
                para.title_marks = parts.title_marks;
                para.orphan_field_ends = parts.orphan_field_ends;
                para.has_para_text = true;
                // [#5174] 묶음 빈칸 표기 출처는 **텍스트 축이 권위**다. PARA_HEADER 가 비트
                // 30 을 빠뜨린 문단이 한컴 원본에도 있어(오라클 실측 9경로), 헤더만 믿으면
                // 그 문단이 저장에서 리터럴로 강등된다. 헤더 값 위에 OR 로 얹는다.
                if parts.nb_space_control {
                    para.control_mask |= 1u32 << 0x001E;
                }
            }
            tags::HWPTAG_PARA_CHAR_SHAPE => {
                para.char_shapes = parse_para_char_shape(&record.data);
            }
            tags::HWPTAG_PARA_LINE_SEG => {
                para.line_segs = parse_para_line_seg(&record.data);
                if !RHWP_LINE_SEG_TAGS.with(std::cell::Cell::get) {
                    // 한/글 저장 줄의 bit 31 은 rhwp 합성 표지가 아니다(#8939).
                    for seg in &mut para.line_segs {
                        seg.tag &= !LineSeg::TAG_IMPLEMENTATION_PROPERTY;
                    }
                }
            }
            tags::HWPTAG_PARA_RANGE_TAG => {
                para.range_tags = parse_para_range_tag(&record.data);
            }
            tags::HWPTAG_CTRL_HEADER => {
                // 컨트롤의 자식 레코드 범위 수집
                let ctrl_start = i;
                i += 1;
                while i < records.len() && records[i].level > base_level + 1 {
                    i += 1;
                }
                let ctrl_records = &records[ctrl_start..i];
                let mut control = parse_ctrl_header(ctrl_records);

                let ctrl_data = match &mut control {
                    Control::Shape(shape) => drawing_ctrl_data(ctrl_records, shape.common_mut()),
                    Control::Picture(pic) => drawing_ctrl_data(ctrl_records, &mut pic.common),
                    Control::Equation(_) => ctrl_records[1..]
                        .iter()
                        .find(|r| r.level == record.level + 1 && r.tag_id == tags::HWPTAG_CTRL_DATA)
                        .map(|r| r.data.clone()),
                    Control::SectionDef(_) => {
                        section_def_ctrl_data_index(&ctrl_records[1..], record.level)
                            .map(|index| ctrl_records[index + 1].data.clone())
                    }
                    _ => ctrl_records[1..]
                        .iter()
                        .take_while(|r| r.tag_id != tags::HWPTAG_CTRL_HEADER)
                        .find(|r| r.tag_id == tags::HWPTAG_CTRL_DATA)
                        .map(|r| r.data.clone()),
                };

                // CTRL_DATA에서 필드 이름 추출 → Field.ctrl_data_name에 설정
                if let Control::Field(ref mut field) = control {
                    if let Some(ref cd) = ctrl_data {
                        field.ctrl_data_name = parse_ctrl_data_field_name(cd);
                    }
                }

                // CTRL_DATA에서 책갈피 이름 추출 (HWP 스펙: 책갈피 이름은 HWPTAG_CTRL_DATA의 ParameterSet에 저장)
                if let Control::Bookmark(ref mut bm) = control {
                    if let Some(ref cd) = ctrl_data {
                        if let Some(name) = parse_ctrl_data_field_name(cd) {
                            bm.name = name;
                        }
                    }
                }

                para.controls.push(control);
                para.ctrl_data_records.push(ctrl_data);
                continue; // i는 이미 전진됨
            }
            _ => {}
        }

        i += 1;
    }

    para.import_markpen_range_tags();
    Ok(para)
}

/// 그림 헤더와 구성 요소에 같은 ParameterSet이 있어도 각 소유자의 레코드를 보존한다.
fn drawing_ctrl_data(
    records: &[Record],
    common: &mut crate::model::shape::CommonObjAttr,
) -> Option<Vec<u8>> {
    use crate::model::shape::DropCapStyle;

    fn direct_data(owner: &[Record]) -> Option<&[u8]> {
        let (parent, descendants) = owner.split_first()?;
        descendants
            .iter()
            .take_while(|r| r.level > parent.level)
            .find(|r| r.level == parent.level + 1 && r.tag_id == tags::HWPTAG_CTRL_DATA)
            .map(|r| r.data.as_slice())
    }

    let header = direct_data(records);
    let component = records
        .iter()
        .position(|r| {
            r.level == records[0].level + 1
                && matches!(
                    r.tag_id,
                    tags::HWPTAG_SHAPE_COMPONENT | tags::HWPTAG_SHAPE_COMPONENT_CONTAINER
                )
        })
        .and_then(|i| direct_data(&records[i..]));
    common.hwp5_header_ctrl_data = header.map(Box::from);
    if let Some(style) = [header, component]
        .into_iter()
        .flatten()
        .find_map(DropCapStyle::from_hwp5_ctrl_data)
    {
        common.drop_cap_style = style;
    }
    component.map(<[u8]>::to_vec)
}

/// PARA_HEADER 바이너리 데이터 파싱
///
/// 레이아웃 (최소 12바이트, 실제로 22~24바이트):
/// - u32: nChars (bit 31은 플래그)
/// - u32: controlMask
/// - u16: paraShapeId
/// - u8:  styleId
/// - u8:  breakType (bits 0-2)
/// - [이후 10~12바이트: numCharShapes, numRangeTags, numLineSegs, instanceId 등]
fn parse_para_header(data: &[u8]) -> Paragraph {
    let mut r = ByteReader::new(data);
    let mut para = Paragraph::default();

    let n_chars_raw = r.read_u32().unwrap_or(0);
    para.char_count = n_chars_raw & 0x7FFFFFFF;
    para.char_count_msb = n_chars_raw & 0x80000000 != 0;

    para.control_mask = r.read_u32().unwrap_or(0);
    para.para_shape_id = r.read_u16().unwrap_or(0);
    para.style_id = r.read_u8().unwrap_or(0);

    // 단 나누기 종류 (표 61: 비트 플래그)
    // 0x01 = 구역 나누기, 0x02 = 다단 나누기, 0x04 = 쪽 나누기, 0x08 = 단 나누기
    let break_val = r.read_u8().unwrap_or(0);
    para.raw_break_type = break_val;
    para.column_type = if break_val & 0x04 != 0 {
        ColumnBreakType::Page
    } else if break_val & 0x08 != 0 {
        ColumnBreakType::Column
    } else if break_val & 0x01 != 0 {
        ColumnBreakType::Section
    } else if break_val & 0x02 != 0 {
        ColumnBreakType::MultiColumn
    } else {
        ColumnBreakType::None
    };

    // 12바이트 이후 추가 데이터 보존 (라운드트립용)
    if data.len() > 12 {
        para.raw_header_extra = data[12..].to_vec();
    }

    para
}

/// PARA_TEXT 바이너리 데이터에서 텍스트 추출
///
/// HWP의 텍스트는 UTF-16LE로 저장되며, 0x0000~0x001F 범위는 컨트롤 문자.
/// - 확장 컨트롤 문자: 8 code unit (16바이트) 차지
/// - 인라인 컨트롤 문자: 1 code unit (2바이트) 차지
fn parse_para_text(data: &[u8]) -> ParaTextParts {
    // 벌크빌드(#4860): 출력 버퍼를 입력 길이 기준으로 미리 예약하고, 평문 런(plain run)은
    // code unit 단위 push 대신 일괄 extend 로 채운다. SIMD 아님 — 순수 메모리/할당
    // 최적화이며 스칼라 구현과 byte-identical.
    //
    // char_offsets 는 "출력 문자 수 ≤ 입력 code unit 수" 라서 n_units 가 정확한 상한 →
    // 재할당 0. text 는 UTF-16→UTF-8 이라 정확한 상한을 못 잡으므로 입력 바이트 수를
    // 예약값으로 쓴다(ASCII 는 여유, 전각은 doubling 1회 이내).
    let n_units = data.len() / 2;
    let mut text = String::with_capacity(data.len());
    let mut literal_figure_spaces = Vec::new();
    let mut unpaired_surrogates = Vec::new();
    let mut char_offsets: Vec<u32> = Vec::with_capacity(n_units);
    let mut field_ranges: Vec<FieldRange> = Vec::new();
    let mut tab_extended: Vec<[u16; 7]> = Vec::new();
    let mut title_marks: Vec<TitleMark> = Vec::new();
    let mut orphan_field_ends: Vec<OrphanFieldEnd> = Vec::new();
    let mut nb_space_control = false;
    let mut nb_space_control_indices = Vec::new();
    let mut pos = 0;
    // 확장 컨트롤(extended) 카운터 → controls[] 인덱스와 1:1 대응
    let mut ctrl_idx: usize = 0;
    // text 문자열 내 문자 수 (바이트가 아닌 char 카운트)
    let mut char_count: usize = 0;
    // 현재 열린 필드 범위 스택 (중첩 필드 지원)
    let mut field_stack: Vec<(usize, usize, u32)> = Vec::new(); // (start_char_idx, control_idx, 종류)

    while pos + 1 < data.len() {
        let code_unit_pos = (pos / 2) as u32; // UTF-16 코드 유닛 인덱스
        let ch = u16::from_le_bytes([data[pos], data[pos + 1]]);

        // 평문 런 빠른 경로 (bulk build) — #4860 실측: 디코드 비용은 스캔이 아니라
        // String/offsets 메모리 쓰기가 지배한다. 평문 code unit(`ch >= 0x20 && 비서로게이트`)
        // 은 아래 루프 마지막 else 분기가 pos+=2 로 방출하는 단일 BMP 문자 집합과 정확히
        // 같다. 이 집합을 런으로 묶어 offsets 는 연속 범위로, text 는 chunk 디코드로 각각
        // 한 번에 extend 해 문자별 분기 캐스케이드와 개별 push 오버헤드를 없앤다. 런 안의
        // 모든 code unit 은 BMP 비서로게이트 스칼라라 `char::from_u32` 가 항상 Some 이다
        // (unwrap_or 폴백은 도달 불가 — byte-identity 를 깨지 않는다).
        if ch >= 0x20 && !(0xD800..=0xDFFF).contains(&ch) {
            let run_start = pos;
            let start_cu = code_unit_pos;
            loop {
                pos += 2;
                if pos + 1 >= data.len() {
                    break;
                }
                let next = u16::from_le_bytes([data[pos], data[pos + 1]]);
                if next < 0x20 || (0xD800..=0xDFFF).contains(&next) {
                    break;
                }
            }
            let end_cu = (pos / 2) as u32;
            literal_figure_spaces.extend(
                data[run_start..pos]
                    .chunks_exact(2)
                    .enumerate()
                    .filter_map(|(i, bytes)| (bytes == [0x07, 0x20]).then_some(char_count + i)),
            );
            char_offsets.extend(start_cu..end_cu);
            text.extend(data[run_start..pos].chunks_exact(2).map(|c| {
                char::from_u32(u16::from_le_bytes([c[0], c[1]]) as u32).unwrap_or('\u{FFFD}')
            }));
            char_count += (end_cu - start_cu) as usize;
            continue;
        }

        if ch == 0 {
            pos += 2;
        } else if ch == 0x0009 {
            // 탭: inline 컨트롤 (8 code unit = 16바이트)
            char_offsets.push(code_unit_pos);
            text.push('\t');
            char_count += 1;
            // TAB 확장 데이터 보존 (code unit 1~7: 탭 너비, 종류 등)
            let mut ext = [0u16; 7];
            for k in 0..7 {
                let bp = pos + 2 + k * 2;
                if bp + 1 < data.len() {
                    ext[k] = u16::from_le_bytes([data[bp], data[bp + 1]]);
                }
            }
            // 직렬화기의 "데이터 없음" 마커([0,...,0,0x0009] — body_text.rs 탭 방출부)는
            // 저장 폭으로 쓰지 않는다. 한컴 실측 탭 확장은 ext[2] 고바이트=종류 enum+1 이라
            // 전부 0 일 수 없고, 이 마커를 실제 폭으로 읽으면 레이아웃이 ext[0]=0 을
            // 탭 결과 위치로 해석해 탭이 무폭이 된다 (#1892 — tab_extended 없던 HWP3
            // 문단이 라운드트립 후 탭 스톱을 잃는 렌더 분기).
            // [#7170] 이 마커를 **버리면** 뒤 탭의 확장이 순번으로 밀려 남의 폭·채움을
            // 쓴다(`tab_extended` 는 '\t' 순번으로 소비된다). 자리는 그대로 채우고,
            // 소비자가 `tab_ext_is_placeholder` 로 걸러 `find_next_tab_stop` 재계산을
            // 택한다.
            tab_extended.push(ext);
            pos += 16;
        } else if ch == 0x000A {
            // 줄 끝: char 컨트롤 (1 code unit = 2바이트)
            char_offsets.push(code_unit_pos);
            text.push('\n');
            char_count += 1;
            pos += 2;
        } else if ch == 0x000D {
            // 문단 끝
            break;
        } else if is_extended_ctrl_char(ch) {
            // 확장/인라인 컨트롤 문자: 8 code unit = 16바이트
            if ch == 0x0003 {
                // FIELD_BEGIN: 확장 컨트롤 → controls[]에 대응
                field_stack.push((char_count, ctrl_idx, field_marker_kind(data, pos)));
                ctrl_idx += 1;
            } else if ch == 0x0004 {
                // FIELD_END: 인라인 컨트롤 → controls[]에 대응하지 않음
                let kind = field_marker_kind(data, pos);
                let open = open_field_for_end(&field_stack, |&(_, _, begin)| begin == kind);
                if let Some((start_idx, field_ctrl_idx, _)) = open.map(|i| field_stack.remove(i)) {
                    // HWP5 는 인라인 개체도 char_count 를 전진시키므로(8유닛 슬롯)
                    // 텍스트 축 0길이가 곧 "안쪽이 비었다"를 뜻한다 — 별도 보정 불필요.
                    field_ranges.push(FieldRange {
                        start_char_idx: start_idx,
                        end_char_idx: char_count,
                        control_idx: field_ctrl_idx,
                        end_field_id: 0,
                        inner_slot_count: ctrl_idx.saturating_sub(field_ctrl_idx + 1),
                    });
                } else {
                    // 짝 FIELD_BEGIN 이 **앞 문단**에 있는 다단락 필드의 종료 마커.
                    //
                    // 종전에는 스택이 비면 아무것도 남기지 않고 흘려보냈다. 그러면 이
                    // 8유닛 슬롯이 IR 에서 사라져 문단 축이 그만큼 짧아지고, 원본
                    // lineseg 의 `textpos` 가 범위 밖을 가리켜 그 문단의 조판이 통째로
                    // 버려진다(01752 문단 13 실측: 한컴 lineseg 11 / rhwp 6, 쪽수 1→2).
                    //
                    // HWPX 파서는 이미 같은 것을 `orphan_field_ends` 로 보존한다
                    // (Task #1556). HWP5 쪽만 비어 있었다.
                    orphan_field_ends.push(OrphanFieldEnd {
                        char_idx: char_count,
                        // HWP5 PARA_TEXT 의 종료 마커는 짝 id 를 싣지 않는다
                        // (`04 00 6b 6c 63 09 01 00 …`). `link_orphan_field_ends` 가
                        // 섹션을 훑어 채운다.
                        begin_id_ref: 0,
                        field_id: 0,
                        begin_ctrl_id: 0,
                        memo_index: 0,
                    });
                }
            } else if is_extended_only_ctrl_char(ch) {
                // extended 컨트롤 (CTRL_HEADER 있음) → ctrl_idx 증가
                ctrl_idx += 1;
            }
            // inline 컨트롤 (4-9, 19-20 중 0x04 제외): ctrl_idx 증가 없음
            //
            // 제목 차례 표시(0x08 + `Mtit`/`Mign`)는 CTRL_HEADER 가 없어 `controls[]` 에
            // 실을 자리가 없다. 그렇다고 그냥 흘려보내면 8유닛 슬롯이 IR 에서 사라져
            // 저장본의 문단 축이 그만큼 짧아지고, 한글은 어긋난 `textpos` 를 만나면
            // 본문을 통째로 버린다(10k 스윕 F-절단군). `title_marks` 로 위치만 보존한다.
            if ch == 0x0008 && pos + 5 < data.len() {
                let ctrl_id = u32::from_le_bytes([
                    data[pos + 2],
                    data[pos + 3],
                    data[pos + 4],
                    data[pos + 5],
                ]);
                match ctrl_id {
                    tags::CTRL_TITLE_MARK_IGNORE_ON => title_marks.push(TitleMark {
                        char_idx: char_count,
                        ignore: true,
                    }),
                    tags::CTRL_TITLE_MARK_IGNORE_OFF => title_marks.push(TitleMark {
                        char_idx: char_count,
                        ignore: false,
                    }),
                    _ => {}
                }
            }
            // 자동번호(0x12) / 새번호(0x12): 텍스트에 공백 placeholder 추가
            // → 렌더러가 이 자리표 글자의 표시 문자열로 번호를 투영한다
            if ch == 0x0012 {
                char_offsets.push(code_unit_pos);
                text.push(' ');
                char_count += 1;
            }
            pos += 16;
        } else if ch < 0x0020 {
            // 문자 컨트롤 (1 code unit = 2바이트)
            match ch {
                0x0018 => {
                    char_offsets.push(code_unit_pos);
                    // 하이픈 (HWP 5.0 표 7: 코드 24) — 줄바꿈 자리에서만 보이는
                    // **소프트 하이픈**이다. 한글은 텍스트 추출에 싣지 않는다.
                    // 종전처럼 '-'(U+002D)로 내리면 실제 하이픈과 구별할 수 없어
                    // HWPX 저장본이 `pertinent` 를 `per-tinent` 로 만든다
                    // (10k 스윕 G-순수증식). #4675 가 U+2007 을 `<hp:fwSpace/>` 로
                    // 옮긴 것과 같은 계열 — 고유 코드포인트로 받아 요소로 되돌린다.
                    text.push('\u{00AD}');
                    char_count += 1;
                }
                0x0019 => {
                    char_offsets.push(code_unit_pos);
                    text.push(' '); // 예약 (코드 25-29) — 호환성 위해 공백 유지
                    char_count += 1;
                }
                0x001E => {
                    char_offsets.push(code_unit_pos);
                    nb_space_control_indices.push(char_count);
                    text.push('\u{00A0}'); // 묶음 빈칸 (HWP 5.0 표 7: 코드 30, NO-BREAK SPACE)
                    char_count += 1;
                    // [#5174] 표기 출처를 남긴다 — 같은 U+00A0 이라도 리터럴 `a0 00` 이었던
                    // 문단은 저장에서 리터럴로 되돌려야 한글이 그 글자를 버리지 않는다.
                    nb_space_control = true;
                }
                0x001F => {
                    char_offsets.push(code_unit_pos);
                    text.push('\u{2007}'); // 고정폭 빈칸 (HWP 5.0 표 7: 코드 31, FIGURE SPACE)
                    char_count += 1;
                }
                _ => {}
            }
            pos += 2;
        } else {
            // 일반 문자 (서로게이트 페어 처리)
            if (0xD800..=0xDBFF).contains(&ch) && pos + 3 < data.len() {
                let low = u16::from_le_bytes([data[pos + 2], data[pos + 3]]);
                if (0xDC00..=0xDFFF).contains(&low) {
                    let code_point = 0x10000 + ((ch as u32 - 0xD800) << 10) + (low as u32 - 0xDC00);
                    if let Some(c) = char::from_u32(code_point) {
                        char_offsets.push(code_unit_pos);
                        text.push(c);
                        char_count += 1;
                    }
                    pos += 4;
                    continue;
                }
            }
            // [#6873] **짝 없는 서로게이트를 버리지 말고 한글과 같은 글자로 받는다.**
            //
            // 바로 위 갈래가 처리하지 못한 서로게이트 — 상위 뒤에 하위가 없거나 하위가
            // 혼자 오는 경우 — 는 유효한 UTF-16 이 아니라 `char::from_u32` 가 `None` 을
            // 주고, 그 글자가 모델에서 통째로 사라졌다. h2h 는 원본 코드 단위를 그대로
            // 흘려보내 살아남지만 h2x 는 잃는다(19211507 `충 주 시 장 DB80`,
            // 18096141 `DFDA` — 각 1글자).
            //
            // 한글도 XML 에 반쪽 서로게이트를 담을 수 없어 **`□`(U+25A1) 로 바꿔 쓴다** —
            // engine 2020 정본 HWPX 로 실측한 값이다. 같은 글자로 받아 길이와 모양을
            // 함께 맞춘다.
            //
            // ```text
            //   19211507  <hp:t>충    주    시    장 </hp:t><hp:t>□</hp:t>
            //   18096141  <hp:t> □   신 청 인</hp:t>
            // ```
            //
            // 상위/하위 어느 쪽이 남았는지는 구분하지 않는다 — 정본이 둘을 같은 글자로
            // 적는다.
            //
            // 글자는 같아도 전진은 다르다. 한/글 2020·2024 Print 는 하위 반쪽을 `□` 로
            // 그리고 전진하지 않으며, 상위 반쪽은 전각만큼 전진한다(#10343). 원래 코드
            // 단위를 글자 위치와 함께 남긴다.
            let scalar = char::from_u32(ch as u32).unwrap_or_else(|| {
                unpaired_surrogates.push((char_count, ch));
                UNPAIRED_SURROGATE_CHAR
            });
            char_offsets.push(code_unit_pos);
            text.push(scalar);
            char_count += 1;
            pos += 2;
        }
    }

    ParaTextParts {
        text,
        literal_figure_spaces,
        unpaired_surrogates,
        char_offsets,
        field_ranges,
        tab_extended,
        title_marks,
        orphan_field_ends,
        nb_space_control,
        nb_space_control_indices,
    }
}

/// extended 컨트롤 문자 여부 (CTRL_HEADER 레코드가 있는 컨트롤)
///
/// HWP 5.0 제어 문자 분류 (표 6):
///   extended: 1-3, 11-12, 14-18, 21-23
///   inline: 4-9, 19-20
fn is_extended_only_ctrl_char(ch: u16) -> bool {
    matches!(ch, 1..=3 | 11..=12 | 14..=18 | 21..=23)
}

/// 필드 시작·끝 표식이 싣는 필드 종류(ctrl id의 낮은 3바이트).
///
/// 끝 표식의 넷째 바이트는 시작 표식과 다를 수 있어(한컴 메모 끝 `65 6d 25 00`)
/// 낮은 3바이트로 견준다.
fn field_marker_kind(data: &[u8], pos: usize) -> u32 {
    match data.get(pos + 2..pos + 5) {
        Some(&[a, b, c]) => u32::from_le_bytes([a, b, c, 0]),
        _ => 0,
    }
}

/// 필드 끝이 닫는 열린 필드의 스택 자리.
///
/// 맨 위 필드가 끝과 맞지 않고 그 아래에 맞는 필드가 있을 때만 그 필드를 닫는다.
/// 엇갈린 두 필드(하이퍼링크 1..3, 메모 2..4)의 끝을 서로 바꿔 갖지 않게 한다.
/// 맞는 필드가 없으면 지금처럼 맨 위 필드를 닫는다.
pub(crate) fn open_field_for_end<T>(stack: &[T], closes: impl Fn(&T) -> bool) -> Option<usize> {
    let top = stack.len().checked_sub(1)?;
    if closes(&stack[top]) {
        return Some(top);
    }
    Some(stack.iter().rposition(closes).unwrap_or(top))
}

/// 16바이트 컨트롤 문자 여부 (8 code unit 차지)
///
/// HWP 5.0 제어 문자 분류 (표 6):
///   char (1 code unit = 2바이트): 0, 10, 13, 24-31
///   inline (8 code unit = 16바이트): 4-9, 19-20
///   extended (8 code unit = 16바이트): 1-3, 11-12, 14-18, 21-23
///
/// 탭(9), 줄 끝(10), 문단 끝(13)은 호출 전에 별도 처리된다.
fn is_extended_ctrl_char(ch: u16) -> bool {
    matches!(ch, 1..=8 | 11..=12 | 14..=23)
}

/// PARA_CHAR_SHAPE 바이너리 데이터 파싱
///
/// 각 항목: [u32 start_pos] + [u32 char_shape_id] (8바이트)
fn parse_para_char_shape(data: &[u8]) -> Vec<CharShapeRef> {
    let mut refs = Vec::new();
    let mut r = ByteReader::new(data);

    while r.remaining() >= 8 {
        let start_pos = r.read_u32().unwrap_or(0);
        let char_shape_id = r.read_u32().unwrap_or(0);
        refs.push(CharShapeRef {
            start_pos,
            char_shape_id,
        });
    }

    refs
}

/// PARA_LINE_SEG 바이너리 데이터 파싱
///
/// 각 항목: 36바이트 (u32 + i32×7 + u32)
fn parse_para_line_seg(data: &[u8]) -> Vec<LineSeg> {
    let mut segs = Vec::new();
    let mut r = ByteReader::new(data);

    while r.remaining() >= 36 {
        segs.push(LineSeg {
            text_start: r.read_u32().unwrap_or(0),
            vertical_pos: r.read_i32().unwrap_or(0),
            line_height: r.read_i32().unwrap_or(0),
            text_height: r.read_i32().unwrap_or(0),
            baseline_distance: r.read_i32().unwrap_or(0),
            line_spacing: r.read_i32().unwrap_or(0),
            column_start: r.read_i32().unwrap_or(0),
            segment_width: r.read_i32().unwrap_or(0),
            tag: r.read_u32().unwrap_or(0),
        });
    }

    // [#2070] 전부 0 높이(lh=0, th=0)인 PARA_LINE_SEG 는 부재로 정규화한다.
    // 생성계 문서(80168 등 규제영향분석서)는 lineseg 를 0 으로 채워 저장하는데,
    // 0 높이 lineseg 는 배치 권위가 없고(한글은 열 때 재계산) 실저장 취급 시
    // NO_LS 성장 경로가 죽어 셀/문단 높이가 선언값으로 붕괴한다
    // (hwpx section.rs parse_paragraph 와 동일 규칙).
    if !segs.is_empty()
        && segs
            .iter()
            .all(|s| s.line_height == 0 && s.text_height == 0)
    {
        return Vec::new();
    }

    segs
}

/// PARA_RANGE_TAG 바이너리 데이터 파싱
///
/// 각 항목: 12바이트 (u32 × 3)
fn parse_para_range_tag(data: &[u8]) -> Vec<RangeTag> {
    let mut result = Vec::new();
    let mut r = ByteReader::new(data);

    while r.remaining() >= 12 {
        result.push(RangeTag {
            start: r.read_u32().unwrap_or(0),
            end: r.read_u32().unwrap_or(0),
            tag: r.read_u32().unwrap_or(0),
        });
    }

    result
}

/// 레코드 목록에서 문단 리스트 추출 (재귀 파싱용)
///
/// TABLE 셀, 머리말/꼬리말, 각주/미주 등에서 문단 목록을 파싱할 때 사용.
pub fn parse_paragraph_list(records: &[Record]) -> Vec<Paragraph> {
    let mut paragraphs = Vec::new();
    let mut idx = 0;

    while idx < records.len() {
        if records[idx].tag_id == tags::HWPTAG_PARA_HEADER {
            let base_level = records[idx].level;
            let start = idx;
            idx += 1;
            while idx < records.len() && records[idx].level > base_level {
                idx += 1;
            }
            if let Ok(para) = parse_paragraph(&records[start..idx]) {
                paragraphs.push(para);
            }
        } else {
            idx += 1;
        }
    }

    // 셀·각주 같은 중첩 문단 목록도 자기 안에서 필드가 여러 문단에 걸칠 수 있다.
    // 최상위에서만 연결하면 그 안의 종료 마커가 짝을 못 찾아 저장에서 빠진다.
    link_orphan_field_ends(&mut paragraphs);

    paragraphs
}

/// CTRL_HEADER 레코드 그룹 파싱
///
/// records[0] = CTRL_HEADER, records[1..] = 자식 레코드
/// ctrl_id(처음 4바이트)로 컨트롤 종류를 식별한다.
fn parse_ctrl_header(records: &[Record]) -> Control {
    if records.is_empty() || records[0].tag_id != tags::HWPTAG_CTRL_HEADER {
        return Control::Unknown(UnknownControl { ctrl_id: 0 });
    }

    let data = &records[0].data;
    if data.len() < 4 {
        return Control::Unknown(UnknownControl { ctrl_id: 0 });
    }

    let ctrl_id = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
    let ctrl_data = &data[4..];
    let child_records = &records[1..];

    match ctrl_id {
        tags::CTRL_SECTION_DEF => {
            let section_def = parse_section_def(ctrl_data, child_records, records[0].level);
            Control::SectionDef(Box::new(section_def))
        }
        tags::CTRL_COLUMN_DEF => {
            let column_def = parse_column_def_ctrl(ctrl_data);
            Control::ColumnDef(column_def)
        }
        _ => {
            // 표, 도형, 그림, 머리말/꼬리말 등은 control.rs에서 처리
            super::control::parse_control(ctrl_id, ctrl_data, child_records)
        }
    }
}

/// SectionDef가 문단 control 슬롯으로 소유할 CTRL_DATA의 자식 배열 인덱스.
///
/// 기존 control 파싱 계약처럼 첫 중첩 CTRL_HEADER까지만 검색한다. 그 뒤의
/// 직접 자식 CTRL_DATA는 바탕쪽 등 raw 자식 레코드의 일부일 수 있으므로
/// 원래 위치를 유지해야 한다.
fn section_def_ctrl_data_index(child_records: &[Record], ctrl_level: u16) -> Option<usize> {
    let direct_child_level = ctrl_level.saturating_add(1);
    child_records
        .iter()
        .enumerate()
        .take_while(|(_, record)| record.tag_id != tags::HWPTAG_CTRL_HEADER)
        .find(|(_, record)| {
            record.tag_id == tags::HWPTAG_CTRL_DATA && record.level == direct_child_level
        })
        .map(|(index, _)| index)
}

/// 구역 정의 파싱 ('secd' 컨트롤)
///
/// ctrl_data: CTRL_HEADER의 ctrl_id 이후 데이터
/// child_records: 자식 레코드 (CTRL_DATA, PAGE_DEF, FOOTNOTE_SHAPE, PAGE_BORDER_FILL, raw 중첩)
/// ctrl_level: SectionDef CTRL_HEADER의 record level
/// 구역 정의 추가 바이트(`SectionDef::raw_ctrl_extra`) 안 메모 모양 번호의 자리.
pub(crate) const MEMO_SHAPE_ID_AT: usize = 6;

fn parse_section_def(ctrl_data: &[u8], child_records: &[Record], ctrl_level: u16) -> SectionDef {
    let mut sd = SectionDef::default();
    let mut r = ByteReader::new(ctrl_data);

    sd.flags = r.read_u32().unwrap_or(0);
    sd.column_spacing = r.read_i16().unwrap_or(0);
    sd.line_grid = r.read_i16().unwrap_or(0);
    sd.char_grid = r.read_i16().unwrap_or(0);
    sd.default_tab_spacing = r.read_u32().unwrap_or(0);
    sd.outline_numbering_id = r.read_u16().unwrap_or(0);
    sd.page_num = r.read_u16().unwrap_or(0);
    sd.picture_num = r.read_u16().unwrap_or(0);
    sd.table_num = r.read_u16().unwrap_or(0);
    sd.equation_num = r.read_u16().unwrap_or(0);

    // 파싱된 필드 이후 추가 바이트 보존 (라운드트립용)
    let consumed = 4 + 2 + 2 + 2 + 4 + 2 + 2 + 2 + 2 + 2; // = 24 bytes
    if ctrl_data.len() > consumed {
        sd.raw_ctrl_extra = ctrl_data[consumed..].to_vec();
    }
    // 원본 추가 바이트의 7·8번째(u16)는 메모 모양 번호다(1부터, 0은 기본). 한컴 12.30에서 메모 모양을
    // 새 구역으로 적용한 HWP와 같은 문서의 HWPX `secPr@memoShapeIDRef`로 확인했다.
    if let Some(id) = sd
        .raw_ctrl_extra
        .get(MEMO_SHAPE_ID_AT..MEMO_SHAPE_ID_AT + 2)
    {
        sd.memo_shape_id = u16::from_le_bytes([id[0], id[1]]);
    }

    // 숨기기 플래그 (flags에서 추출)
    // HWP 5.0 spec table 119: bit 0..5 are first-page hide flags.
    sd.hide_header = sd.flags & 0x0001 != 0;
    sd.hide_footer = sd.flags & 0x0002 != 0;
    sd.hide_master_page = sd.flags & 0x0004 != 0; // bit 2 (HWP5 스펙, 첫쪽 바탕쪽 감춤)
    sd.hide_border = sd.flags & 0x0008 != 0;
    sd.hide_fill = sd.flags & 0x0010 != 0;
    // [#5717] bit 8/9: 구역 첫 쪽에만 테두리/배경 표시 (HWPX visibility SHOW_FIRST 대응)
    sd.first_page_border = sd.flags & 0x0100 != 0;
    sd.first_page_fill = sd.flags & 0x0200 != 0;
    sd.hide_empty_line = sd.flags & 0x00080000 != 0; // bit 19: 빈 줄 감추기
                                                     // bit 20-21: 쪽 번호 종류 (0=이어서, 1=짝수, 2=홀수)
    sd.page_num_type = crate::model::document::hwp_page_num_type(((sd.flags >> 20) & 0x03) as u8);

    // 자식 레코드에서 PAGE_DEF, FOOTNOTE_SHAPE, PAGE_BORDER_FILL 파싱
    let mut footnote_count = 0u32;
    let mut border_fill_count = 0u32;
    let owned_ctrl_data_index = section_def_ctrl_data_index(child_records, ctrl_level);
    for (index, record) in child_records.iter().enumerate() {
        if Some(index) == owned_ctrl_data_index {
            // 첫 중첩 CTRL_HEADER 전의 직접 자식 CTRL_DATA는
            // Paragraph.ctrl_data_records가 canonical owner다.
            continue;
        }

        match record.tag_id {
            tags::HWPTAG_PAGE_DEF => {
                sd.page_def = parse_page_def(&record.data);
            }
            tags::HWPTAG_FOOTNOTE_SHAPE => {
                let fs = parse_footnote_shape_record(&record.data);
                if footnote_count == 0 {
                    sd.footnote_shape = fs;
                } else {
                    sd.endnote_shape = fs;
                }
                footnote_count += 1;
            }
            tags::HWPTAG_PAGE_BORDER_FILL => {
                let pbf = parse_page_border_fill(&record.data);
                if border_fill_count == 0 {
                    sd.page_border_fill = pbf;
                } else {
                    sd.extra_page_border_fills.push(pbf);
                }
                border_fill_count += 1;
            }
            _ => {
                // 인식하지 못한 자식 레코드 보존 (바탕쪽 LIST_HEADER, 문단 등)
                sd.extra_child_records
                    .push(crate::model::document::RawRecord {
                        tag_id: record.tag_id,
                        level: record.level,
                        data: record.data.clone(),
                    });
            }
        }
    }

    // extra_child_records에서 바탕쪽 (LIST_HEADER) 파싱
    sd.master_pages = parse_master_pages_from_raw(&sd.extra_child_records, sd.flags);

    sd
}

/// extra_child_records에서 바탕쪽 LIST_HEADER를 파싱한다.
///
/// LIST_HEADER(tag 66)가 나타나면 바탕쪽으로 파싱.
/// 기본 순서: 1번째=양쪽(Both), 2번째=홀수(Odd), 3번째=짝수(Even).
/// 단, 한컴 2020이 HWPX의 희소 Odd 바탕쪽을 HWP5로 저장할 때는 LIST_HEADER 하나와
/// SECTION_DEF 상위 플래그 `0x80000000`을 쓴다. 이 조합은 앞 구역의 짝수 쪽을
/// 상속하고 현재 구역의 홀수 쪽만 바꾸므로 첫 목록을 Both로 해석하면 안 된다.
fn parse_master_pages_from_raw(raw_records: &[RawRecord], section_flags: u32) -> Vec<MasterPage> {
    let mut master_pages = Vec::new();

    // RawRecord를 Record로 변환
    let records: Vec<Record> = raw_records
        .iter()
        .map(|r| Record {
            tag_id: r.tag_id,
            level: r.level,
            size: r.data.len() as u32,
            data: r.data.clone(),
        })
        .collect();

    // 바탕쪽 LIST_HEADER 위치 수집 (level 2만 — 하위 레벨은 도형 내부 텍스트박스)
    let top_level = records
        .iter()
        .filter(|r| r.tag_id == tags::HWPTAG_LIST_HEADER)
        .map(|r| r.level)
        .min()
        .unwrap_or(0);
    let list_header_positions: Vec<usize> = records
        .iter()
        .enumerate()
        .filter(|(_, r)| r.tag_id == tags::HWPTAG_LIST_HEADER && r.level == top_level)
        .map(|(i, _)| i)
        .collect();

    if list_header_positions.is_empty() {
        return master_pages;
    }

    let apply_order = [
        HeaderFooterApply::Both,
        HeaderFooterApply::Odd,
        HeaderFooterApply::Even,
    ];

    for (mp_idx, &start) in list_header_positions.iter().enumerate() {
        let apply_to = master_page_apply_to(section_flags, list_header_positions.len(), mp_idx)
            .or_else(|| apply_order.get(mp_idx).copied())
            .unwrap_or(HeaderFooterApply::Both);

        // LIST_HEADER 데이터 파싱
        let list_data = &records[start].data;
        let raw_list_header = list_data.to_vec();
        let mut r = ByteReader::new(list_data);

        // 표준 LIST_HEADER 프리픽스: para_count(2) + attr(4) + width_ref(2) = 8바이트
        let _para_count = r.read_u16().unwrap_or(0);
        let _list_attr = r.read_u32().unwrap_or(0);
        let _width_ref = r.read_u16().unwrap_or(0);

        // 바탕쪽 정보 (표 139, 10바이트)
        let text_width = r.read_u32().unwrap_or(0);
        let text_height = r.read_u32().unwrap_or(0);
        let text_ref = r.read_u8().unwrap_or(0);
        let num_ref = r.read_u8().unwrap_or(0);

        // 영역 0×0 LIST_HEADER는 MEMO/주석 컨트롤의 텍스트 박스가 오분류된 것.
        // 실제 바탕쪽은 반드시 text_width > 0 || text_height > 0.
        if text_width == 0 && text_height == 0 {
            continue;
        }

        // 확장 플래그 (byte 18-19, 표 139 이후). 한컴 12.30 저장본에서 기본 바탕쪽은 0, 구역 마지막 쪽은 3,
        // 구역 안 n째 쪽은 n + 3이다.
        let ext_flags = r.read_u16().unwrap_or(0);
        // 바탕쪽 속성 (byte 22-25). 한컴 12.30 저장본에서 bit 0은 기존 바탕쪽과 겹치게 하기,
        // bit 1은 인쇄할 때 바탕쪽 맨 위로 보내기다.
        let _ = r.read_u16();
        let master_attr = r.read_u32().unwrap_or(0);

        // Task #347: ext_flags 비트로 확장 여부 판별 (bit 1) — 휴리스틱(같은 apply_to 중복)
        // 단독으로는 ext_flags=0x03 같은 케이스(첫 등록 + 확장 표시)를 놓침.
        // 비트 + 휴리스틱 OR 조합으로 보강.
        let overlap = master_attr & 0x01 != 0;
        let is_extension = (ext_flags & 0x02 != 0)
            || master_pages
                .iter()
                .any(|m: &MasterPage| m.apply_to == apply_to);

        // 이 LIST_HEADER에 속하는 문단 레코드 범위 결정
        let end = if mp_idx + 1 < list_header_positions.len() {
            list_header_positions[mp_idx + 1]
        } else {
            records.len()
        };

        // LIST_HEADER 다음 레코드부터 문단 파싱
        let para_records = &records[start + 1..end];
        let paragraphs = parse_paragraph_list(para_records);

        // [#6334] 확장 바탕쪽(마지막 쪽·임의 쪽)은 기본 홀/짝 바탕쪽을 **대체**한다.
        //
        // HWPX 는 `pageDuplicate` 로 "겹치게 하기" 의도를 명시하지만 HWP5 에는 그 속성이
        // 없고 overlap 비트만 있다. 그런데 그 비트는 의도를 구분하지 못한다 — 한컴의
        // HWPX -> HWP5 저장본은 `pageDuplicate="0"`(겹치지 않음)인 바탕쪽도 overlap 비트를
        // 함께 세운다(`parser/hwpx/section.rs` 의 같은 지점 주석). 그래서 종전처럼
        // `replace_base: false` 로 두면 확장 바탕쪽이 `rendering.rs` 의 `replace_exts`
        // 필터(`!overlap || replace_base`)에 **절대 들어가지 못하고** 항상 덧그려진다.
        //
        // 한컴 정답지가 대체임을 보인다 — `pdf/exam_science-2022.pdf` 4쪽의 바탕쪽 글자는
        // `32 32`·`* 확인 사항` 뿐이고 기본 짝수 바탕쪽의 `31` 이 없다. 종전 rhwp 는 두 겹을
        // 그려 `['31','32']` 와 `['32','32', …]` 가 18.0 x 15.3px 겹쳤다.
        //
        // 그 overlap 비트로 본 것은 종류 값(구역 마지막 쪽 3)의 bit 0이었다. 겹치게 하기는 byte 22의
        // bit 0에 있다(한컴 12.30 저장본: 겹치게 하기를 고른 마지막 쪽 바탕쪽만 1).
        master_pages.push(MasterPage {
            apply_to,
            is_extension,
            overlap,
            replace_base: is_extension && !overlap,
            ext_flags,
            page_front: master_attr & 0x02 != 0,
            text_direction: 0, // HWP5 바이너리 바탕쪽엔 textDirection 개념 없음
            paragraphs,
            text_width,
            text_height,
            text_ref,
            num_ref,
            hwpx_page_number: None,
            optional_page_number: None,
            raw_list_header,
        });
    }

    master_pages
}

fn master_page_apply_to(
    section_flags: u32,
    list_header_count: usize,
    master_page_index: usize,
) -> Option<HeaderFooterApply> {
    // 한컴은 구역 정의 속성 bit 29·30·31에 양 쪽·짝수 쪽·홀수 쪽 바탕쪽이 있는지 적고, 기본 바탕쪽
    // 목록을 그 차례로 저장한다(한컴 12.30 저장본: 양 쪽 0x20000000, 양 쪽+홀수 쪽 0xa0000000,
    // 짝수 쪽+홀수 쪽 0xc0000000, 셋 0xe0000000, 짝수 쪽 0x40000000). 한컴 2020이 HWPX의 희소 홀수 쪽
    // 바탕쪽을 HWP5로 저장한 0x80000000 목록 하나도 같은 규칙이다. 비트 수와 목록 수가 다르면 차례로 정한다.
    let kinds: Vec<HeaderFooterApply> = [
        (29, HeaderFooterApply::Both),
        (30, HeaderFooterApply::Even),
        (31, HeaderFooterApply::Odd),
    ]
    .into_iter()
    .filter(|(bit, _)| section_flags & (1 << bit) != 0)
    .map(|(_, kind)| kind)
    .collect();
    (kinds.len() == list_header_count)
        .then(|| kinds.get(master_page_index).copied())
        .flatten()
}

/// 단 정의 파싱 ('cold' 컨트롤)
///
/// ctrl_data: CTRL_HEADER의 ctrl_id 이후 데이터
fn parse_column_def_ctrl(ctrl_data: &[u8]) -> ColumnDef {
    let mut cd = ColumnDef::default();
    let mut r = ByteReader::new(ctrl_data);

    // 표 140: UINT16 속성 (표 141 참조)
    let attr = r.read_u16().unwrap_or(0);
    cd.raw_attr = attr;
    // bit 0-1: 단 종류
    cd.column_type = match attr & 0x03 {
        1 => ColumnType::Distribute,
        2 => ColumnType::Parallel,
        _ => ColumnType::Normal,
    };
    // bit 2-9: 단 개수 (1-255)
    cd.column_count = ((attr >> 2) & 0xFF) as u16;
    // bit 10-11: 단 방향
    cd.direction = match (attr >> 10) & 0x03 {
        1 => ColumnDirection::RightToLeft,
        2 => ColumnDirection::Mirror,
        _ => ColumnDirection::LeftToRight,
    };
    // bit 12: 단 너비 동일 여부
    cd.same_width = attr & (1 << 12) != 0;

    // hwplib 기준: same_width 여부에 따라 바이트 순서가 다름
    // [#8406] 1단이어도 bit 12 가 꺼져 있으면 너비·간격 쌍 배치다. 한/글 2010 저장본의 1단
    // 단 정의(samples/issue5057/21484591-gimcheon-sewage-ordinance.hwp 3구역, 14바이트,
    // w=32768 g=0)가 그렇고, 한/글은 bit 12 를 끈 1단 레코드를 쌍으로 읽는다(쌍 없이 저장하면
    // 단 너비 0 으로 글자마다 줄을 바꾼다).
    // 이전 rhwp는 1단에서 bit 12가 꺼져 있어도 간격과 구분선을 12바이트 배치로 저장했다.
    let legacy_single_column = cd.column_count == 1 && ctrl_data.len() == 12;
    if !cd.same_width && cd.column_count > 0 && !legacy_single_column {
        // same_width=false: [attr2(2)] [col0_width(2) col0_gap(2)] [col1_width(2) col1_gap(2)] ...
        // 너비/간격 값은 비례값 (합계=32768), 절대 HWPUNIT이 아님
        let _attr2 = r.read_u16().unwrap_or(0);
        for _ in 0..cd.column_count {
            let w = r.read_i16().unwrap_or(0);
            let g = r.read_i16().unwrap_or(0);
            cd.widths.push(w);
            cd.gaps.push(g);
        }
        cd.proportional_widths = true;
    } else {
        // same_width=true: [gap(2)] [attr2(2)]
        cd.spacing = r.read_i16().unwrap_or(0);
        let _attr2 = r.read_u16().unwrap_or(0);
    }

    // 표 140: 단 구분선
    cd.separator_type = r.read_u8().unwrap_or(0);
    cd.separator_width = r.read_u8().unwrap_or(0);
    cd.separator_color = r.read_color_ref().unwrap_or(0);

    cd
}

/// 용지 설정 파싱 (HWPTAG_PAGE_DEF)
///
/// 레이아웃: u32 × 9 (크기+여백) + u32 attr
fn parse_page_def(data: &[u8]) -> PageDef {
    let mut pd = PageDef::default();
    let mut r = ByteReader::new(data);

    pd.width = r.read_u32().unwrap_or(59528);
    pd.height = r.read_u32().unwrap_or(84188);
    pd.margin_left = r.read_u32().unwrap_or(8504);
    pd.margin_right = r.read_u32().unwrap_or(8504);
    pd.margin_top = r.read_u32().unwrap_or(5669);
    pd.margin_bottom = r.read_u32().unwrap_or(4252);
    pd.margin_header = r.read_u32().unwrap_or(4252);
    pd.margin_footer = r.read_u32().unwrap_or(4252);
    pd.margin_gutter = r.read_u32().unwrap_or(0);
    pd.attr = r.read_u32().unwrap_or(0);

    pd.landscape = pd.attr & 0x01 != 0;
    pd.binding = match (pd.attr >> 1) & 0x03 {
        1 => BindingMethod::DuplexSided,
        2 => BindingMethod::TopFlip,
        _ => BindingMethod::SingleSided,
    };

    pd
}

/// 각주/미주 모양 파싱 (HWPTAG_FOOTNOTE_SHAPE)
///
/// 스펙 문서는 26바이트로 기술하지만, 실제 레코드는 28바이트.
/// note_spacing과 separator_line_type 사이에 미문서화된 2바이트 필드가 있음.
fn parse_footnote_shape_record(data: &[u8]) -> FootnoteShape {
    let mut fs = FootnoteShape::default();
    let mut r = ByteReader::new(data);

    fs.attr = r.read_u32().unwrap_or(0);

    // 표 134: bit 8~9는 위치, bit 10~11은 번호 매기기이다.
    fs.apply_attr_fields_from_raw();

    fs.user_char = char::from_u32(r.read_u16().unwrap_or(0) as u32).unwrap_or('\0');
    fs.prefix_char = char::from_u32(r.read_u16().unwrap_or(0) as u32).unwrap_or('\0');
    fs.suffix_char = char::from_u32(r.read_u16().unwrap_or(0) as u32).unwrap_or('\0');
    fs.start_number = r.read_u16().unwrap_or(1);
    // [#7862] 구분선 길이는 4바이트다. 한/글 기본 미주 모양 `12280 | 224` 는 상위 워드까지
    // 합친 14692344 이고, 한/글 자신의 HWPX 도 `noteLine length="14692344"` 로 적는다.
    // 상위 워드를 "구분선 위" 여백으로 읽으면 구분선이 짧아지고 미주가 위로 올라간다.
    fs.separator_length = r.read_i32().unwrap_or(0);
    // HWP5 에는 HWPX `aboveLine` 슬롯이 없다. "구분선 위" 는 다음 i16 이다.
    fs.separator_margin_top = 0;
    fs.separator_margin_bottom = r.read_i16().unwrap_or(0);
    fs.note_spacing = r.read_i16().unwrap_or(0);

    // 미문서화 2바이트 (스펙에는 없지만 실제 데이터에 존재)
    fs.raw_unknown = r.read_u16().unwrap_or(0);

    fs.separator_line_type = r.read_u8().unwrap_or(0);
    fs.separator_line_width = r.read_u8().unwrap_or(0);
    fs.separator_color = r.read_color_ref().unwrap_or(0);

    fs
}

/// 쪽 테두리/배경 파싱 (HWPTAG_PAGE_BORDER_FILL)
fn parse_page_border_fill(data: &[u8]) -> PageBorderFill {
    let mut pbf = PageBorderFill::default();
    let mut r = ByteReader::new(data);

    pbf.attr = r.read_u32().unwrap_or(0);
    pbf.spacing_left = r.read_i16().unwrap_or(0);
    pbf.spacing_right = r.read_i16().unwrap_or(0);
    pbf.spacing_top = r.read_i16().unwrap_or(0);
    pbf.spacing_bottom = r.read_i16().unwrap_or(0);
    pbf.border_fill_id = r.read_u16().unwrap_or(0);
    // HWP5 PAGE_BORDER_FILL attr bit0 is the stored textBorder value.
    // Hancom Office dialog shows bit0=0 as paper basis and bit0=1 as page basis.
    // Task #1129 Stage 28: on initial load, a Hancom page-basis setting must
    // render from the page/body area edge, not the paper edge.
    pbf.ui_basis = if (pbf.attr & 0x01) != 0 {
        pbf.basis = crate::model::page::PageBorderBasis::BodyBased;
        crate::model::page::PageBorderUiBasis::Page
    } else {
        pbf.basis = crate::model::page::PageBorderBasis::PaperBased;
        crate::model::page::PageBorderUiBasis::Paper
    };

    pbf
}

/// CTRL_DATA에서 필드 이름을 추출한다.
///
/// CTRL_DATA 레이아웃 (누름틀 필드):
///   바이트 0~9: 헤더 (paramset 등)
///   바이트 10~11: WORD - 필드 이름 길이 (글자 수)
///   바이트 12~: WCHAR[len] - 필드 이름 (UTF-16LE)
fn parse_ctrl_data_field_name(data: &[u8]) -> Option<String> {
    if data.len() < 12 {
        return None;
    }
    let name_len = u16::from_le_bytes([data[10], data[11]]) as usize;
    if name_len == 0 {
        return None;
    }
    let name_bytes = &data[12..];
    if name_bytes.len() < name_len * 2 {
        return None;
    }
    let wchars: Vec<u16> = name_bytes[..name_len * 2]
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    let name = String::from_utf16_lossy(&wchars);
    if name.is_empty() {
        None
    } else {
        Some(name)
    }
}

#[cfg(test)]
mod tests;
