//! BodyText 섹션 직렬화
//!
//! `parser::body_text`의 역방향으로, Section/Paragraph를 레코드 스트림으로 변환한다.
//!
//! 레코드 구조:
//! ```text
//! PARA_HEADER (level 0)
//!   PARA_TEXT (level 1)
//!   PARA_CHAR_SHAPE (level 1)
//!   PARA_LINE_SEG (level 1)
//!   PARA_RANGE_TAG (level 1)
//!   CTRL_HEADER (level 1)
//!     ... (level 2+)
//! ```

use super::byte_writer::ByteWriter;
use super::record_writer::write_records;

use crate::model::control::Control;
use crate::model::document::Section;
use crate::model::paragraph::{CharShapeRef, ColumnBreakType, LineSeg, Paragraph, RangeTag};
use crate::parser::record::Record;
use crate::parser::tags;

struct ParaHeader<'a> {
    para: &'a Paragraph,
    num_char_shapes: usize,
    is_last: bool,
    control_mask: u32,
    char_count: u32,
    num_line_segs: usize,
    num_range_tags: usize,
}
enum ParaPayload<'a> {
    Header(ParaHeader<'a>),
    CharShapes(&'a [CharShapeRef]),
    LineSegs(&'a [LineSeg]),
    RangeTags(&'a [RangeTag]),
}
impl super::byte_writer::BinaryProducer for ParaPayload<'_> {
    fn write<W: std::io::Write>(&self, writer: &mut ByteWriter<W>) -> std::io::Result<()> {
        match self {
            Self::Header(input) => write_para_header(input, writer),
            Self::CharShapes(input) => write_serialize_para_char_shape(input, writer),
            Self::LineSegs(input) => write_serialize_para_line_seg(input, writer),
            Self::RangeTags(input) => write_serialize_para_range_tag(input, writer),
        }
    }
}
fn plain_para_payload(payload: ParaPayload<'_>) -> Vec<u8> {
    match crate::storage::Storage::binary(&crate::storage::Unbounded, &payload) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}

/// Section을 레코드 바이너리 스트림으로 직렬화
pub fn serialize_section(section: &Section) -> Vec<u8> {
    serialize_section_inner(section, None)
}

/// FileHeader에 실제 기록할 버전으로 새 문단 헤더를 완성한다.
/// version은 FileHeader[32..36]의 little-endian UINT32다.
pub(crate) fn serialize_section_for_version(section: &Section, version: u32) -> Vec<u8> {
    serialize_section_inner(section, Some(version))
}

fn serialize_section_inner(section: &Section, version: Option<u32>) -> Vec<u8> {
    match try_serialize_section_inner(section, version, None, &crate::storage::Unbounded) {
        Ok(bytes) => bytes,
        Err(never) => match never {},
    }
}

pub(crate) fn try_serialize_section_for_version<S: crate::storage::Storage>(
    section: &Section,
    version: u32,
    memos: &[(u32, &[Paragraph])],
    storage: &S,
) -> Result<Vec<u8>, S::Error> {
    try_serialize_section_inner(section, Some(version), Some(memos), storage)
}

fn try_serialize_section_inner<S: crate::storage::Storage>(
    section: &Section,
    version: Option<u32>,
    document_memos: Option<&[(u32, &[Paragraph])]>,
    storage: &S,
) -> Result<Vec<u8>, S::Error> {
    // 원본 스트림이 있으면 그대로 반환 (완벽한 라운드트립).
    //
    // [#4488] 다만 공개 모델 직접 변경은 raw_stream 을 무효화하지 않으므로,
    // 파싱(+로드 픽스업) 시점에 봉인한 (모델, raw) 다이제스트 쌍과 현재 상태가
    // 둘 다 일치할 때만 통과한다 — 불일치·raw 교체는 아래 모델 writer 로
    // 재생성한다. 봉인 계약은 model::raw_provenance 참조.
    let local;
    let memo_lists = match document_memos {
        Some(lists) => lists,
        None => {
            local = crate::model::section_tail::collect(std::slice::from_ref(section), storage)?;
            &local
        }
    };
    let memo_raw_matches = match section
        .trailing_lists
        .as_ref()
        .and_then(|tail| tail.memo_seal)
    {
        // 변경 추적으로 숨겨진 메모만 있는 원본도 빈 visible 목록과 일치한다.
        Some(seal) => seal == crate::model::section_tail::memo_digest(memo_lists),
        None => memo_lists.is_empty(),
    };
    if memo_raw_matches && section.raw_provenance_permits_reuse() {
        if let Some(ref raw) = section.raw_stream {
            return storage.copy_slice(raw);
        }
    }

    let section = super::column_sizes::for_export_with_storage(section, storage)?;
    let section = section.as_ref();

    // [Task #852 Stage 2.4] Form 컨트롤의 z-order/TabOrder 카운터 reset.
    // 한 섹션 내 Form 등장순으로 0..N-1 부여 → 정답지 패턴 재현.
    super::control::reset_form_order_counter();

    let mut records = Vec::new();
    let has_memo_tail = !memo_lists.is_empty();
    let para_count = section.paragraphs.len();
    // [Issue #1915] IR 계약 폴백: 첫 문단에 Control::SectionDef 가 없는 IR(HWP3 파서
    // 산출물, 외부 생성 IR)은 secd/PAGE_DEF 계열 레코드가 통째로 누락되어 재로드 시
    // 용지·여백이 0 이 된다 (hwpdocs 10k 서베이 41건, 전부 HWP3-origin).
    // hwpx_to_hwp 어댑터의 insert_section_def_control 보강과 동일 계약을 직렬화기
    // 진입에서 적용한다 — 첫 문단만 SectionDef 컨트롤을 삽입한 사본으로 직렬화.
    // 원본 스트림 경로(raw_stream)는 위에서 이미 반환되므로 영향 없음.
    // 실질 page_def(용지 크기 보유)가 있을 때만 보강한다 — 기본값(0×0) section_def
    // 를 가진 합성/부분 IR(유닛테스트 fixture 등)에 무의미한 secd 를 주입해 레코드
    // 시퀀스를 바꾸지 않기 위함.
    let has_real_page_def =
        section.section_def.page_def.width > 0 && section.section_def.page_def.height > 0;
    // The layout model uses one column when the section has no body ColumnDef.
    // Publish that definition when rebuilding an edited section: Hancom opens
    // a secd-only HWP with default paper margins instead of the PAGE_DEF values
    // (#7491, independent one-column save/print contrast). Raw reuse above still
    // preserves an unmodified original; exporting never mutates the model.
    let needs_default_column = !section.paragraphs.iter().any(|p| {
        p.controls
            .iter()
            .any(|c| matches!(c, Control::ColumnDef(_)))
    });
    let first_para_with_secd = section
        .paragraphs
        .first()
        .map(|p| -> Result<Option<Paragraph>, S::Error> {
            let needs_secd = !p
                .controls
                .iter()
                .any(|c| matches!(c, Control::SectionDef(_)));
            let needs_definitions = has_real_page_def && (needs_secd || needs_default_column);
            if !needs_definitions && misplaced_leading_column_def(p).is_none() {
                Ok(None)
            } else {
                let mut clone = storage.clone_paragraph(p)?;
                if needs_definitions && needs_secd {
                    storage.bytes(std::mem::size_of_val(&section.section_def))?;
                    clone.insert_leading_definition(
                        0,
                        Control::SectionDef(Box::new(
                            storage.clone_section_def(&section.section_def)?,
                        )),
                        storage,
                    )?;
                }
                if needs_definitions && needs_default_column {
                    let leading_defs = clone
                        .controls
                        .iter()
                        .take_while(|c| matches!(c, Control::SectionDef(_) | Control::ColumnDef(_)))
                        .count();
                    clone.insert_leading_definition(
                        leading_defs,
                        Control::ColumnDef(crate::model::page::ColumnDef {
                            column_count: 1,
                            same_width: true,
                            ..Default::default()
                        }),
                        storage,
                    )?;
                }
                // 한컴 12.30은 구역 정의 바로 뒤에 단 정의가 없으면 첫 구역의 구역 정의(시작 쪽
                // 번호·기본 탭 간격 등)를 무시한다. 글 앞에 낀 컨트롤(쪽 번호 위치 등) 뒤의 단 정의를
                // 구역 정의 바로 뒤로 옮긴다. 글 앞 슬롯끼리라 글자 자리는 그대로다.
                if let Some((secd, cold)) = misplaced_leading_column_def(&clone) {
                    clone.align_ctrl_data_records();
                    clone.controls[secd + 1..=cold].rotate_right(1);
                    clone.ctrl_data_records[secd + 1..=cold].rotate_right(1);
                }
                Ok(Some(clone))
            }
        })
        .transpose()?
        .flatten();
    for (i, para) in section.paragraphs.iter().enumerate() {
        let is_last = i == para_count - 1;
        let para_ref = if i == 0 {
            first_para_with_secd.as_ref().unwrap_or(para)
        } else {
            para
        };
        try_serialize_paragraph_with_msb(para_ref, 0, is_last, &mut records, storage)?;
    }
    let raw_start = records.len();
    if let Some(tail) = &section.trailing_lists {
        for (_, group) in tail
            .record_groups()
            .filter(|(memo, _)| !memo || memo_raw_matches)
        {
            for raw in group {
                storage.push(
                    &mut records,
                    Record {
                        tag_id: raw.tag_id,
                        level: raw.level,
                        size: raw.data.len() as u32,
                        data: storage.copy_slice(&raw.data)?,
                    },
                )?;
            }
        }
        // 원본 끝 목록이 바탕쪽 목록을 갖지 않으면(메모 목록만 남았거나 바탕쪽 편집이 원본 바탕쪽
        // 목록을 버렸으면) 확장 바탕쪽은 모델이 저장한다.
        if !crate::model::section_tail::holds_master_lists(tail) {
            try_serialize_master_page_tail(section, &mut records, storage)?;
        }
    } else {
        try_serialize_master_page_tail(section, &mut records, storage)?;
    }
    let raw_end = if section.trailing_lists.is_some() {
        records.len()
    } else {
        raw_start
    };
    if has_memo_tail && !memo_raw_matches {
        try_serialize_memo_tail(memo_lists, &mut records, storage)?;
    }
    set_tail_master_count(&mut records, raw_start, storage)?;
    // 변경추적 병합 문단 여부(UINT16)는 5.0.3.2부터 존재한다. 재귀로 생성한
    // 머리말·꼬리말·셀 문단도 같은 출력 버전을 따른다. 보존된 24바이트 이상의
    // 헤더는 건드리지 않으며, 원본 스트림 재사용은 위에서 이미 반환했다.
    if version.is_some_and(|v| v >= 0x0500_0302) {
        let (before_end, after_raw) = records.split_at_mut(raw_end);
        for record in before_end[..raw_start].iter_mut().chain(after_raw) {
            if record.tag_id == tags::HWPTAG_PARA_HEADER && record.data.len() == 22 {
                storage.reserve(&mut record.data, 2)?;
                record.data.extend_from_slice(&0u16.to_le_bytes());
                record.size = record.data.len() as u32;
            }
        }
    }
    super::shadow_margin_metadata::finish_section(&records);
    super::record_writer::try_write_records(&records, storage)
}

/// 구역 정의(secd)의 대표Language 다음 UINT16에 구역 끝에 실제로 쓴 바탕쪽 목록 수를 적는다.
/// 한컴 12.30은 이 수만큼만 구역 끝 바탕쪽 목록(마지막 쪽·임의 쪽)을 읽고, 0이면 무시한다.
/// 원본 끝 목록을 그대로 썼든 모델에서 새로 썼든 쓴 레코드에서 센다(메모 목록은 빼고).
fn set_tail_master_count<S: crate::storage::Storage>(
    records: &mut [Record],
    tail_start: usize,
    storage: &S,
) -> Result<(), S::Error> {
    // CTRL_HEADER 자료에서 ctrl id(4)와 구역 정의 고정부(24), 대표Language(2) 다음 자리.
    const COUNT_AT: usize = 30;
    let mut previous = None;
    let mut count: u16 = 0;
    for record in records[tail_start..].iter().filter(|r| r.level == 1) {
        if record.tag_id == tags::HWPTAG_LIST_HEADER && previous != Some(tags::HWPTAG_MEMO_LIST) {
            count += 1;
        }
        previous = Some(record.tag_id);
    }
    let secd = tags::CTRL_SECTION_DEF.to_le_bytes();
    let Some(record) = records[..tail_start]
        .iter_mut()
        .find(|r| r.tag_id == tags::HWPTAG_CTRL_HEADER && r.data.starts_with(&secd))
    else {
        return Ok(());
    };
    if record.data.len() < COUNT_AT + 2 {
        if count == 0 {
            return Ok(());
        }
        let missing = COUNT_AT + 2 - record.data.len();
        storage.reserve(&mut record.data, missing)?;
        record.data.resize(COUNT_AT + 2, 0);
        record.size = record.data.len() as u32;
    }
    record.data[COUNT_AT..COUNT_AT + 2].copy_from_slice(&count.to_le_bytes());
    Ok(())
}

fn try_serialize_master_page_tail<S: crate::storage::Storage>(
    section: &Section,
    records: &mut Vec<Record>,
    storage: &S,
) -> Result<(), S::Error> {
    storage.bytes(0)?;
    // HWPX LAST_PAGE master page is an extension master page. Hancom HWP5 files store
    // extension master pages after the body paragraph stream as level-1 LIST_HEADER
    // records, not inside the SectionDef child record group.
    if section
        .section_def
        .extra_child_records
        .iter()
        .any(|raw| raw.tag_id == tags::HWPTAG_LIST_HEADER && raw.level == 1)
    {
        return Ok(());
    }

    for master_page in section
        .section_def
        .master_pages
        .iter()
        .filter(|master_page| master_page.is_extension)
    {
        super::control::try_serialize_master_page(master_page, 1, records, storage)?;
    }
    Ok(())
}

fn try_serialize_memo_tail<S: crate::storage::Storage>(
    memo_lists: &[(u32, &[Paragraph])],
    records: &mut Vec<Record>,
    storage: &S,
) -> Result<(), S::Error> {
    // HWP5 spec: 메모 관련 정보는 마지막 구역 끝에 문단 리스트 형태로 저장된다.
    // 한컴 저장본은 진짜 마지막 본문 문단(마지막 문단 비트 유지) 바로 뒤에
    // level 1 MEMO_LIST, LIST_HEADER, 메모 본문 문단을 순서대로 둔다. 빈 root
    // 문단을 만들면 파서가 그것을 본문 문단으로 읽어 저장할 때마다 문단이 는다.
    for (memo_index, paragraphs) in memo_lists {
        storage.push(
            records,
            Record {
                tag_id: tags::HWPTAG_MEMO_LIST,
                level: 1,
                size: 4,
                data: storage.copy_slice(&memo_index.to_le_bytes())?,
            },
        )?;

        let mut list_header = storage.vec(16)?;
        list_header.extend_from_slice(&(paragraphs.len() as u32).to_le_bytes());
        list_header.extend_from_slice(&[0; 12]);
        storage.push(
            records,
            Record {
                tag_id: tags::HWPTAG_LIST_HEADER,
                level: 1,
                size: list_header.len() as u32,
                data: list_header,
            },
        )?;

        for (i, original) in paragraphs.iter().enumerate() {
            let mut para = storage.clone_paragraph(original)?;
            // A body read from an HWP5 memo list keeps its own header tail
            // (instance id and, from 5.0.3.2, the change-tracking word).
            // Only a paragraph without one (HWPX subList, a new memo) gets
            // the zero tail Hancom writes.
            if para.raw_header_extra.len() < 10 {
                para.raw_header_extra = storage.copy_slice(&[0; 12])?;
            }
            // Hancom writes memo body paragraphs under MEMO_LIST without
            // PARA_LINE_SEG records. HWPX subList parsing may synthesize a
            // default line segment, but keeping it here breaks the HWP5 memo
            // container contract.
            para.line_segs.clear();
            try_serialize_paragraph_with_msb(
                &para,
                1,
                i + 1 == paragraphs.len(),
                records,
                storage,
            )?;
        }
    }
    Ok(())
}

/// 문단 목록을 레코드로 직렬화 (재귀용: 셀, 머리말/꼬리말, 각주/미주 내부)
pub fn serialize_paragraph_list(
    paragraphs: &[Paragraph],
    base_level: u16,
    records: &mut Vec<Record>,
) {
    match try_serialize_paragraph_list(paragraphs, base_level, records, &crate::storage::Unbounded)
    {
        Ok(()) => (),
        Err(never) => match never {},
    }
}

pub(crate) fn try_serialize_paragraph_list<S: crate::storage::Storage>(
    paragraphs: &[Paragraph],
    base_level: u16,
    records: &mut Vec<Record>,
    storage: &S,
) -> Result<(), S::Error> {
    let para_count = paragraphs.len();
    for (i, para) in paragraphs.iter().enumerate() {
        try_serialize_paragraph_with_msb(para, base_level, i == para_count - 1, records, storage)?;
    }
    Ok(())
}

/// 단일 문단을 레코드로 직렬화 (MSB를 위치 기반으로 강제 설정)
///
/// is_last: 이 문단이 현재 스코프(섹션/셀/텍스트박스 등)의 마지막 문단인지 여부
fn serialize_paragraph_with_msb(
    para: &Paragraph,
    base_level: u16,
    is_last: bool,
    records: &mut Vec<Record>,
) {
    match try_serialize_paragraph_with_msb(
        para,
        base_level,
        is_last,
        records,
        &crate::storage::Unbounded,
    ) {
        Ok(()) => (),
        Err(never) => match never {},
    }
}
fn try_serialize_paragraph_with_msb<S: crate::storage::Storage>(
    para: &Paragraph,
    base_level: u16,
    is_last: bool,
    records: &mut Vec<Record>,
    storage: &S,
) -> Result<(), S::Error> {
    // HWP는 모든 문단에 최소 1개의 PARA_CHAR_SHAPE 엔트리 필요
    // char_shapes가 비어있으면 기본 엔트리(위치 0, char_shape_id 0)를 사용
    let default_char_shape = [CharShapeRef {
        start_pos: 0,
        char_shape_id: 0,
    }];
    let effective_char_shapes: &[CharShapeRef] = if para.char_shapes.is_empty() {
        &default_char_shape
    } else {
        &para.char_shapes
    };

    // control_mask 재계산: 실제 controls에서 비트 마스크를 산출한다.
    // 모델의 control_mask가 controls와 불일치하면 한컴이 파일 손상으로 판단하므로,
    // 직렬화 시점에 항상 재계산하여 일관성을 보장한다.
    let actual_control_mask = compute_control_mask(para);

    // PARA_TEXT를 먼저 직렬화하여 실제 char_count를 계산한다.
    // char_count가 PARA_TEXT code unit 수와 불일치하면 한컴이 파일 손상으로 판단한다.
    //
    // [#4402] `serialize_para_text` 는 미기입 누름틀의 안내문 잔재(`Field.guide_residue`)를
    // 함께 되살리고, 그로 인해 벌어진 위치들을 `residue_shifts` 로 돌려준다 — 아래
    // PARA_CHAR_SHAPE 가 그 시프트를 반영해야 텍스트 버퍼와 서식 경계가 어긋나지 않는다.
    // 표시만 있는 문단도 PARA_TEXT 가 있어야 8유닛이 파일에 남는다.
    // [#4398] 다단락 필드의 고아 종료 마커(짝 fieldBegin 이 앞 문단)도 8유닛
    // 실체다 — 이것만 있는 문단을 "빈 문단" 으로 접으면 PARA_TEXT 없이 헤더만
    // char_count 를 주장하는 자기모순 레코드가 되거나(종전), #4677 가드로
    // char_count=1 로 무너져 FIELD_END 슬롯이 영구 소실된다. `serialize_para_text`
    // 는 begin_ctrl_id 를 아는 마커만 방출하므로 판정도 같은 조건을 쓴다.
    let has_content = para.has_para_text_content();
    // An explicit empty PARA_TEXT (just its terminator) is different from
    // an absent record. Preserve that source distinction on rebuild.
    let (text_data, residue_shifts): (Option<Vec<u8>>, Vec<GuideResidueShift>) =
        if has_content || para.has_para_text {
            let result = try_serialize_para_text(para, storage)?;
            (Some(result.bytes), result.residue_shifts)
        } else {
            (None, Vec::new())
        };

    // char_count 재계산: PARA_TEXT가 있으면 code unit 수.
    //
    // [#4677] PARA_TEXT 를 내보내지 않는 문단은 **파일에 글자가 0 개**다. 모델 값을 그대로
    // 쓰면 헤더만 N 을 주장하는 문단이 생긴다 — HWPX 파서는 다단락 필드의 고아
    // `<hp:fieldEnd>`(8 유닛)를 `char_count` 에 세지만 HWP5 저장기에는 그 자리를 쓸 방법이
    // 없어서, 텍스트 없는 문단이 `char_count=9` 로 나간다. 한글 2022 는 그 문단을 만나면
    // 본문 전체를 버리고 빈 1쪽 문서로 연다(rhwp 재파싱은 통과 — `--verify` 로는 안 잡힌다).
    // 빈 문단의 규정 값은 끝 마커 1 이다.
    let actual_char_count = if let Some(ref td) = text_data {
        (td.len() / 2) as u32
    } else {
        1
    };

    // [#5961] 저장 lineseg 의 `textpos` 를 **HWP5 문단 축으로 올려서** 내보낸다.
    //
    // `LineSeg::text_start` 는 파서가 파일 값을 그대로 담으므로 출처마다 축이 다르다.
    // HWPX 출처 구역 첫 문단은 `hp:secPr`(구역 머리 run 소속)과 템플릿이 흡수한 첫 단
    // 정의가 자리를 차지하지 않는 짧은 축이다(`Paragraph::hwpx_axis_shift`). 그런데 이
    // 저장기가 쓰는 HWP5 파일은 그 컨트롤들을 8유닛씩 실으므로, 날값을 그대로 쓰면
    // 파일 안에서 `char_offsets` 축과 `textpos` 축이 섞인 문단이 나간다.
    //
    // 그 상태는 #5961 이전에는 렌더러도 날값을 읽어 우연히 상쇄됐지만, 읽는 쪽이 축을
    // 올리게 된 뒤로는 변환본만 줄이 보정폭만큼 일찍 끊긴다 — HWPX 원본 렌더와
    // convert-HWP 렌더가 갈라져 `issue_1880` 자기정합(page 1 `node 123 vs 122`)이
    // 깨졌다. 파일에 싣는 순간 축을 맞춰야 하는 자리다.
    //
    // 경계는 **출처가 아니라 목적지**다. 여기는 HWP5 컨테이너 전용 경로이고 보정폭은
    // HWPX 파서만 채우므로(HWP5·HWP3·HML 출처는 0), x2h 에서만 발동한다. HWPX 재수출
    // (x2x)은 이 함수를 거치지 않고 `serializer/hwpx` 가 날값을 유지한다 — 거기서 축을
    // 옮기면 왕복마다 8씩 흘러내린다(#5943 주석).
    let serializable_line_segs = para.serializable_line_segs();
    let hwp5_axis_line_segs: Option<Vec<LineSeg>> =
        if para.hwpx_axis_shift != 0 && !serializable_line_segs.is_empty() {
            Some(
                storage.collect(serializable_line_segs.iter().map(|seg| LineSeg {
                    text_start: para.line_seg_text_start_of(seg.text_start),
                    ..seg.clone()
                }))?,
            )
        } else {
            None
        };
    let source_line_segs = hwp5_axis_line_segs
        .as_deref()
        .unwrap_or(serializable_line_segs);

    // [#4677] 본문에 대응하지 않는 lineseg 는 파일에 내보내지 않는다 — 조판 전용 보강 줄과
    // PARA_TEXT 밖을 가리키는 줄 두 갈래다(판정은 `line_segs_within_text` 주석 참조).
    // 한글 2022 는 그런 문단을 만나면 본문 전체를 버리고 빈 1쪽 문서로 연다 — rhwp 재파싱만
    // 통과하는 함정이라 `--verify` 로는 잡히지 않는다 (10k 전수 스윕 x2h 소실군).
    //
    // 범위 판정도 축을 올린 값으로 한다 — `actual_char_count` 는 이 파일에 실제로 실린
    // 글자 수라 언제나 HWP5 축이다.
    let line_segs_in_range = if !super::line_cache::can_serialize_line_partition(para) {
        // Text/style mutation retained the old rows only as an edit-reflow
        // template. They are not a serializable partition of the new text.
        &source_line_segs[..0]
    } else {
        line_segs_within_text(source_line_segs, actual_char_count)
    };

    let range_tags = para.try_effective_markpen_range_tags(storage)?;
    // PARA_HEADER (effective_char_shapes 길이 반영)
    // MSB는 모델 값이 아닌 위치 기반으로 결정: 마지막 문단만 MSB=true
    storage.push(
        records,
        Record {
            tag_id: tags::HWPTAG_PARA_HEADER,
            level: base_level,
            size: 0,
            data: storage.binary(&ParaPayload::Header(ParaHeader {
                para,
                num_char_shapes: effective_char_shapes.len(),
                is_last,
                control_mask: actual_control_mask,
                char_count: actual_char_count,
                num_line_segs: line_segs_in_range.len(),
                num_range_tags: range_tags.len(),
            }))?,
        },
    )?;

    // PARA_TEXT
    if let Some(text_data) = text_data {
        storage.push(
            records,
            Record {
                tag_id: tags::HWPTAG_PARA_TEXT,
                level: base_level + 1,
                size: text_data.len() as u32,
                data: text_data,
            },
        )?;
    }

    // PARA_CHAR_SHAPE (항상 출력 — HWP 필수)
    {
        let shifted_char_shapes;
        let char_shapes_for_record: &[CharShapeRef] = if residue_shifts.is_empty() {
            effective_char_shapes
        } else {
            shifted_char_shapes = try_shift_char_shapes_for_residues(
                effective_char_shapes,
                &residue_shifts,
                storage,
            )?;
            &shifted_char_shapes
        };
        let data = storage.binary(&ParaPayload::CharShapes(char_shapes_for_record))?;
        storage.push(
            records,
            Record {
                tag_id: tags::HWPTAG_PARA_CHAR_SHAPE,
                level: base_level + 1,
                size: data.len() as u32,
                data,
            },
        )?;
    }

    // PARA_LINE_SEG
    if !line_segs_in_range.is_empty() {
        let data = storage.binary(&ParaPayload::LineSegs(line_segs_in_range))?;
        storage.push(
            records,
            Record {
                tag_id: tags::HWPTAG_PARA_LINE_SEG,
                level: base_level + 1,
                size: data.len() as u32,
                data,
            },
        )?;
    }

    // PARA_RANGE_TAG
    if !range_tags.is_empty() {
        let data = storage.binary(&ParaPayload::RangeTags(&range_tags))?;
        storage.push(
            records,
            Record {
                tag_id: tags::HWPTAG_PARA_RANGE_TAG,
                level: base_level + 1,
                size: data.len() as u32,
                data,
            },
        )?;
    }

    // CTRL_HEADER (컨트롤별) + CTRL_DATA (있으면)
    for (ctrl_idx, ctrl) in para.controls.iter().enumerate() {
        let ctrl_data_record = para
            .ctrl_data_records
            .get(ctrl_idx)
            .and_then(|opt| opt.as_ref())
            .map(|v| v.as_slice());
        super::control::try_serialize_control(
            ctrl,
            base_level + 1,
            ctrl_data_record,
            records,
            storage,
        )?;
    }
    storage.bytes(0)?;
    Ok(())
}

/// 문단의 control_mask 비트를 계산한다.
///
/// 각 컨트롤의 char_code(제어 문자 코드)가 비트 위치에 대응:
/// - 0x0002 (SectionDef, ColumnDef) → bit 2 = 0x04
/// - 0x0003 (FIELD_BEGIN) → bit 3 = 0x08
/// - 0x0004 (FIELD_END) → bit 4 = 0x10
/// - 0x0009 (TAB) → bit 9 = 0x200
/// - 0x000B (Table, Shape, Picture) → bit 11 = 0x800
/// - 0x0010 (Header, Footer) → bit 16 = 0x10000
/// - etc.
fn compute_control_mask(para: &Paragraph) -> u32 {
    let mut mask: u32 = 0;
    for ctrl in &para.controls {
        // [#4424] CTRL_HEADER 를 만들지 않는 컨트롤은 PARA_TEXT 에도 문자를 내지
        // 않으므로 control_mask 비트도 세우지 않는다 — 셋이 항상 함께 움직여야 한다.
        if !emits_ctrl_header(ctrl) {
            continue;
        }
        let (char_code, _) = control_char_code_and_id(ctrl);
        mask |= 1u32 << char_code;
    }
    // FIELD_END (0x0004): field_ranges가 있으면 비트 4 설정
    if !para.field_ranges.is_empty() {
        mask |= 1u32 << 0x0004;
    }
    // [#4398] 다단락 필드의 고아 종료 마커 — serialize_para_text 가 방출하는
    // 조건(begin_ctrl_id 기지)과 동일하게 비트 4 를 세운다. PARA_TEXT 와 mask 는
    // 항상 함께 움직여야 한다.
    if para.orphan_field_ends.iter().any(|o| o.begin_ctrl_id != 0) {
        mask |= 1u32 << 0x0004;
    }
    // TAB (0x0009): text에 탭이 있으면 비트 9 설정
    if para.text.contains('\t') {
        mask |= 1u32 << 0x0009;
    }
    // LINE_BREAK (0x000A): text에 줄바꿈이 있으면 비트 10 설정
    if para.text.contains('\n') {
        mask |= 1u32 << 0x000A;
    }
    // 묶음 빈칸 (0x001E, NBSP): serialize_para_text 가 U+00A0 마다 코드 0x1E 를 방출하므로
    // (#1793) control_mask 비트 30 도 세워 PARA_HEADER 를 PARA_TEXT 와 일치시킨다.
    //
    // [#5174] 단, 하이픈 비트 24 와 같이 **출처가 제어 표기였을 때만** 세운다.
    // serialize_para_text 가 같은 조건으로만 코드 0x1E 를 방출하므로 둘이 함께 움직인다.
    // 리터럴 원본(한컴 실측 111문서·2,131문단: PARA_TEXT `a0 00`, 비트 30 없음)에 비트를
    // 세우면 PARA_HEADER 가 있지도 않은 제어문자를 주장해 헤더/텍스트가 어긋난다.
    if para
        .text
        .chars()
        .enumerate()
        .any(|(index, ch)| ch == '\u{00A0}' && para.nb_space_is_control_at(index))
    {
        mask |= 1u32 << 0x001E;
    }
    // [#4895] 하이픈 (0x0018) 비트는 **출처가 제어 표기였을 때만** 유지한다.
    // serialize_para_text 가 같은 조건으로만 코드 24 를 방출하므로 둘이 함께 움직인다.
    // 리터럴 원본(한컴 실측 00302: PARA_TEXT `ad 00`, mask 0)에 비트를 세우면
    // PARA_HEADER 가 있지도 않은 제어문자를 주장해 헤더/텍스트가 어긋난다.
    if para.text.contains('\u{00AD}') && para.control_mask & (1u32 << 0x0018) != 0 {
        mask |= 1u32 << 0x0018;
    }
    // 제목 차례 표시 (0x0008): serialize_para_text 가 title_marks 마다 코드 0x08 을
    // 방출하므로 control_mask 비트 8 도 세워 PARA_HEADER 를 PARA_TEXT 와 일치시킨다.
    // 한컴 원본 실측(07589·08288·06858): 표시가 든 문단 286/286 이 비트 8 을 세우고,
    // 나머지 9,285 문단은 하나도 세우지 않아 이 비트는 표시와 정확히 일대일이다.
    if !para.title_marks.is_empty() {
        mask |= 1u32 << 0x0008;
    }
    // FIXED_WIDTH_SPACE (0x001F): HWPX에서 들어온 일부 문맥은 U+2007을
    // literal code point가 아니라 HWP5 fixed blank control로 저장해야 한다.
    if should_serialize_figure_space_as_hwp_fixed_blank(para) {
        mask |= 1u32 << 0x001F;
    }
    mask
}

/// PARA_HEADER 직렬화 (control_mask를 외부에서 전달)
///
/// 레이아웃: char_count(u32) + control_mask(u32) + para_shape_id(u16) + style_id(u8) + break_type(u8)
/// + numCharShapes(u16) + numRangeTags(u16) + numLineSegs(u16) + instanceId(u32) + [추가 바이트]
fn serialize_para_header_with_mask(
    para: &Paragraph,
    num_char_shapes: usize,
    is_last: bool,
    control_mask: u32,
    char_count: u32,
    num_line_segs: usize,
) -> Vec<u8> {
    plain_para_payload(ParaPayload::Header(ParaHeader {
        para,
        num_char_shapes,
        is_last,
        control_mask,
        char_count,
        num_line_segs,
        num_range_tags: para.effective_markpen_range_tags().len(),
    }))
}

fn write_para_header<W: std::io::Write>(
    input: &ParaHeader<'_>,
    w: &mut ByteWriter<W>,
) -> std::io::Result<()> {
    let para = input.para;
    let num_char_shapes = input.num_char_shapes;
    let is_last = input.is_last;
    let control_mask = input.control_mask;
    let char_count = input.char_count;
    let num_line_segs = input.num_line_segs;

    // MSB는 위치 기반으로 결정: 현재 스코프의 마지막 문단만 MSB=1
    let char_count_raw = char_count | if is_last { 0x80000000 } else { 0 };
    w.write_u32(char_count_raw)?;
    w.write_u32(control_mask)?;
    w.write_u16(para.para_shape_id)?;
    w.write_u8(para.style_id)?;

    let break_val: u8 = if para.raw_break_type != 0 {
        para.raw_break_type
    } else {
        match para.column_type {
            ColumnBreakType::Section => 0x01,
            ColumnBreakType::MultiColumn => 0x02,
            // [#4680] 합성 쪽나눔은 저장하지 않는다 — HWPX 저장기가 이미 지키는 계약이고
            // (`serializer/hwpx/section.rs`), HWP3 파서 주석도 "합성 표시를 남겨 저장 포맷
            // 방출에서 제외한다"고 적는다. HWP5 경로만 그 표시를 안 봤다.
            //
            // HWP3 파서는 저장 당시의 **자연 쪽 경계**(pgy 되돌아감·줄 break_flag)를
            // `ColumnBreakType::Page` 로 승격해 조판에 쓴다. 그건 사용자의 명시적
            // 쪽나눔이 아니므로 파일에 쓰면 안 된다 — 한글이 그 문서를 다시 조판할 때
            // 강제 쪽나눔으로 읽어 쪽이 불어난다.
            //
            // 실측(코퍼스 `1480000-201400060`, 한글 2024): 한/글 자신의 HWP5 변환본은
            // 그 21문단에 0 을 쓰는데 우리는 4(쪽 나누기)를 썼다. 그 바이트만 0 으로
            // 되돌리면 우리 저장본이 50쪽 -> 45쪽이 된다(한/글 변환본은 40쪽).
            ColumnBreakType::Page if para.page_break_synthesized => 0x00,
            ColumnBreakType::Page => 0x04,
            ColumnBreakType::Column => 0x08,
            ColumnBreakType::None => 0x00,
        }
    };
    w.write_u8(break_val)?;

    // count 필드는 실제 데이터 기반으로 항상 재생성 (편집 후 불일치 방지)
    w.write_u16(num_char_shapes as u16)?;
    w.write_u16(input.num_range_tags as u16)?;
    w.write_u16(num_line_segs as u16)?;

    // instanceId + 추가 바이트: raw_header_extra에서 복원
    // raw_header_extra[0..6] = numCharShapes(2) + numRangeTags(2) + numLineSegs(2) → 건너뜀
    // raw_header_extra[6..] = instanceId(4) + (옵션) 변경추적 UINT16 (2, 5.0.3.2 이상)
    if para.raw_header_extra.len() >= 10 {
        let extra = &para.raw_header_extra[6..];
        w.write_bytes(extra)?;
    } else {
        // 새 문단: 공통 instanceId만 기록한다. 변경추적 UINT16은 섹션의
        // 레코드를 인코딩하기 전에 실제 출력 FileHeader 버전에 맞춰 추가한다.
        // footnote-01.hwp의 22바이트 헤더는 5.0.3.0 형식이다.
        w.write_u32(0)?;
    }

    Ok(())
}

/// 확장 컨트롤 문자 8 code unit을 code_units에 추가
///
/// 구조 (16바이트 = 8 code units):
///   code_unit[0]: 제어 문자 코드 (0x0002, 0x000B 등)
///   code_unit[1-2]: ctrl_id (u32 LE → 2 code units)
///   code_unit[3-6]: 0 (예약)
///   code_unit[7]: 제어 문자 코드 반복 (HWP 관례)
fn push_extended_ctrl(code_units: &mut Vec<u16>, ctrl_code: u16, ctrl_id: u32) {
    code_units.push(ctrl_code);
    // ctrl_id를 2개의 u16 code units로 변환 (LE)
    let id_bytes = ctrl_id.to_le_bytes();
    code_units.push(u16::from_le_bytes([id_bytes[0], id_bytes[1]]));
    code_units.push(u16::from_le_bytes([id_bytes[2], id_bytes[3]]));
    // 예약 (4 code units)
    for _ in 0..4 {
        code_units.push(0);
    }
    // 마지막 code unit: 제어 문자 코드 반복
    code_units.push(ctrl_code);
}

fn try_push_extended_ctrl<S: crate::storage::Storage>(
    code_units: &mut Vec<u16>,
    ctrl_code: u16,
    ctrl_id: u32,
    storage: &S,
) -> Result<(), S::Error> {
    storage.reserve(code_units, 8)?;
    push_extended_ctrl(code_units, ctrl_code, ctrl_id);
    Ok(())
}
fn try_push_field_end_ctrl<S: crate::storage::Storage>(
    code_units: &mut Vec<u16>,
    marker: FieldEndMarker,
    storage: &S,
) -> Result<(), S::Error> {
    storage.reserve(code_units, 8)?;
    push_field_end_ctrl(code_units, marker);
    Ok(())
}
fn try_push_guide_residue<S: crate::storage::Storage>(
    code_units: &mut Vec<u16>,
    shifts: &mut Vec<GuideResidueShift>,
    residue: &crate::model::control::GuideResidue,
    position: u32,
    storage: &S,
) -> Result<(), S::Error> {
    let count = residue.text.encode_utf16().count();
    storage.reserve(code_units, count)?;
    if count != 0 {
        storage.reserve(shifts, 1)?;
    }
    push_guide_residue(code_units, shifts, residue, position);
    Ok(())
}

/// PARA_TEXT 직렬화
///
/// 텍스트 + 컨트롤 문자를 UTF-16LE로 변환한다.
/// char_offsets를 사용하여 각 문자의 원본 UTF-16 위치를 결정하고,
/// 위치 간 갭(8 code unit)에 컨트롤 문자를 배치한다.
/// 테스트용 public wrapper
#[cfg(test)]
pub fn test_serialize_para_text(para: &Paragraph) -> Vec<u8> {
    serialize_para_text(para).bytes
}

/// [#4402] `serialize_para_text` 가 되살린 안내문 잔재 1건의 위치 정보.
///
/// `position` 은 삽입 **이전** 좌표계 — 즉 적재 시 삭제 수술이 남긴, 지금 `para.char_shapes`/
/// `para.char_offsets` 가 쓰는 collapsed 좌표 — 기준 UTF-16 code unit 위치다.
/// `PARA_CHAR_SHAPE` 를 되살린 텍스트 폭만큼 뒤로 미는 데 쓴다
/// (`shift_char_shapes_for_residues`).
struct GuideResidueShift {
    position: u32,
    width: u32,
    char_shape_id: u32,
}

struct ParaTextResult {
    bytes: Vec<u8>,
    /// 문단 안에서 되살린 안내문 잔재들 — 위치 오름차순.
    residue_shifts: Vec<GuideResidueShift>,
}

/// [#4402] HWP5 저장에서도 미기입 누름틀 안내문을 되살릴지 판정한다.
///
/// `#3545` 가 HWPX 저장(`emit_guide_residue`, `src/serializer/hwpx/section.rs`)에 붙인 것과
/// 동일한 게이트 — 값이 채워진 필드(start != end)와 사용자가 비운 필드(dirty bit 15)는
/// 건너뛴다. 중복 주입·사용자가 비운 값의 부활을 막는다.
fn guide_residue_for<'a>(
    para: &'a Paragraph,
    fr: &crate::model::paragraph::FieldRange,
) -> Option<&'a crate::model::control::GuideResidue> {
    if fr.start_char_idx != fr.end_char_idx {
        return None;
    }
    let Some(Control::Field(f)) = para.controls.get(fr.control_idx) else {
        return None;
    };
    if f.is_dirty() {
        return None;
    }
    let residue = f.guide_residue.as_ref()?;
    if residue.text.is_empty() {
        return None;
    }
    Some(residue)
}

