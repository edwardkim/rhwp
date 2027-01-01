//! 비트맵 레코드 — EMR_STRETCHDIBITS (MS-EMF 2.3.1.7).
//!
//! 레이아웃 (레코드 시작 기준, type+size 8B 포함):
//!   08..24  Bounds: RectL
//!   24..28  xDest: i32
//!   28..32  yDest: i32
//!   32..36  xSrc: i32
//!   36..40  ySrc: i32
//!   40..44  cxSrc: i32
//!   44..48  cySrc: i32
//!   48..52  offBmiSrc: u32
//!   52..56  cbBmiSrc: u32
//!   56..60  offBitsSrc: u32
//!   60..64  cbBitsSrc: u32
//!   64..68  UsageSrc: u32
//!   68..72  BitBltRasterOperation: u32
//!   72..76  cxDest: i32
//!   76..80  cyDest: i32
//!   offBmiSrc..: BITMAPINFO (BMI header + optional palette)
//!   offBitsSrc..: pixel bits
//!
//! 페이로드(= record 시작 + 8)를 받는다. 내부 offset은 `off - 8`로 환산.

use crate::emf::parser::objects::RectL;
use crate::emf::Error;

#[derive(Debug, Clone)]
pub struct StretchDIBits {
    pub bounds: RectL,
    pub x_dest: i32,
    pub y_dest: i32,
    pub cx_dest: i32,
    pub cy_dest: i32,
    /// 원본 창 [xSrc, ySrc, cxSrc, cySrc].
    pub source: [i32; 4],
    /// MS-EMF 2.3.1.7의 BitBltRasterOperation.
    pub raster_operation: u32,
    /// BITMAPINFO 섹션 바이트 (BITMAPINFOHEADER + 팔레트).
    pub bmi: Vec<u8>,
    /// 픽셀 비트.
    pub bits: Vec<u8>,
}

/// 목적 색을 보존하는 항등원을 가진 전송에서 원본 픽셀을 읽은 결과.
struct NeutralPixels {
    neutral: u8,
    width: usize,
    height: usize,
    /// 위에서 아래로 놓은 원본 색(B, G, R).
    pixels: Vec<[u8; 3]>,
}

impl StretchDIBits {
    /// D | 0 = D, D & 255 = D인 전송의 압축되지 않은 원본만 해석한다.
    fn neutral_pixels(&self) -> Option<NeutralPixels> {
        let neutral = match self.raster_operation {
            0x00EE0086 => 0,   // SRCPAINT
            0x008800C6 => 255, // SRCAND
            _ => return None,
        };
        let header = self.bmi.first_chunk::<40>()?;
        let size = read_u32(&header[..4]) as usize;
        let width = read_i32(&header[4..8]);
        let stored_height = read_i32(&header[8..12]);
        let height = stored_height.unsigned_abs() as usize;
        // BITMAPINFOHEADER 계열의 압축되지 않은 색상(BI_RGB)만 해석한다.
        if !(40..=self.bmi.len()).contains(&size)
            || width <= 0
            || height == 0
            || u16::from_le_bytes([header[12], header[13]]) != 1
            || read_u32(&header[16..20]) != 0
        {
            return None;
        }
        let width = width as usize;
        let depth = usize::from(u16::from_le_bytes([header[14], header[15]]));
        // 색상표를 쓰는 깊이는 RGBQUAD 표가 온전히 있을 때만 읽는다(문서 #619 147쪽 막대 무늬:
        // 1비트 SRCPAINT 뒤 4·8비트 SRCAND).
        let palette: Vec<[u8; 3]> = match depth {
            1 | 4 | 8 => {
                let colors = match read_u32(&header[32..36]) as usize {
                    0 => 1 << depth,
                    used => used.min(1 << depth),
                };
                self.bmi
                    .get(size..size + colors * 4)?
                    .chunks_exact(4)
                    .map(|quad| [quad[0], quad[1], quad[2]])
                    .collect()
            }
            24 | 32 => Vec::new(),
            _ => return None,
        };
        let row_bytes = width.checked_mul(depth)?.div_ceil(8);
        let stride = row_bytes.checked_next_multiple_of(4)?;
        let mut rows: Vec<&[u8]> = self.bits.chunks_exact(stride).take(height).collect();
        if rows.len() < height {
            return None;
        }
        if stored_height > 0 {
            rows.reverse();
        }
        let mut pixels = Vec::with_capacity(width * height);
        for row in rows {
            // 24비트 행 끝의 패딩과 32비트 픽셀의 상위 바이트는 색상이 아니다.
            if palette.is_empty() {
                pixels.extend(
                    row[..row_bytes]
                        .chunks_exact(depth / 8)
                        .map(|pixel| [pixel[0], pixel[1], pixel[2]]),
                );
                continue;
            }
            for x in 0..width {
                let bit = x * depth;
                let index = (row[bit / 8] >> (8 - depth - bit % 8)) & ((1u16 << depth) - 1) as u8;
                pixels.push(*palette.get(usize::from(index))?);
            }
        }
        Some(NeutralPixels {
            neutral,
            width,
            height,
            pixels,
        })
    }

    /// 모든 원본 픽셀이 항등원이면 확대·축소 후에도 목적 색이 그대로다.
    pub(crate) fn preserves_destination(&self) -> bool {
        self.neutral_pixels().is_some_and(|source| {
            source
                .pixels
                .iter()
                .all(|pixel| *pixel == [source.neutral; 3])
        })
    }

