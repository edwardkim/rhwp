impl crate::wmf::parser::META_ESCAPE {
    pub(in crate::wmf::parser::records::escape) fn parse_as_CLIP_TO_PATH<R: crate::wmf::Read>(
        buf: &mut R,
        mut record_size: crate::wmf::parser::RecordSize,
        record_function: u16,
    ) -> Result<Self, crate::wmf::parser::ParseError> {
        let ((byte_count, byte_count_bytes), (clip_function, clip_function_bytes)) = (
            crate::wmf::parser::read_u16_from_le_bytes(buf)?,
            crate::wmf::parser::PostScriptClipping::parse(buf)?,
        );
        record_size.consume(byte_count_bytes + clip_function_bytes);

        // [MS-WMF] 2.3.6.6은 4로 적지만, 파워포인트가 만든 그림은 Reserved1 없이 2로 적는다
        // (문서 #641 120쪽, 저장소 표본 pic-in-head-01·issue11083).
        let reserved1 = match byte_count {
            0x0002 => 0x0000,
            0x0004 => {
                let (reserved1, reserved1_bytes) = crate::wmf::parser::read_u16_from_le_bytes(buf)?;
                record_size.consume(reserved1_bytes);
                reserved1
            }
            _ => {
                return Err(crate::wmf::parser::ParseError::UnexpectedPattern {
                    cause: format!(
                        "The byte_count `{byte_count:#06X}` field must be `0x0002` or `0x0004`",
                    ),
                });
            }
        };

        if reserved1 != 0x0000 {
            return Err(crate::wmf::parser::ParseError::UnexpectedPattern {
                cause: format!("The reserved1 `{reserved1:#06X}` field should be `0x0000`",),
            });
        }

        crate::wmf::parser::records::consume_remaining_bytes(buf, record_size)?;

        Ok(Self::CLIP_TO_PATH {
            record_size,
            record_function,
            byte_count,
            clip_function,
            reserved1,
        })
    }
}
