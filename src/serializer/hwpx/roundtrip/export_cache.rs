//! 편집 세션의 조판용 캐시와 HWPX에 저장되는 원본 줄 캐시를 구분한다.

use super::{diff_documents, IrDiff};
use crate::model::{
    control::Control,
    document::Document,
    paragraph::{LineSeg, Paragraph},
    shape::{Caption, ShapeObject},
};

/// HWPX 자기검증만 저장기의 줄 캐시 계약을 적용한다.
/// 원본 IR 보존 검사의 `diff_documents`는 그대로 엄격하게 비교한다.
/// 문서·저장 바이트를 바꾸지 않으며 다른 속성의 차이는 제거하지 않는다.
pub fn diff_exported_hwpx_documents(expected: &Document, actual: &Document) -> IrDiff {
    diff_projected(expected, actual, LinePolicy::HwpxExpected, LinePolicy::Hwpx)
}

#[derive(Clone, Copy)]
enum LinePolicy {
    Hwpx,
    Hwp,
    HwpxExpected,
    HwpExpected,
}

fn diff_projected(
    expected: &Document,
    actual: &Document,
    expected_policy: LinePolicy,
    actual_policy: LinePolicy,
) -> IrDiff {
    let mut expected = expected.clone();
    let mut actual = actual.clone();
    // 한쪽만 적용되는 메모 변환은 원본 사본에만 반영한다.
    // 저장기와 공유하는 일반 줄 투영이나 재파싱 결과에 적용하면 손실을 가린다.
    for (document, policy) in [
        (&mut expected, expected_policy),
        (&mut actual, actual_policy),
    ] {
        for section in &mut document.sections {
            policy.body(&mut section.paragraphs);
            for master in &mut section.section_def.master_pages {
                policy.outside_memo_tail().nested(&mut master.paragraphs);
            }
        }
    }
    diff_documents(&expected, &actual)
}

/// [#8310] HWP 저장 자기검증 — 다시 연 저장본이 원본 HWPX 의 저장 줄 계약을 지닌 변환본
/// (`Document::hwpx_origin_keeps_source_lines`)일 때만 HWPX 와 같은 줄 캐시 계약으로 비교한다.
/// 그 밖의 HWP 저장은 종전대로 `diff_documents` 로 엄격하게 비교한다.
pub fn diff_exported_hwp_documents(expected: &Document, actual: &Document) -> IrDiff {
    if actual.hwpx_origin_keeps_source_lines() {
        diff_projected(expected, actual, LinePolicy::HwpExpected, LinePolicy::Hwp)
    } else {
        diff_documents(expected, actual)
    }
}

/// HWP 저장 사본에서는 새 칸의 임시 줄도 기존 원본 줄 계약(#8310)에 따라 비운다.
pub(crate) fn project_paragraphs(paragraphs: &mut [Paragraph]) {
    LinePolicy::Hwp.nested(paragraphs);
}

/// 구역 본문은 저장기와 같은 기준으로 원본 쪽 좌표를 복원하고, 좌표를 잃은 줄은 비운다.
pub(crate) fn project_body_paragraphs(paragraphs: &mut [Paragraph]) {
    LinePolicy::Hwp.body(paragraphs);
}

impl LinePolicy {
    // section_tail::collect가 탐색하지 않는 하위 트리에는 HWP 메모 저장 규칙을 적용하지 않는다.
    fn outside_memo_tail(self) -> Self {
        match self {
            Self::HwpExpected => Self::Hwp,
            other => other,
        }
    }

    fn nested(self, paragraphs: &mut [Paragraph]) {
        self.project(paragraphs, false);
    }

    fn body(self, paragraphs: &mut [Paragraph]) {
        let uses_source_frames =
            crate::serializer::line_cache::body_uses_source_line_frames(paragraphs);
        self.project(paragraphs, uses_source_frames);
    }

