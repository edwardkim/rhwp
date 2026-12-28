//! header.xml 파싱 — HWPX 문서 메타데이터를 DocInfo로 변환
//!
//! header.xml은 글꼴, 글자모양, 문단모양, 스타일, 테두리/배경 등
//! 문서 전체에서 참조하는 리소스 테이블을 포함한다.

use quick_xml::events::{BytesStart, BytesText, Event};
use quick_xml::Reader;

use crate::model::document::{DocInfo, DocProperties, LinkInheritance, RawRecord};
use crate::model::document_compatibility::CompatibilityTarget;
use crate::model::style::*;
use crate::parser::tags;
use crate::serializer::hwpx::char_shape_tables::{line_shape_id, underline_type_from_hwpx};

use super::utils::{
    attr_str, local_name, parse_bool, parse_color, parse_fill_alpha_byte, parse_gradient_type,
    parse_hatch_style, parse_i16, parse_i32, parse_i8, parse_u16, parse_u32, parse_u8,
    skip_element,
};
use super::HwpxError;

/// 리소스 테이블(charShapes/paraShapes 등)의 `id` 속성 상한.
///
/// [#4281] `id` 는 XML 텍스트에서 `parse_u32`로 그대로 온 값이라, 상한 없이
/// `resize_with(id + 1, ..)` 하면 `id="2000000000"` 같은 몇 바이트짜리 속성이
/// 240GB 할당 시도로 이어져 `handle_alloc_error` → abort 로 프로세스가 죽는다.
/// 같은 패턴이 HML 리소스 테이블(`FONT`/`CHARSHAPE`/`PARASHAPE`/...)에서 이미
/// `#2743`으로 발견·수정됐다(`HmlLimits::max_resource_id`, 기본값도 65,535).
/// 정상 문서의 리소스 테이블 길이는 이 상한에 전혀 근접하지 않는다.
const MAX_RESOURCE_ID: usize = 65_535;

/// `values[index] = value`를 상한 내에서만 수행한다. 초과 시 아무것도
/// 할당하지 않고 `false`를 반환한다 — 호출부는 해당 리소스를 건너뛴다.
fn set_indexed<T: Default>(values: &mut Vec<T>, index: usize, value: T) -> bool {
    if index > MAX_RESOURCE_ID {
        return false;
    }
    if values.len() <= index {
        values.resize_with(index + 1, T::default);
    }
    values[index] = value;
    true
}

/// header.xml의 `<hh:head version="X.Y">` 속성에서 hwpml 스키마 버전을 추출한다.
///
/// 이 값은 HWPML **스키마 버전**일 뿐 HWP3→HWPX 변환 지표가 아니다. 네이티브 한글2022
/// HWPX 도 head version "1.4" 로 저장되므로 변환본 판별에 쓰면 안 된다(Task #1608 — 과거
/// Task #554 의 `== "1.4"` 판별은 오탐지로 제거됨). 현재 용도는 직렬화 무손실을 위한 원본
/// 버전 보존(`doc_info.hwpml_version`)뿐이다.
///
/// 본 함수는 헤더 root element 만 읽고 즉시 반환하므로 비용이 매우 낮다.
pub fn parse_hwpx_hwpml_version(xml: &str) -> Option<String> {
    parse_hwpx_head_attr(xml, b"version")
}

/// header.xml `<hh:head secCnt="N">` 가 선언한 구역 수.
///
/// 한/글은 패키지 spine 이 더 많은 구역 파일을 나열해도 이 값만큼의 앞 구역만
/// 읽는다(hwpx-02 대조 실험: secCnt 1→2 만 바꾸면 5→6쪽, container.rdf 에
/// section1 을 추가해도 secCnt=1 이면 5쪽). 속성이 없거나 정수가 아니면 `None`.
pub fn parse_hwpx_declared_section_count(xml: &str) -> Option<usize> {
    parse_hwpx_head_attr(xml, b"secCnt")?.trim().parse().ok()
}

fn parse_hwpx_head_attr(xml: &str, key: &[u8]) -> Option<String> {
    let mut reader = Reader::from_str(xml);
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e)) => {
                let name = e.name();
                if local_name(name.as_ref()) == b"head" {
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref().as_bytes() == key {
                            return Some(attr_str(&attr));
                        }
                    }
                    return None;
                }
            }
            Ok(Event::Eof) | Err(_) => return None,
            _ => {}
        }
        buf.clear();
    }
}

/// header.xml을 파싱하여 DocInfo와 DocProperties를 생성한다.
pub fn parse_hwpx_header(xml: &str) -> Result<(DocInfo, DocProperties), HwpxError> {
    parse_hwpx_header_with_plain_margin_units(xml, true).map(|(info, props, _)| (info, props))
}

/// 패키지 버전이 정한 평문 여백 단위를 헤더 소비자까지 전달한다.
pub(super) fn parse_hwpx_header_with_plain_margin_units(
    xml: &str,
    physical_plain_margin: bool,
) -> Result<(DocInfo, DocProperties, LinkInheritance), HwpxError> {
    let xml = &*super::namespaces::canonicalize_prefixes(xml);
    let mut link = LinkInheritance::default();
    let mut doc_info = DocInfo::default();
    let mut doc_props = DocProperties::default();

    let mut reader = Reader::from_str(xml);
    let mut buf = Vec::new();

    // 기본값: 7개 언어별 빈 글꼴 목록
    doc_info.font_faces = vec![Vec::new(); 7];

    // 현재 <fontface lang="..."> 컨텍스트 추적
    // HANGUL=0, LATIN=1, HANJA=2, JAPANESE=3, OTHER=4, SYMBOL=5, USER=6
    let mut current_font_group: usize = 0;

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => {
                let name = e.name();
                let local = local_name(name.as_ref());
                match local {
                    b"fontface" => {
                        // <hh:fontface lang="HANGUL"> → 언어 그룹 설정
                        for attr in e.attributes().flatten() {
                            if attr.key.as_ref().as_bytes() == b"lang" {
                                current_font_group = match attr_str(&attr).as_str() {
                                    "HANGUL" => 0,
                                    "LATIN" => 1,
                                    "HANJA" => 2,
                                    "JAPANESE" => 3,
                                    "OTHER" => 4,
                                    "SYMBOL" => 5,
                                    "USER" => 6,
                                    _ => 0,
                                };
                            }
                        }
                    }
                    b"beginNum" => parse_begin_num(e, &mut doc_props),
                    b"font" => {
                        parse_font(e, &mut reader, &mut doc_info, current_font_group, true)?;
                    }
                    b"charPr" => {
                        parse_char_shape(e, &mut reader, &mut doc_info)?;
                    }
                    b"paraPr" => {
                        parse_para_shape(e, &mut reader, &mut doc_info, physical_plain_margin)?;
                    }
                    b"style" => parse_style(e, &mut doc_info),
                    b"borderFill" => {
                        parse_border_fill(e, &mut reader, &mut doc_info, true)?;
                    }
                    b"tabPr" => {
                        parse_tab_def(e, &mut reader, &mut doc_info)?;
                    }
                    b"numbering" => {
                        parse_numbering(e, &mut reader, &mut doc_info, xml)?;
                    }
                    b"memoPr" => {
                        parse_memo_shape(e, &mut doc_info);
                    }
                    b"linkinfo" => {
                        link = parse_doc_option_linkinfo(e, &mut doc_info);
                    }
                    b"trackchageConfig" => parse_track_change_config(e, &mut doc_info),
                    // [Task #1058 후속] BULLET 누락 시 한컴이 default 글머리표를 본문
                    // paragraph 에 자동 부여. HWPX `<hh:bullet id="N" char="❏" useImage="0">`
                    // 4개 → HWP BULLET record 4개. 누락 시 일반 문단 시작 글머리표 부작용.
                    b"bullet" => {
                        let bullet = parse_bullet_hwpx(e, &mut reader, xml)?;
                        doc_info.bullets.push(bullet);
                    }
                    _ => {}
                }
            }
            Ok(Event::Empty(ref e)) => {
                let name = e.name();
                let local = local_name(name.as_ref());
                match local {
                    b"beginNum" => parse_begin_num(e, &mut doc_props),
                    b"font" => {
                        parse_font(e, &mut reader, &mut doc_info, current_font_group, false)?;
                    }
                    b"style" => parse_style(e, &mut doc_info),
                    b"borderFill" => {
                        // 자식이 없어도 다음 서식의 1-based 참조 번호를 유지한다.
                        parse_border_fill(e, &mut reader, &mut doc_info, false)?;
                    }
                    b"tabPr" => {
                        // 자기 닫힘 태그: 빈 TabDef만 push
                        let mut td = TabDef::default();
                        for attr in e.attributes().flatten() {
                            match attr.key.as_ref().as_bytes() {
                                b"autoTabLeft" => td.auto_tab_left = attr_str(&attr) == "1",
                                b"autoTabRight" => td.auto_tab_right = attr_str(&attr) == "1",
                                _ => {}
                            }
                        }
                        doc_info.tab_defs.push(td);
                    }
                    b"memoPr" => {
                        parse_memo_shape(e, &mut doc_info);
                    }
                    b"linkinfo" => {
                        link = parse_doc_option_linkinfo(e, &mut doc_info);
                    }
                    b"trackchageConfig" => parse_track_change_config(e, &mut doc_info),
                    _ => {}
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(HwpxError::XmlError(format!("header.xml: {}", e))),
            _ => {}
        }
        buf.clear();
    }

    doc_props.section_count = 1; // content.hpf에서 갱신됨

    // 문서 설정 tail(`</hh:refList>` ~ `</hh:head>`)을 원본 그대로 보존.
    // compatibleDocument/docOption/trackchageConfig 등은 본문과 무관한 전역
    // 설정이라 헤더 재생성 시 splice 로 무손실 복원한다.
    doc_info.hwpx_head_tail = extract_head_tail(xml);
    let (settings, depth) = doc_info
        .hwpx_head_tail
        .as_deref()
        .map_or((xml, 1), |tail| (tail, 0));
    let target = header_element(settings, depth, b"compatibleDocument")
        .and_then(|(node, _)| compatibility_target(&node));
    if let Some(data) = forbidden_word_record(settings, depth) {
        // 금칙 문자는 DOC_DATA의 자식이다. docOption이 없어도 한컴은 기본 묶음을 쓴다.
        if !doc_info
            .extra_records
            .iter()
            .any(|r| r.tag_id == tags::HWPTAG_DOC_DATA)
        {
            parse_doc_option_linkinfo(&BytesStart::new("hh:linkinfo"), &mut doc_info);
        }
        if let Some(record) = doc_info
            .extra_records
            .iter_mut()
            .find(|r| r.tag_id == tags::HWPTAG_FORBIDDEN_CHAR)
        {
            record.data = data;
        }
    }
    let track_change = doc_info
        .extra_records
        .iter()
        .position(|r| r.tag_id == tags::HWPTAG_TRACKCHANGE);
    if target.is_some() || track_change.is_some() {
        // linkinfo만 있는 구형 헤더도 한컴의 기본 호환 레코드 두 개를 생성한다.
        let before = track_change.unwrap_or(doc_info.extra_records.len());
        target
            .unwrap_or_default()
            .preset()
            .insert_hwpx_records(&mut doc_info, before);
    }
    doc_info.memo_properties_xml = extract_memo_properties(xml);

    Ok((doc_info, doc_props, link))
}

/// HWPX 헤더 원문에서 `<hh:memoProperties>...</hh:memoProperties>`
/// (또는 자기닫힘 `<hh:memoProperties .../>`) 블록을 그대로 추출한다.
/// `parse_memo_shape`가 만드는 HWPTAG_MEMO_SHAPE 바이너리는 hwpx→hwp5
/// 변환용 `extra_records`에만 쌓이고 HWPX 재직렬화 시 사용되지 않으므로,
/// hwpx→hwpx 라운드트립에서 memoPr(메모 모양 정의)이 통째로 사라지는 것을
/// 막기 위해 원문을 verbatim 보존한다.
fn extract_memo_properties(xml: &str) -> Option<String> {
    const OPEN: &str = "<hh:memoProperties";
    let start = xml.find(OPEN)?;
    let tail = &xml[start..];
    let first_close = tail.find('>')?;
    if tail.as_bytes()[first_close - 1] == b'/' {
        // 자기닫힘: <hh:memoProperties itemCnt="0"/>
        return Some(tail[..=first_close].to_string());
    }
    const CLOSE: &str = "</hh:memoProperties>";
    let end = tail.find(CLOSE)? + CLOSE.len();
    Some(tail[..end].to_string())
}

/// HWPX 헤더 문자열에서 `</hh:refList>` 닫는 태그와 `</hh:head>` 사이 구간을
/// 그대로 추출한다(빈 구간이면 `Some("")` — 원본에 설정이 없었음을 보존).
/// 두 경계 마커가 없으면(비-HWPX/HWP5 경로) `None` 을 돌려 하드코딩 폴백.
fn extract_head_tail(xml: &str) -> Option<String> {
    const REF_END: &str = "</hh:refList>";
    const HEAD_END: &str = "</hh:head>";
    let start = xml.find(REF_END)? + REF_END.len();
    let end = xml[start..].find(HEAD_END)? + start;
    Some(xml[start..end].to_string())
}

fn compatibility_target(node: &BytesStart<'_>) -> Option<CompatibilityTarget> {
    node.attributes()
        .flatten()
        .find(|a| a.key.as_ref() == "targetProgram")
        .and_then(|a| CompatibilityTarget::from_xml(&attr_str(&a)))
}

/// 대상 프로그램과 그 바로 아래 layoutCompatibility에 열거된 설정만 읽는다.
/// 명시적으로 비운 목록도 보존하며, 해석할 수 없는 목록을 일부만 옮기지 않는다.
pub(crate) fn explicit_layout(
    tail: &str,
) -> Option<crate::model::document_compatibility::DocumentCompatibility> {
    let (node, children) = header_element(tail, 0, b"compatibleDocument")?;
    let (_, flags) = header_element(&children, 0, b"layoutCompatibility")?;
    let mut layout = crate::model::document_compatibility::DocumentCompatibility {
        target: compatibility_target(&node)?,
        flags: [0; 5],
    };
    let mut reader = Reader::from_str(&flags);
    loop {
        let event = reader.read_event().ok()?;
        match &event {
            Event::Start(e) | Event::Empty(e) => {
                layout.set_xml_flag(local_name(e.name().as_ref()))?;
                if matches!(event, Event::Start(_))
                    && !reader.read_text(e.name()).ok()?.trim().is_empty()
                {
                    return None;
                }
            }
            Event::Comment(_) => {}
            Event::Text(t) if t.trim().is_empty() => {}
            Event::Eof => return Some(layout),
            _ => return None,
        }
    }
}

/// 한컴의 FORBIDDEN_CHAR는 UTF-16 코드 단위 수 네 개 뒤에 각 목록의 본문을 잇는다.
/// HWPX에서는 빈 목록도 한 칸(IAA=)으로 자리를 지킨다. itemCnt로 메모리를 예약하지 않는다.
fn forbidden_word_record(xml: &str, depth: usize) -> Option<Vec<u8>> {
    use base64::{engine::general_purpose::STANDARD, Engine as _};

    let (list, children) = header_element(xml, depth, b"forbiddenWordList")?;
    let mut reader = Reader::from_str(&children);
    let count = list
        .attributes()
        .flatten()
        .find(|a| a.key.as_ref() == "itemCnt")
        .and_then(|a| attr_str(&a).parse::<usize>().ok())?;
    let mut data = vec![0; 16];
    let mut index = 0;
    loop {
        match reader.read_event().ok()? {
            Event::Start(item) if local_name(item.name().as_ref()) == b"forbiddenWord" => {
                let text = reader.read_text(item.name()).ok()?;
                // HWP에 있는 네 자리까지만 옮긴다. 원본 HWPX 재저장에는 tail을 쓴다.
                if index < 4 {
                    let compact: String = text.split_ascii_whitespace().collect();
                    let bytes = STANDARD.decode(compact).ok()?;
                    if !bytes.len().is_multiple_of(2) {
                        return None;
                    }
                    if bytes != [b' ', 0] {
                        let units = u32::try_from(bytes.len() / 2).ok()?;
                        data[index * 4..index * 4 + 4].copy_from_slice(&units.to_le_bytes());
                        data.extend_from_slice(&bytes);
                    }
                }
                index += 1;
            }
            Event::Empty(item) if local_name(item.name().as_ref()) == b"forbiddenWord" => {
                index += 1
            }
            Event::Eof => return (index > 0 && index == count).then_some(data),
            Event::Comment(_) => {}
            Event::Text(t) if t.trim().is_empty() => {}
            _ => return None,
        }
    }
}

/// `<head>`의 직접 자식만 읽는다. 다른 요소의 문자열·주석·하위 동명 요소는 무관하다.
fn header_element<'a>(
    xml: &'a str,
    parent_depth: usize,
    name: &[u8],
) -> Option<(BytesStart<'a>, BytesText<'a>)> {
    let mut reader = Reader::from_str(xml);
    let mut depth = 0usize;
    loop {
        match reader.read_event().ok()? {
            Event::Start(node)
                if depth == parent_depth && local_name(node.name().as_ref()) == name =>
            {
                let children = reader.read_text(node.name()).ok()?;
                return Some((node, children));
            }
            Event::Empty(node)
                if depth == parent_depth && local_name(node.name().as_ref()) == name =>
            {
                return Some((node, BytesText::new("")));
            }
            Event::Start(_) => depth += 1,
            Event::End(_) => depth = depth.saturating_sub(1),
            Event::Eof => return None,
            _ => {}
        }
    }
}

/// HWPX에서 생성하는 인쇄 설정 레코드. 구버전 변환본 복원도 이 배치 전체를 확인한다.
pub(super) fn print_data(print_method: u32, overlap_size: u32) -> Vec<u8> {
    let mut data = Vec::with_capacity(80);
    data.extend_from_slice(&0x021c_u16.to_le_bytes());
    data.extend_from_slice(&1_u16.to_le_bytes());
    data.extend_from_slice(&0_u16.to_le_bytes());
    data.extend_from_slice(&0x0207_u16.to_le_bytes());
    data.extend_from_slice(&0x8000_u16.to_le_bytes());
    data.extend_from_slice(&0x0207_u16.to_le_bytes());
    data.extend_from_slice(&8_u16.to_le_bytes());
    data.extend_from_slice(&0_u16.to_le_bytes());

    let items = [
        (0x400a_u16, 0x0006_u16, 0_u32),
        (0x400e_u16, 0x0006_u16, 0_u32),
        (0x4006_u16, 0x0006_u16, print_method),
        (0x4010_u16, 0x0007_u16, overlap_size),
        (0x401a_u16, 0x0006_u16, 0_u32),
        (0x401d_u16, 0x0006_u16, 0_u32),
        (0x401f_u16, 0x0007_u16, 100_u32),
        (0x4020_u16, 0x0007_u16, 100_u32),
    ];

    for (item_id, item_type, value) in items {
        data.extend_from_slice(&item_id.to_le_bytes());
        data.extend_from_slice(&item_type.to_le_bytes());
        data.extend_from_slice(&value.to_le_bytes());
    }

    data
}

fn parse_doc_option_linkinfo(
    e: &quick_xml::events::BytesStart,
    doc_info: &mut DocInfo,
) -> LinkInheritance {
    let mut page_inherit = false;
    let mut footnote_inherit = false;

    for attr in e.attributes().flatten() {
        match attr.key.as_ref().as_bytes() {
            b"pageInherit" => page_inherit = parse_bool(&attr),
            b"footnoteInherit" => footnote_inherit = parse_bool(&attr),
            _ => {}
        }
    }

    // #10423: 이 두 DOC_DATA 항목은 PrintMethod와 OverlapSize이다.
    // 문서 연결의 번호 이어받기는 DocOptions/_LinkDoc에 별도로 기록한다.
    doc_info.extra_records.push(RawRecord {
        tag_id: tags::HWPTAG_DOC_DATA,
        level: 0,
        data: print_data(0, 0),
    });
    doc_info.extra_records.push(RawRecord {
        tag_id: tags::HWPTAG_FORBIDDEN_CHAR,
        level: 1,
        data: vec![0; 16],
    });

    let mut track_change = vec![0; 1032];
    track_change[..4].copy_from_slice(&56_u32.to_le_bytes());
    doc_info.extra_records.push(RawRecord {
        tag_id: tags::HWPTAG_TRACKCHANGE,
        level: 1,
        data: track_change,
    });
    LinkInheritance {
        page: page_inherit,
        footnote: footnote_inherit,
    }
}

/// `<hh:trackchageConfig flags>` 를 HWP5 `HWPTAG_TRACKCHANGE` 첫 `u32` 에 싣는다.
///
/// 레코드는 `parse_doc_option_linkinfo` 가 한컴 기본값(56)으로 먼저 만든다 — 헤더에서
/// `docOption` 이 `trackchageConfig` 앞에 온다. 한글 2024 는 HWPX 를 HWP 로 저장할 때 이
/// 값을 그대로 옮긴다(exam_social 의 flags 를 0·1·2·4·8·16·24·32·40·48·56·64 로 바꿔
/// 저장한 레코드가 모두 같은 값). 종전에는 56 을 고정해 `flags="0"` 문서가 HWP 저장에서
/// 56 으로 바뀌었다.
fn parse_track_change_config(e: &quick_xml::events::BytesStart, doc_info: &mut DocInfo) {
    let Some(flags) = e
        .attributes()
        .flatten()
        .find(|attr| attr.key.as_ref().as_bytes() == b"flags")
        .map(|attr| parse_u32(&attr))
    else {
        return;
    };
    if let Some(record) = doc_info
        .extra_records
        .iter_mut()
        .find(|r| r.tag_id == tags::HWPTAG_TRACKCHANGE)
    {
        if record.data.len() >= 4 {
            record.data[..4].copy_from_slice(&flags.to_le_bytes());
        }
    }
}

