use std::borrow::Cow;

/// 나눠 적은 객체 하나의 최대 크기.
const MAX_OBJECT_BYTES: usize = 64 * 1024 * 1024;

/// GetDC 뒤에 이어지는 GDI 레코드. EMF+ 레코드 번호와 겹치지 않는 값을 쓴다.
pub(super) const GDI: u16 = 0;

pub(super) struct Record<'a> {
    pub kind: u16,
    pub flags: u16,
    pub data: Cow<'a, [u8]>,
}

/// EMF 레코드 경계 안의 EMF+ 주석만 읽는다. 문자열 검색으로 payload를 찾지 않는다.
pub(super) fn records(bytes: &[u8]) -> Option<Vec<Record<'_>>> {
    if bytes.len() < 88 || u32_at(bytes, 0)? != 1 || bytes.get(40..44)? != b" EMF" {
        return None;
    }
    let mut records = Vec::new();
    let mut continued: Option<Continued> = None;
    let mut offset = 0usize;
    let mut gdi_active = false;
    let mut header = false;
    let mut eof = false;
    while offset.checked_add(8)? <= bytes.len() {
        let kind = u32_at(bytes, offset)?;
        let length = usize::try_from(u32_at(bytes, offset + 4)?).ok()?;
        if length < 8 || length % 4 != 0 {
            return None;
        }
        let end = offset.checked_add(length)?;
        let payload = bytes.get(offset + 8..end)?;
        if kind == 70 && payload.get(4..8) == Some(b"EMF+") {
            let size = usize::try_from(u32_at(payload, 0)?).ok()?;
            let comment = payload.get(4..4usize.checked_add(size)?)?;
            let mut position = 4usize;
            gdi_active = false;
            while position < comment.len() {
                let kind = u16_at(comment, position)?;
                let flags = u16_at(comment, position + 2)?;
                let length = usize::try_from(u32_at(comment, position + 4)?).ok()?;
                let data_length = usize::try_from(u32_at(comment, position + 8)?).ok()?;
                if length < 12 || length % 4 != 0 || data_length > length - 12 {
                    return None;
                }
                let end = position.checked_add(length)?;
                comment.get(position..end)?;
                let data = comment.get(position + 12..position + 12 + data_length)?;
                if records.len() >= 65536 {
                    return None;
                }
                header |= kind == 0x4001;
                eof |= kind == 0x4002;
                gdi_active |= kind == 0x4004;
                let complete = if kind == 0x4008 && flags & 0x8000 != 0 {
                    Continued::push(&mut continued, flags & 0x7fff, data)?
                        .map(|data| (flags & 0x7fff, Cow::Owned(data)))
                } else if continued.is_some() {
                    return None;
                } else {
                    Some((flags, Cow::Borrowed(data)))
                };
                if let Some((flags, data)) = complete {
                    records.push(Record { kind, flags, data });
                }
                position = end;
            }
        } else if gdi_active && kind != 14 {
            // GetDC와 다음 EMF+ 주석 사이의 GDI 레코드는 같은 장치 좌표에 그린다(MS-EMFPLUS
            // 2.3.3.2). Office 차트는 도형을 EMF+로, 글자를 이 자리의 ExtTextOut으로 적는다.
            // 글자와 그 상태만 재생한다. 그 밖의 GDI 그리기가 있으면 EMF+만 표시하여 내용을
            // 잃는 대신 호출자의 기존 전체 경로로 돌아간다.
            if !matches!(
                kind,
                10 | 12 | 18 | 22 | 24 | 28 | 33 | 34 | 36 | 37 | 40 | 75 | 82 | 84
            ) || records.len() >= 65536
            {
                return None;
            }
            records.push(Record {
                kind: GDI,
                flags: 0,
                data: Cow::Borrowed(bytes.get(offset..end)?),
            });
        }
        offset = end;
        if kind == 14 {
            break;
        }
    }
    (header && eof && continued.is_none()).then_some(records)
}

/// 큰 객체는 여러 EmfPlusObject에 나눠 적는다(MS-EMFPLUS 2.3.5.1). 조각마다 앞 4바이트가
/// 객체 전체 크기이고, 모인 크기가 그 값에 닿으면 끝난다.
struct Continued {
    flags: u16,
    total: usize,
    data: Vec<u8>,
}

impl Continued {
    /// 조각을 더하고 객체가 완성되면 내용을 준다. 짝이 맞지 않으면 전체를 거절한다.
    fn push(pending: &mut Option<Self>, flags: u16, chunk: &[u8]) -> Option<Option<Vec<u8>>> {
        let total = usize::try_from(u32_at(chunk, 0)?).ok()?;
        if total > MAX_OBJECT_BYTES {
            return None;
        }
        let object = pending.get_or_insert_with(|| Self {
            flags,
            total,
            data: Vec::new(),
        });
        if object.flags != flags || object.total != total {
            return None;
        }
        object.data.extend_from_slice(chunk.get(4..)?);
        // 마지막 조각에는 4바이트 정렬용 채움이 붙을 수 있다.
        if object.data.len() < total {
            return Some(None);
        }
        let mut data = pending.take()?.data;
        data.truncate(total);
        Some(Some(data))
    }
}

pub(super) fn u16_at(bytes: &[u8], offset: usize) -> Option<u16> {
    Some(u16::from_le_bytes(
        bytes.get(offset..offset.checked_add(2)?)?.try_into().ok()?,
    ))
}

pub(super) fn i16_at(bytes: &[u8], offset: usize) -> Option<i16> {
    Some(i16::from_le_bytes(
        bytes.get(offset..offset.checked_add(2)?)?.try_into().ok()?,
    ))
}

pub(super) fn u32_at(bytes: &[u8], offset: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        bytes.get(offset..offset.checked_add(4)?)?.try_into().ok()?,
    ))
}

pub(super) fn f32_at(bytes: &[u8], offset: usize) -> Option<f64> {
    let value = f32::from_bits(u32_at(bytes, offset)?);
    value.is_finite().then_some(f64::from(value))
}

pub(super) fn matrix(bytes: &[u8]) -> Option<[f64; 6]> {
    Some([
        f32_at(bytes, 0)?,
        f32_at(bytes, 4)?,
        f32_at(bytes, 8)?,
        f32_at(bytes, 12)?,
        f32_at(bytes, 16)?,
        f32_at(bytes, 20)?,
    ])
}

pub(super) fn rect(bytes: &[u8], offset: usize) -> Option<String> {
    let (x, y, w, h) = (
        f32_at(bytes, offset)?,
        f32_at(bytes, offset + 4)?,
        f32_at(bytes, offset + 8)?,
        f32_at(bytes, offset + 12)?,
    );
    (w >= 0.0 && h >= 0.0)
        .then(|| format!("<rect x=\"{x}\" y=\"{y}\" width=\"{w}\" height=\"{h}\"/>"))
}