    fn project(self, paragraphs: &mut [Paragraph], body_uses_source_frames: bool) {
        for para in paragraphs {
            if matches!(self, Self::Hwpx | Self::HwpxExpected) {
                super::normalize_cell_line_tags(para);
            }
            // #5847: 임시 재조판 줄은 파일에 싣지 않는다. 정상 원본 줄은 유지한다.
            if !crate::serializer::line_cache::can_serialize_hwpx_line_partition(
                para,
                body_uses_source_frames,
            ) || (para.source_terminal_inline_shape_line.is_none()
                && para
                    .line_segs
                    .iter()
                    .all(|line| line.tag & LineSeg::TAG_IMPLEMENTATION_PROPERTY != 0))
            {
                para.line_segs.clear();
            } else if let Some(source) = para.source_terminal_inline_shape_line.take() {
                para.line_segs.clear();
                para.line_segs.push(*source);
            } else if let Some(positions) =
                crate::serializer::line_cache::source_vertical_positions(para).map(<[i32]>::to_vec)
            {
                for (line, source) in para.line_segs.iter_mut().zip(positions) {
                    line.vertical_pos = source;
                }
            }
            for control in &mut para.controls {
                match control {
                    Control::Table(table) => {
                        for cell in &mut table.cells {
                            self.nested(&mut cell.paragraphs);
                        }
                        self.project_caption(&mut table.caption);
                    }
                    Control::Picture(picture) => self.project_caption(&mut picture.caption),
                    Control::Equation(eq) => self.project_caption(&mut eq.caption),
                    Control::Shape(shape) => self.project_shape(shape),
                    Control::Header(header) => self.nested(&mut header.paragraphs),
                    Control::Footer(footer) => self.nested(&mut footer.paragraphs),
                    Control::Footnote(note) => self.nested(&mut note.paragraphs),
                    Control::Endnote(note) => self.nested(&mut note.paragraphs),
                    Control::HiddenComment(comment) => {
                        self.outside_memo_tail().nested(&mut comment.paragraphs)
                    }
                    Control::Field(field) => {
                        self.outside_memo_tail().nested(&mut field.memo_paragraphs);
                        match self {
                            Self::HwpxExpected => {
                                if let Some(xml) =
                                    super::super::field::generated_memo_parameters(field)
                                {
                                    field.raw_parameters_xml = Some(xml);
                                }
                            }
                            // try_serialize_memo_tail은 MEMO_LIST 바로 아래 문단의
                            // PARA_LINE_SEG만 생략한다. 문단과 그 자식은 그대로 비교한다.
                            Self::HwpExpected if field.has_memo_tail() => {
                                for para in &mut field.memo_paragraphs {
                                    para.line_segs.clear();
                                }
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    fn project_caption(self, caption: &mut Option<Caption>) {
        if let Some(caption) = caption {
            self.outside_memo_tail().nested(&mut caption.paragraphs);
        }
    }

    fn project_shape(self, shape: &mut ShapeObject) {
        if let Some(drawing) = shape.drawing_mut() {
            if let Some(text_box) = &mut drawing.text_box {
                self.nested(&mut text_box.paragraphs);
            }
        }
        let caption = match shape {
            ShapeObject::Line(shape) => &mut shape.drawing.caption,
            ShapeObject::Rectangle(shape) => &mut shape.drawing.caption,
            ShapeObject::Ellipse(shape) => &mut shape.drawing.caption,
            ShapeObject::Arc(shape) => &mut shape.drawing.caption,
            ShapeObject::Polygon(shape) => &mut shape.drawing.caption,
            ShapeObject::Curve(shape) => &mut shape.drawing.caption,
            ShapeObject::Chart(shape) => &mut shape.caption,
            ShapeObject::Ole(shape) => &mut shape.caption,
            ShapeObject::Group(shape) => &mut shape.caption,
            ShapeObject::Picture(shape) => &mut shape.caption,
        };
        self.project_caption(caption);
        if let ShapeObject::Group(group) = shape {
            for child in &mut group.children {
                self.project_shape(child);
            }
        }
    }
}