/// 안내문 텍스트를 UTF-16 code unit 으로 인코딩해 `code_units` 에 밀어 넣고, 되돌린 폭과
/// 위치를 `residue_shifts` 에 기록한다 (`shift_char_shapes_for_residues` 가 소비한다).
///
/// `position` 은 삽입 시점 기준 아직 시프트를 반영하지 않은 현재 좌표.
fn push_guide_residue(
    code_units: &mut Vec<u16>,
    residue_shifts: &mut Vec<GuideResidueShift>,
    residue: &crate::model::control::GuideResidue,
    position: u32,
) {
    let start_len = code_units.len();
    for c in residue.text.chars() {
        let mut buf = [0u16; 2];
        for cu in c.encode_utf16(&mut buf) {
            code_units.push(*cu);
        }
    }
    let width = (code_units.len() - start_len) as u32;
    if width == 0 {
        return;
    }
    residue_shifts.push(GuideResidueShift {
        position,
        width,
        char_shape_id: residue.char_shape_id,
    });
}

/// 구역 정의와 그 뒤 첫 단 정의 사이에 다른 컨트롤이 끼었으면 두 차례를 돌려준다.
/// 단 정의가 글보다 앞 슬롯에 있고 필드·고정폭 빈칸이 그 사이 차례를 가리키지 않을 때만 옮길 수 있다.
fn misplaced_leading_column_def(para: &Paragraph) -> Option<(usize, usize)> {
    let secd = para
        .controls
        .iter()
        .position(|c| matches!(c, Control::SectionDef(_)))?;
    let cold = secd
        + 1
        + para.controls[secd + 1..]
            .iter()
            .position(|c| matches!(c, Control::ColumnDef(_)))?;
    if cold == secd + 1 {
        return None;
    }
    let between = |index: &usize| (secd..=cold).contains(index);
    if para
        .field_ranges
        .iter()
        .any(|range| between(&range.control_idx))
        || para
            .nb_space_control_indices
            .as_ref()
            .is_some_and(|indices| indices.iter().any(between))
        || para
            .layout_field_values
            .iter()
            .any(|(index, _)| between(index))
    {
        return None;
    }
    let text_start = para.char_offsets.first().copied().unwrap_or(u32::MAX);
    let before_text = control_stream_slots(para)
        .get(cold)
        .copied()
        .flatten()
        .is_some_and(|(raw, _)| raw < text_start);
    before_text.then_some((secd, cold))
}