fn parse_memo_shape(e: &quick_xml::events::BytesStart, doc_info: &mut DocInfo) {
    use crate::model::memo_shape::MemoShape;
    let mut shape = MemoShape {
        width: 0,
        line_type: 0,
        line_width: 0,
        line_color: 0,
        fill_color: 0,
        active_color: 0,
        memo_type: 0,
    };

    for attr in e.attributes().flatten() {
        match attr.key.as_ref().as_bytes() {
            b"width" => shape.width = parse_u32(&attr),
            b"lineWidth" => shape.line_width = parse_u8(&attr),
            b"lineType" => shape.line_type = parse_memo_line_type(&attr_str(&attr)),
            b"lineColor" => shape.line_color = parse_color(&attr),
            b"fillColor" => shape.fill_color = parse_color(&attr),
            b"activeColor" => shape.active_color = parse_color(&attr),
            _ => {}
        }
    }

    doc_info.extra_records.push(RawRecord {
        tag_id: tags::HWPTAG_MEMO_SHAPE,
        level: 1,
        data: shape.to_record(),
    });
    doc_info.memo_shape_count = doc_info
        .extra_records
        .iter()
        .filter(|record| record.tag_id == tags::HWPTAG_MEMO_SHAPE)
        .count() as u32;
}

/// HWPX memoPr `lineType`의 HWP5 MEMO_SHAPE 값. OWPML 이름의 차례가 HWP 값이다
/// (0 NONE, 1 SOLID, 2 DOT, 3 DASH …, 한컴 12.30 저장본으로 확인, `model::memo_shape`).
fn parse_memo_line_type(value: &str) -> u8 {
    crate::model::memo_shape::line_type_from_name(value)
}

// ─── beginNum ───

fn parse_begin_num(e: &quick_xml::events::BytesStart, props: &mut DocProperties) {
    for attr in e.attributes().flatten() {
        match attr.key.as_ref().as_bytes() {
            b"page" => props.page_start_num = parse_u16(&attr),
            b"footnote" => props.footnote_start_num = parse_u16(&attr),
            b"endnote" => props.endnote_start_num = parse_u16(&attr),
            b"pic" => props.picture_start_num = parse_u16(&attr),
            b"tbl" => props.table_start_num = parse_u16(&attr),
            b"equation" => props.equation_start_num = parse_u16(&attr),
            _ => {}
        }
    }
}

// ─── Font ───

fn parse_font(
    e: &quick_xml::events::BytesStart,
    reader: &mut Reader<&[u8]>,
    doc_info: &mut DocInfo,
    font_group: usize,
    has_children: bool,
) -> Result<(), HwpxError> {
    let mut name = String::new();
    let mut font_type = 0u8;
    let mut is_embedded = false;
    let mut bin_item_id_ref = String::new();
    let mut type_info = None;
    let mut subst_font = None;

    for attr in e.attributes().flatten() {
        match attr.key.as_ref().as_bytes() {
            b"face" => name = attr_str(&attr),
            b"type" => {
                font_type = match attr_str(&attr).as_str() {
                    "TTF" => 1,
                    "HFT" => 2,
                    _ => 0,
                };
            }
            b"isEmbedded" => is_embedded = attr_str(&attr) == "1",
            b"binaryItemIDRef" => bin_item_id_ref = attr_str(&attr),
            _ => {}
        }
    }

    if has_children {
        let mut buf = Vec::new();
        loop {
            match reader.read_event_into(&mut buf) {
                Ok(Event::Empty(ref ce)) => match local_name(ce.name().as_ref()) {
                    b"typeInfo" => type_info = Some(parse_font_type_info(ce, &name, font_type)),
                    b"substFont" => subst_font = Some(parse_subst_font(ce)),
                    _ => {}
                },
                Ok(Event::Start(ref ce)) => {
                    if local_name(ce.name().as_ref()) == b"typeInfo" {
                        type_info = Some(parse_font_type_info(ce, &name, font_type));
                    } else {
                        let tag = local_name(ce.name().as_ref()).to_vec();
                        skip_element(reader, &tag)?;
                    }
                }
                Ok(Event::End(ref ce)) if local_name(ce.name().as_ref()) == b"font" => break,
                Ok(Event::Eof) => break,
                Err(e) => return Err(HwpxError::XmlError(e.to_string())),
                _ => {}
            }
            buf.clear();
        }
    }

    if !name.is_empty() {
        let default_name = hwp5_default_font_name(&name).map(str::to_string);
        let font = Font {
            name,
            alt_type: font_type,
            is_embedded,
            bin_item_id_ref,
            resolved_bin_data_id: None,
            type_info,
            default_name,
            subst_font,
            ..Default::default()
        };
        // fontface lang 컨텍스트에 따라 해당 언어 그룹에 추가
        if font_group < doc_info.font_faces.len() {
            doc_info.font_faces[font_group].push(font);
        }
    }

    Ok(())
}

fn parse_font_type_info(
    e: &quick_xml::events::BytesStart,
    font_name: &str,
    font_type: u8,
) -> [u8; 10] {
    let mut info = [0u8; 10];
    info[1] = synthesize_serif_type(font_name, font_type);

    for attr in e.attributes().flatten() {
        let value = attr_str(&attr);
        match attr.key.as_ref().as_bytes() {
            b"familyType" => info[0] = font_family_type_to_u8(&value),
            b"weight" => info[2] = value.parse::<u8>().unwrap_or(0),
            b"proportion" => info[3] = value.parse::<u8>().unwrap_or(0),
            b"contrast" => info[4] = value.parse::<u8>().unwrap_or(0),
            b"strokeVariation" => info[5] = value.parse::<u8>().unwrap_or(0),
            b"armStyle" => info[6] = value.parse::<u8>().unwrap_or(0),
            b"letterform" => info[7] = value.parse::<u8>().unwrap_or(0),
            b"midline" => info[8] = value.parse::<u8>().unwrap_or(0),
            b"xHeight" => info[9] = value.parse::<u8>().unwrap_or(0),
            _ => {}
        }
    }

    info
}

/// `<hh:substFont face="…" type="…" isEmbedded="…" binaryItemIDRef="…"/>` 4개
/// 속성을 보존한다. 부모 `<hh:font>` 와 별개의 type/임베드 정보를 가질 수 있다.
fn parse_subst_font(e: &quick_xml::events::BytesStart) -> SubstFont {
    let mut sf = SubstFont::default();
    for attr in e.attributes().flatten() {
        let value = attr_str(&attr);
        match attr.key.as_ref().as_bytes() {
            b"face" => sf.face = value,
            b"type" => {
                sf.font_type = match value.as_str() {
                    "TTF" => 1,
                    "HFT" => 2,
                    _ => 0,
                };
            }
            b"isEmbedded" => sf.is_embedded = value == "1",
            b"binaryItemIDRef" => sf.bin_item_id_ref = value,
            _ => {}
        }
    }
    sf
}

fn font_family_type_to_u8(value: &str) -> u8 {
    match value {
        "FCAT_MYUNGJO" => 1,
        "FCAT_GOTHIC" => 2,
        "FCAT_SSERIF" => 3,
        "FCAT_BRUSHSCRIPT" => 4,
        "FCAT_DECORATIVE" => 5,
        "FCAT_NONRECTMJ" => 6,
        "FCAT_NONRECTGT" => 7,
        _ => 0,
    }
}

fn synthesize_serif_type(font_name: &str, font_type: u8) -> u8 {
    if font_type == 2 {
        return 0;
    }

    match font_name {
        "굴림" => 11,
        name if name.contains("바탕") || name.contains("명조") => 3,
        _ => 0,
    }
}

fn hwp5_default_font_name(name: &str) -> Option<&'static str> {
    match name {
        "굴림" => Some("Gulim"),
        "한컴바탕" => Some("Haansoft Batang"),
        "함초롬바탕" => Some("HCR Batang"),
        "함초롬돋움" => Some("HCR Dotum"),
        "신명 견명조" => Some("Sinmyeong Gyeonmyeongjo"),
        "신명 디나루" => Some("Sinmyeong Dinaru"),
        "신명 신그래픽" => Some("Sinmyeong Singraphic"),
        "신명 신명조" => Some("Sinmyeong Sinmyeongjo"),
        "신명 중고딕" => Some("Sinmyeong JungGothic"),
        "신명 중명조" => Some("Sinmyeong Jungmyeongjo"),
        "신명 태고딕" => Some("Sinmyeong TaeGothic"),
        "신명 태그래픽" => Some("Sinmyeong TaeGraphic"),
        "한양견명조" => Some("HY GyeonMyeongJo"),
        "한양신명조" => Some("HY ShinMyungJo"),
        "한양중고딕" => Some("HY JungGothic"),
        "명조" => Some("Myeongjo"),
        _ => None,
    }
}

// ─── CharShape ───

fn parse_char_shape(
    e: &quick_xml::events::BytesStart,
    reader: &mut Reader<&[u8]>,
    doc_info: &mut DocInfo,
) -> Result<(), HwpxError> {
    let mut cs = CharShape::default();
    let mut id: Option<usize> = None;

    for attr in e.attributes().flatten() {
        match attr.key.as_ref().as_bytes() {
            b"id" => id = Some(parse_u32(&attr) as usize),
            b"height" => cs.base_size = parse_i32(&attr),
            b"textColor" => cs.text_color = parse_color(&attr),
            b"shadeColor" => cs.shade_color = parse_color(&attr),
            b"useFontSpace" => cs.use_font_space = parse_bool(&attr),
            b"useKerning" => cs.kerning = parse_bool(&attr),
            // symMark(강조점): 방출측 sym_mark_str(cs.emphasis_dot)의 역함수로 파싱한다.
            // 종전엔 no-op 이라 강조점이 설정된 문서가 hwpx 재로드 시 NONE 으로 유실됐다.
            b"symMark" => {
                cs.emphasis_dot = match attr_str(&attr).as_str() {
                    "DOT_ABOVE" => 1,
                    "RING_ABOVE" => 2,
                    "TILDE" => 3,
                    "CARON" => 4,
                    "SIDE" => 5,
                    "COLON" => 6,
                    _ => 0, // NONE
                };
            }
            b"borderFillIDRef" => cs.border_fill_id = parse_u16(&attr),
            _ => {}
        }
    }

    // 자식 요소 파싱
    if !is_empty_event(e) {
        let mut buf = Vec::new();
        loop {
            match reader.read_event_into(&mut buf) {
                Ok(Event::Empty(ref ce)) | Ok(Event::Start(ref ce)) => {
                    let cname = ce.name();
                    let local = local_name(cname.as_ref());
                    match local {
                        b"fontRef" => {
                            for attr in ce.attributes().flatten() {
                                let val = parse_u16(&attr);
                                match attr.key.as_ref().as_bytes() {
                                    b"hangul" => cs.font_ids[0] = val,
                                    b"latin" => cs.font_ids[1] = val,
                                    b"hanja" => cs.font_ids[2] = val,
                                    b"japanese" => cs.font_ids[3] = val,
                                    b"other" => cs.font_ids[4] = val,
                                    b"symbol" => cs.font_ids[5] = val,
                                    b"user" => cs.font_ids[6] = val,
                                    _ => {}
                                }
                            }
                        }
                        b"ratio" => {
                            for attr in ce.attributes().flatten() {
                                let val = parse_u8(&attr);
                                match attr.key.as_ref().as_bytes() {
                                    b"hangul" => cs.ratios[0] = val,
                                    b"latin" => cs.ratios[1] = val,
                                    b"hanja" => cs.ratios[2] = val,
                                    b"japanese" => cs.ratios[3] = val,
                                    b"other" => cs.ratios[4] = val,
                                    b"symbol" => cs.ratios[5] = val,
                                    b"user" => cs.ratios[6] = val,
                                    _ => {}
                                }
                            }
                        }
                        b"spacing" => {
                            for attr in ce.attributes().flatten() {
                                let val = parse_i8(&attr);
                                match attr.key.as_ref().as_bytes() {
                                    b"hangul" => cs.spacings[0] = val,
                                    b"latin" => cs.spacings[1] = val,
                                    b"hanja" => cs.spacings[2] = val,
                                    b"japanese" => cs.spacings[3] = val,
                                    b"other" => cs.spacings[4] = val,
                                    b"symbol" => cs.spacings[5] = val,
                                    b"user" => cs.spacings[6] = val,
                                    _ => {}
                                }
                            }
                        }
                        b"relSz" => {
                            for attr in ce.attributes().flatten() {
                                let val = parse_u8(&attr);
                                match attr.key.as_ref().as_bytes() {
                                    b"hangul" => cs.relative_sizes[0] = val,
                                    b"latin" => cs.relative_sizes[1] = val,
                                    b"hanja" => cs.relative_sizes[2] = val,
                                    b"japanese" => cs.relative_sizes[3] = val,
                                    b"other" => cs.relative_sizes[4] = val,
                                    b"symbol" => cs.relative_sizes[5] = val,
                                    b"user" => cs.relative_sizes[6] = val,
                                    _ => {}
                                }
                            }
                        }
                        b"offset" => {
                            for attr in ce.attributes().flatten() {
                                let val = parse_i8(&attr);
                                match attr.key.as_ref().as_bytes() {
                                    b"hangul" => cs.char_offsets[0] = val,
                                    b"latin" => cs.char_offsets[1] = val,
                                    b"hanja" => cs.char_offsets[2] = val,
                                    b"japanese" => cs.char_offsets[3] = val,
                                    b"other" => cs.char_offsets[4] = val,
                                    b"symbol" => cs.char_offsets[5] = val,
                                    b"user" => cs.char_offsets[6] = val,
                                    _ => {}
                                }
                            }
                        }
                        b"bold" => cs.bold = true,
                        b"italic" => cs.italic = true,
                        b"underline" => {
                            let mut shape = Some(0);
                            for attr in ce.attributes().flatten() {
                                match attr.key.as_ref().as_bytes() {
                                    b"type" => {
                                        cs.underline_type =
                                            underline_type_from_hwpx(&attr_str(&attr))
                                    }
                                    b"color" => cs.underline_color = parse_color(&attr),
                                    b"shape" => shape = line_shape_id(&attr_str(&attr)),
                                    _ => {}
                                }
                            }
                            // NONE·3D는 CENTER와 함께 저장해도 가시 선이 아니다.
                            if let Some(id) = shape {
                                cs.underline_shape = id;
                            } else {
                                cs.underline_type = UnderlineType::None;
                            }
                        }
                        b"strikeout" => {
                            for attr in ce.attributes().flatten() {
                                match attr.key.as_ref().as_bytes() {
                                    b"shape" => {
                                        // 한/글은 비활성 취소선에 3D도 쓴다. 실제 선 13종만 켠다.
                                        let shape = line_shape_id(&attr_str(&attr));
                                        cs.strikethrough = shape.is_some();
                                        cs.strike_shape = shape.unwrap_or(0);
                                    }
                                    b"color" => cs.strike_color = parse_color(&attr),
                                    _ => {}
                                }
                            }
                        }
                        b"outline" => {
                            for attr in ce.attributes().flatten() {
                                if attr.key.as_ref().as_bytes() == b"type" {
                                    let val = attr_str(&attr);
                                    // [#2695] 외곽선 8종 (표 27 선 종류 앞 7개 + NONE).
                                    // HWP5 attr bits 8-10 (3비트) 과 1:1 대응하므로
                                    // 4~7 을 버리면 외곽선이 NONE 으로 소멸한다.
                                    cs.outline_type = match val.as_str() {
                                        "NONE" => 0,
                                        "SOLID" => 1,
                                        "DASH" => 2,
                                        "DOT" => 3,
                                        "DASH_DOT" => 4,
                                        "DASH_DOT_DOT" => 5,
                                        "LONG_DASH" => 6,
                                        "CIRCLE" => 7,
                                        _ => 0,
                                    };
                                }
                            }
                        }
                        b"shadow" => {
                            for attr in ce.attributes().flatten() {
                                match attr.key.as_ref().as_bytes() {
                                    b"type" => {
                                        let val = attr_str(&attr);
                                        // [#2695] HWP5 attr bits 11-12: 1=비연속(DROP,
                                        // offsetX/Y 사용), 2=연속(CONTINUOUS). 둘을 1 로
                                        // 합치면 HWP5 왕복에서 2 가 1 로 손상된다.
                                        cs.shadow_type = match val.as_str() {
                                            "NONE" => 0,
                                            "DROP" => 1,
                                            "CONTINUOUS" => 2,
                                            _ => 0,
                                        };
                                    }
                                    b"color" => cs.shadow_color = parse_color(&attr),
                                    b"offsetX" => cs.shadow_offset_x = parse_i8(&attr),
                                    b"offsetY" => cs.shadow_offset_y = parse_i8(&attr),
                                    _ => {}
                                }
                            }
                        }
                        b"emboss" => {
                            cs.attr |= 1 << 13;
                            cs.emboss = true;
                        }
                        b"engrave" => {
                            cs.attr |= 1 << 14;
                            cs.engrave = true;
                        }
                        b"supscript" => cs.superscript = true,
                        b"subscript" => cs.subscript = true,
                        _ => {}
                    }
                }
                Ok(Event::End(ref ee)) => {
                    let ename = ee.name();
                    if local_name(ename.as_ref()) == b"charPr" {
                        break;
                    }
                }
                Ok(Event::Eof) => break,
                Err(e) => return Err(HwpxError::XmlError(format!("charPr: {}", e))),
                _ => {}
            }
            buf.clear();
        }
    }

    // `id` 속성은 charPrIDRef 가 참조하는 실제 배열 인덱스다. XML 등장 순서를
    // 그대로 push 하면 id 가 등장 순서와 다르거나(재정렬) 중간이 비어 있을 때
    // (스타일 삭제 등) charPrIDRef 참조가 엉뚱한 CharShape 로 해석된다.
    // id 가 없는(비정상) 항목만 등장 순서 fallback 으로 push.
    match id {
        Some(idx) => {
            set_indexed(&mut doc_info.char_shapes, idx, cs);
        }
        None => doc_info.char_shapes.push(cs),
    }
    Ok(())
}

// ─── ParaShape ───

