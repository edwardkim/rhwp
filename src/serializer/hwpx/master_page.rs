//! 바탕쪽(MasterPage) HWPX 직렬화.
//!
//! 바탕쪽은 패키지의 별도 파일 `Contents/masterpage{N}.xml` (`<masterPage>` 루트)로 저장되고,
//! content.hpf manifest 의 `<opf:item id="masterpage{N}">` 로 등록되며, section XML 의 secPr
//! 내부 `<hp:masterPage idRef="masterpage{N}"/>` 로 참조된다. 파서(parse_hwpx_master_page)의 역.
//!
//! 종전 HWPX 직렬화는 바탕쪽을 전혀 쓰지 않아 라운드트립에서 소실되었다(렌더 노드 손실 →
//! 시각 회귀). 본 모듈이 그 직렬화 축을 채운다.

use crate::model::header_footer::{HeaderFooterApply, MasterPage};

use super::context::SerializeContext;
use super::section::{render_detached_paragraph_parts_with_storage, render_hp_p_open_with_storage};
use super::utils::{xml_error, xml_value};
use super::SerializeError;

/// `<masterPage>`/section XML 공용 네임스페이스 블록 (empty_section0.xml 와 동일).
const XMLNS: &str = r#"xmlns:ha="http://www.hancom.co.kr/hwpml/2011/app" xmlns:hp="http://www.hancom.co.kr/hwpml/2011/paragraph" xmlns:hp10="http://www.hancom.co.kr/hwpml/2016/paragraph" xmlns:hs="http://www.hancom.co.kr/hwpml/2011/section" xmlns:hc="http://www.hancom.co.kr/hwpml/2011/core" xmlns:hh="http://www.hancom.co.kr/hwpml/2011/head" xmlns:hhs="http://www.hancom.co.kr/hwpml/2011/history" xmlns:hm="http://www.hancom.co.kr/hwpml/2011/master-page" xmlns:hpf="http://www.hancom.co.kr/schema/2011/hpf" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:opf="http://www.idpf.org/2007/opf/" xmlns:ooxmlchart="http://www.hancom.co.kr/hwpml/2016/ooxmlchart" xmlns:hwpunitchar="http://www.hancom.co.kr/hwpml/2016/HwpUnitChar" xmlns:epub="http://www.idpf.org/2007/ops" xmlns:config="urn:oasis:names:tc:opendocument:xmlns:config:1.0""#;

/// 바탕쪽 적용 유형 문자열 (parser `parse_hwpx_master_page_type` 의 역).
/// 확장 바탕쪽(is_extension)은 ext_flags 의 optional 비트(0x04)로 LAST_PAGE/OPTIONAL_PAGE 구분.
fn master_page_type_str(mp: &MasterPage) -> &'static str {
    if mp.is_extension {
        if mp.optional_page_number.is_some() || mp.ext_flags & 0x04 != 0 {
            "OPTIONAL_PAGE"
        } else {
            "LAST_PAGE"
        }
    } else {
        match mp.apply_to {
            HeaderFooterApply::Even => "EVEN",
            HeaderFooterApply::Odd => "ODD",
            HeaderFooterApply::Both => "BOTH",
        }
    }
}

/// pageDuplicate 문자열 (parser 의 역). 확장 바탕쪽은 replace_base 면 "0", 그 외 overlap 기준.
///
/// [#6323] 종전에는 첫 가지가 `ext_flags & 0x04 == 0`(LAST_PAGE 전용)이라 OPTIONAL_PAGE 가
/// `overlap` 가지로 떨어졌다. 파서는 확장 바탕쪽의 `overlap` 을 `pageDuplicate` 와 무관하게
/// 항상 `true` 로 세우므로, `pageDuplicate="0"` 으로 읽은 OPTIONAL_PAGE 를 저장하면
/// `"1"` 이 되어 **원본과 다른 문서**가 나왔다. 재파싱하면 `replace_base` 가 false 로
/// 뒤집혀 바탕쪽이 대체되지 않고 덧그려진다(`visual_roundtrip_baseline` 구조 불일치).
///
/// 파서가 `is_last_page || is_optional_page` 로 `replace_base` 를 세우므로 이쪽도 같은
/// 경계를 쓴다 — `is_extension` 이면 `replace_base` 가 권위이고, 기본 바탕쪽만 `overlap`
/// 을 본다.
fn page_duplicate_str(mp: &MasterPage) -> &'static str {
    if mp.is_extension {
        // LAST_PAGE · OPTIONAL_PAGE
        if mp.replace_base {
            "0"
        } else {
            "1"
        }
    } else if mp.overlap {
        "1"
    } else {
        "0"
    }
}

/// 바탕쪽 1개를 `Contents/masterpage{N}.xml` 내용으로 직렬화한다.
/// `id` 는 manifest/idRef 와 일치해야 하는 식별자(예: `masterpage0`).
pub fn render_master_page_xml(mp: &MasterPage, id: &str, ctx: &mut SerializeContext) -> String {
    render_master_page_xml_with_storage(mp, id, ctx, &crate::storage::Unbounded)
        .expect("unbounded master-page XML")
}