/// 저장기와 같은 순서로 각 컨트롤의 원본 슬롯 위치를 구한다.
pub(crate) fn control_stream_slots(para: &Paragraph) -> Vec<Option<(u32, usize)>> {
    let mut slots = vec![None; para.controls.len()];
    serialize_para_text_with_slots(para, Some(&mut slots), None);
    slots
}

/// 저장기가 실제로 닫는 각 필드의 스트림 경계다.
pub(crate) fn field_stream_ends(para: &Paragraph) -> Vec<Option<u32>> {
    let mut ends = vec![None; para.field_ranges.len()];
    serialize_para_text_with_slots(para, None, Some(&mut ends));
    ends
}

fn serialize_para_text(para: &Paragraph) -> ParaTextResult {
    match try_serialize_para_text(para, &crate::storage::Unbounded) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}
fn try_serialize_para_text<S: crate::storage::Storage>(
    para: &Paragraph,
    storage: &S,
) -> Result<ParaTextResult, S::Error> {
    try_serialize_para_text_with_slots(para, None, None, storage)
}
fn serialize_para_text_with_slots(
    para: &Paragraph,
    slots: Option<&mut [Option<(u32, usize)>]>,
    ends: Option<&mut [Option<u32>]>,
) -> ParaTextResult {
    match try_serialize_para_text_with_slots(para, slots, ends, &crate::storage::Unbounded) {
        Ok(value) => value,
        Err(never) => match never {},
    }
}
fn try_serialize_para_text_with_slots<S: crate::storage::Storage>(
    para: &Paragraph,
    mut slots: Option<&mut [Option<(u32, usize)>]>,
    mut ends: Option<&mut [Option<u32>]>,
    storage: &S,
) -> Result<ParaTextResult, S::Error> {
    let mut code_units: Vec<u16> = storage.vec(0)?;
    let text_chars: Vec<char> = storage.collect(para.text.chars())?;
    let mut ctrl_idx = 0;
    let mut prev_end: u32 = 0;
    let mut tab_idx: usize = 0; // TAB 확장 데이터 인덱스
    let mut residue_shifts: Vec<GuideResidueShift> = storage.vec(0)?;

    // field_ranges에서 FIELD_END 삽입 정보를 수집
    // 두 종류로 분류:
    // 1. mid-text: end_char_idx < text_chars.len() → 해당 텍스트 문자 앞 갭에 삽입
    // 2. trailing: end_char_idx == text_chars.len() → 남은 컨트롤과 인터리빙
    use std::collections::BTreeMap;
    use std::collections::HashMap;
    let text_len = para.text.chars().count();
    let mut field_ends: BTreeMap<usize, Vec<FieldEndMarker>> = BTreeMap::new();
    // trailing FIELD_END: control_idx → marker 매핑 (FIELD_BEGIN 직후에 삽입)
    let mut trailing_end_after_ctrl: HashMap<usize, Vec<FieldEndMarker>> = HashMap::new();
    // trailing FIELD_END 중 FIELD_BEGIN이 이미 본문에 배치된 경우 (orphan)
    let trailing_orphan_ends: Vec<u32> = Vec::new();
    // [#4402] empty_fields/trailing_end_after_ctrl 과 같은 키로 안내문 잔재를 매핑 —
    // 자기 FIELD_END 직전에 되살린다. mismatch(orphan) 경로는 #3545 와 동일하게 제외한다
    // (슬롯 위치 추정이 이미 무너진 퇴화 경로라 주입이 개선이라 단정할 수 없다).
    let mut trailing_residues: HashMap<usize, Vec<&crate::model::control::GuideResidue>> =
        HashMap::new();

    // [#4.6] 위치별 방출 순서를 명시하기 위한 두 갈래.
    //
    // 파서는 FIELD_BEGIN/END 를 **스택(LIFO)** 으로 짝짓는다(`parser/body_text.rs`). 그래서 한
    // 필드가 끝나는 자리에서 다음 필드가 시작하면 END 가 BEGIN 보다 먼저 나가야 하고, 빈
    // 필드(시작==끝)는 자기 BEGIN 뒤에 END 가 붙어야 한다. 두 경우를 한 통에 담으면 순서를
    // 가릴 수 없다.
    //
    // - `field_ends`   : 시작 < 끝 — 그 자리의 **모든 것보다 먼저** 나간다.
    // - `empty_fields` : 시작 == 끝 — 자기 BEGIN(감싼 안쪽 슬롯이 있으면 그 뒤) **직후에**
    //   나간다. 같은 자리의 빈 필드 둘을 BEGIN·BEGIN·END·END 로 쓰면 파서가 바깥·안쪽으로
    //   짝지어 순서가 뒤바뀐다.
    let mut empty_fields: BTreeMap<usize, Vec<EmptyFieldEnd>> = BTreeMap::new();
    // 컨트롤 → 그 컨트롤이 여는 필드의 시작 문자 위치. FIELD_BEGIN 은 이 위치보다 앞에
    // 나올 수 없다 — 갭 크기만 보고 밀어 넣으면 뒤 필드의 BEGIN 이 앞 갭으로 빨려 들어가
    // 위치 0 에 두 개가 겹쳐 방출된다.
    let mut field_begin_pos: HashMap<usize, usize> = HashMap::new();
    for fr in &para.field_ranges {
        if !field_begin_pos.contains_key(&fr.control_idx) {
            storage.reserve_map(&mut field_begin_pos, 1)?;
        }
        field_begin_pos
            .entry(fr.control_idx)
            .and_modify(|p| *p = (*p).min(fr.start_char_idx))
            .or_insert(fr.start_char_idx);
    }

    for (index, fr) in para.field_ranges.iter().enumerate() {
        let mut marker = if let Some(control) = para.controls.get(fr.control_idx) {
            field_end_marker(control)
        } else {
            FieldEndMarker::default()
        };
        marker.trace_index = Some(index);
        let residue = guide_residue_for(para, fr);
        if fr.end_char_idx < text_len && fr.start_char_idx == fr.end_char_idx {
            if !empty_fields.contains_key(&fr.end_char_idx) {
                storage.tree_entry::<usize, Vec<EmptyFieldEnd<'_>>>()?;
            }
            storage.push(
                empty_fields.entry(fr.end_char_idx).or_default(),
                (fr.control_idx + fr.inner_slot_count, marker, residue),
            )?;
        } else if fr.end_char_idx < text_len {
            if !field_ends.contains_key(&fr.end_char_idx) {
                storage.tree_entry::<usize, Vec<FieldEndMarker>>()?;
            }
            storage.push(field_ends.entry(fr.end_char_idx).or_default(), marker)?;
        } else {
            // trailing FIELD_END: control_idx가 남은 컨트롤에 포함되는지 판별은
            // 메인 루프 후에 수행 (ctrl_idx 확정 후)
            //
            // [#5162] 텍스트 없이 표·그림만 감싼 0길이 누름틀(`start==end==text_len`)은
            // 이 갈래로 온다. FIELD_END 를 자기 FIELD_BEGIN 직후(`control_idx`)에 닫으면
            // 감싼 개체가 필드 **밖**으로 밀려 빈 누름틀이 되고, 한글이 그 자리에 안내문
            // ("이곳을 마우스로 누르고 …")을 본문으로 찍는다. 파서가 채운 `inner_slot_count`
            // 만큼 슬롯을 지나 `control_idx + inner_slot_count` 뒤에서 닫아야 개체가 필드
            // 안에 남는다 — HWPX 직렬화기의 `control_idx + inner_slot_count == emitted_ctrl_idx`
            // (serializer/hwpx/section.rs)와 동형이다. `inner_slot_count == 0`(순수 텍스트·빈
            // 필드)이면 키가 `control_idx` 그대로라 종전과 동일하다.
            let end_after = fr.control_idx + fr.inner_slot_count;
            if !trailing_end_after_ctrl.contains_key(&end_after) {
                storage.reserve_map(&mut trailing_end_after_ctrl, 1)?;
            }
            storage.push(
                trailing_end_after_ctrl.entry(end_after).or_default(),
                marker,
            )?;
            if let Some(residue) = residue {
                if !trailing_residues.contains_key(&end_after) {
                    storage.reserve_map(&mut trailing_residues, 1)?;
                }
                storage.push(trailing_residues.entry(end_after).or_default(), residue)?;
            }
        }
    }

    for (i, ch) in text_chars.iter().enumerate() {
        let offset = if i < para.char_offsets.len() {
            para.char_offsets[i]
        } else {
            prev_end
        };

        // 다단락 필드의 종료 마커 — 짝 fieldBegin 이 앞 문단에 있어 `field_ranges` 가
        // 아니라 `orphan_field_ends` 로 온다. 내지 않으면 8유닛 슬롯이 사라져 이 문단의
        // lineseg 가 범위 밖이 되고 조판이 통째로 버려진다(01752 실측: 쪽수 1→2).
        // `begin_ctrl_id` 가 0 이면 필드 종류를 모른다는 뜻이라 내지 않는다 — 종류를
        // 지어내면 한글이 짝을 못 맞춘다.
        for ofe in para
            .orphan_field_ends
            .iter()
            .filter(|o| o.char_idx == i && o.begin_ctrl_id != 0)
        {
            try_push_field_end_ctrl(
                &mut code_units,
                FieldEndMarker {
                    ctrl_id: ofe.begin_ctrl_id,
                    memo_index: ofe.memo_index,
                    ..Default::default()
                },
                storage,
            )?;
            prev_end += 8;
        }

        // 제목 차례 표시 — CTRL_HEADER 없는 인라인 컨트롤이라 여기서 직접 낸다.
        // 이 자리의 다른 컨트롤보다 먼저 놓는다: 8유닛만 채우면 되므로 순서는 축에
        // 영향을 주지 않고, 실측 대다수(2,237 중 1,879)가 문단 선두다.
        for m in para.title_marks.iter().filter(|m| m.char_idx == i) {
            try_push_extended_ctrl(
                &mut code_units,
                0x0008,
                if m.ignore {
                    tags::CTRL_TITLE_MARK_IGNORE_ON
                } else {
                    tags::CTRL_TITLE_MARK_IGNORE_OFF
                },
                storage,
            )?;
            prev_end += 8;
        }

        // ① 여기서 **끝나는** 필드의 FIELD_END — 이 자리의 무엇보다 먼저 닫는다.
        //    (그래야 같은 자리에서 시작하는 다음 필드의 BEGIN 과 뒤엉키지 않는다)
        //    아래 자리표시자 판정보다도 앞서야 한다. 필드 바로 뒤의 자동번호 공백은 이 끝
        //    슬롯을 지나야 `offset == prev_end` 가 되므로, 늦게 내면 공백을 리터럴로 쓰고
        //    자동번호를 문단 끝에 덧붙여 다시 열 때 공백이 하나 남는다(#7528).
        if let Some(markers) = field_ends.get(&i) {
            for &marker in markers {
                trace_field_end(marker, prev_end, &mut ends);
                try_push_field_end_ctrl(&mut code_units, marker, storage)?;
                prev_end += 8;
            }
        }

        // [Task #1050] AutoNumber placeholder 검출:
        // char_offsets[i] == prev_end 이고 ch == ' ' 이고 다음 char_offset 이 prev_end + 8 +
        // (실제 char 폭)인 경우 = placeholder space (i char 한 자리 차지 + 다음 char 가 8 점프 후).
        // 이 경우 ' ' 대신 AUTO_NUMBER 컨트롤 8 cu 작성 + prev_end = offset + 8.
        let next_offset = if i + 1 < para.char_offsets.len() {
            Some(para.char_offsets[i + 1])
        } else {
            None
        };
        // [#2740] placeholder 가 문단의 **마지막 문자**면 next_offset 이 없어 위 판정이
        // 항상 실패했다. 그러면 공백을 리터럴로 쓰고 남은 컨트롤을 뒤에 다시 방출하므로,
        // 재파싱 때 placeholder 가 하나 더 생겨 저장할 때마다 공백이 1개씩 무한히 늘었다
        // (수렴하지 않음 — 쪽번호 자동번호가 든 머리말/꼬리말이 대표 사례).
        //
        // 마지막 문자를 placeholder 로 봐도 안전한 근거: 파서(parser/body_text.rs:334)는
        // 0x0012 를 만나면 **항상** text 에 공백 placeholder 를 push 한다. 따라서 남은
        // 컨트롤이 자동번호인데 공백이 마지막이면 그 공백이 곧 placeholder 다 — 진짜
        // 공백이었다면 그 뒤에 placeholder 가 하나 더 붙어 마지막이 아니게 된다.
        let is_last_text_char = i + 1 == text_chars.len();
        // 자리표시자 판정 — 종류별 근거는 아래 `match` 팔에 적는다.
        //
        // 판정이 `prev_end`·`ctrl_idx` 에 걸려 있어 **갭을 채우기 전과 후에 각각** 묻는다.
        // 문단 선두에 예약된 갭(구역·단 정의 자리)이 있으면 첫 물음에서는 `prev_end` 가
        // 아직 0 이라 판정이 실패한다 — 그 자리를 채운 뒤 다시 물어야 자리표시자를 알아본다
        // (#4957: `secd`·`cold` 를 앞세운 HWP3 첫 문단).
        //
        // 두 번째 물음(`after_gap`)도 공백 자리표시자를 받아야 각주·개체 바로 뒤나 구역·단
        // 정의 뒤의 자동번호가 자기 자리에 써진다. 다만 이때는 자리 폭으로도 가린다. 공백
        // 자리표시자는 판별자가 글자가 아니라 `controls[ctrl_idx]` 의 코드(0x0012)뿐인데, 갭을
        // 채우고 나면 `ctrl_idx` 가 다른 컨트롤을 가리켜 미주 앞의 **진짜 공백**이 자동번호로
        // 오인될 수 있다(#3495 SO-SUEOP 문단 238). 자리표시자는 8유닛이라 다음 글자가 8의
        // 배수만큼 뒤에 오고, 1유닛인 진짜 공백은 뒤에 슬롯이 붙어도 그렇지 않다.
        let is_placeholder = |prev_end: u32, ctrl_idx: usize, after_gap: bool| -> bool {
            if offset != prev_end
                || ctrl_idx >= para.controls.len()
                || !next_offset.map_or(is_last_text_char, |n| n >= offset + 8)
            {
                return false;
            }
            match *ch {
                // [#4957] HWP3 가시 개체의 자리표시자는 `U+FFFC` 다. 파서가 그 자리에
                // **글자 하나 + 8유닛 슬롯**을 두므로(암호 HWP3 경로가 쓰던 계약을 전
                // 경로로 넓힘) 자동번호 공백과 같은 모양이다 — 여기서 리터럴 대신 컨트롤을
                // 써야 저장본에 원본에 없던 개체 문자가 남지 않는다(10k 전수 HWP3 28문서
                // 56경로). 공백과 달리 컨트롤 종류를 가리지 않는다. `U+FFFC` 는 한컴
                // 원본이 본문에 한 번도 쓰지 않는 글자라(hwp 0/6,579 · hwpx 0/3,418)
                // 진짜 본문과 헷갈릴 여지가 없다.
                '\u{FFFC}' => true,
                // [#3495] 0x0012(자동번호)만 placeholder 공백을 만든다. 두 파서 모두
                // 그렇다 — parser/body_text.rs 는 ch == 0x0012 일 때만, HWPX section.rs 는
                // 0x0012 파트일 때만 text 에 공백을 push 한다. 각주·미주(0x0011)는
                // placeholder 를 만들지 않으므로, 여기 포함하면 미주 앞의 진짜 공백을
                // placeholder 로 오인해 컨트롤로 덮어쓴다 (SO-SUEOP.hwp 문단 238:
                // 공백 12개 -> 11개, 뒤 텍스트가 한 칸 당겨짐).
                ' ' => {
                    matches!(control_char_code_and_id(&para.controls[ctrl_idx]).0, 0x0012)
                        && (!after_gap
                            || next_offset.is_none_or(|n| (n - offset).is_multiple_of(8)))
                }
                _ => false,
            }
        };
        if is_placeholder(prev_end, ctrl_idx, false) {
            if let Some(slots) = slots.as_deref_mut() {
                slots[ctrl_idx] = Some((prev_end, i));
            }
            let (ctrl_code, ctrl_id) = control_char_code_and_id(&para.controls[ctrl_idx]);
            try_push_extended_ctrl(&mut code_units, ctrl_code, ctrl_id, storage)?;
            ctrl_idx += 1;
            prev_end = offset + 8;
            continue;
        }

        // 갭에 컨트롤 문자 배치 (각 컨트롤 = 8 code unit)
        // [#1795] 이 인덱스에 삽입될 FIELD_END(각 8 cu)의 공간을 먼저 예약한다.
        // 예약 없이 갭을 컨트롤로 채우면 FIELD_END 전용 갭(8 cu)을 다음 컨트롤이
        // 선점하여 이후 모든 char_offsets 가 시프트되고, 재파싱 시 lineseg
        // text_start 매핑이 어긋나 줄바꿈 위치가 이동한다 (seoul_0043 글상자).
        // ① 여기서 끝나는 필드의 FIELD_END 는 위 자리표시자 판정보다 먼저 냈다.

        // ② 갭 채우기 — 아직 닫지 않은 빈 필드의 END 자리는 예약해 둔다.
        let mut empty_here = empty_fields.remove(&i).unwrap_or_default();
        while prev_end + 8 + empty_here.len() as u32 * 8 <= offset
            && ctrl_idx < para.controls.len()
            // 필드를 여는 컨트롤은 자기 시작 위치 전에 방출하지 않는다.
            && field_begin_pos
                .get(&ctrl_idx)
                .is_none_or(|&start| start <= i)
        {
            if emits_ctrl_header(&para.controls[ctrl_idx]) {
                if let Some(slots) = slots.as_deref_mut() {
                    slots[ctrl_idx] = Some((prev_end, i));
                }
                let (ctrl_code, ctrl_id) = control_char_code_and_id(&para.controls[ctrl_idx]);
                try_push_extended_ctrl(&mut code_units, ctrl_code, ctrl_id, storage)?;
                prev_end += 8;
            }
            try_close_empty_fields(
                &mut empty_here,
                ctrl_idx,
                &mut code_units,
                &mut residue_shifts,
                &mut prev_end,
                &mut ends,
                storage,
            )?;
            ctrl_idx += 1;
        }

        // ③ 이 자리에서 시작하는 필드의 FIELD_BEGIN 은 **갭 예산과 무관하게 강제 방출**한다.
        //    갭은 텍스트 편집 뒤 실제 구조보다 크거나 작게 남을 수 있어서, 예산만 믿으면
        //    필드가 통째로 사라진다(막기만 했을 때 실제로 165→164 로 줄었다).
        while ctrl_idx < para.controls.len()
            && field_begin_pos
                .get(&ctrl_idx)
                .is_some_and(|&start| start == i)
        {
            if emits_ctrl_header(&para.controls[ctrl_idx]) {
                if let Some(slots) = slots.as_deref_mut() {
                    slots[ctrl_idx] = Some((prev_end, i));
                }
                let (ctrl_code, ctrl_id) = control_char_code_and_id(&para.controls[ctrl_idx]);
                try_push_extended_ctrl(&mut code_units, ctrl_code, ctrl_id, storage)?;
                prev_end += 8;
            }
            try_close_empty_fields(
                &mut empty_here,
                ctrl_idx,
                &mut code_units,
                &mut residue_shifts,
                &mut prev_end,
                &mut ends,
                storage,
            )?;
            ctrl_idx += 1;
        }

        // ③-b 갭을 채우고 나서 자리표시자를 다시 묻는다 — 위 첫 물음은 선두 예약 갭
        //     때문에 실패했을 수 있다. 여기서 걸리면 `ctrl_idx` 가 갭을 채운 만큼 앞으로
        //     가 있어, 자리표시자가 **자기 컨트롤**과 짝지어진다(#4957).
        if is_placeholder(prev_end, ctrl_idx, true) {
            if let Some(slots) = slots.as_deref_mut() {
                slots[ctrl_idx] = Some((prev_end, i));
            }
            let (ctrl_code, ctrl_id) = control_char_code_and_id(&para.controls[ctrl_idx]);
            try_push_extended_ctrl(&mut code_units, ctrl_code, ctrl_id, storage)?;
            ctrl_idx += 1;
            prev_end = offset + 8;
            continue;
        }

        // ④ 닫는 슬롯을 이 자리에서 만나지 못한 빈 필드의 FIELD_END.
        try_close_empty_fields(
            &mut empty_here,
            usize::MAX,
            &mut code_units,
            &mut residue_shifts,
            &mut prev_end,
            &mut ends,
            storage,
        )?;

        // 텍스트 문자 쓰기
        match *ch {
            '\t' => {
                storage.push(&mut code_units, 0x0009)?;
                // TAB 확장 데이터 복원 (탭 너비, 종류 등)
                if tab_idx < para.tab_extended.len() {
                    for &cu in &para.tab_extended[tab_idx] {
                        storage.push(&mut code_units, cu)?;
                    }
                } else {
                    // tab_extended 없을 때: ext[6]=0x0009 마커 필수, 나머지 0
                    for cu in [0u16, 0, 0, 0, 0, 0, 0x0009] {
                        storage.push(&mut code_units, cu)?;
                    }
                }
                tab_idx += 1;
                prev_end = offset + 8;
            }
            '\n' => {
                storage.push(&mut code_units, 0x000A)?;
                prev_end = offset + 1;
            }
            // [#5174] 묶음 빈칸(U+00A0)은 소프트 하이픈과 같이 **원본 표기를 따라간다.**
            // #1793 은 늘 코드 30(0x1E)으로 되돌렸지만, 한컴이 만든 문서는 두 표기를 다 쓴다
            // (10k 코퍼스 실측: 제어 표기 151문서·3,422문단 · 리터럴 111문서·2,131문단,
            // 한 문단이 둘을 섞는 경우는 0건).
            //
            // 한글은 제어코드를 텍스트 추출에 싣지 않고 리터럴은 싣는다. 혼용 문단도
            // 각 문자의 원본 표기를 따라야 한다. 개별 출처가 없는 기존 입력만 문단의
            // control_mask 비트 30으로 판정한다.
            '\u{00A0}' if para.nb_space_is_control_at(i) => {
                // 묶음 빈칸 (HWP 5.0 표 7: 코드 30). 코드 24(0x18)는 하이픈이므로
                // 여기 쓰면 안 된다 (#1793).
                storage.push(&mut code_units, 0x001E)?;
                prev_end = offset + 1;
            }
            // [#4895] 소프트 하이픈(U+00AD)은 **원본 표기를 따라간다.** #4776 은 늘
            // 코드 24(0x18)로 되돌렸지만, 한컴이 만든 문서는 두 표기를 다 쓴다
            // (10k 코퍼스 실측: 리터럴 원본 58문서 · 제어 표기 원본 10문서).
            // 한글 2022 는 0x18 을 텍스트로 복원하지 않으므로, 리터럴 원본을 제어코드로
            // 바꾸면 저장본에서 글자가 사라진다(10k 스윕 36경로 회귀).
            // 출처 신호는 PARA_HEADER `control_mask` 비트 24 다 — 그 비트가 선 문단만
            // 제어코드로 되돌리고, 나머지는 아래 기본 분기가 리터럴로 방출한다.
            '\u{00AD}' if para.control_mask & (1u32 << 0x0018) != 0 => {
                storage.push(&mut code_units, 0x0018)?;
                prev_end = offset + 1;
            }
            '\u{2007}' => {
                if !para.literal_figure_spaces.contains(&i)
                    && should_serialize_figure_space_as_hwp_fixed_blank(para)
                {
                    storage.push(&mut code_units, 0x001F)?;
                } else {
                    storage.push(&mut code_units, 0x2007)?;
                }
                prev_end = offset + 1;
            }
            // [#10343] 짝 없는 서로게이트는 원래 코드 단위로 되돌린다. `□` 로 저장하면
            // 다시 열 때 전진 0 계약을 잃는다.
            '\u{25A1}' => {
                let unit = para
                    .unpaired_surrogates
                    .iter()
                    .find_map(|&(position, unit)| (position == i).then_some(unit))
                    .unwrap_or(0x25A1);
                storage.push(&mut code_units, unit)?;
                prev_end = offset + 1;
            }
            c => {
                let mut buf = [0u16; 2];
                let encoded = c.encode_utf16(&mut buf);
                for cu in encoded.iter() {
                    storage.push(&mut code_units, *cu)?;
                }
                prev_end = offset + encoded.len() as u32;
            }
        }
    }

    // 남은 컨트롤 배치 + trailing FIELD_END 인터리빙
    // FIELD_BEGIN 컨트롤 직후에 대응하는 FIELD_END를 삽입하여 올바른 순서를 보장한다.
    //
    // [#4402] 이 구간은 본디 위치 예산(offset/prev_end 갭 채우기)을 추적하지 않지만,
    // `char_shapes` 시프트 계산은 절대 위치가 필요하다 — `prev_end` 를 그대로 이어 써서
    // (메인 루프가 끝난 시점 값에서 시작) 8 code unit 씩 전진시킨다.

    // [#9082] 글자 끝에서 닫히는 필드 가운데 닫는 자리(`control_idx + inner_slot_count`
    // 번째 컨트롤 뒤)가 이미 본문 루프에서 지나간 것은 여기서 닫는다. 값이 든 누름틀이
    // 이 경우다 — FIELD_BEGIN 이 값의 첫 글자 앞에서 나갔다. 파서는 `inner_slot_count` 를
    // BEGIN 과 END 사이 컨트롤 수로 채우므로 아직 남은 컨트롤은 모두 그 필드 **밖**이다.
    // 아래 루프는 `ctrl_idx` 부터만 보아 이 표식을 꺼내지 못하고, 그대로 두면 문단 맨
    // 끝(남은 컨트롤들 뒤)에 붙어 필드가 뒤따르던 표·책갈피를 감싼다. 한글은 값을 채워도
    // 끝 표식을 값 바로 뒤에 쓴다(`시작 · 값 · 끝 · 표1 · 표2`).
    // 고아 종료 마커보다 먼저 닫는다 — 이 문단에서 연 필드가 앞 문단에서 연 필드보다 안쪽이다.
    let mut passed_end_slots: Vec<usize> = storage.collect(
        trailing_end_after_ctrl
            .keys()
            .copied()
            .filter(|&end_after| end_after < ctrl_idx),
    )?;
    passed_end_slots.sort_unstable();
    for end_after in passed_end_slots {
        if let Some(end_markers) = trailing_end_after_ctrl.remove(&end_after) {
            for marker in end_markers {
                trace_field_end(marker, prev_end, &mut ends);
                try_push_field_end_ctrl(&mut code_units, marker, storage)?;
                prev_end += 8;
            }
        }
    }

    // 마지막 문자 뒤(또는 텍스트가 없는 문단)의 고아 종료 마커.
    for ofe in para
        .orphan_field_ends
        .iter()
        .filter(|o| o.char_idx >= text_chars.len() && o.begin_ctrl_id != 0)
    {
        try_push_field_end_ctrl(
            &mut code_units,
            FieldEndMarker {
                ctrl_id: ofe.begin_ctrl_id,
                memo_index: ofe.memo_index,
                ..Default::default()
            },
            storage,
        )?;
        prev_end += 8;
    }

    // 마지막 문자 뒤(또는 텍스트가 없는 문단)의 제목 차례 표시.
    for m in para
        .title_marks
        .iter()
        .filter(|m| m.char_idx >= text_chars.len())
    {
        try_push_extended_ctrl(
            &mut code_units,
            0x0008,
            if m.ignore {
                tags::CTRL_TITLE_MARK_IGNORE_ON
            } else {
                tags::CTRL_TITLE_MARK_IGNORE_OFF
            },
            storage,
        )?;
        prev_end += 8;
    }

    while ctrl_idx < para.controls.len() {
        if emits_ctrl_header(&para.controls[ctrl_idx]) {
            if let Some(slots) = slots.as_deref_mut() {
                slots[ctrl_idx] = Some((prev_end, text_chars.len()));
            }
            let (ctrl_code, ctrl_id) = control_char_code_and_id(&para.controls[ctrl_idx]);
            try_push_extended_ctrl(&mut code_units, ctrl_code, ctrl_id, storage)?;
            prev_end += 8;
        }

        // 이 컨트롤(FIELD_BEGIN)에 대응하는 안내문 잔재 — 자기 FIELD_END 바로 앞.
        if let Some(residues) = trailing_residues.get(&ctrl_idx) {
            for &residue in residues {
                try_push_guide_residue(
                    &mut code_units,
                    &mut residue_shifts,
                    residue,
                    prev_end,
                    storage,
                )?;
            }
        }

        // 이 컨트롤(FIELD_BEGIN)에 대응하는 trailing FIELD_END 삽입
        if let Some(end_markers) = trailing_end_after_ctrl.remove(&ctrl_idx) {
            for marker in end_markers {
                trace_field_end(marker, prev_end, &mut ends);
                try_push_field_end_ctrl(&mut code_units, marker, storage)?;
                prev_end += 8;
            }
        }

        ctrl_idx += 1;
    }

    // 남은 trailing FIELD_END: 닫는 자리가 `controls` 범위를 벗어난 경우.
    // (닫는 자리가 본문 루프에서 이미 지나간 것은 위 [#9082] 에서 남은 컨트롤 앞에 닫았다)
    //
    // [#4402] 이 경로의 안내문 잔재는 의도적으로 되살리지 않는다 — 슬롯 위치 추정이
    // 이미 무너진 mismatch/퇴화 경로라 주입이 개선이라 단정할 수 없다는 #3545 의
    // HWPX 축 판단(`emit_guide_residue` 는 이 경로를 다루지 않는다)을 그대로 따른다.
    for end_markers in trailing_end_after_ctrl.values() {
        for &marker in end_markers {
            trace_field_end(marker, prev_end, &mut ends);
            try_push_field_end_ctrl(&mut code_units, marker, storage)?;
            prev_end += 8;
        }
    }

    // 문단 끝 마커
    storage.push(&mut code_units, 0x000D)?;

    // UTF-16LE 바이트로 변환
    let mut bytes = storage.vec(code_units.len().saturating_mul(2))?;
    for cu in &code_units {
        bytes.extend_from_slice(&cu.to_le_bytes());
    }
    storage.bytes(
        residue_shifts
            .len()
            .saturating_mul(std::mem::size_of::<GuideResidueShift>()),
    )?;
    residue_shifts.sort_by_key(|s| s.position);
    Ok(ParaTextResult {
        bytes,
        residue_shifts,
    })
}