fn parse_para_shape(
    e: &quick_xml::events::BytesStart,
    reader: &mut Reader<&[u8]>,
    doc_info: &mut DocInfo,
    physical_plain_margin: bool,
) -> Result<(), HwpxError> {
    // `lineSpacing` 요소가 없는 paraPr 은 종전 0 이 그대로 남았다.
    // 0% 를 실값으로 존중하도록 고친 뒤(`compute_line_spacing_hwp`)로는 그 0 이
    // "advance 0" 으로 읽혀 줄이 겹친다 → 미지정은 HWP 기본 160% 로 채워 명시 0 과 가른다.
    // HWP5(`doc_info.rs`)·HML(`hml/reader.rs`)은 이미 `unwrap_or(160)` 으로 같은 계약이다.
    // 실제 요소가 있으면 아래 평문·switch 경로가 무조건 덮어쓰므로 기존 문서는 무영향.
    let mut ps = ParaShape {
        line_spacing: 160,
        line_spacing_type: crate::model::style::LineSpacingType::Percent,
        ..ParaShape::default()
    };
    // OWPML ParaShapeType의 snapToGrid 기본값은 true.
    ps.attr1 |= 1 << 8;
    let mut id: Option<usize> = None;

    for attr in e.attributes().flatten() {
        match attr.key.as_ref().as_bytes() {
            b"id" => id = Some(parse_u32(&attr) as usize),
            b"tabPrIDRef" => ps.tab_def_id = parse_u16(&attr),
            b"condense" => {
                let condense = parse_u32(&attr).min(75);
                ps.attr1 = (ps.attr1 & !(0x7f << 9)) | (condense << 9);
            }
            b"fontLineHeight" => {
                if parse_bool(&attr) {
                    ps.attr1 |= 1 << 22;
                } else {
                    ps.attr1 &= !(1 << 22);
                }
            }
            b"snapToGrid" => {
                if parse_bool(&attr) {
                    ps.attr1 |= 1 << 8;
                } else {
                    ps.attr1 &= !(1 << 8);
                }
            }
            b"checked" => {
                let bit = crate::model::style::PARA_ATTR2_CHECKED_BULLET;
                if parse_bool(&attr) {
                    ps.attr2 |= bit;
                } else {
                    ps.attr2 &= !bit;
                }
            }
            _ => {}
        }
    }

    let mut plain_line_spacing = false;
    if !is_empty_event(e) {
        let mut buf = Vec::new();
        loop {
            match reader.read_event_into(&mut buf) {
                Ok(Event::Empty(ref ce)) => {
                    if parse_para_shape_child(ce, &mut ps) == ParaShapeChildKind::LineSpacing {
                        plain_line_spacing = true;
                    }
                }
                Ok(Event::Start(ref ce)) => {
                    match parse_para_shape_child(ce, &mut ps) {
                        ParaShapeChildKind::Margin => {
                            // [#4898] switch 밖 평문 여백 — 원본 표기를 보존한다.
                            ps.hwpx_plain_para_margin = true;
                            ps.hwpx_plain_para_margin_physical = physical_plain_margin;
                            parse_para_shape_margin_children(reader, &mut ps)?;
                        }
                        ParaShapeChildKind::Switch => {
                            ps.hwpx_plain_para_margin = false;
                            // <switch>/<case>/<default> 네임스페이스 분기 처리
                            // HwpUnitChar case를 우선 적용, 없으면 default 사용
                            parse_para_shape_switch(reader, &mut ps, physical_plain_margin)?;
                        }
                        ParaShapeChildKind::LineSpacing => plain_line_spacing = true,
                        ParaShapeChildKind::Other => {}
                    }
                }
                Ok(Event::End(ref ee)) => {
                    let ename = ee.name();
                    if local_name(ename.as_ref()) == b"paraPr" {
                        break;
                    }
                }
                Ok(Event::Eof) => break,
                Err(e) => return Err(HwpxError::XmlError(format!("paraPr: {}", e))),
                _ => {}
            }
            buf.clear();
        }
    }

    // switch 밖 평문 `<hh:lineSpacing>` 의 고정·최소·여백 값은 평문 여백과 같은 단위 계약을 따른다.
    // 패키지 xmlVersion 1.4 이상은 물리 HWPUNIT 이라 공통 IR(2× 스케일)로 올리고, 이전 판본은
    // 저장 IR 값 그대로다. 웹한글기안기 인쇄 실측: 고정 2000 은 1.4 에서 20pt, 1.2 에서 10pt,
    // 여백 500 은 1.4 에서 5pt, 1.2 에서 2.5pt 를 띄운다(HWP5 저장값 4000 → 20pt 와 같은 IR).
    if plain_line_spacing
        && physical_plain_margin
        && ps.line_spacing_type != LineSpacingType::Percent
    {
        ps.line_spacing = ps.line_spacing.saturating_mul(2);
    }

    // [Task #1058 후속] line_spacing_v2 (UINT32, 5.0.2.5 이상) 보정.
    // HWPX 미명시 시 line_spacing (INT32) 값과 동기화 — 한컴 정답지의 모든 ParaShape 가
    // line_spacing_v2 보유.
    //
    // 주의: attr1 bit 7 강제 set 은 부작용 (정답지가 0 인 ParaShape (예: ps[5]) 까지
    // 한컴 default 와 다르게 만들어 글머리표 등 부정합 trigger). 본 본질은 Style record 의
    // lang_id 필드 (Task #1058 의 Style 정정) 영역.
    if ps.line_spacing_v2 == 0 {
        ps.line_spacing_v2 = ps.line_spacing as u32;
    }

    // `id` 속성은 paraPrIDRef 가 참조하는 실제 배열 인덱스다. charPr 과 동일한
    // 이유로 등장 순서 push 대신 id 로 배치한다.
    match id {
        Some(idx) => {
            set_indexed(&mut doc_info.para_shapes, idx, ps);
        }
        None => doc_info.para_shapes.push(ps),
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ParaShapeChildKind {
    Margin,
    Switch,
    LineSpacing,
    Other,
}

fn parse_para_shape_child(
    ce: &quick_xml::events::BytesStart,
    ps: &mut ParaShape,
) -> ParaShapeChildKind {
    let cname = ce.name();
    let local = local_name(cname.as_ref());
    match local {
        b"align" => {
            for attr in ce.attributes().flatten() {
                match attr.key.as_ref().as_bytes() {
                    b"horizontal" => ps.alignment = parse_alignment(&attr),
                    b"vertical" => {
                        ps.attr1 = (ps.attr1 & !(0x03 << 20))
                            | (parse_vertical_alignment_bits(&attr) << 20);
                    }
                    _ => {}
                }
            }
            ParaShapeChildKind::Other
        }
        b"heading" => {
            for attr in ce.attributes().flatten() {
                match attr.key.as_ref().as_bytes() {
                    b"type" => {
                        let val = attr_str(&attr);
                        ps.head_type = match val.as_str() {
                            "OUTLINE" => HeadType::Outline,
                            "NUMBER" | "NUMBERING" => HeadType::Number,
                            "BULLET" => HeadType::Bullet,
                            _ => HeadType::None,
                        };
                    }
                    b"idRef" => ps.numbering_id = parse_u16(&attr),
                    b"level" => ps.para_level = parse_u8(&attr),
                    _ => {}
                }
            }
            ParaShapeChildKind::Other
        }
        b"margin" => {
            parse_para_shape_margin_attrs(ce, ps);
            ParaShapeChildKind::Margin
        }
        b"lineSpacing" => {
            for attr in ce.attributes().flatten() {
                match attr.key.as_ref().as_bytes() {
                    b"type" => {
                        let val = attr_str(&attr);
                        ps.line_spacing_type = match val.as_str() {
                            "PERCENT" => LineSpacingType::Percent,
                            "FIXED" => LineSpacingType::Fixed,
                            // 방출측 line_spacing_type_str 은 SpaceOnly 를 "BETWEEN_LINES" 로
                            // 낸다. 이를 안 받으면 rhwp 가 저장한 SpaceOnly 줄간격이 재로드 시
                            // Percent 로 유실된다(_ => Percent). SPACEONLY/SPACE_ONLY 는 leniency 유지.
                            "SPACEONLY" | "SPACE_ONLY" | "BETWEEN_LINES" => {
                                LineSpacingType::SpaceOnly
                            }
                            "MINIMUM" | "AT_LEAST" => LineSpacingType::Minimum,
                            _ => LineSpacingType::Percent,
                        };
                    }
                    b"value" => ps.line_spacing = parse_i32(&attr),
                    _ => {}
                }
            }
            ParaShapeChildKind::LineSpacing
        }
        b"border" => {
            for attr in ce.attributes().flatten() {
                match attr.key.as_ref().as_bytes() {
                    b"borderFillIDRef" => ps.border_fill_id = parse_u16(&attr),
                    b"offsetLeft" => ps.border_spacing[0] = parse_i16(&attr),
                    b"offsetRight" => ps.border_spacing[1] = parse_i16(&attr),
                    b"offsetTop" => ps.border_spacing[2] = parse_i16(&attr),
                    b"offsetBottom" => ps.border_spacing[3] = parse_i16(&attr),
                    b"connect" => {
                        if parse_bool(&attr) {
                            ps.attr1 |= 1 << 28;
                        } else {
                            ps.attr1 &= !(1 << 28);
                        }
                    }
                    b"ignoreMargin" => {
                        if parse_bool(&attr) {
                            ps.attr1 |= 1 << 29;
                        } else {
                            ps.attr1 &= !(1 << 29);
                        }
                    }
                    _ => {}
                }
            }
            ParaShapeChildKind::Other
        }
        b"breakSetting" => {
            for attr in ce.attributes().flatten() {
                match attr.key.as_ref().as_bytes() {
                    b"breakLatinWord" => {
                        // 저장용 원문과 재개방 뒤 편집·조판이 읽는 속성 비트를 함께 복원한다.
                        let value = attr_str(&attr);
                        let unit = crate::model::style::latin_break_unit_from_hwpx(&value);
                        ps.attr1 = (ps.attr1 & !(0x03 << 5)) | (unit << 5);
                        ps.break_latin_word = Some(value);
                    }
                    b"breakNonLatinWord" => {
                        // HWP5 ParaShape attr1 bit 7: non-Latin line-break unit.
                        //
                        // Do not force this bit globally. Some Hancom-exported
                        // HWPX paraPr records require it (for example master-page
                        // page-number AutoNumber paragraphs), while other records
                        // explicitly do not. Preserve the HWPX contract only when
                        // the attribute says so.
                        let value = attr_str(&attr);
                        if value == "KEEP_WORD" {
                            ps.attr1 |= 1 << 7;
                        } else {
                            ps.attr1 &= !(1 << 7);
                        }
                    }
                    b"widowOrphan" => {
                        if parse_bool(&attr) {
                            ps.attr1 |= 1 << 16;
                        } else {
                            ps.attr1 &= !(1 << 16);
                        }
                    }
                    b"keepWithNext" => {
                        if parse_bool(&attr) {
                            ps.attr1 |= 1 << 17;
                        } else {
                            ps.attr1 &= !(1 << 17);
                        }
                    }
                    b"keepLines" => {
                        if parse_bool(&attr) {
                            ps.attr1 |= 1 << 18;
                        } else {
                            ps.attr1 &= !(1 << 18);
                        }
                    }
                    b"pageBreakBefore" => {
                        if parse_bool(&attr) {
                            ps.attr1 |= 1 << 19;
                        } else {
                            ps.attr1 &= !(1 << 19);
                        }
                    }
                    b"lineWrap" => {
                        // [#6875] 문단 "한 줄로 입력" — HWP5 ParaShape attr2 bits 0-1.
                        // 종전엔 읽지 않아 x2h·x2x 왕복에서 SQUEEZE 문단이 BREAK 로
                        // 굳고, 한/글이 그 문단을 여러 줄로 다시 나눠 쪽수가 갈렸다.
                        ps.attr2 = (ps.attr2 & !PARA_ATTR2_LINE_WRAP_MASK)
                            | para_line_wrap_bits(&attr_str(&attr));
                    }
                    _ => {}
                }
            }
            ParaShapeChildKind::Other
        }
        b"autoSpacing" => {
            // HWPX autoSpacing은 HWP ParaShape.attr1 bits 20..21이 아니다.
            // 해당 비트는 문단 세로 정렬이며, <align vertical="...">에서 채운다.
            // 한컴 HWP5의 자동 간격 정본은 attr2 bits 4/5다.
            for attr in ce.attributes().flatten() {
                match attr.key.as_ref().as_bytes() {
                    b"eAsianEng" => {
                        if parse_bool(&attr) {
                            ps.attr2 |= 1 << 4;
                        } else {
                            ps.attr2 &= !(1 << 4);
                        }
                    }
                    b"eAsianNum" => {
                        if parse_bool(&attr) {
                            ps.attr2 |= 1 << 5;
                        } else {
                            ps.attr2 &= !(1 << 5);
                        }
                    }
                    _ => {}
                }
            }
            ParaShapeChildKind::Other
        }
        b"switch" => ParaShapeChildKind::Switch,
        _ => ParaShapeChildKind::Other,
    }
}

fn parse_para_shape_margin_attrs(ce: &quick_xml::events::BytesStart, ps: &mut ParaShape) {
    for attr in ce.attributes().flatten() {
        match attr.key.as_ref().as_bytes() {
            b"left" => ps.margin_left = parse_i32(&attr),
            b"right" => ps.margin_right = parse_i32(&attr),
            b"indent" => ps.indent = parse_i32(&attr),
            b"prev" => ps.spacing_before = parse_i32(&attr),
            b"next" => ps.spacing_after = parse_i32(&attr),
            _ => {}
        }
    }
}

fn parse_para_shape_margin_value_child(ce: &quick_xml::events::BytesStart, ps: &mut ParaShape) {
    let cname = ce.name();
    let local = local_name(cname.as_ref());
    if !matches!(local, b"intent" | b"left" | b"right" | b"prev" | b"next") {
        return;
    }
    // 여백 값 요소는 core 네임스페이스(`hc:`)다. 한/글은 다른 접두어로 쓴 요소를 읽지
    // 않는다 — 옛 rhwp 저장본 `samples/hwpx/hwpx-02.hwpx` 는 `<hh:intent>` 로
    // 썼고, 한/글 2022 PDF 는 그 내어쓰기(-5184)를 적용하지 않는다(2쪽 `39.2억` 줄 x
    // 113.44 = 본문 왼쪽). 같은 파일의 접두어만 `hc:` 로 바꾸면 한/글이 148.00 으로
    // 내어 쓴다(engine 2020 대조 실험). 접두어가 없는 요소는 종전대로 읽는다.
    if let Some(prefix) = cname.prefix() {
        if prefix.into_inner() != "hc" {
            return;
        }
    }

    // 패키지 xmlVersion 1.4 이상에서만 평문 HWPUNIT은 물리 단위다.
    // 이전 버전은 한컴 HWP 저장본과 같은 IR 값이므로 확대하지 않는다.
    // 단위가 없는 이전 표기는 그대로 읽고, switch/default는 별도 왕복 계약을 따른다.
    let unit = ce
        .attributes()
        .flatten()
        .find_map(|attr| (attr.key.as_ref().as_bytes() == b"unit").then(|| attr_str(&attr)));
    for attr in ce.attributes().flatten() {
        if attr.key.as_ref().as_bytes() != b"value" {
            continue;
        }
        let raw = parse_i32(&attr);
        let value = match unit.as_deref() {
            Some("HWPUNIT") if ps.hwpx_plain_para_margin_physical => raw.saturating_mul(2),
            // IR 하위 비트는 CHAR/HWPUNIT 단위 선택을 보존한다.
            // CHAR의 물리 값은 렌더러가 문서 기본 스타일의 em으로 해소한다.
            Some("CHAR") if ps.hwpx_plain_para_margin_physical => {
                raw.saturating_mul(2).saturating_add(1)
            }
            _ => raw,
        };
        match local {
            b"intent" => ps.indent = value,
            b"left" => ps.margin_left = value,
            b"right" => ps.margin_right = value,
            b"prev" => ps.spacing_before = value,
            b"next" => ps.spacing_after = value,
            _ => {}
        }
    }
}

fn parse_para_shape_margin_children(
    reader: &mut Reader<&[u8]>,
    ps: &mut ParaShape,
) -> Result<(), HwpxError> {
    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Empty(ref ce)) | Ok(Event::Start(ref ce)) => {
                parse_para_shape_margin_value_child(ce, ps);
            }
            Ok(Event::End(ref ee)) => {
                let ename = ee.name();
                if local_name(ename.as_ref()) == b"margin" {
                    break;
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(HwpxError::XmlError(format!("paraPr margin: {}", e))),
            _ => {}
        }
        buf.clear();
    }
    Ok(())
}

/// 한/글이 8~10수준 문단 머리를 담는 `<hp:case>` 의 required-namespace.
pub(crate) const HWPML_2016_PARAGRAPH_NS: &str = "http://www.hancom.co.kr/hwpml/2016/paragraph";

/// `<switch>` 내부의 `<case>`/`<default>` 분기에서 margin, lineSpacing을 파싱.
/// HwpUnitChar 네임스페이스 case를 우선 적용한다.
fn parse_para_shape_switch(
    reader: &mut Reader<&[u8]>,
    ps: &mut ParaShape,
    physical_margin_units: bool,
) -> Result<(), HwpxError> {
    let mut buf = Vec::new();
    let mut in_hwpunitchar_case = false;
    let mut in_paragraph_case = false;
    let mut in_default = false;
    let mut found_case = false;
    // 한/글은 8~10수준 문단 머리를 2016 문단 네임스페이스 case 에만 두고 default 는 머리 없음이다.
    let mut found_heading_case = false;
    // default 값을 임시 저장 (case가 없을 때 폴백)
    let mut def_margin_left: Option<i32> = None;
    let mut def_margin_right: Option<i32> = None;
    let mut def_indent: Option<i32> = None;
    let mut def_prev: Option<i32> = None;
    let mut def_next: Option<i32> = None;
    let mut def_line_spacing_type: Option<LineSpacingType> = None;
    let mut def_line_spacing: Option<i32> = None;
    // 고정 줄간격의 정수 직렬화 정밀도는 여백의 CHAR/HWPUNIT 표지와 별개다.
    let mut case_line_spacing: Option<i32> = None;

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref ce)) => {
                let cname = ce.name();
                let local = local_name(cname.as_ref());
                match local {
                    b"case" => {
                        // required-namespace 속성 확인
                        let is_hwpunitchar = ce.attributes().flatten().any(|attr| {
                            let val = attr_str(&attr);
                            val.contains("HwpUnitChar")
                        });
                        if is_hwpunitchar {
                            in_hwpunitchar_case = true;
                        }
                        in_paragraph_case = ce
                            .attributes()
                            .flatten()
                            .any(|attr| attr_str(&attr) == HWPML_2016_PARAGRAPH_NS);
                    }
                    b"default" => {
                        in_default = true;
                    }
                    _ => {}
                }
            }
            Ok(Event::Empty(ref ce)) => {
                let cname = ce.name();
                let local = local_name(cname.as_ref());
                if local == b"heading" && (in_paragraph_case || (in_default && !found_heading_case))
                {
                    parse_para_shape_child(ce, ps);
                    found_heading_case |= in_paragraph_case;
                }
                if in_hwpunitchar_case || in_default {
                    match local {
                        b"margin" | b"intent" | b"left" | b"right" | b"prev" | b"next" => {
                            // margin 하위 요소들: <left value="..." />, <prev value="..." /> 등
                            let tag_name = local;
                            // [#6875] HwpUnitChar case의 CHAR는 IR 하위 비트1이다.
                            // 이는 소수 정밀도가 아니라 기본 스타일 em에 대한 상대 단위다.
                            // 비트를 잃으면 왕복 뒤 절대 HWPUNIT 간격으로 바뀐다
                            // (07939: 558 → 545쪽). `value`보다 먼저 읽어 보존한다.
                            let char_unit = ce.attributes().flatten().any(|attr| {
                                attr.key.as_ref().as_bytes() == b"unit"
                                    && attr.value.as_ref() == "CHAR"
                            });
                            for attr in ce.attributes().flatten() {
                                if attr.key.as_ref().as_bytes() == b"value" {
                                    let val = parse_i32(&attr);
                                    if in_hwpunitchar_case {
                                        // HwpUnitChar 값은 실제 HWPUNIT(1× 스케일)이므로
                                        // HWP 바이너리와 동일한 2× IR 스케일로 정규화한다.
                                        // HWP3 암호 원본의 별도 spacing 계약은 HWP3 parser
                                        // 안에서만 처리한다. HWPX 전체에 반감 적용하면
                                        // 일반 HWPX 문단 흐름과 기준 HWP3 변환본이 함께 밀린다.
                                        // 손상 문서의 극단 value 는 i32 곱셈 오버플로 패닉을
                                        // 유발하므로 saturating 으로 막는다(정상값은 무영향).
                                        let val2x = val
                                            .saturating_mul(2)
                                            .saturating_add(i32::from(char_unit));
                                        match tag_name {
                                            b"left" => {
                                                ps.margin_left = val2x;
                                            }
                                            b"right" => {
                                                ps.margin_right = val2x;
                                            }
                                            b"intent" => {
                                                ps.indent = val2x;
                                            }
                                            b"prev" => {
                                                ps.spacing_before = val2x;
                                            }
                                            b"next" => {
                                                ps.spacing_after = val2x;
                                            }
                                            _ => {}
                                        }
                                        found_case = true;
                                    } else if in_default {
                                        match tag_name {
                                            b"left" => def_margin_left = Some(val),
                                            b"right" => def_margin_right = Some(val),
                                            b"intent" => def_indent = Some(val),
                                            b"prev" => def_prev = Some(val),
                                            b"next" => def_next = Some(val),
                                            _ => {}
                                        }
                                    }
                                }
                            }
                        }
                        b"lineSpacing" => {
                            let mut ls_type = None;
                            let mut ls_val = None;
                            let mut char_unit = false;
                            for attr in ce.attributes().flatten() {
                                match attr.key.as_ref().as_bytes() {
                                    b"type" => {
                                        ls_type = Some(match attr_str(&attr).as_str() {
                                            "PERCENT" => LineSpacingType::Percent,
                                            "FIXED" => LineSpacingType::Fixed,
                                            // 방출측이 SpaceOnly 를 "BETWEEN_LINES" 로 내므로
                                            // 되읽기도 이를 받아야 왕복 보존(SPACE_ONLY 는 leniency).
                                            "SPACEONLY" | "SPACE_ONLY" | "BETWEEN_LINES" => {
                                                LineSpacingType::SpaceOnly
                                            }
                                            "MINIMUM" | "AT_LEAST" => LineSpacingType::Minimum,
                                            _ => LineSpacingType::Percent,
                                        });
                                    }
                                    b"value" => ls_val = Some(parse_i32(&attr)),
                                    b"unit" => char_unit = attr_str(&attr) == "CHAR",
                                    _ => {}
                                }
                            }
                            if in_hwpunitchar_case {
                                ps.hwpx_case_line_spacing_char = char_unit;
                                if let Some(t) = ls_type {
                                    ps.line_spacing_type = t;
                                }
                                if let Some(v) = ls_val {
                                    // Fixed/SpaceOnly/Minimum은 HWPUNIT이므로 2× 스케일 변환
                                    let effective_type = ls_type.unwrap_or(ps.line_spacing_type);
                                    ps.line_spacing = match effective_type {
                                        LineSpacingType::Percent => v,
                                        // 손상 value 의 i32 곱셈 오버플로 패닉 차단.
                                        _ => v.saturating_mul(2),
                                    };
                                    case_line_spacing = Some(v);
                                }
                                found_case = true;
                            } else if in_default {
                                def_line_spacing_type = ls_type;
                                def_line_spacing = ls_val;
                            }
                        }
                        _ => {}
                    }
                }
            }
            Ok(Event::End(ref ee)) => {
                let ename = ee.name();
                let local = local_name(ename.as_ref());
                match local {
                    b"case" => {
                        in_hwpunitchar_case = false;
                        in_paragraph_case = false;
                    }
                    b"default" => {
                        in_default = false;
                    }
                    b"switch" => break,
                    _ => {}
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(HwpxError::XmlError(format!("switch: {}", e))),
            _ => {}
        }
        buf.clear();
    }

    // HwpUnitChar case가 없으면 default 값 적용
    if !found_case {
        if let Some(v) = def_margin_left {
            ps.margin_left = v;
        }
        if let Some(v) = def_margin_right {
            ps.margin_right = v;
        }
        if let Some(v) = def_indent {
            ps.indent = v;
        }
        if let Some(v) = def_prev {
            ps.spacing_before = v;
        }
        if let Some(v) = def_next {
            ps.spacing_after = v;
        }
        if let Some(t) = def_line_spacing_type {
            ps.line_spacing_type = t;
        }
        if let Some(v) = def_line_spacing {
            ps.line_spacing = v;
        }
    } else {
        // 여백의 홀수 비트는 정밀도가 아니라 CHAR 단위다(#6875, #7816).
        // 선택한 case의 명시 HWPUNIT을 홀수 fallback으로 덮으면 다른 길이가 된다.
        // fallback은 이전 캐시 문맥의 독립 인증 자료로만 보존한다(#7765).
        ps.hwpx_default_horizontal_margins = match (def_margin_left, def_margin_right, def_indent) {
            (Some(left), Some(right), Some(indent)) => Some([left, right, indent]),
            _ => None,
        };
        let ls_exact = match ps.line_spacing_type {
            // PERCENT 는 비율이라 반감 대상이 아니다(방출측도 양쪽에 같은 값을 쓴다).
            LineSpacingType::Percent => None,
            _ => exact_line_spacing_from_default(case_line_spacing, def_line_spacing),
        };
        if let Some(v) = ls_exact {
            ps.line_spacing = v;
        }
    }

    // [#7545] xmlVersion 1.2의 case 여백은 이미 바이너리 ParaShape 단위다.
    // 1.4 이후의 물리 HWPUNIT 해석을 적용하면 내어쓰기와 문단 간격이 두 배가 된다.
    // 한컴 2020의 동일 원본 HWP 저장 결과로 확인한 단위이며, 줄간격 비율은 그대로 둔다.
    if !physical_margin_units && found_case {
        ps.margin_left /= 2;
        ps.margin_right /= 2;
        ps.indent /= 2;
        ps.spacing_before /= 2;
        ps.spacing_after /= 2;
        if ps.line_spacing_type != LineSpacingType::Percent {
            ps.line_spacing /= 2;
        }
    }

    Ok(())
}