pub(crate) fn render_master_page_xml_with_storage<S: crate::storage::Storage>(
    mp: &MasterPage,
    id: &str,
    ctx: &mut SerializeContext,
    storage: &S,
) -> Result<String, SerializeError>
where
    S::Error: std::fmt::Display,
{
    storage.bytes(0).map_err(xml_error)?;

    let mut body = String::new();
    let mut vert_cursor: u32 = 0;
    for p in &mp.paragraphs {
        let (runs, linesegs, advance) =
            render_detached_paragraph_parts_with_storage(p, vert_cursor, ctx, storage)?;
        ctx.check_storage()?;
        vert_cursor = advance;
        let pid = ctx.next_para_id();
        let sid = ctx.effective_style_id(p.style_id);
        storage
            .push_str(
                &mut body,
                &render_hp_p_open_with_storage(p, pid, sid, storage)?,
            )
            .map_err(xml_error)?;
        storage.push_str(&mut body, &runs).map_err(xml_error)?;
        storage.push_str(&mut body, &linesegs).map_err(xml_error)?;
        storage.push_str(&mut body, "</hp:p>").map_err(xml_error)?;
    }

    xml_value(
        storage,
        format_args!(
            concat!(
                r#"<?xml version="1.0" encoding="UTF-8" standalone="yes" ?>"#,
                r#"<masterPage {xmlns} id="{id}" type="{ty}" pageNumber="{pn}" pageDuplicate="{pd}" pageFront="{pf}">"#,
                r#"<hp:subList id="" textDirection="{td}" lineWrap="BREAK" vertAlign="TOP" linkListIDRef="0" linkListNextIDRef="0" textWidth="{tw}" textHeight="{th}" hasTextRef="{tr}" hasNumRef="{nr}">"#,
                "{body}",
                r#"</hp:subList></masterPage>"#,
            ),
            xmlns = XMLNS,
            id = id,
            ty = master_page_type_str(mp),
            pn = mp.optional_page_number.or(mp.hwpx_page_number).unwrap_or(0),
            pd = page_duplicate_str(mp),
            pf = mp.page_front as u8,
            td = if mp.text_direction == 1 {
                "VERTICAL"
            } else {
                "HORIZONTAL"
            },
            tw = mp.text_width,
            th = mp.text_height,
            tr = mp.text_ref,
            nr = mp.num_ref,
            body = body,
        ),
    )
}

/// secPr 내부에 삽입할 `<hp:masterPage idRef="..."/>` 참조 묶음.
/// `ids` 는 이 섹션 바탕쪽들의 식별자(전역 인덱스 기반).
pub fn render_master_page_refs(ids: &[String]) -> String {
    render_master_page_refs_with_storage(ids, &crate::storage::Unbounded)
        .expect("unbounded master-page XML")
}

pub(crate) fn render_master_page_refs_with_storage<S: crate::storage::Storage>(
    ids: &[String],
    storage: &S,
) -> Result<String, SerializeError>
where
    S::Error: std::fmt::Display,
{
    storage.bytes(0).map_err(xml_error)?;

    let mut out = String::new();
    for id in ids {
        storage
            .push_str(
                &mut out,
                &xml_value(storage, format_args!(r#"<hp:masterPage idRef="{id}"/>"#))?,
            )
            .map_err(xml_error)?;
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::document::Document;

    #[test]
    fn master_page_page_front_round_trips() {
        // pageFront(인쇄할 때 바탕쪽 맨 위로 보내기)가 render→parse 왕복에서 보존돼야 한다.
        // 종전엔 serializer 가 pageFront="0" 고정, 파서 미독으로 유실됐다.
        let mp = MasterPage {
            page_front: true,
            ..Default::default()
        };
        let doc = Document::default();
        let mut ctx = SerializeContext::collect_from_document(&doc);
        let xml = render_master_page_xml(&mp, "0", &mut ctx);
        assert!(xml.contains(r#"pageFront="1""#), "pageFront=1 방출: {xml}");

        let parsed =
            crate::parser::hwpx::section::parse_hwpx_master_page(&xml).expect("master page parse");
        assert!(parsed.page_front, "pageFront 이 왕복에서 보존돼야 함");
    }

    #[test]
    fn master_page_text_direction_round_trips() {
        // 세로쓰기 바탕쪽(hp:subList@textDirection="VERTICAL")이 render→parse 왕복에서
        // 보존돼야 한다. 종전엔 serializer 가 textDirection="HORIZONTAL" 고정, 파서 미독으로
        // 세로쓰기가 유실됐다.
        let mp = MasterPage {
            text_direction: 1,
            ..Default::default()
        };
        let doc = Document::default();
        let mut ctx = SerializeContext::collect_from_document(&doc);
        let xml = render_master_page_xml(&mp, "0", &mut ctx);
        assert!(
            xml.contains(r#"textDirection="VERTICAL""#),
            "textDirection=VERTICAL 방출: {xml}"
        );

        let parsed =
            crate::parser::hwpx::section::parse_hwpx_master_page(&xml).expect("master page parse");
        assert_eq!(
            parsed.text_direction, 1,
            "text_direction 이 왕복에서 보존돼야 함"
        );
    }
}