/// [#4402] `PARA_CHAR_SHAPE` 에 되살린 안내문 잔재 폭을 반영해 `start_pos` 를 민다.
///
/// HWP5 의 char_shape 는 (HWPX 의 런별 `charPrIDRef` 와 달리) 문단 텍스트 버퍼 안 절대
/// UTF-16 위치를 가리키는 표다. `serialize_para_text` 가 삽입한 잔재 폭만큼 그 뒤 항목을
/// 밀어주지 않으면 이후 모든 서식 경계가 어긋난다.
///
/// 적재 시 삭제 수술(`document_core::commands::document`)은 (a) 삭제 범위 **안**의 경계를
/// 삭제 시작점(`u_start`)으로 접고 (b) 삭제 범위 **뒤**의 경계는 `u_start` 로 감산해 옮긴다 —
/// 둘 다 결과적으로 `u_start` 에 위치가 겹칠 수 있다(zero-width). `residue.char_shape_id` 는
/// 삭제 **전** 좌표에서 `u_start` 이하 마지막 항목(= 잔재 자신의 서식)을 가리키므로, 같은
/// 위치에 묶인 항목들 중 그 id 를 가진 것까지는 그대로 두고(잔재가 시작하는 지점) 그 뒤부터
/// 미는 것이 되돌리기의 역연산이다. 그 id 를 못 찾으면(잔재 자신의 항목이 `u_start` 보다
/// 앞에 있던 축퇴 경로) 묶음 전체가 삭제 범위 뒤에서 온 것으로 보고 첫 항목부터 민다.
fn try_shift_char_shapes_for_residues<S: crate::storage::Storage>(
    char_shapes: &[CharShapeRef],
    residue_shifts: &[GuideResidueShift],
    storage: &S,
) -> Result<Vec<CharShapeRef>, S::Error> {
    if residue_shifts.is_empty() {
        return storage.collect(char_shapes.iter().cloned());
    }
    let mut result = storage.vec(char_shapes.len())?;
    let mut shift: u32 = 0;
    let mut next = 0usize;
    let mut i = 0usize;
    while i < char_shapes.len() {
        while next < residue_shifts.len()
            && residue_shifts[next].position < char_shapes[i].start_pos
        {
            shift += residue_shifts[next].width;
            next += 1;
        }
        if next < residue_shifts.len() && residue_shifts[next].position == char_shapes[i].start_pos
        {
            let pos = char_shapes[i].start_pos;
            let mut j = i;
            while j < char_shapes.len() && char_shapes[j].start_pos == pos {
                j += 1;
            }
            let residue = &residue_shifts[next];
            let anchor = (i..j).find(|&k| char_shapes[k].char_shape_id == residue.char_shape_id);
            let shift_from = anchor.map(|a| a + 1).unwrap_or(i);
            for (k, cs) in char_shapes.iter().enumerate().take(j).skip(i) {
                let extra = if k < shift_from { 0 } else { residue.width };
                result.push(CharShapeRef {
                    start_pos: pos + shift + extra,
                    char_shape_id: cs.char_shape_id,
                });
            }
            shift += residue.width;
            next += 1;
            i = j;
            continue;
        }
        result.push(CharShapeRef {
            start_pos: char_shapes[i].start_pos + shift,
            char_shape_id: char_shapes[i].char_shape_id,
        });
        i += 1;
    }
    Ok(result)
}

