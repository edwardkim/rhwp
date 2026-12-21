//! BorderFill의 paint 결과. 문단과 셀이 같은 색·무늬·그라데이션·그림 의미를 쓴다.

use super::*;
use crate::renderer::style_resolver::ResolvedBorderStyle;

/// 실제 줄 전진에서 생산한 배경 밴드. anchor는 후속 배치 이동까지 따라간다.
#[derive(Clone, Debug)]
pub(super) struct ParagraphFillBand {
    pub line_index: Option<usize>,
    pub anchor: Option<(NodeId, f64)>,
    pub top: f64,
    pub bottom: f64,
}

/// 저장 줄의 가로 조각은 같은 물리 줄의 채우기를 공유한다.
pub(super) fn paragraph_fill_line_index(para: Option<&Paragraph>, mut index: usize) -> usize {
    while para.is_some_and(|para| {
        crate::renderer::height_measurer::stored_seg_is_row_fragment(para, index)
    }) {
        index -= 1;
    }
    index
}

// 바둑판식 채우기는 셀에서 잘리기 전의 그림 크기로 반복한다.
// EMF의 Frame은 0.01mm 단위이므로 원본 장치의 픽셀 좌표로 변환한다.
fn emf_tile_size(
    data: &[u8],
    mode: crate::model::style::ImageFillMode,
    dpi: f64,
) -> Option<(f64, f64)> {
    use crate::model::style::ImageFillMode::{
        TileAll, TileHorzBottom, TileHorzTop, TileVertLeft, TileVertRight,
    };
    if !matches!(
        mode,
        TileAll | TileHorzTop | TileHorzBottom | TileVertLeft | TileVertRight
    ) || crate::renderer::image_resolver::detect_image_mime_type(data) != "image/x-emf"
    {
        return None;
    }
    let mut cursor = crate::emf::parser::Cursor::new(data);
    cursor.peek_record_header().ok()?;
    let (_, _, width, height) = crate::emf::Header::read(&mut cursor).ok()?.device_frame()?;
    // 한 픽셀도 없는 프레임은 반복 단위로 쓰지 않는다.
    let scale = dpi / 96.0;
    (width >= 1.0 && height >= 1.0).then_some((width * scale, height * scale))
}

impl LayoutEngine {
    pub(super) fn border_fill_background_nodes(
        &self,
        tree: &mut PageLayoutContext,
        style: Option<&ResolvedBorderStyle>,
        bounds: BoundingBox,
        bin_data_content: &[BinDataContent],
    ) -> Vec<RenderNode> {
        let mut nodes = Vec::new();
        let fill_color = style.and_then(|s| s.fill_color);
        let pattern = style.and_then(|s| s.pattern);
        let gradient = style.and_then(|s| s.gradient.clone());
        if fill_color.is_some() || pattern.is_some() || gradient.is_some() {
            nodes.push(RenderNode::new(
                tree.next_id(),
                RenderNodeType::Rectangle(RectangleNode::new(
                    0.0,
                    ShapeStyle {
                        fill_color,
                        pattern,
                        ..Default::default()
                    },
                    gradient,
                )),
                bounds,
            ));
        }
        if let Some(fill) = style.and_then(|s| s.image_fill.as_ref()) {
            if let Some(bytes) = find_bin_data_bytes(bin_data_content, fill.bin_data_id) {
                // ResolvedImageFill은 이진 순서, ImageNode는 화면 순서다(#6895).
                let (brightness, contrast) = fill.display_brightness_contrast();
                nodes.push(RenderNode::new(
                    tree.next_id(),
                    RenderNodeType::Image(ImageNode {
                        fill_mode: Some(fill.fill_mode),
                        original_size: emf_tile_size(&bytes, fill.fill_mode, self.dpi),
                        brightness,
                        contrast,
                        effect: fill.effect,
                        ..ImageNode::new(fill.bin_data_id, Some(bytes))
                    }),
                    bounds,
                ));
            }
        }
        nodes
    }
}
