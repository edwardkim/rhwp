//! 후속 어울림 문단의 저장 줄 매칭과 그림 anchor 조회.
//! 본문 문단 인덱스만 사용한다. 미주의 전역 인덱스 경로와 합치지 않는다.
//! 원본 조건/상수를 보존하며 페이지 상태·IR을 변경하지 않는다.

use crate::model::control::Control;
use crate::model::page::PageDef;
use crate::model::paragraph::Paragraph;
use crate::renderer::pagination::WrapAnchorRef;

#[derive(Clone, Copy)]
pub(in crate::renderer::typeset) struct WrapBand {
    pub cs: i32,
    pub sw: i32,
    pub anchor_para: usize,
    pub any_seg: bool,
}

pub(in crate::renderer::typeset) struct WrapMatch {
    pub matched: bool,
    pub is_empty_para: bool,
}

pub(in crate::renderer::typeset) fn classify(
    para: &Paragraph,
    paragraphs: &[Paragraph],
    page_def: &PageDef,
    band: WrapBand,
) -> WrapMatch {
    let para_cs = para.line_segs.first().map(|s| s.column_start).unwrap_or(0);
    let para_sw = para
        .line_segs
        .first()
        .map(|s| s.segment_width as i32)
        .unwrap_or(0);
    let is_empty_para = para
        .text
        .chars()
        .all(|ch| ch.is_whitespace() || ch == '\r' || ch == '\n')
        && para.controls.is_empty();
    let any_seg_matches = para
        .line_segs
        .iter()
        .any(|s| s.column_start == band.cs && s.segment_width as i32 == band.sw);
    let body_w = (page_def.layout_stored_size().0 as i32)
        - (page_def.margin_left as i32)
        - (page_def.margin_right as i32);
    let sw0_match = band.sw == 0 && is_empty_para && para_sw > 0 && para_sw < body_w / 2;
    // [Task #724] HWP5 변환본 case: anchor host 의 wrap=Square image 위치/폭/margin
    // 으로 expected_cs 정확 계산 후 para_cs 일치 확인. anchor cs=0 (caption-style)
    // 한정 가드. expected_cs = (image_x_offset + width + 2*margin) - body_left.
    let anchor_image_match = if band.cs == 0 {
        let body_left = page_def.margin_left as i32;
        let expected_cs_hu = paragraphs
            .get(band.anchor_para)
            .and_then(|p| {
                p.controls.iter().find_map(|c| {
                    let cm = match c {
                        Control::Picture(pic) => Some(&pic.common),
                        Control::Shape(s) => {
                            if let crate::model::shape::ShapeObject::Picture(pic) = s.as_ref() {
                                Some(&pic.common)
                            } else {
                                None
                            }
                        }
                        _ => None,
                    };
                    cm.filter(|cm| {
                        !cm.treat_as_char
                            && matches!(cm.text_wrap, crate::model::shape::TextWrap::Square)
                    })
                    .map(|cm| {
                        cm.horizontal_offset as i32 + cm.width as i32 + 2 * cm.margin.right as i32
                            - body_left
                    })
                })
            })
            .unwrap_or(0);
        expected_cs_hu > 0
            && (para_cs - expected_cs_hu).abs() < 200
            && para_sw > 0
            && para_cs + para_sw <= body_w + 200
    } else {
        false
    };
    // [Task #901] cs 일치 + 합리적 sw 매칭 (anchor 의 wrap zone region 다양성).
    // pic2.hwp paragraph 1 (cs=24470 sw=18050) vs anchor (wrap_around_cs=24470 sw=2570)
    // — cs 같지만 sw 다름 (다른 wrap region). 기존 매칭 실패 → wrap_anchors 미등록
    // → paragraph 좌측 그려짐. anchor_any_seg 가 활성이면 cs 정확 일치 만으로
    // wrap zone 내부 paragraph 로 인정.
    //
    // [#8778] cs 일치는 그 줄이 실제로 띠의 차선 안에 있을 때만 증거다. 차선이 단 시작에서
    // 시작하는 띠(cs=0, 그림 왼쪽의 좁은 차선)는 전폭 본문 줄도 cs=0 이라, 저장 줄이
    // 단 전폭인 문단까지 띠에 매칭되어 띠가 닫히지 않고 다음 쪽 문단까지 좁은 차선 폭을
    // 받았다. 첫 줄이 차선 줄(cs>0 이거나 폭이 본문보다 좁음)이어야 한다.
    let para_in_wrap_zone = para
        .line_segs
        .first()
        .is_some_and(|seg| seg.is_in_wrap_zone(body_w));
    let cs_only_match = band.any_seg && para_cs == band.cs && para_sw > 0 && para_in_wrap_zone;
    // 표 왼쪽 띠는 끝(표 왼쪽 바깥 경계)이 같고 줄 시작은 문단 들여쓰기마다 다르다.
    // 띠가 그 경계에서 끝나고 이 문단의 저장 줄도 모두 거기서 끝날 때만 같은 띠다.
    let left_lane_match = paragraphs
        .get(band.anchor_para)
        .and_then(crate::renderer::square_table_left_lane_end)
        .is_some_and(|lane_end| {
            band.cs.checked_add(band.sw) == Some(lane_end)
                && para.controls.is_empty()
                && crate::renderer::stored_rows_end_at_square_left_lane(para, lane_end)
        });
    let matched = (para_cs == band.cs && para_sw == band.sw)
        || (any_seg_matches && (is_empty_para || band.any_seg))
        || sw0_match
        || anchor_image_match
        || cs_only_match
        || left_lane_match;
    WrapMatch {
        matched,
        is_empty_para,
    }
}