/// PARA_CHAR_SHAPE 직렬화
///
/// 각 항목: start_pos(u32) + char_shape_id(u32) = 8바이트
fn serialize_para_char_shape(char_shapes: &[CharShapeRef]) -> Vec<u8> {
    plain_para_payload(ParaPayload::CharShapes(char_shapes))
}

fn write_serialize_para_char_shape<W: std::io::Write>(
    char_shapes: &[CharShapeRef],
    w: &mut ByteWriter<W>,
) -> std::io::Result<()> {
    for cs in char_shapes {
        w.write_u32(cs.start_pos)?;
        w.write_u32(cs.char_shape_id)?;
    }
    Ok(())
}

/// 본문 중간 빈 필드의 `(닫기 직전 컨트롤 번호, 종료 표지, 되살릴 안내문 잔재)`.
type EmptyFieldEnd<'a> = (
    usize,
    FieldEndMarker,
    Option<&'a crate::model::control::GuideResidue>,
);

/// `closed` 번 컨트롤 바로 뒤에서 닫히는 빈 필드의 FIELD_END 를 쓴다. `usize::MAX` 면 남은
/// 것을 모두 쓴다. [#4402] 안내문 잔재는 자기 FIELD_END 바로 앞에 되살린다 (HWPX
/// `emit_field_end_at` 과 동일 순서 — BEGIN 뒤, END 앞).
fn try_close_empty_fields<S: crate::storage::Storage>(
    pending: &mut Vec<EmptyFieldEnd<'_>>,
    closed: usize,
    code_units: &mut Vec<u16>,
    residue_shifts: &mut Vec<GuideResidueShift>,
    prev_end: &mut u32,
    ends: &mut Option<&mut [Option<u32>]>,
    storage: &S,
) -> Result<(), S::Error> {
    let mut result = Ok(());
    pending.retain(|&(close_after, marker, residue)| {
        if result.is_err() {
            return true;
        }
        if closed != usize::MAX && close_after != closed {
            return true;
        }
        result = (|| {
            if let Some(residue) = residue {
                try_push_guide_residue(code_units, residue_shifts, residue, *prev_end, storage)?;
            }
            trace_field_end(marker, *prev_end, ends);
            try_push_field_end_ctrl(code_units, marker, storage)?;
            *prev_end += 8;
            Ok(())
        })();
        result.is_err()
    });
    result
}

#[derive(Debug, Clone, Copy, Default)]
struct FieldEndMarker {
    ctrl_id: u32,
    memo_index: u32,
    trace_index: Option<usize>,
}

fn trace_field_end(marker: FieldEndMarker, pos: u32, ends: &mut Option<&mut [Option<u32>]>) {
    if let Some((ends, index)) = ends.as_deref_mut().zip(marker.trace_index) {
        ends[index] = Some(pos);
    }
}

fn field_end_marker(ctrl: &Control) -> FieldEndMarker {
    match ctrl {
        Control::Field(field)
            if field.field_type == crate::model::control::FieldType::Memo
                || field.command.starts_with("MEMO/") =>
        {
            FieldEndMarker {
                ctrl_id: tags::FIELD_MEMO,
                memo_index: field.memo_index_from_command(),
                trace_index: None,
            }
        }
        Control::Field(field) if field.ctrl_id == tags::FIELD_UNKNOWN => FieldEndMarker {
            ctrl_id: tags::revision_marker(&field.command).unwrap_or(field.ctrl_id),
            memo_index: field.memo_index,
            trace_index: None,
        },
        Control::Field(field) => FieldEndMarker {
            ctrl_id: field.ctrl_id,
            memo_index: 0,
            trace_index: None,
        },
        _ => FieldEndMarker::default(),
    }
}

fn push_field_end_ctrl(code_units: &mut Vec<u16>, marker: FieldEndMarker) {
    if marker.ctrl_id == tags::FIELD_MEMO {
        // Hancom writes MEMO field end with a distinct 8-code-unit marker:
        //   04 00 65 6d 25 00 01 ff ff 00 01 00 00 00 04 00
        // The sixth code unit is the memo index. Hard-coding `1` only
        // makes the first memo look correct and breaks later memo anchors.
        // The begin marker is still `%%me`; reusing that begin marker for
        // FIELD_END makes Hancom open the file but leaves memo visual styling
        // unapplied.
        code_units.extend_from_slice(&[
            0x0004,
            0x6d65,
            0x0025,
            0xff01,
            0x00ff,
            marker.memo_index as u16,
            0x0000,
            0x0004,
        ]);
    } else if tags::is_revision_marker(marker.ctrl_id) {
        // 교정부호 끝 표식은 시작 ID의 하위 세 바이트와 여섯 번째 단위의 순번을 쓴다.
        let start = code_units.len();
        push_extended_ctrl(code_units, 0x0004, marker.ctrl_id & 0x00ff_ffff);
        code_units[start + 5] = marker.memo_index as u16;
    } else {
        push_extended_ctrl(code_units, 0x0004, marker.ctrl_id);
    }
}

/// [#4677] 파일에 실을 수 있는 lineseg 만 남긴 슬라이스.
///
/// 두 가지를 잘라 낸다. 둘 다 한글 2022 가 본문을 통째로 버리게 만드는 값이다 — rhwp 는
/// 자기가 쓴 파일을 그대로 다시 읽으므로 `--verify` 로는 잡히지 않는다.
///
/// 1. **조판 전용 보강 줄**(`Paragraph::layout_only_fill_lines`) — 셀 저장 높이를 채우려고
///    끝에 덧붙인, 본문에 없는 줄. 한컴 정답지는 그 셀 문단에 줄을 하나만 쓴다.
/// 2. **PARA_TEXT 밖을 가리키는 줄** — HWP5 가 규정하지 않는 컨트롤(색인 표시 `idxm` 등)을
///    저장에서 떨구면 문단이 8 유닛씩 짧아지는데, 원본 HWPX 의 lineseg 는 그 컨트롤을 센
///    `textpos` 를 그대로 들고 있다.
///
/// 경계값 `text_start == char_count` 는 **정상**이다 — 한컴 자신이 빈 문단(`char_count=1`)에
/// 끝 마커를 가리키는 둘째 세그먼트(`text_start=1`, EMPTY_SEGMENT)를 쓴다(`hwpctl_API_v2.4.hwp`
/// 14곳). 그래서 판정은 `>` 다. 실제로 문제가 된 값은 훨씬 멀리 나간다(문단 길이 5 에
/// `text_start=10`, 37 에 40).
///
/// 첫 줄(`text_start == 0`)은 어떤 문단에도 있어야 하므로 전부 범위를 벗어나면 그대로 둔다
/// (문단 자체가 비정상이라는 뜻이며, 줄을 0 개로 만들면 다른 손상이 된다). 유효한 줄이
/// 하나라도 있으면 **접두부만** 남긴다 — 줄은 순서대로 이어져야 한다.
///
/// 경계는 `text_start == char_count` 를 **포함하지 않는다**. 한글이 직접 쓴 문서에 그 값이
/// 흔하기 때문이다 — 빈 문단(`char_count=1`, 줄 `[0, 1]`)과 개체만 있는 셀 문단
/// (`char_count=9`, 줄 `[0, 9]`)이 그렇고, 저장소 샘플 5건에서 40개 문단이 이 형태다.
/// 한글은 그 문서를 정상 개방하므로 끝 위치를 가리키는 줄은 버릴 값이 아니다. 오라클로
/// 본문 폐기를 확정한 값은 모두 끝을 **넘어선다**(`char_count=5` 에 `10`, `37` 에 `40`).
fn line_segs_within_text(line_segs: &[LineSeg], char_count: u32) -> &[LineSeg] {
    let in_range = line_segs_within_text_axis(line_segs, char_count);
    if in_range.is_empty() {
        line_segs
    } else {
        in_range
    }
}

/// [#5563] 문단 축을 넘어서지 않는 줄만 남긴 접두부.
///
/// 판정(`>` 경계·접두부만 남기는 이유)은 위 `line_segs_within_text` 주석이 정본이다.
/// HWP5 저장기와 HWPX 저장기가 **같은 규칙**을 써야 하므로 그 판정만 여기로 떼어
/// 둘이 공유한다 — HWPX 쪽은 조판 전용 보강 줄 계약(#4677)을 갖지 않으므로 축
/// 판정만 필요하다.
///
/// 첫 줄부터 범위 밖이면 빈 슬라이스를 돌려준다. 무엇을 할지는 호출부가 정한다 —
/// HWP5 는 원본을 그대로 두고(문단 자체가 비정상), HWPX 는 `linesegarray` 를 통째로
/// 생략해 한글이 스스로 조판하게 한다(#1380 과 같은 계약).
pub(crate) fn line_segs_within_text_axis(line_segs: &[LineSeg], char_count: u32) -> &[LineSeg] {
    let in_range = line_segs
        .iter()
        .position(|seg| seg.text_start > char_count)
        .unwrap_or(line_segs.len());
    &line_segs[..in_range]
}

/// PARA_LINE_SEG 직렬화
///
/// 각 항목: 36바이트 (u32 + i32×7 + u32)
fn serialize_para_line_seg(line_segs: &[LineSeg]) -> Vec<u8> {
    plain_para_payload(ParaPayload::LineSegs(line_segs))
}

fn write_serialize_para_line_seg<W: std::io::Write>(
    line_segs: &[LineSeg],
    w: &mut ByteWriter<W>,
) -> std::io::Result<()> {
    for seg in line_segs {
        w.write_u32(seg.text_start)?;
        w.write_i32(seg.vertical_pos)?;
        w.write_i32(seg.line_height)?;
        w.write_i32(seg.text_height)?;
        w.write_i32(seg.baseline_distance)?;
        w.write_i32(seg.line_spacing)?;
        w.write_i32(seg.column_start)?;
        w.write_i32(seg.segment_width)?;
        w.write_u32(seg.tag)?;
    }
    Ok(())
}