/// 고정/최소/여백 줄간격에서 정수 반감으로 잃은 정밀도를 복원한다(#3368).
/// `|default − case × 2| ≤ 1`인 경우만 받아 음수 내림과 0 방향 절단을 모두 보존한다.
/// 여백에는 적용하지 않는다. 여백의 홀수 비트는 명시 CHAR 단위 표지다(#7765).
fn exact_line_spacing_from_default(case: Option<i32>, default: Option<i32>) -> Option<i32> {
    let (case, default) = (case?, default?);
    // i64 승격은 오버플로 없이 gap 을 계산하기 위한 것이다.
    let gap = i64::from(default) - i64::from(case) * 2;
    if case != default && gap.abs() <= 1 {
        Some(default)
    } else {
        None
    }
}

// ─── Style ───

fn parse_style(e: &quick_xml::events::BytesStart, doc_info: &mut DocInfo) {
    let mut style = Style::default();
    style.lang_id = 1042; // default 한국어 (HWPX 미지정 시)
    for attr in e.attributes().flatten() {
        match attr.key.as_ref().as_bytes() {
            b"name" => style.local_name = attr_str(&attr),
            b"engName" => style.english_name = attr_str(&attr),
            b"type" => {
                let val = attr_str(&attr);
                style.style_type = match val.as_str() {
                    "PARA" | "PARAGRAPH" => 0,
                    "CHAR" | "CHARACTER" => 1,
                    _ => 0,
                };
            }
            b"paraPrIDRef" => style.para_shape_id = parse_u16(&attr),
            b"charPrIDRef" => style.char_shape_id = parse_u16(&attr),
            b"nextStyleIDRef" => style.next_style_id = parse_u8(&attr),
            // [Task #1058 후속] HWPX `langID` → Style.lang_id (spec 표 47).
            // HWPX 의 `langID="1042"` 가 한컴 정답지의 Style record 의 INT16 lang_id.
            b"langID" => {
                if let Ok(s) = std::str::from_utf8(attr.value.as_ref().as_bytes()) {
                    if let Ok(v) = s.parse::<i16>() {
                        style.lang_id = v;
                    }
                }
            }
            // [Task #2839] HWPX `lockForm` → Style.lock_form.
            // 종전엔 이 속성을 아예 읽지 않아 시리얼라이저가 항상 "0" 을
            // 하드코딩했고, 원본 lockForm="1"(양식 잠금) 이 왕복마다 유실됐다.
            b"lockForm" => style.lock_form = attr_str(&attr) == "1",
            _ => {}
        }
    }
    doc_info.styles.push(style);
}

// ─── BorderFill ───

fn parse_border_fill(
    e: &quick_xml::events::BytesStart,
    reader: &mut Reader<&[u8]>,
    doc_info: &mut DocInfo,
    has_children: bool,
) -> Result<(), HwpxError> {
    // OWPML BorderFillType은 각 변을 생략할 수 있다. 한컴 저장본에서
    // 생략한 변은 검정 실선 0.12 mm이고, 명시한 NONE은 선 없음이다.
    let mut bf = BorderFill::default();
    for edge in &mut bf.borders {
        edge.width = 1;
    }
    for attr in e.attributes().flatten() {
        match attr.key.as_ref().as_bytes() {
            b"centerLine" => {
                bf.center_line = parse_center_line(&attr);
                if bf.center_line == CenterLine::None {
                    bf.attr &= !(1 << 13);
                } else {
                    bf.attr |= 1 << 13;
                }
            }
            b"breakCellSeparateLine" => {
                bf.break_cell_separate_line = parse_bool(&attr);
            }
            // [#2973] 필드와 함께 attr bit0(표 24 3D 효과)도 동기화한다 — 방출측
            // (#2965)이 attr 비트에서 읽으므로, centerLine(bit13)과 같은 패턴.
            b"threeD" => {
                bf.three_d = parse_bool(&attr);
                if bf.three_d {
                    bf.attr |= 1;
                } else {
                    bf.attr &= !1;
                }
            }
            _ => {}
        }
    }

    if has_children {
        let mut buf = Vec::new();
        let mut border_idx = 0usize;
        loop {
            match reader.read_event_into(&mut buf) {
                Ok(Event::Empty(ref ce)) | Ok(Event::Start(ref ce)) => {
                    let cname = ce.name();
                    let local = local_name(cname.as_ref());
                    match local {
                        b"leftBorder" | b"rightBorder" | b"topBorder" | b"bottomBorder" => {
                            let idx = match local {
                                b"leftBorder" => 0,
                                b"rightBorder" => 1,
                                b"topBorder" => 2,
                                b"bottomBorder" => 3,
                                _ => {
                                    border_idx += 1;
                                    border_idx - 1
                                }
                            };
                            if idx < 4 {
                                for attr in ce.attributes().flatten() {
                                    match attr.key.as_ref().as_bytes() {
                                        b"type" => {
                                            bf.borders[idx].line_type =
                                                parse_border_line_type(&attr)
                                        }
                                        b"width" => {
                                            bf.borders[idx].width = parse_border_width(&attr)
                                        }
                                        b"color" => bf.borders[idx].color = parse_color(&attr),
                                        _ => {}
                                    }
                                }
                            }
                        }
                        b"diagonal" => {
                            for attr in ce.attributes().flatten() {
                                match attr.key.as_ref().as_bytes() {
                                    b"type" => {
                                        bf.diagonal.diagonal_type =
                                            parse_border_line_type_code(&attr)
                                    }
                                    b"width" => bf.diagonal.width = parse_border_width(&attr),
                                    b"color" => bf.diagonal.color = parse_color(&attr),
                                    _ => {}
                                }
                            }
                        }
                        b"fillBrush" => {
                            // fillBrush 자식 요소를 파싱
                            // Start 이벤트이면 자식을 읽어야 함
                        }
                        b"winBrush" => {
                            bf.fill.fill_type = FillType::Solid;
                            let mut solid = SolidFill {
                                pattern_type: -1,
                                ..SolidFill::default()
                            };
                            // [Issue #1172] faceColor="none" 은 "배경 채우기 없음" 을 뜻한다.
                            // 무늬(hatchStyle) 도 없으면 이 winBrush 는 빈 채우기이므로
                            // FillType::None 으로 둔다. 종전엔 winBrush 존재만으로 무조건
                            // Solid 로 처리해 faceColor="none" 배경이 흰색 Solid 로 잘못
                            // 해석되어, 문단모양/렌더에 의도치 않은 배경이 생겼다.
                            let mut face_is_none = false;
                            for attr in ce.attributes().flatten() {
                                match attr.key.as_ref().as_bytes() {
                                    b"faceColor" => {
                                        solid.background_color = parse_color(&attr);
                                        // 한글 2018은 같은 색 없음 값을 #FFFFFFFF로 저장한다.
                                        face_is_none = solid.background_color == 0xffff_ffff
                                            || attr_str(&attr).eq_ignore_ascii_case("none");
                                    }
                                    b"hatchColor" => solid.pattern_color = parse_color(&attr),
                                    b"hatchStyle" => {
                                        if let Some(pattern_type) =
                                            parse_hatch_style(&attr_str(&attr))
                                        {
                                            solid.pattern_type = pattern_type;
                                        }
                                    }
                                    b"alpha" => {
                                        if let Some(alpha) = parse_fill_alpha_byte(&attr_str(&attr))
                                        {
                                            bf.fill.alpha = alpha;
                                        }
                                    }
                                    _ => {}
                                }
                            }
                            // faceColor=none + 무늬 없음 → 렌더는 "채우기 없음"(FillType::None).
                            // 단, winBrush 요소 자체는 원본에 존재하므로 solid 데이터를
                            // 항상 보존해 직렬화 때 그대로 복원한다(round-trip 무손실).
                            // 의미 분리: fill_type 은 "어떻게 렌더되는가"(None=빈 채우기),
                            // solid.is_some() 는 "winBrush 요소가 원본에 있었는가". 렌더 소비자는
                            // fill_type==Solid 로만 채우기를 그리므로 None+solid 조합은 렌더상
                            // 무채움이며, 동시에 직렬화기는 solid 로 winBrush 를 되살린다.
                            if face_is_none && solid.pattern_type < 0 {
                                bf.fill.fill_type = FillType::None;
                            }
                            bf.fill.solid = Some(solid);
                        }
                        b"gradation" => {
                            bf.fill.fill_type = FillType::Gradient;
                            let mut grad = GradientFill::default();
                            for attr in ce.attributes().flatten() {
                                match attr.key.as_ref().as_bytes() {
                                    b"type" => {
                                        grad.gradient_type = parse_gradient_type(&attr_str(&attr))
                                    }
                                    b"angle" => grad.angle = parse_i16(&attr),
                                    b"centerX" => grad.center_x = parse_i16(&attr),
                                    b"centerY" => grad.center_y = parse_i16(&attr),
                                    b"blur" | b"step" => grad.blur = parse_i16(&attr),
                                    b"stepCenter" => grad.step_center = parse_u8(&attr),
                                    b"alpha" => {
                                        if let Some(alpha) = parse_fill_alpha_byte(&attr_str(&attr))
                                        {
                                            bf.fill.alpha = alpha;
                                        }
                                    }
                                    _ => {}
                                }
                            }
                            bf.fill.gradient = Some(grad);
                        }
                        b"color" => {
                            // <hh:color value="#RRGGBB"/> — gradation 자식
                            if let Some(ref mut grad) = bf.fill.gradient {
                                for attr in ce.attributes().flatten() {
                                    if attr.key.as_ref().as_bytes() == b"value" {
                                        grad.colors.push(parse_color(&attr));
                                    }
                                }
                            }
                        }
                        b"imgBrush" => {
                            bf.fill.fill_type = FillType::Image;
                            let mut img_fill = ImageFill::default();
                            for attr in ce.attributes().flatten() {
                                match attr.key.as_ref().as_bytes() {
                                    b"mode" => {
                                        img_fill.fill_mode = match attr_str(&attr).as_str() {
                                            "TILE" | "TILE_ALL" => ImageFillMode::TileAll,
                                            "TILE_HORZ_TOP" => ImageFillMode::TileHorzTop,
                                            "TILE_HORZ_BOTTOM" => ImageFillMode::TileHorzBottom,
                                            "TILE_VERT_LEFT" => ImageFillMode::TileVertLeft,
                                            "TILE_VERT_RIGHT" => ImageFillMode::TileVertRight,
                                            "CENTER" => ImageFillMode::Center,
                                            "CENTER_TOP" => ImageFillMode::CenterTop,
                                            "CENTER_BOTTOM" => ImageFillMode::CenterBottom,
                                            "FIT" | "FIT_TO_SIZE" | "STRETCH" => {
                                                ImageFillMode::FitToSize
                                            }
                                            "ZOOM" => ImageFillMode::Zoom,
                                            "TOTAL" => ImageFillMode::Total,
                                            "TOP_LEFT_ALIGN" => ImageFillMode::LeftTop,
                                            _ => ImageFillMode::TileAll,
                                        };
                                    }
                                    // HWPX의 속성명은 HWP5 이진 FILL_INFO와 반대 순서로
                                    // 기록된다. 공통 ImageFill은 이진 HWP5의 저장 계약
                                    // (brightness, contrast)을 사용하므로 이 자리에서
                                    // 정규화한다. 같은 문서의 HWP5 변환본과 기준 PDF의
                                    // 쪽 배경 색조로 교차 확인했다.
                                    b"bright" => img_fill.contrast = parse_i8(&attr),
                                    b"contrast" => img_fill.brightness = parse_i8(&attr),
                                    _ => {}
                                }
                            }
                            bf.fill.image = Some(img_fill);
                        }
                        b"img" | b"image" => {
                            // imgBrush 내부의 이미지 참조.
                            // [Issue #1156] 쪽 테두리/배경 그림의 "워터마크 효과" 는
                            // <hc:img> 의 bright/contrast/effect 로 표현된다 (한컴 UI:
                            // 쪽 테두리/배경 > 그림 > 워터마크 효과). 종전에는
                            // binaryItemIDRef 만 읽어 bright/contrast/effect 가 손실되어
                            // 배경 워터마크 반투명 합성이 빠졌다 (SVG/PNG 회귀).
                            if let Some(ref mut img_fill) = bf.fill.image {
                                for attr in ce.attributes().flatten() {
                                    match attr.key.as_ref().as_bytes() {
                                        b"binaryItemIDRef" => {
                                            let val = attr_str(&attr);
                                            let num: String = val
                                                .chars()
                                                .filter(|c| c.is_ascii_digit())
                                                .collect();
                                            img_fill.bin_data_id = num.parse().unwrap_or(0);
                                        }
                                        // imgBrush 속성에 없고 img에만 있는 경우도 같은
                                        // HWPX→HWP5 공통 모델 정규화 규약을 적용한다.
                                        b"bright" => img_fill.contrast = parse_i8(&attr),
                                        b"contrast" => img_fill.brightness = parse_i8(&attr),
                                        b"effect" => {
                                            img_fill.effect = match attr_str(&attr).as_str() {
                                                "GRAY_SCALE" => 1,
                                                "BLACK_WHITE" => 2,
                                                _ => 0, // REAL_PIC
                                            };
                                        }
                                        _ => {}
                                    }
                                }
                            }
                        }
                        b"slash" => {
                            // slash/backSlash 의 type 은 대각선 "방향/형태" enum 이며
                            // 선 종류가 아니다. 방향 비트(attr bits 2~4)만 설정하고,
                            // 선 종류/굵기/색은 <hh:diagonal> 요소가 전담한다.
                            for attr in ce.attributes().flatten() {
                                match attr.key.as_ref().as_bytes() {
                                    b"type" => {
                                        let code = parse_slash_shape_code(&attr);
                                        set_diagonal_attr_bits(&mut bf, 2, code);
                                    }
                                    b"Crooked" => set_diagonal_attr_field(
                                        &mut bf.attr,
                                        8,
                                        0x03,
                                        parse_u16(&attr),
                                    ),
                                    b"isCounter" => set_bit(&mut bf.attr, 11, parse_bool(&attr)),
                                    _ => {}
                                }
                            }
                        }
                        b"backSlash" => {
                            // backSlash 방향 비트(attr bits 5~7)만 설정.
                            for attr in ce.attributes().flatten() {
                                match attr.key.as_ref().as_bytes() {
                                    b"type" => {
                                        let code = parse_slash_shape_code(&attr);
                                        set_diagonal_attr_bits(&mut bf, 5, code);
                                    }
                                    b"Crooked" => set_bit(&mut bf.attr, 10, parse_bool(&attr)),
                                    b"isCounter" => set_bit(&mut bf.attr, 12, parse_bool(&attr)),
                                    _ => {}
                                }
                            }
                        }
                        _ => {}
                    }
                }
                Ok(Event::End(ref ee)) => {
                    let ename = ee.name();
                    if local_name(ename.as_ref()) == b"borderFill" {
                        break;
                    }
                }
                Ok(Event::Eof) => break,
                Err(e) => return Err(HwpxError::XmlError(format!("borderFill: {}", e))),
                _ => {}
            }
            buf.clear();
        }
    }

    doc_info.border_fills.push(bf);
    Ok(())
}

// ─── TabDef ───

fn parse_tab_item(ce: &quick_xml::events::BytesStart, in_hwpunitchar_case: bool) -> TabItem {
    let mut item = TabItem::default();
    for attr in ce.attributes().flatten() {
        match attr.key.as_ref().as_bytes() {
            b"pos" => item.position = parse_u32(&attr),
            b"unit" if in_hwpunitchar_case => {
                item.hwpx_case_position_char = attr_str(&attr) == "CHAR"
            }
            b"type" => {
                item.tab_type = match attr_str(&attr).as_str() {
                    "LEFT" => 0,
                    "RIGHT" => 1,
                    "CENTER" => 2,
                    "DECIMAL" => 3,
                    _ => 0,
                };
            }
            b"leader" => {
                // HWP fill_type: 0=없음, 1=실선, 2=파선, 3=점선,
                // 4=일점쇄선, 5=이점쇄선, 6=긴파선, 7=원형점선,
                // 8=이중실선, 9=얇고굵은이중선, 10=굵고얇은이중선, 11=삼중선
                // HWPML leader 명칭은 HWP 바이너리 fill_type과 직접 대응
                // "DASH"=점선(3), "DOT"=파선(2) — HWPML 명명이 직관과 반대
                item.fill_type = match attr_str(&attr).as_str() {
                    "NONE" => 0,
                    "SOLID" => 1,
                    "DOT" => 2,          // 파선
                    "DASH" => 3,         // 점선
                    "DASH_DOT" => 4,     // 일점쇄선
                    "DASH_DOT_DOT" => 5, // 이점쇄선
                    "LONG_DASH" => 6,    // 긴파선
                    "CIRCLE" => 7,       // 원형점선
                    // 방출측 tab_leader_str 은 fill_type 8 을 "DOUBLE_SLIM" 으로 낸다
                    // (border 명명과 동일). 안 받으면 이중실선 탭 리더가 왕복 시 NONE(0)으로 유실.
                    "DOUBLE_LINE" | "DOUBLE_SLIM" => 8, // 이중실선
                    // OWPML LineType3 스펙 리터럴은 SLIM_THICK/THICK_SLIM/SLIM_THICK_SLIM
                    // (Core XML schema.xml 335~349행). THIN_THICK/THICK_THIN/TRIM 은
                    // rhwp 내부에서만 쓰던 비표준 이름이라 스펙 준수 문서(#2857)를 못 읽었다.
                    "THIN_THICK" | "SLIM_THICK" => 9, // 얇고 굵은 이중선
                    "THICK_THIN" | "THICK_SLIM" => 10, // 굵고 얇은 이중선
                    "TRIM" | "SLIM_THICK_SLIM" => 11, // 얇고 굵고 얇은 삼중선
                    _ => 0,
                };
            }
            _ => {}
        }
    }
    item
}

fn parse_tab_def(
    e: &quick_xml::events::BytesStart,
    reader: &mut Reader<&[u8]>,
    doc_info: &mut DocInfo,
) -> Result<(), HwpxError> {
    let mut td = TabDef::default();

    for attr in e.attributes().flatten() {
        match attr.key.as_ref().as_bytes() {
            b"autoTabLeft" => td.auto_tab_left = attr_str(&attr) == "1",
            b"autoTabRight" => td.auto_tab_right = attr_str(&attr) == "1",
            _ => {}
        }
    }

    if !is_empty_event(e) {
        let mut buf = Vec::new();
        let mut in_hwpunitchar_case = false;
        let mut in_default = false;
        let mut found_case = false;
        let mut default_tabs: Vec<TabItem> = Vec::new();
        loop {
            match reader.read_event_into(&mut buf) {
                Ok(Event::Start(ref ce)) => {
                    let cname = ce.name();
                    let local = local_name(cname.as_ref());
                    match local {
                        b"case" => {
                            let is_hwpunitchar = ce
                                .attributes()
                                .flatten()
                                .any(|attr| attr_str(&attr).contains("HwpUnitChar"));
                            if is_hwpunitchar {
                                in_hwpunitchar_case = true;
                            }
                        }
                        b"default" => {
                            in_default = true;
                        }
                        _ => {}
                    }
                }
                Ok(Event::Empty(ref ce)) => {
                    let cname = ce.name();
                    let local = local_name(cname.as_ref());
                    if local == b"tabItem" {
                        let mut item = parse_tab_item(ce, in_hwpunitchar_case);
                        if in_hwpunitchar_case {
                            // HwpUnitChar 값은 실제 HWPUNIT(1× 스케일)이므로
                            // HWP 바이너리와 동일한 2× 스케일로 변환.
                            // 손상 pos 의 u32 곱셈 오버플로 패닉 차단(정상값은 무영향).
                            item.position = item.position.saturating_mul(2);
                            td.tabs.push(item);
                            found_case = true;
                        } else if in_default {
                            // default 값은 이미 2× 스케일
                            default_tabs.push(item);
                        } else {
                            // 직접 지정한 위치는 HWPUNIT이다. switch의 default만 이미 2배 단위다.
                            item.position = item.position.saturating_mul(2);
                            td.tabs.push(item);
                        }
                    }
                }
                Ok(Event::End(ref ee)) => {
                    let ename = ee.name();
                    let local = local_name(ename.as_ref());
                    match local {
                        b"case" => {
                            in_hwpunitchar_case = false;
                        }
                        b"default" => {
                            in_default = false;
                        }
                        b"tabPr" => break,
                        _ => {}
                    }
                }
                Ok(Event::Eof) => break,
                Err(e) => return Err(HwpxError::XmlError(format!("tabPr: {}", e))),
                _ => {}
            }
            buf.clear();
        }
        // HwpUnitChar case가 없으면 default 값 적용
        if !found_case && !default_tabs.is_empty() {
            td.tabs = default_tabs;
        } else if found_case && td.tabs.len() == default_tabs.len() {
            // [#3551] case 와 default 가 짝으로 있을 때, 홀수 위치는 case(=저장값/2)
            // 로 정확히 표현되지 않아 case × 2 가 원값보다 1 작아진다(101 → 50 → 100).
            // 원값은 default 에 그대로 있으므로 어긋난 항목만 default 로 되돌린다.
            // #3368 이 paraPr 여백에서 지적한 것과 같은 계약이다. 차이가 1 을 넘으면
            // 두 값이 애초에 짝이 아니라는 뜻이므로 종전대로 case 를 신뢰한다.
            for (item, def) in td.tabs.iter_mut().zip(default_tabs.iter()) {
                if item.position != def.position && item.position.abs_diff(def.position) <= 1 {
                    item.position = def.position;
                }
            }
        }
    }

    doc_info.tab_defs.push(td);
    Ok(())
}

