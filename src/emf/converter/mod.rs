//! EMF → SVG 컨버터. 단계 11은 DeviceContext/DcStack/ObjectTable 구조만 제공하고,
//! 실제 Player 로직(레코드 순회 → SVG 출력)은 단계 12~13에서 구현한다.

mod arc;
pub mod device_context;
mod device_stroke;
mod pattern_brush;
pub mod player;
mod source_rop_pair;
pub mod svg;
mod text_origin;
pub(crate) use text_origin::{display_text, verified_cell_frame};

pub use device_context::{DcStack, DeviceContext, GraphicsObject, ObjectTable};
pub use player::Player;
pub use svg::{colorref_to_rgb, escape_xml, SvgBuilder};