/// PARA_RANGE_TAG 직렬화
///
/// 각 항목: 12바이트 (u32 × 3)
fn serialize_para_range_tag(range_tags: &[RangeTag]) -> Vec<u8> {
    plain_para_payload(ParaPayload::RangeTags(range_tags))
}

fn write_serialize_para_range_tag<W: std::io::Write>(
    range_tags: &[RangeTag],
    w: &mut ByteWriter<W>,
) -> std::io::Result<()> {
    for rt in range_tags {
        w.write_u32(rt.start)?;
        w.write_u32(rt.end)?;
        w.write_u32(rt.tag)?;
    }
    Ok(())
}

fn should_serialize_figure_space_as_hwp_fixed_blank(para: &Paragraph) -> bool {
    const HWP5_AUTONUM_FWSPACE_TRAILING_TAG: u32 = 0x0100_0023;
    const HWP5_FIXED_WIDTH_SPACE_MASK: u32 = 1u32 << 0x001f;

    if !para
        .text
        .chars()
        .enumerate()
        .any(|(i, ch)| ch == '\u{2007}' && !para.literal_figure_spaces.contains(&i))
    {
        return false;
    }

    if para.control_mask & HWP5_FIXED_WIDTH_SPACE_MASK != 0 && para.text.contains('\u{2007}') {
        return true;
    }

    para.text.starts_with(" \u{2007}")
        && para
            .controls
            .iter()
            .any(|ctrl| matches!(ctrl, Control::AutoNumber(_)))
        && para
            .range_tags
            .iter()
            .any(|range_tag| range_tag.tag == HWP5_AUTONUM_FWSPACE_TRAILING_TAG)
}

/// 컨트롤에 대응하는 PARA_TEXT 내 제어 문자 코드와 ctrl_id를 반환
///
/// HWP 5.0 제어 문자 분류 (표 6):
///   0x0002: 구역/단 정의 (secd, cold)
///   0x000B: 표/그림/도형 (tbl, gso)
///   0x0010: 머리말/꼬리말 (head, foot)
///   0x0011: 각주/미주 (fn, en)
///   0x0012: 자동번호 (atno)
///   0x0015: 페이지 컨트롤/새 번호 (pgnp, pghi, nwno)
///   0x0016: 책갈피 (bokm)
///   0x0017: 덧말·글자겹침·숨은 설명 (tdut, tcps, tcmt) — [#5154] 실측
/// 이 컨트롤이 CTRL_HEADER 레코드를 만드는가.
///
/// [#4424] `serialize_control` 의 catch-all arm(`Hyperlink | Ruby | Unknown`)은
/// `ctrl_id == 0` 이면 CTRL_HEADER 를 아예 만들지 않는다. 그런데 PARA_TEXT 쪽은
/// 그것과 무관하게 확장 컨트롤 문자(0x000B)를 방출해 왔다.
///
/// HWP5 파서는 확장 컨트롤 문자를 셀 때마다 `controls[]` 인덱스를 하나 올리므로
/// (`parser/body_text.rs` 의 `is_extended_only_ctrl_char` 가 11 을 포함한다),
/// 짝 없는 문자 하나가 **뒤따르는 필드의 `field_ranges[].control_idx` 를 한 칸
/// 밀어 존재하지 않는 인덱스를 가리키게 만든다.**
///
/// 그래서 텍스트 쪽 방출 조건을 레코드 쪽과 정확히 같게 맞춘다. 문자를 내지 않으면
/// 컨트롤 자체는 잃지만(하이퍼링크는 HWP5 에 규정된 슬롯이 없다 — HWP5 파서는
/// `Control::Hyperlink` 를 만들지 않고 생성 지점이 HWP3 하나뿐이다), 짝짓기는
/// 깨지지 않는다. 슬롯을 발명하는 것보다 낫다.
///
/// `Control::Ruby` 는 같은 arm 이지만 규정된 ctrl_id(`tdut`)가 있어 방출을 막는 것이
/// 답이 아니다 — #4397 에서 따로 다룬다. 여기서는 건드리지 않는다.
fn emits_ctrl_header(ctrl: &Control) -> bool {
    // [#4677] 판정은 `Control::occupies_ctrl_char_slot` 하나에서만 나온다 — 합성 lineseg 의
    // `text_start` 를 계산하는 renderer 쪽이 같은 규칙을 봐야 오프셋이 어긋나지 않는다.
    ctrl.occupies_ctrl_char_slot()
}