// ─── Numbering ───

/// [Task #1058 후속] `<hh:bullet>` 파싱 — HWP BULLET record (표 44).
/// HWPX 의 4개 bullet 정의를 IR 의 bullets 에 매핑. 누락 시 한컴이 default 글머리표를
/// 본문 paragraph 에 자동 부여 (글머리표 부작용).
fn parse_bullet_hwpx(
    e: &quick_xml::events::BytesStart,
    reader: &mut Reader<&[u8]>,
    xml: &str,
) -> Result<Bullet, HwpxError> {
    let mut bullet = Bullet::default();
    let mut has_image_ref = false;

    for attr in e.attributes().flatten() {
        match attr.key.as_ref().as_bytes() {
            b"char" => {
                if let Some(c) = attr_str(&attr).chars().next() {
                    bullet.bullet_char = c;
                }
            }
            b"useImage" => {
                if let Ok(s) = std::str::from_utf8(attr.value.as_ref().as_bytes()) {
                    if s == "1" {
                        bullet.image_bullet = 1;
                    }
                }
            }
            b"checkedChar" => {
                if let Some(c) = attr_str(&attr).chars().next() {
                    bullet.check_bullet_char = c;
                }
            }
            _ => {}
        }
    }

    // 자식 <hh:paraHead>(align/useInstWidth/widthAdjust/textOffset/charPrIDRef 등),
    // <hh:img> 를 순회. widthAdjust/textOffset/charPrIDRef 는 Bullet 필드로 흡수하고,
    // 7수준 모델로 표현 못하는 나머지 속성(align/useInstWidth/autoIndent/checkable 등)은
    // numbering.raw_para_heads(#2695 계열)와 같은 방식으로 원본 구간을 통째로 보존해
    // 직렬화 시 splice 한다(무손실 라운드트립).
    // <hh:img binaryItemIDRef="imageN"> 는 이미지 글머리표의 실제 BinData 참조 ID —
    // useImage="1" 만으로는 이미지 ID를 알 수 없으므로 참조 누락 시 문자를 사용한다.
    if !is_empty_event(e) {
        let inner_start = reader.buffer_position() as usize;
        let mut inner_end = inner_start;
        let mut buf = Vec::new();
        loop {
            let pos_before = reader.buffer_position() as usize;
            match reader.read_event_into(&mut buf) {
                Ok(Event::Start(ref ce)) | Ok(Event::Empty(ref ce))
                    if local_name(ce.name().as_ref()) == b"img" =>
                {
                    for attr in ce.attributes().flatten() {
                        let value = attr.value.as_ref();
                        match attr.key.as_ref().as_bytes() {
                            b"contrast" => {
                                bullet.image_data[0] = value.parse::<i8>().unwrap_or(0) as u8
                            }
                            b"bright" => {
                                bullet.image_data[1] = value.parse::<i8>().unwrap_or(0) as u8
                            }
                            b"effect" => {
                                bullet.image_data[2] = match value {
                                    "GRAY_SCALE" => 1,
                                    "BLACK_WHITE" => 2,
                                    "PATTERN_8_8" => 3,
                                    _ => 0,
                                }
                            }
                            _ => {}
                        }
                    }
                    if let Some(attr) = ce
                        .attributes()
                        .flatten()
                        .find(|a| a.key.as_ref().as_bytes() == b"binaryItemIDRef")
                    {
                        let s = attr.value.as_ref().to_owned();
                        let num: String = s.chars().filter(|c| c.is_ascii_digit()).collect();
                        if let Ok(id) = num.parse::<i32>() {
                            if id > 0 {
                                bullet.image_bullet = id;
                                has_image_ref = true;
                            }
                        }
                    }
                }
                Ok(Event::Empty(ref ce)) => {
                    if local_name(ce.name().as_ref()) == b"paraHead" {
                        apply_bullet_para_head_attrs(&mut bullet, ce);
                    }
                }
                Ok(Event::Start(ref ce)) => {
                    if local_name(ce.name().as_ref()) == b"paraHead" {
                        apply_bullet_para_head_attrs(&mut bullet, ce);
                    }
                }
                Ok(Event::End(ref ee)) => {
                    if local_name(ee.name().as_ref()) == b"bullet" {
                        inner_end = pos_before;
                        break;
                    }
                }
                Ok(Event::Eof) => {
                    inner_end = pos_before;
                    break;
                }
                Err(e) => return Err(HwpxError::XmlError(format!("bullet: {}", e))),
                _ => {}
            }
            buf.clear();
        }

        if inner_end >= inner_start && inner_end <= xml.len() {
            bullet.raw_para_head = Some(xml[inner_start..inner_end].to_string());
        }
    }

    // 실제 참조가 없는 이미지 사용 표시는 다른 BinData를 가리키지 않는다.
    // 한컴은 이 경우 원본 글머리표 문자를 사용한다. 원래 속성은 저장 시 보존한다.
    if bullet.image_bullet > 0 && !has_image_ref {
        bullet.image_bullet = 0;
        bullet.hwpx_image_without_ref = true;
    }
    Ok(bullet)
}

/// `<hh:bullet>` 자식 `<hh:paraHead>` 의 widthAdjust/textOffset/charPrIDRef 를
/// Bullet 필드(HWP5 BULLET record 의 문단 머리 정보 12바이트와 동일 의미)로 흡수한다.
/// align/useInstWidth/autoIndent/textOffsetType 은 같은 정보의 속성 비트로 옮긴다.
fn apply_bullet_para_head_attrs(bullet: &mut Bullet, e: &quick_xml::events::BytesStart) {
    for attr in e.attributes().flatten() {
        match attr.key.as_ref().as_bytes() {
            b"charPrIDRef" => bullet.char_shape_id = parse_u32(&attr),
            b"widthAdjust" => bullet.width_adjust = parse_i16(&attr),
            b"textOffset" => bullet.text_distance = parse_i16(&attr),
            key => bullet.attr = apply_para_head_attr_bit(bullet.attr, key, &attr_str(&attr)),
        }
    }
}

/// [#7418] `hh:paraHead` 의 배치 속성을 HWP5 문단 머리 정보(표 41) 속성 비트로 옮긴다:
/// bit0-1 정렬(LEFT 0 · CENTER 1 · RIGHT 2), bit2 useInstWidth, bit3 autoIndent,
/// bit4 textOffsetType(PERCENT 0 · HWPUNIT 1). 직렬화기(`numbering_head_align_str` 등)의
/// 역방향이다. 줄 배치가 마커 영역(본문과의 거리 단위·자동 내어쓰기)을 이 비트로 정한다.
fn apply_para_head_attr_bit(attr: u32, key: &[u8], value: &str) -> u32 {
    let set = |attr: u32, bit: u32, on: bool| if on { attr | bit } else { attr & !bit };
    match key {
        b"align" => {
            let code = match value {
                "CENTER" => 1,
                "RIGHT" => 2,
                _ => 0,
            };
            (attr & !0x03) | code
        }
        b"useInstWidth" => set(attr, 1 << 2, value == "1" || value == "true"),
        b"autoIndent" => set(attr, 1 << 3, value == "1" || value == "true"),
        b"textOffsetType" => set(attr, 1 << 4, value == "HWPUNIT"),
        _ => attr,
    }
}

fn parse_numbering(
    e: &quick_xml::events::BytesStart,
    reader: &mut Reader<&[u8]>,
    doc_info: &mut DocInfo,
    xml: &str,
) -> Result<(), HwpxError> {
    let mut num = Numbering::default();

    for attr in e.attributes().flatten() {
        if attr.key.as_ref().as_bytes() == b"start" {
            num.start_number = parse_u16(&attr);
        }
    }

    if !is_empty_event(e) {
        // 여는 태그 `<hh:numbering ...>` 직후 = 자식 paraHead 영역 시작 오프셋.
        // reader 는 Reader::from_str(xml) 이므로 buffer_position 이 곧 xml 바이트
        // 오프셋이다. 닫는 태그 직전 위치(이번 이터레이션 read 직전 오프셋)를
        // 끝으로 잡아 닫는 태그 길이 계산 없이 byte-exact 구간을 얻는다.
        let inner_start = reader.buffer_position() as usize;
        let mut inner_end = inner_start;
        let mut buf = Vec::new();
        loop {
            let pos_before = reader.buffer_position() as usize;
            match reader.read_event_into(&mut buf) {
                Ok(Event::Empty(ref ce)) => {
                    let cname = ce.name();
                    let local = local_name(cname.as_ref());
                    if local == b"paraHead" {
                        let (level, head, start, format_str) = parse_numbering_para_head_attrs(ce);
                        apply_numbering_para_head(&mut num, level, head, start, format_str);
                    }
                }
                Ok(Event::Start(ref ce)) => {
                    let cname = ce.name();
                    let local = local_name(cname.as_ref());
                    if local == b"paraHead" {
                        let (level, head, start, mut format_str) =
                            parse_numbering_para_head_attrs(ce);
                        format_str.push_str(&read_numbering_para_head_text(reader)?);
                        apply_numbering_para_head(&mut num, level, head, start, format_str);
                    }
                }
                Ok(Event::End(ref ee)) => {
                    let ename = ee.name();
                    if local_name(ename.as_ref()) == b"numbering" {
                        inner_end = pos_before;
                        break;
                    }
                }
                Ok(Event::Eof) => {
                    inner_end = pos_before;
                    break;
                }
                Err(e) => return Err(HwpxError::XmlError(format!("numbering: {}", e))),
                _ => {}
            }
            buf.clear();
        }

        // 무손실 splice 용 원본 paraHead 구간 보존(7수준 모델로 표현 못하는
        // 8~10수준/checkable/형식문자열 포함). 경계가 깨졌으면 보존하지 않는다.
        if inner_end >= inner_start && inner_end <= xml.len() {
            num.raw_para_heads = Some(xml[inner_start..inner_end].to_string());
        }
    }

    doc_info.numberings.push(num);
    Ok(())
}

fn parse_numbering_para_head_attrs(
    e: &quick_xml::events::BytesStart,
) -> (usize, NumberingHead, Option<u32>, String) {
    let mut level: usize = 0;
    let mut start: Option<u32> = None;
    let mut head = NumberingHead::default();
    let mut format_str = String::new();

    for attr in e.attributes().flatten() {
        match attr.key.as_ref().as_bytes() {
            b"level" => level = parse_u32(&attr) as usize,
            b"start" => start = Some(parse_u32(&attr)),
            b"text" => format_str = attr_str(&attr),
            b"numFormat" => {
                head.number_format = parse_numbering_format_code(&attr_str(&attr));
                head.attr = (head.attr & !(0x1f << 5)) | ((head.number_format as u32) << 5);
            }
            b"charPrIDRef" => head.char_shape_id = parse_u32(&attr),
            b"widthAdjust" => head.width_adjust = parse_i16(&attr),
            b"textOffset" => head.text_distance = parse_i16(&attr),
            key => head.attr = apply_para_head_attr_bit(head.attr, key, &attr_str(&attr)),
        }
    }

    (level, head, start, format_str)
}

fn read_numbering_para_head_text(reader: &mut Reader<&[u8]>) -> Result<String, HwpxError> {
    let mut buf = Vec::new();
    let mut text = String::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Text(ref t)) => {
                text.push_str(t.as_ref());
            }
            Ok(Event::CData(ref t)) => {
                text.push_str(t.as_ref());
            }
            // 번호 서식의 &·<·>는 글자 참조로 따로 온다. 버리면 다시 열 때 빠진다.
            Ok(Event::GeneralRef(ref r)) => {
                text.push_str(&super::section::decode_xml_general_ref(r));
            }
            Ok(Event::End(ref ee)) => {
                if local_name(ee.name().as_ref()) == b"paraHead" {
                    break;
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(HwpxError::XmlError(format!("numbering paraHead: {}", e))),
            _ => {}
        }
        buf.clear();
    }

    Ok(text)
}

fn apply_numbering_para_head(
    num: &mut Numbering,
    level: usize,
    head: NumberingHead,
    start: Option<u32>,
    format_str: String,
) {
    if !(1..=crate::model::style::NUMBERING_LEVELS).contains(&level) {
        return;
    }

    let idx = level - 1;
    num.heads[idx] = head;
    if let Some(start) = start {
        num.level_start_numbers[idx] = start;
    }
    num.level_formats[idx] = format_str;
}

pub(crate) fn parse_numbering_format_code(value: &str) -> u8 {
    // 코드 값은 한글문서파일형식 5.0 rev1.3 "표 41: 문단 번호 형식"과 OWPML
    // Core XML schema.xml 의 NumberType1 enumeration 순서가 1:1 대응한다
    // (mydocs/tech/한글문서파일형식_5.0_revision1.3.md:978-993). 이전 구현은
    // HANGUL_JAMO(표 41 값 10)를 HANGUL_SYLLABLE(8)과 동일 코드로 뭉개고,
    // CIRCLED_LATIN_CAPITAL/CIRCLED_LATIN_SMALL/CIRCLED_HANGUL_SYLLABLE/
    // CIRCLED_HANGUL_JAMO/HANGUL_PHONETIC/CIRCLED_IDEOGRAPH 6개 스펙 리터럴을
    // 아예 인식하지 못해 `_ => value.parse().unwrap_or(0)` 폴백으로 DIGIT(0)로
    // 조용히 유실시켰다(#2857 과 동일한 버그 유형).
    match value {
        "DIGIT" | "ARABIC" => 0,
        // "CIRCLED_DIGIT"이 스펙 철자(NumberType1)이나, "CIRCLE_DIGIT"(D 없음)로 저장된
        // 한컴 실물 파일과의 호환을 위해 둘 다 인식한다 (section.rs autoNumFormat/pageNum과 동일 처리).
        "CIRCLED_DIGIT" | "CIRCLE_DIGIT" => 1,
        "ROMAN_CAPITAL" | "ROMAN_UPPER" | "ROMAN" => 2,
        "ROMAN_SMALL" | "ROMAN_LOWER" => 3,
        "LATIN_CAPITAL" | "LATIN_UPPER" | "ALPHA_CAPITAL" => 4,
        "LATIN_SMALL" | "LATIN_LOWER" | "ALPHA_SMALL" => 5,
        "CIRCLED_LATIN_CAPITAL" => 6,
        "CIRCLED_LATIN_SMALL" => 7,
        "HANGUL_SYLLABLE" => 8,
        "CIRCLED_HANGUL_SYLLABLE" => 9,
        "HANGUL_JAMO" => 10,
        "CIRCLED_HANGUL_JAMO" => 11,
        "HANGUL_PHONETIC" | "HANGUL_NUMBER" => 12,
        "IDEOGRAPH" | "HANJA_NUMBER" => 13,
        "CIRCLED_IDEOGRAPH" => 14,
        // 한/글은 갑·을·병을 DECAGON_CIRCLE, 甲·乙·丙을 DECAGON_CIRCLE_HANJA로 쓴다.
        "DECAGON_CIRCLE" => 15,
        "DECAGON_CIRCLE_HANJA" => 16,
        // 각주·쪽 번호의 4가지 기호(*, †, ‡, §)와 사용자 기호(표 134 0x80·0x81)
        "SYMBOL" => 0x80,
        "USER_CHAR" => 0x81,
        _ => value.parse().unwrap_or(0),
    }
}

// ─── 유틸리티 함수 (header 전용) ───

fn is_empty_event(_e: &quick_xml::events::BytesStart) -> bool {
    // quick-xml의 Event::Empty vs Event::Start 구분으로 판단
    // 호출측에서 Empty/Start 구분 없이 패턴 매칭하므로 항상 false 반환
    // (자식 파싱 루프가 End 태그에서 break하므로 안전)
    false
}

fn parse_alignment(attr: &quick_xml::events::attributes::Attribute) -> Alignment {
    match attr_str(attr).as_str() {
        "JUSTIFY" => Alignment::Justify,
        "LEFT" => Alignment::Left,
        "RIGHT" => Alignment::Right,
        "CENTER" => Alignment::Center,
        "DISTRIBUTE" => Alignment::Distribute,
        // OWPML의 DISTRIBUTE_SPACE는 나눔 정렬(공백에만 배분)이다.
        "DISTRIBUTE_SPACE" => Alignment::Split,
        _ => Alignment::Justify,
    }
}

fn parse_vertical_alignment_bits(attr: &quick_xml::events::attributes::Attribute) -> u32 {
    match attr_str(attr).as_str() {
        "TOP" => 1,
        "CENTER" => 2,
        "BOTTOM" => 3,
        "BASELINE" => 0,
        _ => 0,
    }
}

fn parse_border_line_type(attr: &quick_xml::events::attributes::Attribute) -> BorderLineType {
    match attr_str(attr).as_str() {
        "NONE" => BorderLineType::None,
        "SOLID" => BorderLineType::Solid,
        // HWPX LineType2의 DASH/DOT 이름은 HWP5 BORDER_FILL 선 코드와 반대다.
        // Hancom 2020이 저장한 HWP의 실제 레코드도 `DASH`를 code 3(점선)으로
        // 기록한다. 이름만 보고 2(파선)로 저장하면 점선 표 테두리가 파선으로 바뀐다.
        "DASH" => BorderLineType::Dot,
        "DOT" => BorderLineType::Dash,
        "DASH_DOT" => BorderLineType::DashDot,
        "DASH_DOT_DOT" => BorderLineType::DashDotDot,
        "LONG_DASH" => BorderLineType::LongDash,
        "CIRCLE" => BorderLineType::Circle,
        "DOUBLE_SLIM" | "DOUBLE" => BorderLineType::Double,
        "SLIM_THICK" => BorderLineType::ThinThickDouble,
        "THICK_SLIM" => BorderLineType::ThickThinDouble,
        "SLIM_THICK_SLIM" => BorderLineType::ThinThickThinTriple,
        "WAVE" => BorderLineType::Wave,
        "DOUBLE_WAVE" => BorderLineType::DoubleWave,
        // 방출측 border_line_type_str 은 3D 계열을 이 문자열들로 낸다. 파서가 안 받으면
        // (_ => Solid) 3D 테두리가 .hwpx 왕복 시 실선으로 유실된다. 변형은 이미 model 에 존재.
        "THICK3D" => BorderLineType::Thick3D,
        "THICKREV3D" => BorderLineType::Thick3DReverse,
        "3D" => BorderLineType::Thin3D,
        "REV3D" => BorderLineType::Thin3DReverse,
        _ => BorderLineType::Solid,
    }
}

