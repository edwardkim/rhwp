//! 같은 원본/목적 창에 이어 찍는 EMR_STRETCHDIBITS의 OR·AND 마스크 짝.
//!
//! Office의 GDI 재생본은 반투명·안티앨리어싱 면을 1비트 마스크(SRCPAINT)와 색 그림(SRCAND)
//! 두 레코드로 적는다. SVG에는 목적 픽셀 연산이 없으므로 짝의 결과가 모든 목적 값에 대해
//! 상수 또는 항등인 경우만 투명 그림 하나로 내린다. 판정은 WMF와 같은 함수를 쓴다.

use crate::emf::parser::records::StretchDIBits;

const SRCPAINT: u32 = 0x00EE_0086;
const SRCAND: u32 = 0x0088_00C6;
const MAX_PIXELS: u64 = 16_777_216;

pub(super) struct PendingSourceRop {
    or: bool,
    destination: [i32; 4],
    pixels: image::RgbaImage,
    /// 이미 방출한 그림과 그 앞의 SVG 길이. 목적을 바꾸지 않는 전송이면 없다.
    pub(super) node: Option<(usize, String)>,
}

impl PendingSourceRop {
    pub(super) fn new(bitmap: &StretchDIBits) -> Option<Self> {
        if !matches!(bitmap.raster_operation, SRCPAINT | SRCAND) {
            return None;
        }
        let header = bitmap.bmi.first_chunk::<16>()?;
        let side = |at: usize| {
            let bytes = [header[at], header[at + 1], header[at + 2], header[at + 3]];
            i32::from_le_bytes(bytes)
        };
        let (width, height) = (side(4), side(8));
        // 일부만 쓰는 원본과 상하가 뒤집힌 원본은 전체 그림 짝으로 합치지 않는다.
        if width <= 0
            || height <= 0
            || bitmap.source != [0, 0, width, height]
            || u64::from(width.unsigned_abs()) * u64::from(height.unsigned_abs()) > MAX_PIXELS
        {
            return None;
        }
        let pixels = crate::renderer::image_resolver::decode_image_with_format_limited(
            &super::player::dib_to_bmp(&bitmap.bmi, &bitmap.bits),
            image::ImageFormat::Bmp,
        )?
        .to_rgba8();
        Some(Self {
            or: bitmap.raster_operation == SRCPAINT,
            destination: [bitmap.x_dest, bitmap.y_dest, bitmap.cx_dest, bitmap.cy_dest],
            pixels,
            node: None,
        })
    }

    pub(super) fn compose(&self, second: &Self) -> Option<Vec<u8>> {
        if self.or == second.or || self.destination != second.destination {
            return None;
        }
        crate::wmf::converter::compose_source_rop_png(&self.pixels, &second.pixels, self.or)
    }
}