fn control_char_code_and_id(ctrl: &Control) -> (u16, u32) {
    match ctrl {
        Control::SectionDef(_) => (0x0002, tags::CTRL_SECTION_DEF),
        Control::ColumnDef(_) => (0x0002, tags::CTRL_COLUMN_DEF),
        Control::Table(_) => (0x000B, tags::CTRL_TABLE),
        Control::Shape(_) => (0x000B, tags::CTRL_GEN_SHAPE),
        Control::Picture(_) => (0x000B, tags::CTRL_GEN_SHAPE),
        // [#5154] 숨은 설명은 한컴 원본에서 코드 **0x0017** 로 나간다. 0x000F 를 쓰면 한글이
        // 숨은 설명으로 인식하지 못해 텍스트 내보내기에서 `[숨은설명:시작]`/`[숨은설명:끝]`
        // 마커가 통째로 사라진다(`tcmt` CTRL_HEADER 개수는 그대로라 컨트롤 인구조사로는
        // 안 잡힌다). 한컴 정품 실측: `0x17` 출현 = `tcmt` CTRL_HEADER 수 × 2
        // (00464 1→2 · 03383 4→8 · 07505 2→4 · 08383 5→10 · 08382 36→72).
        // 확장 제어는 `[코드, id 2유닛, 예약 4유닛, 코드]` 라 코드가 두 번 나온다.
        Control::HiddenComment(_) => (0x0017, tags::CTRL_HIDDEN_COMMENT),
        Control::Header(_) => (0x0010, tags::CTRL_HEADER),
        Control::Footer(_) => (0x0010, tags::CTRL_FOOTER),
        Control::Footnote(_) => (0x0011, tags::CTRL_FOOTNOTE),
        Control::Endnote(_) => (0x0011, tags::CTRL_ENDNOTE),
        Control::AutoNumber(_) => (0x0012, tags::CTRL_AUTO_NUMBER),
        // Hancom HWP5 oracle files store `nwno` in the 0x0015 page-control
        // family. Serializing it as 0x0012 makes Hancom 2020 treat the first
        // section paragraph as damaged/modified around the page control chain.
        Control::NewNumber(_) => (0x0015, tags::CTRL_NEW_NUMBER),
        Control::PageNumberPos(_) => (0x0015, tags::CTRL_PAGE_NUM_POS),
        Control::PageNumCtrl(_) => (0x0015, tags::CTRL_PAGE_NUM_CTRL),
        Control::PageHide(_) => (0x0015, tags::CTRL_PAGE_HIDE),
        Control::Bookmark(_) => (0x0016, tags::CTRL_BOOKMARK),
        Control::IndexMark(_) => (0x0016, tags::CTRL_INDEX_MARK),
        Control::Hyperlink(_) => (0x000B, 0),
        // [#4677] 덧말은 한컴 원본에서 `17 00 74 75 64 74 …`(코드 0x0017 + 'tdut')로 나간다.
        // 종전엔 `(0x000B, 0)` — 개체 제어문자 자리에 **id 0** 을 써 놓고 짝이 되는
        // CTRL_HEADER 는 내지 않았다. 한글 2022 는 짝 없는 개체 제어문자를 만나면 본문을
        // 통째로 버린다(0자·1쪽). `CTRL_CHAR_OVERLAP` 상수는 이름과 달리 'tdut'(덧말)이다.
        Control::Ruby(_) => (0x0017, tags::CTRL_CHAR_OVERLAP),
        Control::CharOverlap(_) => (0x0017, tags::CTRL_TCPS),
        // Native MEMO의 CTRL_HEADER는 %unk여도 본문 FIELD_BEGIN은 %%me다.
        // 시작·종료 마커가 같은 메모 정체성을 소비해야 목록 번호와 연결된다.
        Control::Field(_) => (0x0003, field_end_marker(ctrl).ctrl_id),
        Control::Equation(_) => (0x000B, tags::CTRL_EQUATION),
        Control::Form(_) => (0x000B, tags::CTRL_FORM),
        Control::Unknown(u) => (0x000B, u.ctrl_id),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::control::{
        AutoNumber, Bookmark, Field, FieldType, Hyperlink, IndexMark, NewNumber, PageNumCtrl,
        PageStartsOn,
    };
    use crate::model::document::{Section, SectionDef};
    use crate::model::paragraph::{
        CharShapeRef, FieldRange, LineSeg, Paragraph, RangeTag, TitleMark,
    };
    use crate::parser::body_text::parse_body_text_section;

    /// 간단한 텍스트 문단 라운드트립
    #[test]
    fn test_roundtrip_simple_text() {
        let para = Paragraph {
            char_count: 6,
            text: "Hello".to_string(),
            char_offsets: vec![0, 1, 2, 3, 4],
            char_shapes: vec![CharShapeRef {
                start_pos: 0,
                char_shape_id: 0,
            }],
            line_segs: vec![LineSeg {
                text_start: 0,
                line_height: 400,
                text_height: 400,
                baseline_distance: 320,
                ..Default::default()
            }],
            ..Default::default()
        };

        let section = Section {
            paragraphs: vec![para],
            raw_stream: None,
            raw_provenance: None,
            ..Default::default()
        };

        let bytes = serialize_section(&section);
        let parsed = parse_body_text_section(&bytes).unwrap();

        assert_eq!(parsed.paragraphs.len(), 1);
        assert_eq!(parsed.paragraphs[0].text, "Hello");
        assert_eq!(parsed.paragraphs[0].char_offsets, vec![0, 1, 2, 3, 4]);
    }

    /// 쪽 번호 시작 쪽 라운드트립 — 세 값 모두 자기 자리로 돌아와야 한다.
    ///
    /// 열거 대응은 한글 2022 양방향 실측이다(06731 을 HWPX 로 저장 → 속성만 바꿔
    /// 다시 HWP5 로 저장, 각 17/17): 0=BOTH, 1=EVEN, 2=ODD.
    #[test]
    fn test_roundtrip_page_num_ctrl() {
        for want in [PageStartsOn::Both, PageStartsOn::Even, PageStartsOn::Odd] {
            let para = Paragraph {
                char_count: 9,
                controls: vec![Control::PageNumCtrl(PageNumCtrl {
                    page_starts_on: want,
                })],
                ..Default::default()
            };
            let section = Section {
                paragraphs: vec![para],
                raw_stream: None,
                raw_provenance: None,
                ..Default::default()
            };
            let parsed = parse_body_text_section(&serialize_section(&section)).unwrap();
            match &parsed.paragraphs[0].controls[0] {
                Control::PageNumCtrl(pnc) => assert_eq!(pnc.page_starts_on, want),
                other => panic!("PageNumCtrl 이 아니다: {other:?}"),
            }
        }
    }

    /// 규정 밖 값은 기본값(BOTH)으로 떨어뜨린다 — 열거 밖 값을 그대로 쓰면 한글이
    /// 쓰레기값으로 읽는다(#4756 FieldType 계열과 같은 계약).
    #[test]
    fn page_starts_on_rejects_values_outside_the_enum() {
        assert_eq!(PageStartsOn::from_hwp5(3), PageStartsOn::Both);
        assert_eq!(PageStartsOn::from_hwp5(u32::MAX), PageStartsOn::Both);
        assert_eq!(PageStartsOn::from_hwpx("SOMETHING"), PageStartsOn::Both);
        for v in [PageStartsOn::Both, PageStartsOn::Even, PageStartsOn::Odd] {
            assert_eq!(PageStartsOn::from_hwp5(v.to_hwp5()), v);
            assert_eq!(PageStartsOn::from_hwpx(v.as_hwpx()), v);
        }
    }

    /// 찾아보기 표식 라운드트립 — 키와 8유닛 자리가 함께 살아야 한다.
    ///
    /// arm 이 없으면 `Control::Unknown` 이 되고, HWPX 저장기가 슬롯으로는 세어 놓고
    /// XML 은 내지 않아 문단 축이 8유닛 짧아진다. 한글은 범위를 넘는 `textpos` 를
    /// 만나면 파일을 아예 열지 못한다(06926·07833·08051 실측).
    #[test]
    fn test_roundtrip_index_mark() {
        let para = Paragraph {
            // 글자 2 + 표식 8 + 끝 마커 1
            char_count: 11,
            text: "가나".to_string(),
            char_offsets: vec![0, 1],
            controls: vec![Control::IndexMark(IndexMark {
                first_key: "위로보상금과".to_string(),
                second_key: String::new(),
            })],
            ..Default::default()
        };
        let section = Section {
            paragraphs: vec![para],
            raw_stream: None,
            raw_provenance: None,
            ..Default::default()
        };
        let parsed = parse_body_text_section(&serialize_section(&section)).unwrap();
        let out = &parsed.paragraphs[0];

        assert_eq!(out.text, "가나");
        assert_eq!(
            out.controls.len(),
            1,
            "표식이 컨트롤로 남아야 한다: {:?}",
            out.controls
        );
        match &out.controls[0] {
            Control::IndexMark(im) => {
                assert_eq!(im.first_key, "위로보상금과");
                assert_eq!(im.second_key, "");
            }
            other => panic!("IndexMark 가 아니다: {other:?}"),
        }
        assert_eq!(
            out.control_mask & (1 << 0x0016),
            1 << 0x0016,
            "찾아보기 표식은 컨트롤 문자 0x16 을 쓴다"
        );
    }

    /// 두 키가 모두 있는 표식도 그대로 왕복한다.
    #[test]
    fn test_roundtrip_index_mark_with_second_key() {
        let para = Paragraph {
            char_count: 9,
            controls: vec![Control::IndexMark(IndexMark {
                first_key: "첫키".to_string(),
                second_key: "둘째키".to_string(),
            })],
            ..Default::default()
        };
        let section = Section {
            paragraphs: vec![para],
            raw_stream: None,
            raw_provenance: None,
            ..Default::default()
        };
        let parsed = parse_body_text_section(&serialize_section(&section)).unwrap();
        match &parsed.paragraphs[0].controls[0] {
            Control::IndexMark(im) => {
                assert_eq!(
                    (im.first_key.as_str(), im.second_key.as_str()),
                    ("첫키", "둘째키")
                );
            }
            other => panic!("IndexMark 가 아니다: {other:?}"),
        }
    }

    /// 제목 차례 표시 라운드트립 — 위치·`ignore` 값·8유닛 폭이 모두 살아야 한다.
    ///
    /// 이 표시를 흘리면 문단 축이 8유닛 짧아지고, 한글은 축이 어긋난 lineseg 를
    /// 만나면 본문을 통째로 버린다(10k 스윕 F-절단군 77문서·2,237개).
    #[test]
    fn test_roundtrip_title_mark() {
        let para = Paragraph {
            // 표시 8 + 글자 2 + 끝 마커 1
            char_count: 11,
            text: "가나".to_string(),
            char_offsets: vec![8, 9],
            title_marks: vec![TitleMark {
                char_idx: 0,
                ignore: true,
            }],
            char_shapes: vec![CharShapeRef {
                start_pos: 0,
                char_shape_id: 0,
            }],
            ..Default::default()
        };

        let section = Section {
            paragraphs: vec![para],
            raw_stream: None,
            raw_provenance: None,
            ..Default::default()
        };
        let parsed = parse_body_text_section(&serialize_section(&section)).unwrap();
        let out = &parsed.paragraphs[0];

        assert_eq!(out.text, "가나", "표시가 텍스트로 새면 안 된다");
        assert_eq!(
            out.title_marks,
            vec![TitleMark {
                char_idx: 0,
                ignore: true,
            }]
        );
        assert_eq!(out.char_offsets, vec![8, 9], "표시가 앞 8유닛을 점유한다");
        assert_eq!(out.char_count, 11);
        assert_eq!(
            out.control_mask & (1 << 0x0008),
            1 << 0x0008,
            "한컴 원본 실측(286/286)대로 control_mask 비트 8 을 세운다"
        );
    }

    /// `ignore="0"`(`Mign`)도 자기 ID 로 나가야 한다 — 두 fourcc 가 별개 컨트롤이다.
    #[test]
    fn test_roundtrip_title_mark_ignore_off() {
        let para = Paragraph {
            char_count: 10,
            text: "가".to_string(),
            char_offsets: vec![0],
            title_marks: vec![TitleMark {
                char_idx: 1,
                ignore: false,
            }],
            ..Default::default()
        };
        let section = Section {
            paragraphs: vec![para],
            raw_stream: None,
            raw_provenance: None,
            ..Default::default()
        };
        let parsed = parse_body_text_section(&serialize_section(&section)).unwrap();
        assert_eq!(
            parsed.paragraphs[0].title_marks,
            vec![TitleMark {
                char_idx: 1,
                ignore: false,
            }]
        );
    }

    /// 한글 텍스트 라운드트립
    #[test]
    fn test_roundtrip_korean_text() {
        let para = Paragraph {
            char_count: 10,
            text: "한글 테스트입니다.".to_string(),
            char_offsets: vec![0, 1, 2, 3, 4, 5, 6, 7, 8],
            char_shapes: vec![CharShapeRef {
                start_pos: 0,
                char_shape_id: 1,
            }],
            line_segs: vec![LineSeg {
                text_start: 0,
                ..Default::default()
            }],
            ..Default::default()
        };

        let section = Section {
            paragraphs: vec![para],
            raw_stream: None,
            raw_provenance: None,
            ..Default::default()
        };

        let bytes = serialize_section(&section);
        let parsed = parse_body_text_section(&bytes).unwrap();

        assert_eq!(parsed.paragraphs[0].text, "한글 테스트입니다.");
    }

    /// 탭 문자 포함 라운드트립
    #[test]
    fn test_roundtrip_with_tab() {
        let para = Paragraph {
            char_count: 4,
            text: "A\tB".to_string(),
            char_offsets: vec![0, 1, 9],
            char_shapes: vec![CharShapeRef {
                start_pos: 0,
                char_shape_id: 0,
            }],
            line_segs: vec![LineSeg {
                text_start: 0,
                ..Default::default()
            }],
            ..Default::default()
        };

        let section = Section {
            paragraphs: vec![para],
            raw_stream: None,
            raw_provenance: None,
            ..Default::default()
        };

        let bytes = serialize_section(&section);
        let parsed = parse_body_text_section(&bytes).unwrap();

        assert_eq!(parsed.paragraphs[0].text, "A\tB");
        assert_eq!(parsed.paragraphs[0].char_offsets, vec![0, 1, 9]);
    }

    /// 줄바꿈 포함 라운드트립
    #[test]
    fn test_roundtrip_with_linebreak() {
        let para = Paragraph {
            char_count: 4,
            text: "A\nB".to_string(),
            char_offsets: vec![0, 1, 2],
            char_shapes: vec![CharShapeRef {
                start_pos: 0,
                char_shape_id: 0,
            }],
            line_segs: vec![LineSeg {
                text_start: 0,
                ..Default::default()
            }],
            ..Default::default()
        };

        let section = Section {
            paragraphs: vec![para],
            raw_stream: None,
            raw_provenance: None,
            ..Default::default()
        };

        let bytes = serialize_section(&section);
        let parsed = parse_body_text_section(&bytes).unwrap();

        assert_eq!(parsed.paragraphs[0].text, "A\nB");
    }

    /// 빈 문단 직렬화
    #[test]
    fn test_serialize_empty_paragraph() {
        let para = Paragraph {
            char_count: 0,
            ..Default::default()
        };

        let section = Section {
            paragraphs: vec![para],
            raw_stream: None,
            raw_provenance: None,
            ..Default::default()
        };

        let bytes = serialize_section(&section);
        let parsed = parse_body_text_section(&bytes).unwrap();

        assert_eq!(parsed.paragraphs.len(), 1);
        assert!(parsed.paragraphs[0].text.is_empty());
    }

    /// 여러 문단 라운드트립
    #[test]
    fn test_roundtrip_multiple_paragraphs() {
        let para1 = Paragraph {
            char_count: 4,
            text: "ABC".to_string(),
            char_offsets: vec![0, 1, 2],
            char_shapes: vec![CharShapeRef {
                start_pos: 0,
                char_shape_id: 0,
            }],
            para_shape_id: 0,
            style_id: 0,
            line_segs: vec![LineSeg {
                text_start: 0,
                ..Default::default()
            }],
            ..Default::default()
        };

        let para2 = Paragraph {
            char_count: 4,
            text: "DEF".to_string(),
            char_offsets: vec![0, 1, 2],
            char_shapes: vec![CharShapeRef {
                start_pos: 0,
                char_shape_id: 1,
            }],
            para_shape_id: 1,
            style_id: 0,
            line_segs: vec![LineSeg {
                text_start: 0,
                ..Default::default()
            }],
            ..Default::default()
        };

        let section = Section {
            paragraphs: vec![para1, para2],
            raw_stream: None,
            raw_provenance: None,
            ..Default::default()
        };

        let bytes = serialize_section(&section);
        let parsed = parse_body_text_section(&bytes).unwrap();

        assert_eq!(parsed.paragraphs.len(), 2);
        assert_eq!(parsed.paragraphs[0].text, "ABC");
        assert_eq!(parsed.paragraphs[1].text, "DEF");
        assert_eq!(parsed.paragraphs[1].para_shape_id, 1);
    }

    /// PARA_CHAR_SHAPE 라운드트립
    #[test]
    fn test_roundtrip_char_shapes() {
        let para = Paragraph {
            char_count: 5,
            text: "ABCD".to_string(),
            char_offsets: vec![0, 1, 2, 3],
            char_shapes: vec![
                CharShapeRef {
                    start_pos: 0,
                    char_shape_id: 1,
                },
                CharShapeRef {
                    start_pos: 2,
                    char_shape_id: 3,
                },
            ],
            line_segs: vec![LineSeg {
                text_start: 0,
                ..Default::default()
            }],
            ..Default::default()
        };

        let section = Section {
            paragraphs: vec![para],
            raw_stream: None,
            raw_provenance: None,
            ..Default::default()
        };

        let bytes = serialize_section(&section);
        let parsed = parse_body_text_section(&bytes).unwrap();

        assert_eq!(parsed.paragraphs[0].char_shapes.len(), 2);
        assert_eq!(parsed.paragraphs[0].char_shapes[0].start_pos, 0);
        assert_eq!(parsed.paragraphs[0].char_shapes[0].char_shape_id, 1);
        assert_eq!(parsed.paragraphs[0].char_shapes[1].start_pos, 2);
        assert_eq!(parsed.paragraphs[0].char_shapes[1].char_shape_id, 3);
    }

    /// PARA_LINE_SEG 라운드트립
    #[test]
    fn test_roundtrip_line_segs() {
        dirty_text_partition_is_not_serialized_as_current_linesegs();
        let para = Paragraph {
            char_count: 3,
            text: "AB".to_string(),
            char_offsets: vec![0, 1],
            char_shapes: vec![CharShapeRef {
                start_pos: 0,
                char_shape_id: 0,
            }],
            line_segs: vec![LineSeg {
                text_start: 0,
                vertical_pos: 100,
                line_height: 500,
                text_height: 400,
                baseline_distance: 300,
                line_spacing: 200,
                column_start: 0,
                segment_width: 42000,
                tag: 0x01,
            }],
            ..Default::default()
        };

        let section = Section {
            paragraphs: vec![para],
            raw_stream: None,
            raw_provenance: None,
            ..Default::default()
        };

        let bytes = serialize_section(&section);
        let parsed = parse_body_text_section(&bytes).unwrap();

        assert_eq!(parsed.paragraphs[0].line_segs.len(), 1);
        let seg = &parsed.paragraphs[0].line_segs[0];
        assert_eq!(seg.vertical_pos, 100);
        assert_eq!(seg.line_height, 500);
        assert_eq!(seg.segment_width, 42000);
        assert!(seg.is_first_line_of_page());
    }

    fn dirty_text_partition_is_not_serialized_as_current_linesegs() {
        let mut para = Paragraph {
            char_count: 3,
            text: "AB".to_string(),
            char_offsets: vec![0, 1],
            char_shapes: vec![CharShapeRef {
                start_pos: 0,
                char_shape_id: 0,
            }],
            line_segs: vec![LineSeg {
                text_start: 0,
                line_height: 500,
                segment_width: 42_000,
                tag: LineSeg::TAG_SINGLE_SEGMENT_LINE,
                ..Default::default()
            }],
            ..Default::default()
        };
        para.insert_text_at(2, " moderately wider");
        para.invalidate_layout_inputs();
        assert!(para.stored_text_partition_is_dirty());

        let bytes = serialize_section(&Section {
            paragraphs: vec![para],
            raw_stream: None,
            raw_provenance: None,
            ..Default::default()
        });
        let parsed = parse_body_text_section(&bytes).unwrap();
        assert!(parsed.paragraphs[0].line_segs.is_empty());
    }

    /// [#4677] PARA_TEXT 밖을 가리키는 lineseg 는 파일에 나가지 않는다.
    ///
    /// 색인 표시(`idxm`)처럼 HWP5 저장에서 떨어지는 컨트롤이 있으면 문단이 8 유닛 짧아지는데,
    /// 원본 HWPX 의 lineseg 는 그 컨트롤을 센 `textpos` 를 그대로 들고 있다. 그 값을 그대로
    /// 쓰면 한글 2022 가 본문 전체를 버리고 빈 1쪽으로 연다.
    #[test]
    fn test_out_of_range_line_segs_are_not_serialized() {
        let para = Paragraph {
            char_count: 3,
            text: "AB".to_string(),
            char_offsets: vec![0, 1],
            char_shapes: vec![CharShapeRef {
                start_pos: 0,
                char_shape_id: 0,
            }],
            line_segs: vec![
                LineSeg {
                    text_start: 0,
                    line_height: 500,
                    ..Default::default()
                },
                // 떨어져 나간 8 유닛 컨트롤을 센 잔재 — "AB" + 문단끝 = 3 유닛보다 멀리 나간다.
                // (경계값 `text_start == char_count` 는 한컴도 쓰는 정상 값이라 남긴다.)
                LineSeg {
                    text_start: 10,
                    line_height: 500,
                    ..Default::default()
                },
            ],
            ..Default::default()
        };

        let section = Section {
            paragraphs: vec![para],
            raw_stream: None,
            raw_provenance: None,
            ..Default::default()
        };

        let bytes = serialize_section(&section);
        let parsed = parse_body_text_section(&bytes).unwrap();

        assert_eq!(
            parsed.paragraphs[0].line_segs.len(),
            1,
            "범위 밖 lineseg 는 레코드에서 제외된다"
        );
        assert_eq!(parsed.paragraphs[0].line_segs[0].text_start, 0);
    }

    /// [#4677] 끝 위치를 가리키는 lineseg 는 남는다 — 한글이 직접 쓰는 값이다.
    ///
    /// 빈 문단은 `char_count=1` 에 줄 `[0, 1]` 로 저장되는 일이 흔하다(저장소 샘플 5건에
    /// 40개 문단). 경계를 `>=` 로 잡으면 그 둘째 줄까지 잘려 평범한 문서를 편집·저장할
    /// 때마다 조판 정보가 사라진다 — 범위 밖 판정은 끝을 **넘어선** 값에만 걸어야 한다.
    #[test]
    fn test_line_seg_at_text_end_is_kept() {
        let para = Paragraph {
            char_count: 1,
            line_segs: vec![
                LineSeg {
                    text_start: 0,
                    line_height: 500,
                    ..Default::default()
                },
                // 끝 위치(= char_count)를 가리키는 줄 — 한글 원본에 실재한다.
                LineSeg {
                    text_start: 1,
                    line_height: 500,
                    ..Default::default()
                },
            ],
            ..Default::default()
        };

        let section = Section {
            paragraphs: vec![para],
            raw_stream: None,
            raw_provenance: None,
            ..Default::default()
        };

        let bytes = serialize_section(&section);
        let parsed = parse_body_text_section(&bytes).unwrap();

        assert_eq!(
            parsed.paragraphs[0].line_segs.len(),
            2,
            "끝 위치를 가리키는 줄은 범위 밖이 아니다"
        );
    }

    /// [#4677] PARA_TEXT 를 내보내지 않는 문단의 `char_count` 는 끝 마커 1 이다.
    ///
    /// HWPX 파서는 다단락 필드의 고아 `<hp:fieldEnd>` 를 8 유닛으로 세지만 HWP5 저장기에는
    /// 그 자리를 쓸 방법이 없다. 헤더만 9 를 주장하고 글자는 하나도 없는 문단이 되면
    /// 한글 2022 는 본문 전체를 버린다.
    #[test]
    fn test_char_count_without_para_text_is_normalized() {
        let para = Paragraph {
            char_count: 9, // 고아 fieldEnd 8 유닛 + 끝 마커
            text: String::new(),
            controls: Vec::new(),
            has_para_text: false,
            char_shapes: vec![CharShapeRef {
                start_pos: 0,
                char_shape_id: 0,
            }],
            ..Default::default()
        };

        let section = Section {
            paragraphs: vec![para],
            raw_stream: None,
            raw_provenance: None,
            ..Default::default()
        };

        let bytes = serialize_section(&section);
        let parsed = parse_body_text_section(&bytes).unwrap();

        assert_eq!(
            parsed.paragraphs[0].char_count, 1,
            "PARA_TEXT 없는 문단은 끝 마커 1 만 센다"
        );
    }

    /// [#4677] 조판 전용 보강 줄은 파일에 나가지 않는다.
    ///
    /// HWPX RowBreak 표 셀의 저장 높이를 채우려고 덧붙인 줄은 본문에 없는 줄이다. 한컴은
    /// 그 셀 문단에 줄을 하나만 쓰고, 두 줄짜리로 저장하면 본문 전체를 버린다.
    #[test]
    fn test_layout_only_fill_lines_are_not_serialized() {
        let para = Paragraph {
            char_count: 3,
            text: "AB".to_string(),
            char_offsets: vec![0, 1],
            char_shapes: vec![CharShapeRef {
                start_pos: 0,
                char_shape_id: 0,
            }],
            line_segs: vec![
                LineSeg {
                    text_start: 0,
                    line_height: 500,
                    ..Default::default()
                },
                // 셀 높이를 채우려고 덧붙인 줄 — 위치는 범위 안이지만 본문에 없는 줄이다.
                LineSeg {
                    text_start: 1,
                    line_height: 500,
                    ..Default::default()
                },
            ],
            layout_only_fill_lines: 1,
            ..Default::default()
        };

        let section = Section {
            paragraphs: vec![para],
            raw_stream: None,
            raw_provenance: None,
            ..Default::default()
        };

        let bytes = serialize_section(&section);
        let parsed = parse_body_text_section(&bytes).unwrap();

        assert_eq!(
            parsed.paragraphs[0].line_segs.len(),
            1,
            "조판 전용 보강 줄은 레코드에서 제외된다"
        );

        memo_tail_writes_no_root_paragraph();
    }

    fn memo_tail_writes_no_root_paragraph() {
        let paragraphs = [Paragraph::new_empty()];
        let memo_lists = [(1, paragraphs.as_slice())];
        let mut records = Vec::new();

        try_serialize_memo_tail(&memo_lists, &mut records, &crate::storage::Unbounded).unwrap();

        assert_eq!(records[0].tag_id, tags::HWPTAG_MEMO_LIST);
        assert!(
            records.iter().all(|record| record.level >= 1),
            "memo lists hang under the real last body paragraph"
        );
    }

    /// PARA_RANGE_TAG 라운드트립
    #[test]
    fn test_roundtrip_range_tags() {
        let para = Paragraph {
            char_count: 20,
            text: "ABCDEFGHIJKLMNOPQRS".to_string(),
            char_offsets: (0..19).collect(),
            char_shapes: vec![CharShapeRef {
                start_pos: 0,
                char_shape_id: 0,
            }],
            line_segs: vec![LineSeg {
                text_start: 0,
                ..Default::default()
            }],
            range_tags: vec![RangeTag {
                start: 5,
                end: 15,
                tag: 0x01000003,
            }],
            ..Default::default()
        };

        let section = Section {
            paragraphs: vec![para],
            raw_stream: None,
            raw_provenance: None,
            ..Default::default()
        };

        let bytes = serialize_section(&section);
        let parsed = parse_body_text_section(&bytes).unwrap();

        assert_eq!(parsed.paragraphs[0].range_tags.len(), 1);
        assert_eq!(parsed.paragraphs[0].range_tags[0].start, 5);
        assert_eq!(parsed.paragraphs[0].range_tags[0].end, 15);
        assert_eq!(parsed.paragraphs[0].range_tags[0].tag, 0x01000003);
    }

    #[test]
    fn test_plain_fixed_width_space_keeps_unicode_code_point() {
        let para = Paragraph {
            char_count: 2,
            text: "\u{2007}".to_string(),
            char_offsets: vec![0],
            ..Default::default()
        };

        let bytes = test_serialize_para_text(&para);

        assert_eq!(&bytes[0..2], &0x2007_u16.to_le_bytes());
    }

    #[test]
    fn test_autonum_range_tagged_fixed_width_space_serializes_as_hwp_control_code() {
        let para = Paragraph {
            char_count: 17,
            text: " \u{2007}(사회·문화)".to_string(),
            char_offsets: vec![0, 8, 9, 10, 11, 12, 13, 14, 15],
            controls: vec![Control::AutoNumber(AutoNumber::default())],
            range_tags: vec![RangeTag {
                start: 15,
                end: 16,
                tag: 0x0100_0023,
            }],
            ..Default::default()
        };

        let bytes = test_serialize_para_text(&para);

        assert_eq!(&bytes[16..18], &0x001F_u16.to_le_bytes());
    }

    #[test]
    fn test_control_mask_fixed_width_space_serializes_as_hwp_control_code() {
        let para = Paragraph {
            char_count: 10,
            control_mask: 1u32 << 0x001f,
            text: "사회탐구\u{2007}영역".to_string(),
            char_offsets: vec![0, 1, 2, 3, 4, 5, 6, 7, 8],
            ..Default::default()
        };

        let bytes = test_serialize_para_text(&para);

        assert_eq!(&bytes[8..10], &0x001F_u16.to_le_bytes());
        assert_ne!(compute_control_mask(&para) & (1u32 << 0x001f), 0);
    }

    /// [#1793] 묶음 빈칸(NBSP, U+00A0)의 **제어 표기 출처**는 코드 30(0x1E)으로
    /// 직렬화되어야 한다. 코드 24(0x18)는 하이픈이라 재파싱 시 '-' 로 손상된다.
    ///
    /// [#5174] 출처 신호(`control_mask` 비트 30)가 조건으로 붙었다 — 종전에는 무조건
    /// 코드 30 이었고, 그래서 리터럴 원본(111문서·2,131문단)이 제어로 승격됐다.
    #[test]
    fn test_nbsp_from_control_origin_serializes_as_code_30() {
        let para = Paragraph {
            char_count: 4,
            text: "가\u{00A0}나".to_string(),
            char_offsets: vec![0, 1, 2],
            control_mask: 1u32 << 0x001E,
            ..Default::default()
        };

        let bytes = test_serialize_para_text(&para);

        assert_eq!(&bytes[2..4], &0x001E_u16.to_le_bytes());
        assert_ne!(compute_control_mask(&para) & (1u32 << 0x001E), 0);
    }

    /// [#4895] 소프트 하이픈(U+00AD)은 코드 24(0x18)가 아니라 **리터럴 문자**로 나간다.
    ///
    /// #4776 이 표 7 의 코드 24 로 되돌렸다가 10k 전수에서 36경로가 깨졌다 —
    /// 한글 2022 는 0x18 을 텍스트로 복원하지 않아 저장본에서 글자가 사라진다.
    /// 한컴 원본 실측(00302)도 PARA_TEXT 에 `ad 00`(리터럴)을 담는다.
    #[test]
    fn test_soft_hyphen_serializes_as_literal_char() {
        let para = Paragraph {
            char_count: 4,
            text: "가\u{00AD}나".to_string(),
            char_offsets: vec![0, 1, 2],
            ..Default::default()
        };

        let bytes = test_serialize_para_text(&para);

        assert_eq!(&bytes[2..4], &0x00AD_u16.to_le_bytes());
    }

    /// [#4895] 리터럴 출처면 control_mask 비트 24 도 세우지 않는다.
    /// 한컴 원본(00302)의 PARA_HEADER 도 소프트 하이픈이 든 문단에서 mask 가 0 이다.
    #[test]
    fn test_soft_hyphen_does_not_set_control_mask_bit_24() {
        let para = Paragraph {
            char_count: 4,
            text: "가\u{00AD}나".to_string(),
            char_offsets: vec![0, 1, 2],
            ..Default::default()
        };

        assert_eq!(compute_control_mask(&para) & (1u32 << 0x0018), 0);
    }

    /// [#4895] 반대로 **제어 표기 원본**(control_mask 비트 24)은 코드 24 로 되돌린다 —
    /// 한글이 그 자리를 텍스트로 내지 않는 것까지가 원본의 동작이라, 리터럴로 바꾸면
    /// 원본에 없던 글자가 생긴다. 10k 코퍼스에 이런 원본이 10문서 있다.
    #[test]
    fn test_soft_hyphen_from_control_origin_stays_code_24() {
        let para = Paragraph {
            char_count: 4,
            control_mask: 1u32 << 0x0018,
            text: "가\u{00AD}나".to_string(),
            char_offsets: vec![0, 1, 2],
            ..Default::default()
        };

        let bytes = test_serialize_para_text(&para);

        assert_eq!(&bytes[2..4], &0x0018_u16.to_le_bytes());
        assert_ne!(compute_control_mask(&para) & (1u32 << 0x0018), 0);
    }

    /// [NBSP mask] PARA_HEADER `control_mask` 비트 30 과 PARA_TEXT 는 **항상 함께 움직인다.**
    ///
    /// [#5174] 종전에는 U+00A0 만 있으면 비트를 세웠는데, 출처가 리터럴이면 PARA_TEXT 에
    /// 제어코드가 없으므로 헤더가 있지도 않은 제어문자를 주장하게 된다. 이제 두 출처
    /// 모두에서 짝이 맞는지 본다 — 한컴 원본 실측에서도 비트 30 은 제어코드 존재와
    /// 5,553/5,553(100%) 일치했다.
    #[test]
    fn test_nbsp_control_mask_bit_30_tracks_para_text() {
        for origin_is_control in [false, true] {
            let para = Paragraph {
                char_count: 4,
                text: "가\u{00A0}나".to_string(),
                char_offsets: vec![0, 1, 2],
                control_mask: if origin_is_control { 1u32 << 0x001E } else { 0 },
                ..Default::default()
            };
            let bytes = test_serialize_para_text(&para);
            let emitted_control = bytes[2..4] == 0x001E_u16.to_le_bytes();
            let mask_set = compute_control_mask(&para) & (1u32 << 0x001E) != 0;
            assert_eq!(
                emitted_control, origin_is_control,
                "PARA_TEXT 표기가 출처를 따라가야 한다"
            );
            assert_eq!(
                mask_set, emitted_control,
                "control_mask 비트 30 과 PARA_TEXT 제어코드는 함께 움직여야 한다"
            );
        }
    }

    /// 컨트롤 문자 코드 매핑 테스트
    #[test]
    fn test_control_char_code() {
        assert_eq!(
            control_char_code_and_id(&Control::SectionDef(Box::default())).0,
            0x0002
        );
        assert_eq!(
            control_char_code_and_id(&Control::AutoNumber(AutoNumber::default())).0,
            0x0012
        );
        assert_eq!(
            control_char_code_and_id(&Control::NewNumber(NewNumber::default())).0,
            0x0015
        );
    }

    // 한글 2024로 저장한 103674의 두 번째 LINE. 헤더는 %unk이지만 시작은 %%*L이다.
    #[test]
    fn revision_line_uses_distinct_text_markers() {
        let para = Paragraph {
            char_count: 2,
            text: "A".to_string(),
            char_offsets: vec![8],
            controls: vec![Control::Field(Field {
                field_type: FieldType::Unknown,
                ctrl_id: tags::FIELD_UNKNOWN,
                command: "$RevisionLine;".into(),
                memo_index: 2,
                ..Default::default()
            })],
            field_ranges: vec![crate::model::paragraph::FieldRange {
                end_char_idx: 1,
                ..Default::default()
            }],
            ..Default::default()
        };
        let bytes = test_serialize_para_text(&para);
        assert!(bytes.starts_with(&[3, 0, 0x4c, 0x2a, 0x25, 0x25]));
        let end = [4, 0, 0x4c, 0x2a, 0x25, 0, 0, 0, 0, 0, 2, 0, 0, 0, 4, 0];
        assert!(bytes.windows(end.len()).any(|w| w == end));
    }

    #[test]
    fn test_memo_field_end_uses_hancom_marker_tail() {
        let para = Paragraph {
            char_count: 2,
            text: "A".to_string(),
            char_offsets: vec![8],
            char_shapes: vec![CharShapeRef {
                start_pos: 0,
                char_shape_id: 0,
            }],
            controls: vec![Control::Field(Field {
                field_type: FieldType::Memo,
                ctrl_id: tags::FIELD_MEMO,
                command: "MEMO/65535/2/1517431184/31247371/user/\\;;".to_string(),
                memo_index: 2,
                ..Default::default()
            })],
            field_ranges: vec![crate::model::paragraph::FieldRange {
                start_char_idx: 0,
                end_char_idx: 1,
                control_idx: 0,
                ..Default::default()
            }],
            ..Default::default()
        };

        let bytes = test_serialize_para_text(&para);
        let expected_field_end = [
            0x04, 0x00, 0x65, 0x6d, 0x25, 0x00, 0x01, 0xff, 0xff, 0x00, 0x02, 0x00, 0x00, 0x00,
            0x04, 0x00,
        ];

        assert!(bytes
            .windows(expected_field_end.len())
            .any(|window| window == expected_field_end));
    }

    /// [#1795] FIELD_END 전용 갭(8 cu)을 다음 컨트롤(FIELD_BEGIN)이 선점하면
    /// 이후 char_offsets 가 시프트되어 lineseg text_start 매핑이 어긋난다.
    /// 필드 2개 문단에서 스트림 배치와 offsets 가 라운드트립 보존되는지 검증.
    #[test]
    fn test_field_end_gap_not_stolen_by_next_control() {
        let make_field = || {
            Control::Field(Field {
                field_type: FieldType::Hyperlink,
                ctrl_id: tags::FIELD_HYPERLINK,
                ..Default::default()
            })
        };
        let para = Paragraph {
            char_count: 38,
            text: "ab cd".to_string(),
            // [FB0 0..8] a=8 b=9 [FE0 10..18] ' '=18 [FB1 19..27] c=27 d=28 [FE1] 0x0D
            char_offsets: vec![8, 9, 18, 27, 28],
            char_shapes: vec![CharShapeRef {
                start_pos: 0,
                char_shape_id: 0,
            }],
            line_segs: vec![LineSeg {
                text_start: 0,
                ..Default::default()
            }],
            controls: vec![make_field(), make_field()],
            field_ranges: vec![
                crate::model::paragraph::FieldRange {
                    start_char_idx: 0,
                    end_char_idx: 2,
                    control_idx: 0,
                    ..Default::default()
                },
                crate::model::paragraph::FieldRange {
                    start_char_idx: 3,
                    end_char_idx: 5,
                    control_idx: 1,
                    ..Default::default()
                },
            ],
            ..Default::default()
        };

        let section = Section {
            paragraphs: vec![para],
            raw_stream: None,
            raw_provenance: None,
            ..Default::default()
        };

        let bytes = serialize_section(&section);
        let parsed = parse_body_text_section(&bytes).unwrap();

        assert_eq!(parsed.paragraphs.len(), 1);
        let p = &parsed.paragraphs[0];
        assert_eq!(p.text, "ab cd");
        assert_eq!(
            p.char_offsets,
            vec![8, 9, 18, 27, 28],
            "FIELD_END 갭 선점으로 char_offsets 가 시프트되면 안 된다"
        );
        assert_eq!(p.field_ranges.len(), 2);
        assert_eq!(
            p.field_ranges[1].start_char_idx, 3,
            "두 번째 필드 범위가 앞으로 당겨지면 안 된다"
        );
        assert_eq!(p.field_ranges[1].end_char_idx, 5);
    }

    /// 확장 컨트롤 포함 문단 라운드트립
    #[test]
    fn test_roundtrip_with_section_def_control() {
        let sd = SectionDef {
            flags: 0,
            default_tab_spacing: 800,
            page_num: 1,
            ..Default::default()
        };

        let para = Paragraph {
            char_count: 4,
            text: "AB".to_string(),
            char_offsets: vec![0, 9], // 0~7 = secd 컨트롤, 8~8 gap? 아니, 0=A, 1~8=secd, 9=B
            char_shapes: vec![CharShapeRef {
                start_pos: 0,
                char_shape_id: 0,
            }],
            line_segs: vec![LineSeg {
                text_start: 0,
                ..Default::default()
            }],
            controls: vec![Control::SectionDef(Box::new(sd))],
            ..Default::default()
        };

        let section = Section {
            paragraphs: vec![para],
            raw_stream: None,
            raw_provenance: None,
            ..Default::default()
        };

        let bytes = serialize_section(&section);
        let parsed = parse_body_text_section(&bytes).unwrap();

        assert_eq!(parsed.paragraphs[0].text, "AB");
        // SectionDef 컨트롤이 파싱되어 section_def에 반영
        assert_eq!(parsed.section_def.default_tab_spacing, 800);
    }

    #[test]
    fn issue4680_serializer_fallback_shifts_all_leading_control_coordinates() {
        use crate::model::page::PageDef;

        let para = Paragraph {
            text: "AB".to_string(),
            char_offsets: vec![0, 1],
            char_shapes: vec![
                CharShapeRef {
                    start_pos: 0,
                    char_shape_id: 1,
                },
                CharShapeRef {
                    start_pos: 1,
                    char_shape_id: 2,
                },
            ],
            range_tags: vec![RangeTag {
                start: 0,
                end: 1,
                tag: 0x0100_0003,
            }],
            line_segs: vec![
                LineSeg {
                    text_start: 0,
                    line_height: 500,
                    text_height: 400,
                    ..Default::default()
                },
                LineSeg {
                    text_start: 1,
                    line_height: 500,
                    text_height: 400,
                    ..Default::default()
                },
            ],
            controls: vec![Control::ColumnDef(Default::default())],
            ..Default::default()
        };
        let section = Section {
            section_def: SectionDef {
                page_def: PageDef {
                    width: 59528,
                    height: 84188,
                    ..Default::default()
                },
                ..Default::default()
            },
            paragraphs: vec![para],
            trailing_lists: None,
            raw_stream: None,
            raw_provenance: None,
        };

        let bytes = serialize_section(&section);
        let parsed = parse_body_text_section(&bytes).unwrap();
        let parsed_para = &parsed.paragraphs[0];

        assert_eq!(parsed_para.char_offsets, vec![16, 17]);
        assert_eq!(parsed_para.char_shapes[0].start_pos, 0);
        assert_eq!(parsed_para.char_shapes[1].start_pos, 17);
        assert_eq!(parsed_para.range_tags[0].start, 16);
        assert_eq!(parsed_para.range_tags[0].end, 17);
        assert_eq!(parsed_para.line_segs[0].text_start, 0);
        assert_eq!(parsed_para.line_segs[1].text_start, 17);
    }

    /// #4424: `Control::Hyperlink` 는 `control_char_code_and_id` 에서 `(0x000B, 0)` 이라
    /// PARA_TEXT 에 확장 컨트롤 문자 0x000B 만 남기고 CTRL_HEADER 레코드는 만들지 않는다.
    ///
    /// 파서(`parse_para_text`)는 확장 컨트롤 문자를 만날 때마다 `ctrl_idx` 를 올려
    /// `controls[]` 와 위치를 1:1로 맞춘다(`is_extended_only_ctrl_char` 가 11 을 포함).
    /// 짝 없는 0x000B 하나가 그 카운터를 한 칸 올려버리므로, **뒤따르는 필드의
    /// `field_ranges[].control_idx` 가 실제 `controls[]` 인덱스보다 하나 크게 잡힌다.**
    ///
    /// `controls` 벡터 자체는 CTRL_HEADER 레코드 순서로 따로 만들어지므로 멀쩡하다 —
    /// 어긋나는 것은 위치↔인덱스 매핑이고, 그 매핑을 `wasm_api` 의 필드 조회들이 쓴다.
    #[test]
    fn test_hyperlink_does_not_shift_following_field_control_idx() {
        let para = Paragraph {
            // 'A'(1) + Hyperlink(1) + FIELD_BEGIN(1) + 'B'(1) + FIELD_END(1) + 문단끝(1)
            char_count: 6,
            text: "AB".to_string(),
            char_offsets: vec![0, 10],
            char_shapes: vec![CharShapeRef {
                start_pos: 0,
                char_shape_id: 0,
            }],
            line_segs: vec![LineSeg {
                text_start: 0,
                ..Default::default()
            }],
            controls: vec![
                Control::Hyperlink(Hyperlink {
                    url: String::new(),
                    text: String::new(),
                }),
                Control::Field(Field {
                    field_type: FieldType::ClickHere,
                    ctrl_id: crate::parser::tags::FIELD_CLICKHERE,
                    ..Default::default()
                }),
            ],
            field_ranges: vec![FieldRange {
                start_char_idx: 1,
                end_char_idx: 2,
                control_idx: 1,
                end_field_id: 0,
                inner_slot_count: 0,
            }],
            ..Default::default()
        };

        let section = Section {
            paragraphs: vec![para],
            raw_stream: None,
            raw_provenance: None,
            ..Default::default()
        };

        let bytes = serialize_section(&section);
        let parsed = parse_body_text_section(&bytes).unwrap();
        let p = &parsed.paragraphs[0];

        // 하이퍼링크는 레코드가 없으니 controls 에는 필드 하나만 남는다 (손실은 이 테스트의
        // 관심사가 아니다 — 소실 자체는 #4397/#4424 본문에서 따로 다룬다).

        assert_eq!(
            p.controls.len(),
            1,
            "하이퍼링크는 레코드가 없으니 controls 에는 필드 하나만 남는다"
        );
        assert!(
            matches!(p.controls[0], Control::Field(_)),
            "controls[0] 이 필드여야 한다: {:?}",
            p.controls[0]
        );

        // 핵심 단언: 필드를 가리키는 인덱스가 실제 위치(0)여야 한다.
        assert_eq!(
            p.field_ranges.len(),
            1,
            "필드 범위가 하나 잡혀야 한다: {:?}",
            p.field_ranges
        );
        assert_eq!(
            p.field_ranges[0].control_idx, 0,
            "짝 없는 0x000B 가 ctrl_idx 를 밀어 필드 인덱스가 어긋났다 \
             (controls[{}] 는 존재하지 않는다)",
            p.field_ranges[0].control_idx
        );
    }

    /// 단 나누기 종류 라운드트립
    #[test]
    fn test_roundtrip_break_type() {
        let para = Paragraph {
            char_count: 2,
            text: "A".to_string(),
            char_offsets: vec![0],
            column_type: ColumnBreakType::Page,
            char_shapes: vec![CharShapeRef {
                start_pos: 0,
                char_shape_id: 0,
            }],
            line_segs: vec![LineSeg {
                text_start: 0,
                ..Default::default()
            }],
            ..Default::default()
        };

        let section = Section {
            paragraphs: vec![para],
            raw_stream: None,
            raw_provenance: None,
            ..Default::default()
        };

        let bytes = serialize_section(&section);
        let parsed = parse_body_text_section(&bytes).unwrap();

        assert_eq!(parsed.paragraphs[0].column_type, ColumnBreakType::Page);
    }
}
