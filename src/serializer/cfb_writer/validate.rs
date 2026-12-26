//! HWP5 PARA_HEADER 의 개수 필드 상한 검사.
//!
//! PARA_HEADER 는 `char_shapes`·`line_segs`·`range_tags` 개수를 각각 u16 으로
//! 기록하는데, 직렬화기는 `as u16` 로 쓴다. 모델의 개수가 이를 넘으면 저장은
//! 성공하지만 파일에는 잘린 개수가 실려 문서가 손상되므로, 기록을 시작하기 전에
//! 거부한다.

use crate::model::control::Control;
use crate::model::document::Section;
use crate::model::paragraph::Paragraph;
use crate::model::shape::{DrawingObjAttr, ShapeObject};

use super::SerializeError;

const U16_LIMIT: usize = u16::MAX as usize;

pub(super) fn validate_section(section: &Section) -> Result<(), SerializeError> {
    validate_paragraphs(&section.paragraphs)?;
    for master in &section.section_def.master_pages {
        validate_paragraphs(&master.paragraphs)?;
    }
    Ok(())
}

pub(super) fn validate_paragraphs(paragraphs: &[Paragraph]) -> Result<(), SerializeError> {
    for para in paragraphs {
        // 직렬화기가 실제로 PARA_HEADER 에 기록하는 값과 같은 기준으로 센다.
        // 빈 char_shapes 는 기본 항목 1개로 기록되고, 줄은 serializable_line_segs
        // 접두부에서 본문 범위 안의 줄만 나가며(그 상한은 이 길이), 범위 태그는
        // markpen 표식을 반영한 유효 목록이다.
        let char_shapes = if para.char_shapes.is_empty() {
            1
        } else {
            para.char_shapes.len()
        };
        let line_segs = para.serializable_line_segs().len();
        let range_tags = para.effective_markpen_range_tags().len();
        for (name, count) in [
            ("char_shapes", char_shapes),
            ("line_segs", line_segs),
            ("range_tags", range_tags),
        ] {
            if count > U16_LIMIT {
                return Err(SerializeError::UnsupportedInput(format!(
                    "paragraph {name} count {count} exceeds HWP u16 limit {U16_LIMIT}"
                )));
            }
        }
        for control in &para.controls {
            match control {
                Control::Table(table) => {
                    for cell in &table.cells {
                        validate_paragraphs(&cell.paragraphs)?;
                    }
                    if let Some(caption) = &table.caption {
                        validate_paragraphs(&caption.paragraphs)?;
                    }
                }
                Control::Shape(shape) => validate_shape(shape)?,
                Control::Picture(picture) => {
                    if let Some(caption) = &picture.caption {
                        validate_paragraphs(&caption.paragraphs)?;
                    }
                }
                Control::Header(header) => validate_paragraphs(&header.paragraphs)?,
                Control::Footer(footer) => validate_paragraphs(&footer.paragraphs)?,
                Control::Footnote(note) => validate_paragraphs(&note.paragraphs)?,
                Control::Endnote(note) => validate_paragraphs(&note.paragraphs)?,
                Control::HiddenComment(comment) => validate_paragraphs(&comment.paragraphs)?,
                _ => {}
            }
        }
    }
    Ok(())
}

fn validate_drawing(drawing: &DrawingObjAttr) -> Result<(), SerializeError> {
    if let Some(text_box) = &drawing.text_box {
        validate_paragraphs(&text_box.paragraphs)?;
    }
    if let Some(caption) = &drawing.caption {
        validate_paragraphs(&caption.paragraphs)?;
    }
    Ok(())
}

fn validate_shape(shape: &ShapeObject) -> Result<(), SerializeError> {
    match shape {
        ShapeObject::Line(s) => validate_drawing(&s.drawing),
        ShapeObject::Rectangle(s) => validate_drawing(&s.drawing),
        ShapeObject::Ellipse(s) => validate_drawing(&s.drawing),
        ShapeObject::Arc(s) => validate_drawing(&s.drawing),
        ShapeObject::Polygon(s) => validate_drawing(&s.drawing),
        ShapeObject::Curve(s) => validate_drawing(&s.drawing),
        ShapeObject::Group(group) => {
            for child in &group.children {
                validate_shape(child)?;
            }
            if let Some(caption) = &group.caption {
                validate_paragraphs(&caption.paragraphs)?;
            }
            Ok(())
        }
        ShapeObject::Picture(picture) => {
            if let Some(caption) = &picture.caption {
                validate_paragraphs(&caption.paragraphs)?;
            }
            Ok(())
        }
        ShapeObject::Chart(chart) => {
            validate_drawing(&chart.drawing)?;
            if let Some(caption) = &chart.caption {
                validate_paragraphs(&caption.paragraphs)?;
            }
            Ok(())
        }
        ShapeObject::Ole(ole) => {
            validate_drawing(&ole.drawing)?;
            if let Some(caption) = &ole.caption {
                validate_paragraphs(&caption.paragraphs)?;
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::document::Document;
    use crate::model::paragraph::RangeTag;
    use crate::model::table::{Cell, Table};
    use crate::serializer::serialize_hwp;

    fn range_tags(count: usize) -> Vec<RangeTag> {
        vec![
            RangeTag {
                start: 0,
                end: 1,
                tag: 0
            };
            count
        ]
    }

    #[test]
    fn accepts_metadata_at_the_u16_limit() {
        let para = Paragraph {
            range_tags: range_tags(u16::MAX as usize),
            ..Default::default()
        };
        assert!(validate_paragraphs(std::slice::from_ref(&para)).is_ok());
    }

    #[test]
    fn rejects_metadata_one_past_the_u16_limit() {
        let para = Paragraph {
            range_tags: range_tags(u16::MAX as usize + 1),
            ..Default::default()
        };
        let error = validate_paragraphs(std::slice::from_ref(&para)).unwrap_err();
        assert!(matches!(
            error,
            SerializeError::UnsupportedInput(message) if message.contains("range_tags")
        ));
    }

    #[test]
    fn rejects_oversized_char_shapes() {
        let para = Paragraph {
            char_shapes: vec![Default::default(); u16::MAX as usize + 1],
            ..Default::default()
        };
        let error = validate_paragraphs(std::slice::from_ref(&para)).unwrap_err();
        assert!(matches!(
            error,
            SerializeError::UnsupportedInput(message) if message.contains("char_shapes")
        ));
    }

    #[test]
    fn rejects_oversized_line_segs() {
        let para = Paragraph {
            line_segs: vec![Default::default(); u16::MAX as usize + 1],
            ..Default::default()
        };
        let error = validate_paragraphs(std::slice::from_ref(&para)).unwrap_err();
        assert!(matches!(
            error,
            SerializeError::UnsupportedInput(message) if message.contains("line_segs")
        ));
    }

    #[test]
    fn serialize_hwp_rejects_oversized_nested_paragraph_metadata() {
        let oversized = Paragraph {
            range_tags: range_tags(u16::MAX as usize + 1),
            ..Default::default()
        };
        let doc = Document {
            sections: vec![Section {
                paragraphs: vec![Paragraph {
                    controls: vec![Control::Table(Box::new(Table {
                        cells: vec![Cell {
                            paragraphs: vec![oversized],
                            ..Default::default()
                        }],
                        ..Default::default()
                    }))],
                    ..Default::default()
                }],
                ..Default::default()
            }],
            ..Default::default()
        };

        assert!(matches!(
            serialize_hwp(&doc),
            Err(SerializeError::UnsupportedInput(message)) if message.contains("range_tags")
        ));
    }
}