    /// 항등원 픽셀은 목적 색을 남기므로 투명, 나머지는 원본 색으로 옮긴 RGBA.
    /// 항등원이 하나도 없으면 투명 처리가 필요 없어 None이다.
    pub(crate) fn destination_keyed_rgba(&self) -> Option<(u32, u32, Vec<u8>)> {
        let source = self.neutral_pixels()?;
        let neutral = [source.neutral; 3];
        if !source.pixels.contains(&neutral) {
            return None;
        }
        let rgba = source
            .pixels
            .iter()
            .flat_map(|&[b, g, r]| [r, g, b, if [b, g, r] == neutral { 0 } else { 255 }])
            .collect();
        Some((source.width as u32, source.height as u32, rgba))
    }
}

/// EMR_CREATEDIBPATTERNBRUSHPT의 장치 비트맵 브러시 원본.
#[derive(Debug, Clone)]
pub struct DibPatternBrush {
    pub usage: u32,
    pub bmi: Vec<u8>,
    pub bits: Vec<u8>,
}

/// 레코드 자체 기준 offset은 다른 DIB 레코드와 같은 방식으로 검증한다.
pub fn parse_pattern_brush(payload: &[u8]) -> Result<(u32, DibPatternBrush), Error> {
    if payload.len() < 24 {
        return Err(Error::UnexpectedEof { at: 0, need: 24 });
    }
    let handle = read_u32(&payload[..4]);
    let usage = read_u32(&payload[4..8]);
    let bmi = slice_at(
        payload,
        read_u32(&payload[8..12]) as usize,
        read_u32(&payload[12..16]) as usize,
    )?;
    let bits = slice_at(
        payload,
        read_u32(&payload[16..20]) as usize,
        read_u32(&payload[20..24]) as usize,
    )?;
    Ok((
        handle,
        DibPatternBrush {
            usage,
            bmi: bmi.to_vec(),
            bits: bits.to_vec(),
        },
    ))
}

/// Source-independent EMR_BITBLT operations (MS-EMF 2.3.1.2).
#[derive(Debug, Clone, Copy)]
pub struct PatternBlt {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    pub raster_operation: u32,
}

/// Retain the previous unsupported-record path for source bitmap transfers
/// and ROPs that require destination pixel access.
pub fn parse_pattern_blt(payload: &[u8]) -> Option<PatternBlt> {
    if payload.len() < 92 {
        return None;
    }
    let raster_operation = read_u32(&payload[32..36]);
    if !matches!(raster_operation, 0x00F00021 | 0x00000042 | 0x00FF0062)
        || read_u32(&payload[80..84]) != 0
        || read_u32(&payload[88..92]) != 0
    {
        return None;
    }
    Some(PatternBlt {
        x: read_i32(&payload[16..20]),
        y: read_i32(&payload[20..24]),
        width: read_i32(&payload[24..28]),
        height: read_i32(&payload[28..32]),
        raster_operation,
    })
}

const HEADER_BYTES: usize = 8;
const FIXED: usize = 72;

pub fn parse(payload: &[u8]) -> Result<StretchDIBits, Error> {
    if payload.len() < FIXED {
        return Err(Error::UnexpectedEof { at: 0, need: FIXED });
    }

    let bounds = RectL {
        left: read_i32(&payload[0..4]),
        top: read_i32(&payload[4..8]),
        right: read_i32(&payload[8..12]),
        bottom: read_i32(&payload[12..16]),
    };
    let x_dest = read_i32(&payload[16..20]);
    let y_dest = read_i32(&payload[20..24]);
    let source = [24, 28, 32, 36].map(|at| read_i32(&payload[at..at + 4]));
    let off_bmi = read_u32(&payload[40..44]) as usize;
    let cb_bmi = read_u32(&payload[44..48]) as usize;
    let off_bits = read_u32(&payload[48..52]) as usize;
    let cb_bits = read_u32(&payload[52..56]) as usize;
    let raster_operation = read_u32(&payload[60..64]);
    let cx_dest = read_i32(&payload[64..68]);
    let cy_dest = read_i32(&payload[68..72]);

    let bmi = slice_at(payload, off_bmi, cb_bmi)?;
    let bits = slice_at(payload, off_bits, cb_bits)?;

    Ok(StretchDIBits {
        bounds,
        x_dest,
        y_dest,
        cx_dest,
        cy_dest,
        source,
        raster_operation,
        bmi: bmi.to_vec(),
        bits: bits.to_vec(),
    })
}

fn slice_at(payload: &[u8], record_off: usize, len: usize) -> Result<&[u8], Error> {
    let start = record_off
        .checked_sub(HEADER_BYTES)
        .ok_or(Error::UnexpectedEof {
            at: 0,
            need: HEADER_BYTES,
        })?;
    let end = start.checked_add(len).ok_or(Error::UnexpectedEof {
        at: start,
        need: len,
    })?;
    if end > payload.len() {
        return Err(Error::UnexpectedEof {
            at: start,
            need: len,
        });
    }
    Ok(&payload[start..end])
}

fn read_u32(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}
fn read_i32(b: &[u8]) -> i32 {
    read_u32(b) as i32
}