pub(in crate::renderer::typeset) fn anchor_is_picture(
    paragraphs: &[Paragraph],
    band: WrapBand,
) -> bool {
    paragraphs
        .get(band.anchor_para)
        .map(|p| {
            p.controls.iter().any(|c| match c {
                Control::Picture(pic) => !pic.common.treat_as_char,
                Control::Shape(s) => {
                    if let crate::model::shape::ShapeObject::Picture(pic) = s.as_ref() {
                        !pic.common.treat_as_char
                    } else {
                        false
                    }
                }
                _ => false,
            })
        })
        .unwrap_or(false)
}

/// 쪽·종이 기준 Square 표는 typeset_block_table에서 표 높이를 본문에
/// 예약하지 않는다. 문단 상대 프레임과 혼재한 host는 같은 소유로 해석하지 않는다.
pub(in crate::renderer::typeset) fn anchor_table_has_absolute_frame(
    paragraphs: &[Paragraph],
    band: WrapBand,
) -> bool {
    let Some(anchor) = paragraphs.get(band.anchor_para) else {
        return false;
    };
    let mut tables = anchor
        .controls
        .iter()
        .filter_map(|control| match control {
            Control::Table(table)
                if !table.common.treat_as_char
                    && table.common.text_wrap == crate::model::shape::TextWrap::Square =>
            {
                Some(table.as_ref())
            }
            _ => None,
        })
        .peekable();
    tables.peek().is_some()
        && tables.all(|table| {
            matches!(
                table.common.vert_rel_to,
                crate::model::shape::VertRelTo::Page | crate::model::shape::VertRelTo::Paper
            )
        })
}

/// 뒤 문단의 모든 저장 조각이 밴드를 연 host 의 어울림 표 상자 옆에 놓였는가.
pub(in crate::renderer::typeset) fn stored_rows_flank_anchor_table(
    para: &Paragraph,
    paragraphs: &[Paragraph],
    band: WrapBand,
) -> bool {
    paragraphs.get(band.anchor_para).is_some_and(|host| {
        crate::renderer::float_placement::stored_rows_flank_square_table(host, para)
    })
}

pub(in crate::renderer::typeset) fn picture_anchor(band: WrapBand) -> WrapAnchorRef {
    WrapAnchorRef {
        anchor_para_index: band.anchor_para,
        anchor_cs: band.cs,
        anchor_sw: band.sw,
        band_y_range: None,
    }
}