pub(super) fn parse_border_line_type_code(attr: &quick_xml::events::attributes::Attribute) -> u8 {
    match parse_border_line_type(attr) {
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

/// HWPX slash/backSlash 의 형태(type) enum 을 HWP5 BORDER_FILL attr 의
/// 3비트 방향 코드로 변환한다. (선 종류가 아니라 대각선 방향/형태)
///
/// | HWPX type     | 3비트 | 의미              |
/// |---------------|-------|-------------------|
/// | NONE          | 0     | 없음              |
/// | CENTER        | 0b010 | 단순 슬래시       |
/// | CENTER_BELOW  | 0b011 | 가운데 + 아래     |
/// | CENTER_ABOVE  | 0b110 | 가운데 + 위       |
/// | 기타/ALL      | 0b111 | 3방향             |
fn parse_slash_shape_code(attr: &quick_xml::events::attributes::Attribute) -> u8 {
    match attr_str(attr).as_str() {
        "NONE" => 0,
        "CENTER" => 0b010,
        "CENTER_BELOW" => 0b011,
        "CENTER_ABOVE" => 0b110,
        _ => 0b111,
    }
}

fn parse_center_line(attr: &quick_xml::events::attributes::Attribute) -> CenterLine {
    CenterLine::from_hwpx(&attr_str(attr))
}

/// HWP5 BORDER_FILL attr 의 대각선 방향 비트 필드를 설정한다.
/// slash 는 shift=2, backSlash 는 shift=5 위치의 3비트.
/// `code` 는 [`parse_slash_shape_code`] 가 반환한 3비트 방향 코드.
fn set_diagonal_attr_bits(bf: &mut BorderFill, shift: u16, code: u8) {
    let mask = 0x07u16 << shift;
    bf.attr &= !mask;
    bf.attr |= ((code as u16) & 0x07) << shift;
}

fn set_diagonal_attr_field(attr: &mut u16, shift: u16, mask_value: u16, value: u16) {
    let mask = mask_value << shift;
    *attr &= !mask;
    *attr |= (value & mask_value) << shift;
}

fn set_bit(attr: &mut u16, bit: u16, enabled: bool) {
    let mask = 1u16 << bit;
    if enabled {
        *attr |= mask;
    } else {
        *attr &= !mask;
    }
}

fn parse_border_width(attr: &quick_xml::events::attributes::Attribute) -> u8 {
    let s = attr_str(attr);
    // "0.12 mm", "0.4 mm" 등에서 mm 값을 뽑아 한컴 표준 16단계 굵기 index 로 최근접
    // 매핑한다. 직렬화기 border_width_mm 과 동일한 BORDER_WIDTHS 테이블을 공유해야
    // 라운드트립이 무손실이다.
    let mm: f64 = s
        .split_whitespace()
        .next()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0.1);
    border_width_index(mm)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_memo_line_type_dot_is_distinct_from_solid() {
        // OWPML memoPr lineType 은 SOLID 와 DOT 이 서로 다른 값이다.
        // 종전엔 DOT 이 SOLID 와 같은 1 로 매핑되어 HWP5 MEMO_SHAPE 바이너리로
        // 왕복할 때 점선 메모 테두리가 실선으로 뭉개졌다.
        assert_ne!(parse_memo_line_type("DOT"), parse_memo_line_type("SOLID"));
    }

    #[test]
    fn test_parse_linkinfo_false_still_materializes_hwp5_docinfo_bundle() {
        let xml = r##"<?xml version="1.0" encoding="UTF-8"?>
<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head">
  <hh:compatibleDocument targetProgram="HWP201X">
    <hh:layoutCompatibility/>
  </hh:compatibleDocument>
  <hh:docOption>
    <hh:linkinfo path="" pageInherit="0" footnoteInherit="0"/>
  </hh:docOption>
  <hh:trackchageConfig flags="56"/>
</hh:head>"##;

        let (doc_info, _) = parse_hwpx_header(xml).unwrap();
        let records: Vec<_> = doc_info
            .extra_records
            .iter()
            .map(|record| (record.tag_id, record.level, record.data.len()))
            .collect();

        assert_eq!(
            records,
            vec![
                (tags::HWPTAG_DOC_DATA, 0, 80),
                (tags::HWPTAG_FORBIDDEN_CHAR, 1, 16),
                (tags::HWPTAG_COMPATIBLE_DOCUMENT, 0, 4),
                (tags::HWPTAG_LAYOUT_COMPATIBILITY, 1, 20),
                (tags::HWPTAG_TRACKCHANGE, 1, 1032),
            ]
        );
    }

    #[test]
    fn test_parse_bullet_hwpx_checked_char() {
        // checkedChar 는 체크 글머리표(checkbox bullet)의 체크 문자다. 종전 파서는
        // char/useImage 만 읽고 checkedChar 를 무시해 IR.check_bullet_char 가 항상
        // 기본값('\0')이었다 — 체크박스 글머리표가 라운드트립에서 소실된다.
        let xml = r##"<?xml version="1.0" encoding="UTF-8"?>
<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head">
  <hh:refList>
    <hh:bullets itemCnt="1">
      <hh:bullet id="0" char="□" checkedChar="☑" useImage="0">
        <hh:paraHead level="0" align="LEFT" useInstWidth="0" autoIndent="1" widthAdjust="0" textOffsetType="PERCENT" textOffset="50" numFormat="DIGIT" charPrIDRef="4294967295" checkable="1"/>
      </hh:bullet>
    </hh:bullets>
  </hh:refList>
</hh:head>"##;

        let (doc_info, _) = parse_hwpx_header(xml).unwrap();
        assert_eq!(doc_info.bullets.len(), 1);
        assert_eq!(doc_info.bullets[0].check_bullet_char, '☑');
    }

    #[test]
    fn test_parse_bullet_hwpx_image_id_from_binary_item_id_ref() {
        let xml = r##"<?xml version="1.0" encoding="UTF-8"?>
<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head">
  <hh:refList>
    <hh:bullets itemCnt="1">
      <hh:bullet id="1" char="0x0" useImage="1">
        <hh:img binaryItemIDRef="image3" bright="0" contrast="0" effect="REAL_PIC"/>
      </hh:bullet>
    </hh:bullets>
  </hh:refList>
</hh:head>"##;

        let (doc_info, _) = parse_hwpx_header(xml).unwrap();
        assert_eq!(
            doc_info.bullets[0].image_bullet, 3,
            "이미지 글머리표는 <hh:img binaryItemIDRef>의 실제 BinData ID(3)로 매핑되어야 함. \
             useImage=\"1\" 만으로는 어떤 이미지인지 알 수 없어, 이대로 두면 이미지 글머리표가 \
             항상 ID 1로 고정된다."
        );
    }

    #[test]
    fn test_parse_tab_item_leader_accepts_owpml_spec_literal_slim_thick() {
        // OWPML LineType3 스펙 리터럴(Core XML schema.xml 335행)은 "SLIM_THICK"이다.
        // rhwp 내부 전용 이름 "THIN_THICK"만 받으면 한/글이 저장한 정상 문서의
        // 탭 리더가 NONE(0)으로 유실된다 (#2857).
        let xml = r##"<?xml version="1.0" encoding="UTF-8"?>
<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head">
  <hh:refList>
    <hh:tabProperties itemCnt="1">
      <hh:tabPr id="0" autoTabLeft="0" autoTabRight="0">
        <hh:tabItem pos="1000" type="LEFT" leader="SLIM_THICK"/>
      </hh:tabPr>
    </hh:tabProperties>
  </hh:refList>
</hh:head>"##;

        let (doc_info, _) = parse_hwpx_header(xml).unwrap();
        assert_eq!(doc_info.tab_defs[0].tabs[0].fill_type, 9);
    }

    #[test]
    fn test_parse_hwpx_numbering_para_head_text_body() {
        let xml = r##"<?xml version="1.0" encoding="UTF-8"?>
<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head">
  <hh:refList>
    <hh:numberings itemCnt="1">
      <hh:numbering id="1" start="0">
        <hh:paraHead start="1" level="1" numFormat="DIGIT"
          widthAdjust="800" textOffset="50" charPrIDRef="7">^1.</hh:paraHead>
        <hh:paraHead start="3" level="2" numFormat="HANGUL_SYLLABLE">(^2)</hh:paraHead>
      </hh:numbering>
    </hh:numberings>
  </hh:refList>
</hh:head>"##;

        let (doc_info, _) = parse_hwpx_header(xml).unwrap();
        let numbering = &doc_info.numberings[0];

        assert_eq!(numbering.start_number, 0);
        assert_eq!(numbering.level_formats[0], "^1.");
        assert_eq!(numbering.level_formats[1], "(^2)");
        assert_eq!(numbering.level_start_numbers[0], 1);
        assert_eq!(numbering.level_start_numbers[1], 3);
        assert_eq!(numbering.heads[0].number_format, 0);
        assert_eq!(numbering.heads[1].number_format, 8);
        assert_eq!(numbering.heads[0].width_adjust, 800);
        assert_eq!(numbering.heads[0].text_distance, 50);
        assert_eq!(numbering.heads[0].char_shape_id, 7);
        assert_eq!((numbering.heads[1].attr >> 5) & 0x0f, 8);
    }

    #[test]
    fn test_parse_hwpx_numbering_para_head_empty_text_attr() {
        let xml = r##"<?xml version="1.0" encoding="UTF-8"?>
<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head">
  <hh:refList>
    <hh:numberings itemCnt="1">
      <hh:numbering id="1" start="1">
        <hh:paraHead start="1" level="1" numFormat="CIRCLED_DIGIT" text="^1"/>
      </hh:numbering>
    </hh:numberings>
  </hh:refList>
</hh:head>"##;

        let (doc_info, _) = parse_hwpx_header(xml).unwrap();
        let numbering = &doc_info.numberings[0];

        assert_eq!(numbering.level_formats[0], "^1");
        assert_eq!(numbering.heads[0].number_format, 1);
        assert_eq!((numbering.heads[0].attr >> 5) & 0x0f, 1);
    }

    #[test]
    fn numbering_para_head_circled_latin_capital_is_not_lost_as_digit() {
        // OWPML Core XML schema.xml NumberType1 / 표41(값 6)의 정식 리터럴인데,
        // 이전 parse_numbering_format_code 는 이 리터럴을 인식하지 못해
        // DIGIT(0)로 조용히 유실시켰다. 값 6으로 보존되어야 한다.
        let xml = r##"<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head"><hh:refList><hh:numberings itemCnt="1"><hh:numbering id="1" start="0"><hh:paraHead start="1" level="1" numFormat="CIRCLED_LATIN_CAPITAL">^1.</hh:paraHead></hh:numbering></hh:numberings></hh:refList></hh:head>"##;

        let (doc_info, _) = parse_hwpx_header(xml).unwrap();
        assert_eq!(doc_info.numberings[0].heads[0].number_format, 6);
    }

    #[test]
    fn test_parse_hwpx_numbering_para_head_accepts_circle_digit_typo_for_hancom_compat() {
        // section.rs의 autoNumFormat/pageNum formatType과 마찬가지로, 문단 번호 모양
        // numFormat도 한컴 실물 파일의 오탈자 "CIRCLE_DIGIT"(D 없음)를 스펙 철자
        // "CIRCLED_DIGIT"과 동일하게 인식해야 한다 (#3011).
        let xml = r##"<?xml version="1.0" encoding="UTF-8"?>
<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head">
  <hh:refList>
    <hh:numberings itemCnt="1">
      <hh:numbering id="1" start="1">
        <hh:paraHead start="1" level="1" numFormat="CIRCLE_DIGIT" text="^1"/>
      </hh:numbering>
    </hh:numberings>
  </hh:refList>
</hh:head>"##;

        let (doc_info, _) = parse_hwpx_header(xml).unwrap();
        let numbering = &doc_info.numberings[0];

        assert_eq!(numbering.heads[0].number_format, 1);
    }

    #[test]
    fn numbering_raw_para_heads_captures_inner_verbatim_for_lossless_roundtrip() {
        // Finding 21: 모델은 7수준만 표현하지만 HWPX 는 10수준 +
        // align/useInstWidth/autoIndent/checkable/형식문자열을 가진다.
        // 무손실 라운드트립을 위해 여는/닫는 태그 사이 원본 구간을 byte-exact
        // 로 보존하는지 확인한다(level 7 checkable="1", level 8 self-closing 포함).
        let inner = r##"<hh:paraHead start="1" level="1" align="LEFT" useInstWidth="1" autoIndent="1" widthAdjust="0" textOffsetType="PERCENT" textOffset="50" numFormat="DIGIT" charPrIDRef="4294967295" checkable="0">^1.</hh:paraHead><hh:paraHead start="1" level="7" align="LEFT" useInstWidth="1" autoIndent="1" widthAdjust="0" textOffsetType="PERCENT" textOffset="50" numFormat="CIRCLED_DIGIT" charPrIDRef="4294967295" checkable="1">^7</hh:paraHead><hh:paraHead start="1" level="8" align="LEFT" useInstWidth="0" autoIndent="0" widthAdjust="0" textOffsetType="PERCENT" textOffset="0" numFormat="DIGIT" charPrIDRef="0" checkable="0"/>"##;
        let xml = format!(
            r##"<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head"><hh:refList><hh:numberings itemCnt="1"><hh:numbering id="1" start="0">{inner}</hh:numbering></hh:numberings></hh:refList></hh:head>"##
        );

        let (doc_info, _) = parse_hwpx_header(&xml).unwrap();
        assert_eq!(
            doc_info.numberings[0].raw_para_heads.as_deref(),
            Some(inner)
        );
    }

    #[test]
    fn bullet_para_head_align_useinstwidth_survive_roundtrip_via_raw_splice() {
        // [#2790] 종전 parse_bullet_hwpx 는 char/useImage 만 읽고 <hh:paraHead> 를
        // 통째로 skip 했다. 그 결과 align="CENTER"/useInstWidth="1" 처럼 기본값과
        // 다른 원본 값이 직렬화 시 항상 "LEFT"/"0" 로 하드코딩돼 소실됐다.
        // raw_para_head splice 로 원본 구간이 byte-exact 보존되는지 확인한다.
        let inner = r##"<hh:paraHead level="0" align="CENTER" useInstWidth="1" autoIndent="0" widthAdjust="120" textOffsetType="PERCENT" textOffset="30" numFormat="DIGIT" charPrIDRef="9" checkable="1"/>"##;
        let xml = format!(
            r##"<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head"><hh:refList><hh:bullets itemCnt="1"><hh:bullet id="1" char="❏" useImage="0">{inner}</hh:bullet></hh:bullets></hh:refList></hh:head>"##
        );

        let (doc_info, _) = parse_hwpx_header(&xml).unwrap();
        let bullet = &doc_info.bullets[0];

        assert_eq!(bullet.raw_para_head.as_deref(), Some(inner));
        assert_eq!(bullet.width_adjust, 120);
        assert_eq!(bullet.text_distance, 30);
        assert_eq!(bullet.char_shape_id, 9);
    }

    #[test]
    fn test_parse_hwpx_para_shape_condense_attr_bits() {
        let xml = r##"<?xml version="1.0" encoding="UTF-8"?>
<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head"
  xmlns:hc="http://www.hancom.co.kr/hwpml/2011/core">
  <hh:refList>
    <hh:paraProperties itemCnt="1">
      <hh:paraPr id="1" tabPrIDRef="0" condense="30" fontLineHeight="1">
        <hh:align horizontal="JUSTIFY" vertical="BASELINE"/>
        <hh:heading type="NUMBER" idRef="3" level="0"/>
        <hh:margin>
          <hc:intent value="-2260" unit="HWPUNIT"/>
          <hc:left value="0" unit="HWPUNIT"/>
          <hc:right value="0" unit="HWPUNIT"/>
          <hc:prev value="0" unit="HWPUNIT"/>
          <hc:next value="340" unit="HWPUNIT"/>
        </hh:margin>
        <hh:lineSpacing type="PERCENT" value="140" unit="HWPUNIT"/>
      </hh:paraPr>
    </hh:paraProperties>
  </hh:refList>
</hh:head>"##;

        let (doc_info, _) = parse_hwpx_header(xml).unwrap();
        // paraPr id="1" 이므로 paraPrIDRef=1 이 참조할 실제 배열 위치는 index 1.
        let ps = &doc_info.para_shapes[1];

        assert_eq!((ps.attr1 >> 9) & 0x7f, 30);
        assert_eq!(ps.attr1 & (1 << 22), 1 << 22);
        assert_eq!(ps.head_type, HeadType::Number);
        assert_eq!(ps.numbering_id, 3);
        assert_eq!(ps.para_level, 0);
        // 분기 없는 HWPUNIT도 한컴 HWP 저장본과 같은 2배 IR 단위다.
        assert_eq!(ps.indent, -4520);
        assert_eq!(ps.spacing_after, 680);
    }

    #[test]
    fn hwpunitchar_spacing_uses_common_hwp5_ir_scale() {
        let xml = r##"<?xml version="1.0" encoding="UTF-8"?>
<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head"
  xmlns:hc="http://www.hancom.co.kr/hwpml/2011/core"
  xmlns:hp="http://www.hancom.co.kr/hwpml/2011/paragraph">
  <hh:refList>
    <hh:paraProperties itemCnt="1">
      <hh:paraPr id="1">
        <hp:switch>
          <hp:case hp:required-namespace="http://www.hancom.co.kr/hwpml/2016/HwpUnitChar">
            <hh:margin>
              <hc:intent value="-2260" unit="HWPUNIT"/>
              <hc:left value="3500" unit="HWPUNIT"/>
              <hc:right value="2500" unit="HWPUNIT"/>
              <hc:prev value="284" unit="HWPUNIT"/>
              <hc:next value="568" unit="HWPUNIT"/>
            </hh:margin>
          </hp:case>
        </hp:switch>
      </hh:paraPr>
    </hh:paraProperties>
  </hh:refList>
</hh:head>"##;

        let (doc_info, _) = parse_hwpx_header(xml).unwrap();
        let ps = &doc_info.para_shapes[1];
        assert_eq!(ps.margin_left, 7000);
        assert_eq!(ps.margin_right, 5000);
        assert_eq!(ps.indent, -4520);
        assert_eq!(ps.spacing_before, 568);
        assert_eq!(ps.spacing_after, 1136);
    }

    /// 손상 HWPX 의 HwpUnitChar `<hp:case>` 값이 2× IR 스케일 변환에서 정수
    /// 곱셈 오버플로 패닉(DoS)을 일으키지 않고 saturating 으로 안전 처리되는지
    /// 검증한다. 종전에는 `value`/`pos` 극단값이 `parse_hwpx_header` 를 패닉시켜
    /// info/export-text/export-structure/convert 전부가 손상 문서 한 건에
    /// 죽었다(header.rs:1288/1357/1907, `attempt to multiply with overflow`).
    #[test]
    fn hwpunitchar_oversized_value_saturates_without_panic() {
        let xml = r##"<?xml version="1.0" encoding="UTF-8"?>
<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head"
  xmlns:hc="http://www.hancom.co.kr/hwpml/2011/core"
  xmlns:hp="http://www.hancom.co.kr/hwpml/2011/paragraph">
  <hh:refList>
    <hh:paraProperties itemCnt="1">
      <hh:paraPr id="1">
        <hp:switch>
          <hp:case hp:required-namespace="http://www.hancom.co.kr/hwpml/2016/HwpUnitChar">
            <hh:margin>
              <hc:left value="2000000000" unit="HWPUNIT"/>
              <hc:right value="2000000000" unit="HWPUNIT"/>
            </hh:margin>
            <hh:lineSpacing type="FIXED" value="2000000000"/>
          </hp:case>
        </hp:switch>
      </hh:paraPr>
    </hh:paraProperties>
    <hh:tabProperties itemCnt="1">
      <hh:tabPr id="0" autoTabLeft="0" autoTabRight="0">
        <hp:switch>
          <hp:case hp:required-namespace="http://www.hancom.co.kr/hwpml/2016/HwpUnitChar">
            <hh:tabItem pos="2147483648" type="LEFT" leader="NONE" unit="HWPUNIT"/>
          </hp:case>
        </hp:switch>
      </hh:tabPr>
    </hh:tabProperties>
  </hh:refList>
</hh:head>"##;

        // 핵심: 패닉하지 않고 Ok 를 돌려준다.
        let (doc_info, _) = parse_hwpx_header(xml).expect("손상 HwpUnitChar 값은 패닉 없이 파싱");
        let ps = &doc_info.para_shapes[1];
        // 2_000_000_000 × 2 는 i32 를 넘으므로 i32::MAX 로 포화된다.
        assert_eq!(ps.margin_left, i32::MAX);
        assert_eq!(ps.margin_right, i32::MAX);
        assert_eq!(ps.line_spacing, i32::MAX);
        // 2_147_483_648(u32) × 2 는 u32 를 넘으므로 u32::MAX 로 포화된다.
        assert_eq!(doc_info.tab_defs[0].tabs[0].position, u32::MAX);
    }

    #[test]
    fn odd_para_margin_survives_hwpx_serialize_parse_roundtrip() {
        // [#3368] 홀수 여백(ml=101)은 <hp:case>(HwpUnitChar) 의 정수 나눗셈으로
        // 표현할 수 없어 case×2 로만 되읽으면 101 → 50 → 100 으로 1 만큼 줄었다
        // (ir-diff "PS[64] ml: 100vs101", exit 3). writer 가 <hp:default> 에 원본값을
        // 같이 쓰므로 되읽기가 이를 채택해 왕복이 고정점이 되어야 한다.
        use crate::serializer::hwpx::{context::SerializeContext, header::write_header};

        let mut ps = ParaShape::default();
        ps.margin_left = 101;
        ps.margin_right = -101; // 음수 홀수(0 방향 절단)도 함께 고정
        ps.indent = 2621;
        ps.spacing_before = 7;
        ps.spacing_after = 9;
        ps.line_spacing = 333;
        ps.line_spacing_type = LineSpacingType::Fixed;

        let mut doc = crate::model::document::Document::default();
        doc.doc_info.para_shapes = vec![ps];
        let ctx = SerializeContext::collect_from_document(&doc);
        let xml = String::from_utf8(write_header(&doc, &ctx).expect("write_header"))
            .expect("header.xml 은 UTF-8");

        let (doc_info, _) = parse_hwpx_header(&xml).expect("parse header");
        let back = &doc_info.para_shapes[0];

        assert_eq!(back.margin_left, 101, "홀수 좌측여백 왕복: {xml}");
        assert_eq!(back.margin_right, -101, "음수 홀수 우측여백 왕복: {xml}");
        assert_eq!(back.indent, 2621, "홀수 들여쓰기 왕복: {xml}");
        assert_eq!(back.spacing_before, 7, "홀수 문단위 간격 왕복: {xml}");
        assert_eq!(back.spacing_after, 9, "홀수 문단아래 간격 왕복: {xml}");
        assert_eq!(back.line_spacing, 333, "홀수 고정 줄간격 왕복: {xml}");
    }

    #[test]
    fn hancom_equal_case_default_switch_keeps_hwpunitchar_scale() {
        // [#3368] default 채택은 반감 관계(case = default/2)일 때로 한정한다.
        // 한컴 산출물 중 두 분기에 같은 값을 쓰는 문서(반감 없음)까지 default 를
        // 채택하면 모든 여백이 절반으로 접힌다. case×2 해석이 유지돼야 한다.
        let xml = r##"<?xml version="1.0" encoding="UTF-8"?>
<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head"
  xmlns:hc="http://www.hancom.co.kr/hwpml/2011/core"
  xmlns:hp="http://www.hancom.co.kr/hwpml/2011/paragraph">
  <hh:refList>
    <hh:paraProperties itemCnt="1">
      <hh:paraPr id="1">
        <hp:switch>
          <hp:case hp:required-namespace="http://www.hancom.co.kr/hwpml/2016/HwpUnitChar">
            <hh:margin>
              <hc:intent value="-700" unit="HWPUNIT"/>
              <hc:left value="1400" unit="HWPUNIT"/>
              <hc:right value="0" unit="HWPUNIT"/>
              <hc:prev value="0" unit="HWPUNIT"/>
              <hc:next value="120" unit="HWPUNIT"/>
            </hh:margin>
          </hp:case>
          <hp:default>
            <hh:margin>
              <hc:intent value="-700" unit="HWPUNIT"/>
              <hc:left value="1400" unit="HWPUNIT"/>
              <hc:right value="0" unit="HWPUNIT"/>
              <hc:prev value="0" unit="HWPUNIT"/>
              <hc:next value="120" unit="HWPUNIT"/>
            </hh:margin>
          </hp:default>
        </hp:switch>
      </hh:paraPr>
    </hh:paraProperties>
  </hh:refList>
</hh:head>"##;

        let (doc_info, _) = parse_hwpx_header(xml).unwrap();
        let ps = &doc_info.para_shapes[1];

        assert_eq!(ps.margin_left, 2800, "동일값 switch 는 case×2 유지");
        assert_eq!(ps.indent, -1400, "동일값 switch 는 case×2 유지");
        assert_eq!(ps.spacing_after, 240, "동일값 switch 는 case×2 유지");
    }

    #[test]
    fn para_shape_linespacing_between_lines_parses_as_space_only() {
        // 방출측 line_spacing_type_str 은 SpaceOnly 를 "BETWEEN_LINES" 로 낸다. 파서가 이를
        // 안 받으면(_ => Percent) rhwp 저장 SpaceOnly 줄간격이 재로드 시 Percent 로 유실된다.
        let xml = r##"<?xml version="1.0" encoding="UTF-8"?>
<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head" xmlns:hc="http://www.hancom.co.kr/hwpml/2011/core">
  <hh:refList>
    <hh:paraProperties itemCnt="1">
      <hh:paraPr id="1" tabPrIDRef="0">
        <hh:align horizontal="JUSTIFY" vertical="BASELINE"/>
        <hh:lineSpacing type="BETWEEN_LINES" value="200" unit="HWPUNIT"/>
      </hh:paraPr>
    </hh:paraProperties>
  </hh:refList>
</hh:head>"##;
        let (doc_info, _) = parse_hwpx_header(xml).unwrap();
        // paraPr id="1" → index 1.
        assert_eq!(
            doc_info.para_shapes[1].line_spacing_type,
            crate::model::style::LineSpacingType::SpaceOnly,
            "type=BETWEEN_LINES 가 SpaceOnly 로 파싱돼야 함(Percent 유실 방지)"
        );
    }

    #[test]
    fn test_parse_hwpx_para_shape_break_non_latin_word_bit() {
        let xml = r##"<?xml version="1.0" encoding="UTF-8"?>
<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head">
  <hh:refList>
    <hh:paraProperties itemCnt="2">
      <hh:paraPr id="1" tabPrIDRef="0" condense="0" fontLineHeight="0">
        <hh:align horizontal="JUSTIFY" vertical="BASELINE"/>
        <hh:breakSetting breakLatinWord="KEEP_WORD" breakNonLatinWord="KEEP_WORD" widowOrphan="0" keepWithNext="0" keepLines="0" pageBreakBefore="0" lineWrap="BREAK"/>
      </hh:paraPr>
      <hh:paraPr id="2" tabPrIDRef="0" condense="0" fontLineHeight="0">
        <hh:align horizontal="JUSTIFY" vertical="BASELINE"/>
        <hh:breakSetting breakLatinWord="HYPHENATION" breakNonLatinWord="BREAK_WORD" widowOrphan="0" keepWithNext="0" keepLines="0" pageBreakBefore="0" lineWrap="BREAK"/>
      </hh:paraPr>
    </hh:paraProperties>
  </hh:refList>
</hh:head>"##;

        let (doc_info, _) = parse_hwpx_header(xml).unwrap();

        // paraPr id="1"/"2" → index 1/2 (index 0 은 정의되지 않아 default).
        assert_eq!(doc_info.para_shapes[1].attr1 & (1 << 7), 1 << 7);
        assert_eq!(doc_info.para_shapes[2].attr1 & (1 << 7), 0);
        assert_eq!(
            doc_info.para_shapes[1].break_latin_word.as_deref(),
            Some("KEEP_WORD")
        );
        assert_eq!(
            doc_info.para_shapes[2].break_latin_word.as_deref(),
            Some("HYPHENATION")
        );
    }

    #[test]
    fn para_shape_break_setting_and_auto_spacing_use_distinct_bits() {
        let xml = r##"<?xml version="1.0" encoding="UTF-8"?>
<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head">
  <hh:refList>
    <hh:paraProperties itemCnt="1">
      <hh:paraPr id="1" tabPrIDRef="0">
        <hh:align horizontal="JUSTIFY" vertical="CENTER"/>
        <hh:breakSetting breakLatinWord="KEEP_WORD" breakNonLatinWord="KEEP_WORD" widowOrphan="1" keepWithNext="1" keepLines="1" pageBreakBefore="1" lineWrap="BREAK"/>
        <hh:autoSpacing eAsianEng="1" eAsianNum="1"/>
      </hh:paraPr>
    </hh:paraProperties>
  </hh:refList>
</hh:head>"##;

        let (doc_info, _) = parse_hwpx_header(xml).expect("HWPX header parse");
        let ps = &doc_info.para_shapes[1];
        assert_eq!(
            ps.attr1 & ((1 << 16) | (1 << 17) | (1 << 18) | (1 << 19)),
            (1 << 16) | (1 << 17) | (1 << 18) | (1 << 19),
            "breakSetting은 attr1 16-19에만 기록해야 한다"
        );
        assert_eq!(
            ps.attr2 & ((1 << 4) | (1 << 5)),
            (1 << 4) | (1 << 5),
            "autoSpacing은 attr2 4/5에 기록해야 한다"
        );
        assert_eq!(
            ps.attr2 & ((1 << 6) | (1 << 7) | (1 << 8)),
            0,
            "구 breakSetting attr2 6-8 규약을 새 HWPX 입력에 만들면 안 된다"
        );
    }

    #[test]
    fn test_parse_hwpx_para_shape_snap_to_grid_bit() {
        let xml = r##"<?xml version="1.0" encoding="UTF-8"?>
<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head">
    <hh:refList>
    <hh:paraProperties itemCnt="3">
      <hh:paraPr id="1" tabPrIDRef="0">
        <hh:align horizontal="JUSTIFY" vertical="BASELINE"/>
      </hh:paraPr>
      <hh:paraPr id="2" tabPrIDRef="0" snapToGrid="0">
        <hh:align horizontal="JUSTIFY" vertical="BASELINE"/>
      </hh:paraPr>
      <hh:paraPr id="3" tabPrIDRef="0" snapToGrid="1">
        <hh:align horizontal="JUSTIFY" vertical="BASELINE"/>
      </hh:paraPr>
    </hh:paraProperties>
  </hh:refList>
</hh:head>"##;

        let (doc_info, _) = parse_hwpx_header(xml).unwrap();

        // paraPr id="1"/"2"/"3" → index 1/2/3 (index 0 은 정의되지 않아 default).
        assert_eq!(doc_info.para_shapes[1].attr1 & (1 << 8), 1 << 8);
        assert_eq!(doc_info.para_shapes[2].attr1 & (1 << 8), 0);
        assert_eq!(doc_info.para_shapes[3].attr1 & (1 << 8), 1 << 8);
    }

    #[test]
    fn test_parse_color_rgb() {
        let attr_data = b"#FF0000";
        // 빨강: RRGGBB → 0x000000FF (BBGGRR)
        let xml = r##"<e color="#FF0000"/>"##.to_string();
        let mut reader = Reader::from_str(&xml);
        let mut buf = Vec::new();
        if let Ok(Event::Empty(ref e)) = reader.read_event_into(&mut buf) {
            for attr in e.attributes().flatten() {
                if attr.key.as_ref().as_bytes() == b"color" {
                    assert_eq!(parse_color(&attr), 0x000000FF);
                }
            }
        }
    }

    #[test]
    fn test_parse_color_none() {
        let xml = r#"<e color="none"/>"#;
        let mut reader = Reader::from_str(xml);
        let mut buf = Vec::new();
        if let Ok(Event::Empty(ref e)) = reader.read_event_into(&mut buf) {
            for attr in e.attributes().flatten() {
                if attr.key.as_ref().as_bytes() == b"color" {
                    assert_eq!(parse_color(&attr), 0xFFFFFFFF);
                }
            }
        }
    }

    #[test]
    fn parse_border_line_type_accepts_3d_styles() {
        use crate::model::style::BorderLineType;
        // 방출측 border_line_type_str 이 내는 3D 계열 문자열이 Solid 로 유실되지 않아야 한다.
        let cases = [
            ("THICK3D", BorderLineType::Thick3D),
            ("THICKREV3D", BorderLineType::Thick3DReverse),
            ("3D", BorderLineType::Thin3D),
            ("REV3D", BorderLineType::Thin3DReverse),
        ];
        for (value, expected) in cases {
            let xml = format!(r#"<e type="{value}"/>"#);
            let mut reader = Reader::from_str(&xml);
            let mut buf = Vec::new();
            if let Ok(Event::Empty(ref e)) = reader.read_event_into(&mut buf) {
                for attr in e.attributes().flatten() {
                    if attr.key.as_ref().as_bytes() == b"type" {
                        assert_eq!(parse_border_line_type(&attr), expected, "{value}");
                    }
                }
            }
        }
    }

    #[test]
    fn parse_border_fill_line_type_uses_hwp5_dash_dot_contract() {
        use crate::model::style::BorderLineType;

        let xml = r##"<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head">
  <hh:refList>
    <hh:borderFills itemCnt="1">
      <hh:borderFill id="1" threeD="0" shadow="0" centerLine="NONE" breakCellSeparateLine="0">
        <hh:leftBorder type="DASH" width="0.12 mm" color="#000000"/>
        <hh:rightBorder type="DOT" width="0.12 mm" color="#000000"/>
      </hh:borderFill>
    </hh:borderFills>
  </hh:refList>
</hh:head>"##;

        let (doc_info, _) = parse_hwpx_header(xml).expect("HWPX borderFill parse");
        assert_eq!(
            doc_info.border_fills[0].borders[0].line_type,
            BorderLineType::Dot
        );
        assert_eq!(
            doc_info.border_fills[0].borders[1].line_type,
            BorderLineType::Dash
        );
    }

    #[test]
    fn issue3551_odd_tab_position_prefers_exact_default() {
        // [#3551] 홀수 저장값은 case(=저장값/2)로 정확히 표현되지 않는다(101 → 50).
        // 원값이 default 에 그대로 있으므로 어긋난 항목만 default 로 되살려야
        // 왕복이 고정점이 된다. #3368 이 paraPr 여백에서 지적한 것과 같은 계약.
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head"
         xmlns:hp="http://www.hancom.co.kr/hwpml/2011/paragraph">
  <hh:refList>
    <hh:tabProperties itemCnt="1">
      <hh:tabPr id="0" autoTabLeft="0" autoTabRight="0">
        <hp:switch>
          <hp:case hp:required-namespace="http://www.hancom.co.kr/hwpml/2016/HwpUnitChar">
            <hh:tabItem pos="50" type="LEFT" leader="NONE" unit="HWPUNIT"/>
          </hp:case>
          <hp:default>
            <hh:tabItem pos="101" type="LEFT" leader="NONE"/>
          </hp:default>
        </hp:switch>
        <hp:switch>
          <hp:case hp:required-namespace="http://www.hancom.co.kr/hwpml/2016/HwpUnitChar">
            <hh:tabItem pos="1644" type="LEFT" leader="NONE" unit="HWPUNIT"/>
          </hp:case>
          <hp:default>
            <hh:tabItem pos="3288" type="LEFT" leader="NONE"/>
          </hp:default>
        </hp:switch>
      </hh:tabPr>
    </hh:tabProperties>
  </hh:refList>
</hh:head>"#;
        let doc_info = parse_hwpx_header(xml).expect("header parse");
        let tabs = &doc_info.0.tab_defs[0].tabs;
        assert_eq!(
            tabs[0].position, 101,
            "홀수 위치는 default 원값(101)이어야 함 — case×2 는 100 으로 1 잃는다"
        );
        assert_eq!(
            tabs[1].position, 3288,
            "짝수 위치는 종전대로 case×2(3288) 와 default 가 일치"
        );
    }

    #[test]
    fn parse_tab_item_leader_double_slim_maps_to_8() {
        // 방출측 tab_leader_str 이 fill_type 8 을 "DOUBLE_SLIM" 으로 내므로 파서도 8 로
        // 받아야 이중실선 탭 리더가 왕복 보존된다(종전엔 _ => 0/NONE 유실).
        let xml = r#"<hh:tabItem pos="1000" type="LEFT" leader="DOUBLE_SLIM"/>"#;
        let mut reader = Reader::from_str(xml);
        let mut buf = Vec::new();
        match reader.read_event_into(&mut buf) {
            Ok(Event::Empty(ref e)) => {
                assert_eq!(
                    parse_tab_item(e, false).fill_type,
                    8,
                    "DOUBLE_SLIM → fill_type 8"
                );
            }
            other => panic!("tabItem not parsed: {other:?}"),
        }
    }

    #[test]
    fn test_parse_alignment() {
        let cases = [
            ("CENTER", Alignment::Center),
            ("DISTRIBUTE", Alignment::Distribute),
            ("DISTRIBUTE_SPACE", Alignment::Split),
        ];

        for (value, expected) in cases {
            let xml = format!(r#"<e horizontal="{value}"/>"#);
            let mut reader = Reader::from_str(&xml);
            let mut buf = Vec::new();
            if let Ok(Event::Empty(ref e)) = reader.read_event_into(&mut buf) {
                for attr in e.attributes().flatten() {
                    if attr.key.as_ref().as_bytes() == b"horizontal" {
                        assert_eq!(parse_alignment(&attr), expected);
                    }
                }
            }
        }
    }

    #[test]
    fn test_parse_vertical_alignment_bits() {
        let xml = r#"<e vertical="CENTER"/>"#;
        let mut reader = Reader::from_str(xml);
        let mut buf = Vec::new();
        if let Ok(Event::Empty(ref e)) = reader.read_event_into(&mut buf) {
            for attr in e.attributes().flatten() {
                if attr.key.as_ref().as_bytes() == b"vertical" {
                    assert_eq!(parse_vertical_alignment_bits(&attr), 2);
                }
            }
        }
    }

    #[test]
    fn test_parse_hwpx_memo_shape_record() {
        let xml = r##"<?xml version="1.0" encoding="UTF-8"?>
<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head">
  <hh:refList>
    <hh:memoProperties itemCnt="1">
      <hh:memoPr id="1" width="15591" lineWidth="5" lineType="DASH"
        lineColor="#A9A9A9" fillColor="#FDFCC6" activeColor="#C0DBFB"
        memoType="NOMAL"/>
    </hh:memoProperties>
  </hh:refList>
</hh:head>"##;

        let (doc_info, _) = parse_hwpx_header(xml).unwrap();
        let memo_records: Vec<_> = doc_info
            .extra_records
            .iter()
            .filter(|record| record.tag_id == tags::HWPTAG_MEMO_SHAPE)
            .collect();

        assert_eq!(doc_info.memo_shape_count, 1);
        assert_eq!(memo_records.len(), 1);
        assert_eq!(
            memo_records[0].data,
            vec![
                0xe7, 0x3c, 0x00, 0x00, 0x03, 0x05, 0xa9, 0xa9, 0xa9, 0x00, 0xfd, 0xfc, 0xc6, 0x00,
                0xc0, 0xdb, 0xfb, 0x00, 0x00, 0x00, 0x00, 0x00,
            ]
        );
    }

    #[test]
    fn test_parse_hwpx_memo_shape_solid_line_type_uses_hwp5_value() {
        assert_eq!(parse_memo_line_type("SOLID"), 1);
        assert_eq!(parse_memo_line_type("DASH"), 3);
    }

    #[test]
    fn test_parse_hwpx_font_type_info_and_hwp5_default_name() {
        let xml = r##"<?xml version="1.0" encoding="UTF-8"?>
<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head">
  <hh:refList>
    <hh:fontfaces itemCnt="1">
      <hh:fontface lang="HANGUL" fontCnt="2">
        <hh:font id="0" face="한컴바탕" type="TTF" isEmbedded="0">
          <hh:typeInfo familyType="FCAT_GOTHIC" weight="6" proportion="0" contrast="0" strokeVariation="1" armStyle="1" letterform="1" midline="1" xHeight="1"/>
        </hh:font>
        <hh:font id="1" face="신명 견명조" type="HFT" isEmbedded="0">
          <hh:typeInfo familyType="FCAT_MYUNGJO" weight="0" proportion="0" contrast="0" strokeVariation="0" armStyle="0" letterform="0" midline="0" xHeight="0"/>
        </hh:font>
      </hh:fontface>
    </hh:fontfaces>
  </hh:refList>
</hh:head>"##;

        let (doc_info, _) = parse_hwpx_header(xml).unwrap();
        let ttf = &doc_info.font_faces[0][0];
        let hft = &doc_info.font_faces[0][1];

        assert_eq!(ttf.alt_type, 1);
        assert_eq!(ttf.type_info, Some([2, 3, 6, 0, 0, 1, 1, 1, 1, 1]));
        assert_eq!(ttf.default_name, Some("Haansoft Batang".to_string()));
        assert_eq!(hft.alt_type, 2);
        assert_eq!(hft.type_info, Some([1, 0, 0, 0, 0, 0, 0, 0, 0, 0]));
        assert_eq!(
            hft.default_name,
            Some("Sinmyeong Gyeonmyeongjo".to_string())
        );
    }

    #[test]
    fn extract_head_tail_captures_settings_region() {
        let xml = r##"<hh:head><hh:beginNum/><hh:refList><hh:fontfaces/></hh:refList><hh:compatibleDocument targetProgram="HWP201X"><hh:layoutCompatibility/></hh:compatibleDocument><hh:trackchageConfig flags="56"/></hh:head>"##;
        assert_eq!(
            extract_head_tail(xml),
            Some(r#"<hh:compatibleDocument targetProgram="HWP201X"><hh:layoutCompatibility/></hh:compatibleDocument><hh:trackchageConfig flags="56"/>"#.to_string()),
            "refList 와 head 닫는 태그 사이 설정 구간을 그대로 추출해야 함"
        );
        // 설정이 없으면 빈 문자열로 보존(원본에 없었음을 구분; 폴백과 다름).
        assert_eq!(
            extract_head_tail("<hh:head><hh:refList></hh:refList></hh:head>"),
            Some(String::new())
        );
        // 경계 마커가 없으면 None → serializer 하드코딩 폴백.
        assert_eq!(extract_head_tail("<other/>"), None);
    }

    #[test]
    fn test_parse_hwpx_subst_font_captures_all_attributes() {
        // HFT 글꼴이 TTF 대체 글꼴을 갖는 경우(부모와 type 이 다를 수 있음) +
        // substFont 와 typeInfo 가 함께 있는 경우 두 가지를 모두 검증.
        let xml = r##"<?xml version="1.0" encoding="UTF-8"?>
<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head">
  <hh:refList>
    <hh:fontfaces itemCnt="1">
      <hh:fontface lang="HANGUL" fontCnt="2">
        <hh:font id="0" face="HCI Poppy" type="HFT" isEmbedded="0">
          <hh:substFont face="한컴바탕" type="TTF" isEmbedded="0" binaryItemIDRef=""/>
        </hh:font>
        <hh:font id="1" face="바탕" type="TTF" isEmbedded="0">
          <hh:substFont face="함초롬바탕" type="TTF" isEmbedded="0" binaryItemIDRef=""/>
          <hh:typeInfo familyType="FCAT_GOTHIC" weight="6" proportion="0" contrast="0" strokeVariation="1" armStyle="1" letterform="1" midline="1" xHeight="1"/>
        </hh:font>
      </hh:fontface>
    </hh:fontfaces>
  </hh:refList>
</hh:head>"##;

        let (doc_info, _) = parse_hwpx_header(xml).unwrap();
        let hft = &doc_info.font_faces[0][0];
        let ttf = &doc_info.font_faces[0][1];

        // 부모 type=HFT(2) 이지만 대체 글꼴 type=TTF(1) — 독립 보존.
        assert_eq!(hft.alt_type, 2);
        assert_eq!(
            hft.subst_font,
            Some(SubstFont {
                face: "한컴바탕".to_string(),
                font_type: 1,
                is_embedded: false,
                bin_item_id_ref: String::new(),
                resolved_bin_data_id: None,
            })
        );
        assert_eq!(hft.type_info, None);

        // substFont 와 typeInfo 공존.
        assert_eq!(
            ttf.subst_font,
            Some(SubstFont {
                face: "함초롬바탕".to_string(),
                font_type: 1,
                is_embedded: false,
                bin_item_id_ref: String::new(),
                resolved_bin_data_id: None,
            })
        );
        assert_eq!(ttf.type_info, Some([2, 3, 6, 0, 0, 1, 1, 1, 1, 1]));
    }

    #[test]
    fn parse_empty_winbrush_preserves_solid_for_lossless_roundtrip() {
        // [Finding 12] winBrush faceColor="none"+무늬없음 은 렌더상 빈 채우기이므로
        // fill_type=None 으로 두되, winBrush 요소 자체는 원본에 있었으므로 solid 를
        // 보존해야 직렬화 때 그대로 복원된다. 종전엔 solid 를 버려 요소가 누락됐다.
        use crate::model::style::FillType;
        let xml = r##"<?xml version="1.0" encoding="UTF-8"?>
<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head" xmlns:hc="http://www.hancom.co.kr/hwpml/2011/core">
  <hh:refList>
    <hh:borderFills itemCnt="1">
      <hh:borderFill id="1" threeD="0" shadow="0" centerLine="NONE" breakCellSeparateLine="0">
        <hh:slash type="NONE" Crooked="0" isCounter="0"/>
        <hh:backSlash type="NONE" Crooked="0" isCounter="0"/>
        <hh:leftBorder type="NONE" width="0.1 mm" color="#000000"/>
        <hh:rightBorder type="NONE" width="0.1 mm" color="#000000"/>
        <hh:topBorder type="NONE" width="0.1 mm" color="#000000"/>
        <hh:bottomBorder type="NONE" width="0.1 mm" color="#000000"/>
        <hc:fillBrush>
          <hc:winBrush faceColor="none" hatchColor="#FF000000" alpha="0"/>
        </hc:fillBrush>
      </hh:borderFill>
    </hh:borderFills>
  </hh:refList>
</hh:head>"##;

        for color in ["none", "#FFFFFFFF", "#ffffffff"] {
            let xml = xml.replace("faceColor=\"none\"", &format!("faceColor=\"{color}\""));
            let (doc_info, _) = parse_hwpx_header(&xml).unwrap();
            let bf = &doc_info.border_fills[0];

            // 렌더는 빈 채우기.
            assert_eq!(
                bf.fill.fill_type,
                FillType::None,
                "빈 winBrush 는 렌더상 채움 없음"
            );
            // 직렬화 복원을 위해 solid 데이터는 보존.
            let solid = bf
                .fill
                .solid
                .as_ref()
                .expect("winBrush solid 데이터 보존 필요");
            assert_eq!(
                solid.background_color, 0xFFFF_FFFF,
                "faceColor=none 센티넬 보존"
            );
            assert_eq!(
                solid.pattern_color, 0xFF00_0000,
                "hatchColor=#FF000000 보존"
            );
            assert_eq!(solid.pattern_type, -1, "무늬 없음");
        }
    }

    #[test]
    fn test_parse_char_pr_preserves_shadow_offsets_even_when_shadow_is_none() {
        let xml = r##"<?xml version="1.0" encoding="UTF-8"?>
<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head">
  <hh:refList>
    <hh:fontfaces itemCnt="1">
      <hh:fontface lang="HANGUL" fontCnt="1">
        <hh:font id="0" face="함초롬바탕" type="TTF"/>
      </hh:fontface>
    </hh:fontfaces>
    <hh:charProperties itemCnt="1">
      <hh:charPr id="0" height="1200" textColor="#000000" shadeColor="none" useFontSpace="0" useKerning="0" symMark="NONE">
        <hh:fontRef hangul="0" latin="0" hanja="0" japanese="0" other="0" symbol="0" user="0"/>
        <hh:shadow type="NONE" color="#C0C0C0" offsetX="10" offsetY="10"/>
      </hh:charPr>
    </hh:charProperties>
  </hh:refList>
</hh:head>"##;

        let (doc_info, _) = parse_hwpx_header(xml).unwrap();
        let cs = &doc_info.char_shapes[0];

        assert_eq!(cs.shadow_type, 0);
        assert_eq!(cs.shadow_color, 0x00C0C0C0);
        assert_eq!(cs.shadow_offset_x, 10);
        assert_eq!(cs.shadow_offset_y, 10);
    }

    /// [#4141] `<hh:relSz>` 자식이 없는 `charPr` 은 OWPML 기본값 100 으로 남아야 한다.
    ///
    /// 종전엔 `CharShape::default()` 의 파생값 0 이 남아, 그 IR 을 그대로 방출하는 라이터
    /// (`serializer/hwpx/header.rs:638`, `serializer/char_shape.rs:21`)를 통해 유효범위
    /// 10~250 밖의 `relSz="0"` 이 저장됐다. 한컴은 `크기 × 상대크기%` 로 해석한다.
    #[test]
    fn char_pr_without_rel_sz_child_defaults_to_100_percent() {
        let xml = r##"<?xml version="1.0" encoding="UTF-8"?>
<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head">
  <hh:refList>
    <hh:charProperties itemCnt="1">
      <hh:charPr id="0" height="1000" textColor="#000000" shadeColor="none" useFontSpace="0" useKerning="0" symMark="NONE">
        <hh:fontRef hangul="0" latin="0" hanja="0" japanese="0" other="0" symbol="0" user="0"/>
        <hh:ratio hangul="95" latin="95" hanja="95" japanese="95" other="95" symbol="95" user="95"/>
      </hh:charPr>
    </hh:charProperties>
  </hh:refList>
</hh:head>"##;

        let (doc_info, _) = parse_hwpx_header(xml).unwrap();

        assert_eq!(
            doc_info.char_shapes[0].relative_sizes, [100; 7],
            "relSz 자식이 없으면 OWPML 기본값 100 이어야 한다 (Header XML schema.xml:716-728)"
        );
        // 명시된 장평은 그대로 살아야 한다 — 기본값 채움이 실제 값을 덮으면 안 된다.
        assert_eq!(doc_info.char_shapes[0].ratios, [95; 7]);
    }

    /// [#4141] `charPr` id 갭을 메우는 자리도 유효한 상대크기를 가져야 한다.
    ///
    /// `parse_char_properties` 는 `id` 를 배열 인덱스로 쓰고 빈 자리를
    /// `resize_with(idx + 1, CharShape::default)` 로 메운다. 그 자리가 참조되면
    /// 저장 바이트에 relSz=0 이 그대로 나간다.
    #[test]
    fn char_pr_id_gap_filler_gets_valid_relative_size() {
        let xml = r##"<?xml version="1.0" encoding="UTF-8"?>
<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head">
  <hh:refList>
    <hh:charProperties itemCnt="2">
      <hh:charPr id="0" height="1000" textColor="#000000" shadeColor="none" useFontSpace="0" useKerning="0" symMark="NONE">
        <hh:relSz hangul="100" latin="100" hanja="100" japanese="100" other="100" symbol="100" user="100"/>
      </hh:charPr>
      <hh:charPr id="3" height="1000" textColor="#000000" shadeColor="none" useFontSpace="0" useKerning="0" symMark="NONE">
        <hh:relSz hangul="100" latin="100" hanja="100" japanese="100" other="100" symbol="100" user="100"/>
      </hh:charPr>
    </hh:charProperties>
  </hh:refList>
</hh:head>"##;

        let (doc_info, _) = parse_hwpx_header(xml).unwrap();

        assert!(
            doc_info.char_shapes.len() >= 4,
            "id 3 까지 자리가 잡혀야 한다: {}",
            doc_info.char_shapes.len()
        );
        for (id, cs) in doc_info.char_shapes.iter().enumerate() {
            assert!(
                cs.relative_sizes.iter().all(|&v| (10..=250).contains(&v)),
                "charPr id={id} (갭 채움 자리 포함)의 상대크기가 유효범위 10~250 밖이다: {:?}",
                cs.relative_sizes
            );
        }
    }

    #[test]
    fn parse_char_pr_captures_sym_mark() {
        // symMark(강조점)은 종전에 파서가 no-op 으로 무시해 hwpx 재로드 시 NONE 으로 유실됐다.
        // 방출측 sym_mark_str 의 모든 유효 문자열을 역방향으로 보존한다.
        for (sym_mark, expected) in [
            ("NONE", 0),
            ("DOT_ABOVE", 1),
            ("RING_ABOVE", 2),
            ("TILDE", 3),
            ("CARON", 4),
            ("SIDE", 5),
            ("COLON", 6),
        ] {
            let xml = format!(
                r##"<?xml version="1.0" encoding="UTF-8"?>
<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head">
  <hh:refList>
    <hh:charProperties itemCnt="1">
      <hh:charPr id="0" height="1000" textColor="#000000" shadeColor="none" useFontSpace="0" useKerning="0" symMark="{sym_mark}">
        <hh:fontRef hangul="0" latin="0" hanja="0" japanese="0" other="0" symbol="0" user="0"/>
      </hh:charPr>
    </hh:charProperties>
  </hh:refList>
</hh:head>"##
            );
            let (doc_info, _) = parse_hwpx_header(&xml).unwrap();
            assert_eq!(
                doc_info.char_shapes[0].emphasis_dot, expected,
                "symMark={sym_mark} 가 emphasis_dot={expected} 로 파싱돼야 함"
            );
        }
    }

    #[test]
    fn test_parse_char_pr_captures_use_kerning() {
        // [Finding 20] useKerning 은 종전에 파서가 무시해 항상 false 로 직렬화됐다.
        // 이제 cs.kerning 으로 보존해 round-trip 무손실.
        let xml = r##"<?xml version="1.0" encoding="UTF-8"?>
<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head">
  <hh:refList>
    <hh:charProperties itemCnt="2">
      <hh:charPr id="0" height="1000" textColor="#000000" shadeColor="none" useFontSpace="0" useKerning="1" symMark="NONE">
        <hh:fontRef hangul="0" latin="0" hanja="0" japanese="0" other="0" symbol="0" user="0"/>
      </hh:charPr>
      <hh:charPr id="1" height="1000" textColor="#000000" shadeColor="none" useFontSpace="0" useKerning="0" symMark="NONE">
        <hh:fontRef hangul="0" latin="0" hanja="0" japanese="0" other="0" symbol="0" user="0"/>
      </hh:charPr>
    </hh:charProperties>
  </hh:refList>
</hh:head>"##;

        let (doc_info, _) = parse_hwpx_header(xml).unwrap();
        assert!(
            doc_info.char_shapes[0].kerning,
            "useKerning=1 → kerning=true"
        );
        assert!(
            !doc_info.char_shapes[1].kerning,
            "useKerning=0 → kerning=false"
        );
    }

    #[test]
    fn test_is_real_strike_shape_valid_shapes() {
        // OWPML LineSym2 전체 — 모두 true
        for shape in &[
            "SOLID",
            "DASH",
            "DOT",
            "DASH_DOT",
            "DASH_DOT_DOT",
            "LONG_DASH",
            "CIRCLE",
            "DOUBLE_SLIM",
            "SLIM_THICK",
            "THICK_SLIM",
            "SLIM_THICK_SLIM",
            "WAVE",
            "DOUBLEWAVE",
            "DOUBLE_WAVE",
        ] {
            assert!(
                line_shape_id(shape).is_some(),
                "{} should be a real strike shape",
                shape
            );
        }
    }

    #[test]
    fn test_is_real_strike_shape_placeholder_none() {
        assert!(line_shape_id("NONE").is_none());
    }

    #[test]
    fn test_is_real_strike_shape_placeholder_3d() {
        // 한컴 익스포터의 대표 placeholder — 본문 전체가 취소선으로 찍히던 버그
        assert!(line_shape_id("3D").is_none());
    }

    #[test]
    fn test_is_real_strike_shape_unknown_fail_closed() {
        // 미래에 한컴이 추가할 수 있는 placeholder. 블랙리스트였다면 true로
        // 오인식되어 본문에 취소선이 그려질 것이다. 화이트리스트는 false.
        assert!(line_shape_id("4D").is_none());
        assert!(line_shape_id("Ghost").is_none());
        assert!(line_shape_id("").is_none());
        assert!(line_shape_id("solid").is_none()); // 대소문자 구분
    }

    /// `slash`/`backSlash` 의 type 속성으로 [`parse_slash_shape_code`] 를 호출한다.
    fn slash_code(type_val: &str) -> u8 {
        let xml = format!(r#"<e type="{type_val}"/>"#);
        let mut reader = Reader::from_str(&xml);
        let mut buf = Vec::new();
        if let Ok(Event::Empty(ref e)) = reader.read_event_into(&mut buf) {
            for attr in e.attributes().flatten() {
                if attr.key.as_ref().as_bytes() == b"type" {
                    return parse_slash_shape_code(&attr);
                }
            }
        }
        panic!("type 속성 파싱 실패");
    }

    #[test]
    fn test_parse_slash_shape_code() {
        // 형태 enum → HWP5 attr 3비트 방향 코드. (선 종류가 아님)
        assert_eq!(slash_code("NONE"), 0);
        assert_eq!(slash_code("CENTER"), 0b010);
        assert_eq!(slash_code("CENTER_BELOW"), 0b011);
        assert_eq!(slash_code("CENTER_ABOVE"), 0b110);
        // 미지 형태는 3방향(0b111)으로 폴백.
        assert_eq!(slash_code("ALL"), 0b111);
    }

    #[test]
    fn test_set_diagonal_attr_bits() {
        let mut bf = BorderFill::default();
        // slash = shift 2 (bits 2~4)
        set_diagonal_attr_bits(&mut bf, 2, 0b010);
        assert_eq!((bf.attr >> 2) & 0x07, 0b010);
        // backSlash = shift 5 (bits 5~7), slash 비트 보존
        set_diagonal_attr_bits(&mut bf, 5, 0b011);
        assert_eq!((bf.attr >> 5) & 0x07, 0b011);
        assert_eq!((bf.attr >> 2) & 0x07, 0b010);
        // code 0 → 비트 클리어
        set_diagonal_attr_bits(&mut bf, 2, 0);
        assert_eq!((bf.attr >> 2) & 0x07, 0);
    }

    /// 단일 borderFill 을 헤더 XML 로 감싸 파싱한 뒤 첫 borderFill 을 돌려준다.
    fn parse_single_border_fill(border_fill_xml: &str) -> BorderFill {
        let xml = format!(
            r##"<?xml version="1.0" encoding="UTF-8"?>
<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head"
         xmlns:hc="http://www.hancom.co.kr/hwpml/2011/core">
  <hh:refList>
    <hh:borderFills itemCnt="1">{border_fill_xml}</hh:borderFills>
  </hh:refList>
</hh:head>"##
        );
        let (doc_info, _) = parse_hwpx_header(&xml).unwrap();
        doc_info
            .border_fills
            .into_iter()
            .next()
            .expect("borderFill 파싱 실패")
    }

    #[test]
    fn test_border_fill_three_d_attr_parsed() {
        // threeD="1" 은 파서가 읽어 모델에 보존해야 한다(직렬화 시 하드코딩 "0" 방지).
        let bf = parse_single_border_fill(r#"<hh:borderFill id="9" threeD="1"></hh:borderFill>"#);
        assert!(bf.three_d, "threeD=\"1\" 이 bf.three_d 로 파싱되어야 함");
    }

    #[test]
    fn test_img_brush_total_keeps_total_mode() {
        let bf = parse_single_border_fill(
            r#"<hh:borderFill id="346">
                 <hh:fillBrush>
                   <hc:imgBrush mode="TOTAL" bright="50" contrast="-15" effect="REAL_PIC">
                     <hc:img binaryItemIDRef="image36"/>
                   </hc:imgBrush>
                 </hh:fillBrush>
               </hh:borderFill>"#,
        );

        let img = bf.fill.image.expect("image brush");
        assert_eq!(img.fill_mode, ImageFillMode::Total);
        assert_eq!(img.bin_data_id, 36);
        assert_eq!(
            (img.brightness, img.contrast),
            (-15, 50),
            "HWPX bright/contrast는 HWP5 공통 ImageFill 저장 순서로 정규화한다"
        );
    }

    #[test]
    fn test_slash_center_without_diagonal_no_line() {
        // #1038 회귀 가드: slash type="CENTER" 만 있고 <hh:diagonal> 가 없으면
        // 방향 비트만 설정되고 diagonal_type 은 0 으로 남아야 한다(대각선 미표시).
        let bf = parse_single_border_fill(
            r#"<hh:borderFill id="341">
                 <hh:slash type="CENTER" Crooked="0" isCounter="0"/>
                 <hh:backSlash type="NONE" Crooked="0" isCounter="0"/>
               </hh:borderFill>"#,
        );
        assert_eq!((bf.attr >> 2) & 0x07, 0b010, "slash 방향 비트 설정");
        assert_eq!((bf.attr >> 5) & 0x07, 0, "backSlash 비트 없음");
        assert_eq!(
            bf.diagonal.diagonal_type, 0,
            "diagonal 요소 없음 → diagonal_type 0 (대각선 미표시)"
        );
    }

    #[test]
    fn test_diagonal_element_sets_line_independent_of_slash() {
        // slash type="NONE" 이라도 <hh:diagonal type="SOLID"> 가 있으면
        // diagonal_type 은 선 종류에서 설정되고, slash 방향 비트는 0.
        let bf = parse_single_border_fill(
            r##"<hh:borderFill id="1">
                 <hh:slash type="NONE" Crooked="0" isCounter="0"/>
                 <hh:backSlash type="NONE" Crooked="0" isCounter="0"/>
                 <hh:diagonal type="SOLID" width="0.1 mm" color="#000000"/>
               </hh:borderFill>"##,
        );
        assert_eq!((bf.attr >> 2) & 0x07, 0, "slash 방향 비트 없음");
        assert_eq!(bf.diagonal.diagonal_type, 1, "diagonal SOLID → 선 종류 1");
    }

    #[test]
    fn test_center_line_vertical_sets_attr_and_direction() {
        let bf = parse_single_border_fill(
            r##"<hh:borderFill id="9" centerLine="VERTICAL">
                 <hh:slash type="NONE" Crooked="3" isCounter="0"/>
                 <hh:backSlash type="NONE" Crooked="0" isCounter="0"/>
                 <hh:diagonal type="SOLID" width="2.0 mm" color="#41C7F4"/>
               </hh:borderFill>"##,
        );

        assert_eq!(bf.center_line, CenterLine::Vertical);
        assert_ne!(bf.attr & (1 << 13), 0, "centerLine != NONE → bit 13 설정");
        assert_eq!((bf.attr >> 8) & 0x03, 3, "slash Crooked=3 보존");
        assert_eq!(
            bf.diagonal.diagonal_type, 1,
            "중심선도 diagonal 스타일 사용"
        );
        assert_eq!(bf.diagonal.color, 0x00F4_C741);
    }

    #[test]
    fn test_slash_crooked_preserves_two_bit_value() {
        let bf = parse_single_border_fill(
            r##"<hh:borderFill id="5">
                 <hh:slash type="NONE" Crooked="2" isCounter="0"/>
                 <hh:backSlash type="CENTER" Crooked="0" isCounter="0"/>
                 <hh:diagonal type="SOLID" width="0.1 mm" color="#000000"/>
               </hh:borderFill>"##,
        );

        assert_eq!((bf.attr >> 8) & 0x03, 2, "Crooked=2 보존");
        assert_eq!((bf.attr >> 5) & 0x07, 0b010, "backSlash CENTER 보존");
    }

    /// `<hh:charPr id="N">`/`<hh:paraPr id="N">`의 `id` 속성을 무시하고 XML 등장
    /// 순서(push 순서)를 그대로 배열 인덱스로 쓰면, id 가 등장 순서와 다르거나
    /// (역순) 중간이 비어 있을 때 `charPrIDRef`/`paraPrIDRef` 참조가 엉뚱한
    /// 항목으로 해석된다. 한컴이 내보내는 파일은 보통 id 순으로 정렬돼 있어
    /// 드러나지 않지만, OWPML 스펙상 id 는 임의 참조값일 뿐 등장 순서를
    /// 보장하지 않는다 (예: 스타일 편집기로 재정렬되거나 서드파티 생성기가
    /// 만든 파일).
    #[test]
    fn test_char_pr_id_out_of_order_resolves_by_id_not_document_order() {
        // id="1" 항목이 먼저, id="0" 항목이 나중에 등장 — 등장 순서 그대로
        // push 하면 char_shapes[0] 에 id="1"의 속성(height=2000)이 들어가
        // charPrIDRef="0" 참조가 실제로는 id="1" 의 서식을 받게 된다.
        let xml = r##"<?xml version="1.0" encoding="UTF-8"?>
<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head">
  <hh:refList>
    <hh:charProperties itemCnt="2">
      <hh:charPr id="1" height="2000" textColor="#000000" shadeColor="none" useFontSpace="0" useKerning="0" symMark="NONE">
        <hh:fontRef hangul="0" latin="0" hanja="0" japanese="0" other="0" symbol="0" user="0"/>
      </hh:charPr>
      <hh:charPr id="0" height="1000" textColor="#000000" shadeColor="none" useFontSpace="0" useKerning="0" symMark="NONE">
        <hh:fontRef hangul="0" latin="0" hanja="0" japanese="0" other="0" symbol="0" user="0"/>
      </hh:charPr>
    </hh:charProperties>
  </hh:refList>
</hh:head>"##;

        let (doc_info, _) = parse_hwpx_header(xml).unwrap();

        // charPrIDRef="0" 을 참조하는 run 은 id="0"(height=1000) 서식을 받아야 한다.
        let cs0 = doc_info
            .char_shapes
            .first()
            .expect("id=0 charPr 이 존재해야 함");
        assert_eq!(
            cs0.base_size, 1000,
            "charPrIDRef=0 은 id=\"0\" 항목이어야 함"
        );

        let cs1 = doc_info
            .char_shapes
            .get(1)
            .expect("id=1 charPr 이 존재해야 함");
        assert_eq!(
            cs1.base_size, 2000,
            "charPrIDRef=1 은 id=\"1\" 항목이어야 함"
        );
    }

    #[test]
    fn test_char_pr_huge_id_does_not_allocate_unbounded_memory() {
        // [#4281] id 는 XML 텍스트에서 그대로 온 usize 라, 상한 없이
        // resize_with(id+1, ..) 하면 몇 백 바이트짜리 파일로 수백 GB 할당을
        // 시도하다 abort 한다. 상한을 넘는 id 는 조용히 건너뛰어야 한다
        // (패닉/abort 없이 정상 반환, 해당 id 는 char_shapes 에 채워지지 않음).
        let xml = r##"<?xml version="1.0" encoding="UTF-8"?>
<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head">
  <hh:refList>
    <hh:charProperties itemCnt="1">
      <hh:charPr id="4000000000" height="1000" textColor="#000000" shadeColor="none" useFontSpace="0" useKerning="0" symMark="NONE">
        <hh:fontRef hangul="0" latin="0" hanja="0" japanese="0" other="0" symbol="0" user="0"/>
      </hh:charPr>
    </hh:charProperties>
  </hh:refList>
</hh:head>"##;

        let (doc_info, _) = parse_hwpx_header(xml).unwrap();
        assert!(
            doc_info.char_shapes.len() <= 65_536,
            "상한 초과 id 는 char_shapes 를 부풀리지 않아야 함 (len={})",
            doc_info.char_shapes.len()
        );
    }

    /// paraPr 도 charPr 과 동일한 결함을 공유한다: id 속성을 무시하고 등장 순서로
    /// push 하므로, id 가 비순차적이면 `paraPrIDRef` 가 잘못된 문단 서식을
    /// 가리킨다.
    #[test]
    fn test_para_pr_id_out_of_order_resolves_by_id_not_document_order() {
        let xml = r##"<?xml version="1.0" encoding="UTF-8"?>
<hh:head xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head">
  <hh:refList>
    <hh:paraProperties itemCnt="2">
      <hh:paraPr id="1" tabPrIDRef="0">
        <hh:align horizontal="RIGHT"/>
      </hh:paraPr>
      <hh:paraPr id="0" tabPrIDRef="0">
        <hh:align horizontal="LEFT"/>
      </hh:paraPr>
    </hh:paraProperties>
  </hh:refList>
</hh:head>"##;

        let (doc_info, _) = parse_hwpx_header(xml).unwrap();

        let ps0 = doc_info
            .para_shapes
            .first()
            .expect("id=0 paraPr 이 존재해야 함");
        assert_eq!(
            ps0.alignment,
            Alignment::Left,
            "paraPrIDRef=0 은 id=\"0\"(LEFT) 항목이어야 함"
        );

        let ps1 = doc_info
            .para_shapes
            .get(1)
            .expect("id=1 paraPr 이 존재해야 함");
        assert_eq!(
            ps1.alignment,
            Alignment::Right,
            "paraPrIDRef=1 은 id=\"1\"(RIGHT) 항목이어야 함"
        );
    }
}
