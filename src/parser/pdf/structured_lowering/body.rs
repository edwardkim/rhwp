//! Commit representable body proposals through the same paragraph result as cells.
use super::super::table_inference::page_rect;
use super::*;
use crate::model::shape::{DrawingObjAttr, RectangleShape, TextBox};
use crate::parser::pdf::recognition::BodyRecognition;
use pdf_oxide::geometry::Rect;

fn intersects(a: &CommonObjAttr, b: &CommonObjAttr) -> bool {
    let (ax, ay) = (
        a.horizontal_offset as i32 as f32 / 100.,
        a.vertical_offset as i32 as f32 / 100.,
    );
    let (bx, by) = (
        b.horizontal_offset as i32 as f32 / 100.,
        b.vertical_offset as i32 as f32 / 100.,
    );
    ax < bx + b.width as f32 / 100.
        && bx < ax + a.width as f32 / 100.
        && ay < by + b.height as f32 / 100.
        && by < ay + a.height as f32 / 100.
}
/// 그림이 아래 글자를 가릴 수 있는가. PDF 가 상자 테두리·밑줄을 짧은 변 1pt 이하의 채움
/// 사각형으로 그린 선(편집 우선 가져오기 시험지: 0.24~0.36pt)과, 채움·그림자가 없는 도형은
/// 글자 잉크를 덮지 않는다 — 낱말을 두른 상자의 변은 글자 옆·위·아래를 지난다.
fn paint_occludes(control: &Control) -> bool {
    const RULE_THICKNESS: u32 = 100; // 1pt
    match control {
        Control::Shape(shape) => {
            let common = shape.common();
            if common.width.min(common.height) <= RULE_THICKNESS {
                return false;
            }
            shape.drawing().is_none_or(|drawing| {
                drawing.fill.fill_type != crate::model::style::FillType::None
                    || drawing.shadow_type != 0
            })
        }
        _ => true,
    }
}
/// 끼어든 그림이 있으면 그 문단들을 한 글상자로 묶지 않는다. 묶음을 나누는 판정은 그림이
/// 글자를 가리는지와 무관하다 — 테두리 상자 안팎 글을 한 글상자로 합치면 상자 안 배치가
/// 사라진다(편집 우선 가져오기 1쪽 머리 상자).
fn paint_interleaves(
    controls: &[Control],
    consumed: &BTreeSet<usize>,
    removed: &BTreeSet<usize>,
) -> bool {
    let mut layers = consumed
        .iter()
        .filter_map(|&i| paint_frame(&controls[i]).map(|f| f.z_order));
    let Some(initial) = layers.next() else {
        return true;
    };
    let (first, last) = layers.fold((initial, initial), |(first, last), z| {
        (first.min(z), last.max(z))
    });
    controls.iter().enumerate().any(|(i, c)| {
        !consumed.contains(&i)
            && !removed.contains(&i)
            && paint_frame(c).is_some_and(|frame| {
                frame.z_order > first
                    && frame.z_order < last
                    && consumed.iter().any(|&source| {
                        paint_frame(&controls[source]).is_some_and(|s| intersects(frame, s))
                    })
            })
    })
}
fn paint_order(
    controls: &[Control],
    consumed: &BTreeSet<usize>,
    removed: &BTreeSet<usize>,
) -> Result<i32, String> {
    let mut layers = consumed
        .iter()
        .filter_map(|&i| paint_frame(&controls[i]).map(|f| f.z_order));
    let initial = layers.next().ok_or("body frame has no source paint")?;
    let (first, last) = layers.fold((initial, initial), |(first, last), z| {
        (first.min(z), last.max(z))
    });
    for (i, c) in controls.iter().enumerate() {
        if consumed.contains(&i) || removed.contains(&i) {
            continue;
        }
        let Some(frame) = paint_frame(c) else {
            continue;
        };
        if frame.z_order <= first || frame.z_order >= last {
            continue;
        }
        // [#8362] 채움도 그림자도 없는 도형(낱말을 두른 테두리 상자 등)은 글자를 가리지 않아
        // 본문과의 그리기 순서가 화면에 드러나지 않는다. 이 상자 때문에 문단 전체를 위치 고정
        // 낱말 글상자로 남기면, 그 줄들이 흐름에서 자리를 차지하지 않아 한/글이 다음 글을 그
        // 자리로 끌어올려 겹쳐 그린다(편집 우선 가져오기 8·15쪽).
        if !paint_occludes(c) {
            continue;
        }
        // [#8362] 본문을 한 층으로 다시 그리면 이 그림은 모든 본문 글자 아래로 간다. 화면이
        // 달라지는 것은 이 그림이 원본에서 덮던 글자, 곧 이 그림보다 먼저 그린 겹친 글자뿐이다.
        // 낱말을 두른 상자처럼 그 안 글자보다 먼저 그린 그림은 순서를 바꿔도 같다.
        if consumed.iter().any(|&source| {
            paint_frame(&controls[source])
                .is_some_and(|s| s.z_order < frame.z_order && intersects(frame, s))
        }) {
            return Err(
                "overlapping source paint interleaves body text; retain source owners".into(),
            );
        }
    }
    Ok(last)
}
/// 본문 층 사이에 끼었지만 겹친 본문 글자가 모두 나중에 그려진 가리는 그림. 본문을 한 층으로
/// 다시 그리면 이 그림은 그 글자들 아래에 있어야 원본과 같다 — 흐름 본문 위에 그리는 기본
/// 배치(글 앞)로 두면 채움이 낱말을 덮는다(편집 우선 가져오기 7쪽 «르포르» 상자).
fn paints_beneath_body<'a>(
    controls: &'a [Control],
    consumed: &'a BTreeSet<usize>,
    removed: &'a BTreeSet<usize>,
) -> impl Iterator<Item = usize> + 'a {
    let mut layers = consumed
        .iter()
        .filter_map(|&i| paint_frame(&controls[i]).map(|f| f.z_order));
    let bounds = layers.next().map(|initial| {
        layers.fold((initial, initial), |(first, last), z| {
            (first.min(z), last.max(z))
        })
    });
    let (first, last) = bounds.unwrap_or((0, 0));
    controls
        .iter()
        .enumerate()
        .filter(move |&(i, c)| {
            bounds.is_some()
                && !consumed.contains(&i)
                && !removed.contains(&i)
                && paint_occludes(c)
                && paint_frame(c).is_some_and(|frame| {
                    frame.z_order > first
                        && frame.z_order < last
                        && consumed.iter().any(|&source| {
                            paint_frame(&controls[source]).is_some_and(|s| intersects(frame, s))
                        })
                })
        })
        .map(|(i, _)| i)
}
/// 원본 글자의 범위를 온전히 담고 글자보다 먼저 칠한 채움 도형의 그리기 순서. 낱말 상자의
/// 채움은 흐름 본문 아래에 두고, 본문 옆 도형과 별도로 래스터화한 테두리는 기존 층을 유지한다.
fn paints_before_body<'a>(
    page: &'a ExtractedPage,
    controls: &'a [Control],
    consumed: &'a BTreeSet<usize>,
    removed: &'a BTreeSet<usize>,
    source_spans: &'a [usize],
) -> impl Iterator<Item = i32> + 'a {
    let first = consumed
        .iter()
        .filter_map(|&i| paint_frame(&controls[i]).map(|f| f.z_order))
        .min();
    controls.iter().enumerate().filter_map(move |(i, c)| {
        let Control::Shape(shape) = c else {
            return None;
        };
        let frame = shape.common();
        let bounds = Rect::new(
            frame.horizontal_offset as i32 as f32 / 100.,
            frame.vertical_offset as i32 as f32 / 100.,
            frame.width as f32 / 100.,
            frame.height as f32 / 100.,
        );
        (!consumed.contains(&i)
            && !removed.contains(&i)
            && frame.z_order < first?
            && paint_occludes(c)
            && source_spans.iter().any(|&source| {
                bounds.contains_rect(&page_rect(page.spans[source].bbox, page.media_box))
            }))
        .then_some(frame.z_order)
    })
}
struct Prepared<'a> {
    proposal: &'a ParagraphProposal,
    item: FlowItem,
    owned: BTreeSet<usize>,
}
fn prepare<'a>(
    page: &ExtractedPage,
    doc: &mut Document,
    region: &BodyRecognition,
    p: &'a ParagraphProposal,
    span_controls: &[Option<usize>],
    shape_ids: &[Option<u32>],
    styles: &SourceStyles,
    typography: &std::cell::RefCell<Vec<Value>>,
    removed: &BTreeSet<usize>,
) -> Result<Prepared<'a>, String> {
    if p.span_indices
        .iter()
        .any(|&i| super::super::text_clip::has_nonrectangular(page.span_clips[i].as_deref()))
    {
        return Err("source text clip requires positional editable owner".into());
    }
    if p.span_indices.iter().any(|&i| {
        page.span_fonts[i]
            .as_ref()
            .is_some_and(|font| !font.type3_empty_unicode.is_empty())
    }) {
        return Err("mixed Type3 paint requires per-character positional owner".into());
    }
    let allocation = Allocation(&page.import_budget);
    let mut owned = BTreeSet::new();
    for &source in &p.span_indices {
        let control = span_controls[source].ok_or("missing body source owner")?;
        if removed.contains(&control)
            || !allocation
                .insert_set(&mut owned, control)
                .map_err(message)?
        {
            return Err("body source already owned".into());
        }
    }
    let item = match verified_paragraph(page, doc, p, region.bbox, shape_ids, styles, typography) {
        Ok(item) => item,
        Err(reason) => {
            return Err(allocation
                .display(&format_args!("body {reason}"))
                .map_err(message)?)
        }
    };
    Ok(Prepared {
        proposal: p,
        item,
        owned,
    })
}
fn frame(
    doc: &mut Document,
    region: &BodyRecognition,
    mut flow: Vec<FlowItem>,
    consumed: &BTreeSet<usize>,
    controls: &[Control],
    removed: &BTreeSet<usize>,
    id: u32,
    allocation: Allocation<'_>,
) -> Result<Control, String> {
    let z = paint_order(controls, consumed, removed)?;
    let top = flow.first().ok_or("empty body frame")?.top;
    let mut previous_bottom = top;
    let mut previous_style = None;
    for item in &mut flow {
        if item.top < previous_bottom - 0.5 {
            return Err("overlapping body paragraph frames".into());
        }
        let gap = (item.top - previous_bottom).max(0.);
        if let Some(style) = previous_style {
            doc.doc_info.para_shapes[style as usize].spacing_after = physical_margin(gap)?;
        }
        // Publish source vpos cumulatively in the common textbox frame. Fresh
        // reflow uses the same paragraph spacing, not a PDF paint override.
        let offset = hu(item.top - top)? as i32;
        for line in &mut item.paragraph.line_segs {
            line.vertical_pos += offset;
        }
        previous_bottom = item.bottom;
        previous_style = Some(item.paragraph.para_shape_id);
    }
    let mut attrs = super::super::lowering::common(
        region.bbox.x,
        top,
        region.bbox.width,
        previous_bottom - top,
        id,
    )?;
    attrs.z_order = z;
    let (width, height) = (attrs.width, attrs.height);
    Ok(Control::Shape(
        allocation
            .boxed(ShapeObject::Rectangle(RectangleShape {
                common: attrs,
                x_coords: [0, width as i32, width as i32, 0],
                y_coords: [0, 0, height as i32, height as i32],
                drawing: DrawingObjAttr {
                    shape_attr: super::super::lowering::component(width, height),
                    inst_id: id,
                    text_box: Some(TextBox {
                        max_width: width,
                        text_margin_explicit: true,
                        paragraphs: allocation
                            .collect(flow.into_iter().map(|f| f.paragraph))
                            .map_err(message)?,
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                ..Default::default()
            }))
            .map_err(message)?,
    ))
}
#[derive(Default)]
struct Output {
    frames: Vec<Control>,
    reports: Vec<Value>,
    paragraphs: usize,
    beneath: BTreeSet<usize>,
}
impl Output {
    fn commit(
        &mut self,
        ri: usize,
        region: &BodyRecognition,
        batch: &mut Vec<Prepared<'_>>,
        cp: StyleCheckpoint,
        doc: &mut Document,
        typography: &std::cell::RefCell<Vec<Value>>,
        controls: &[Control],
        removed: &mut BTreeSet<usize>,
        next_id: &mut u32,
        page: &ExtractedPage,
    ) -> Result<bool, String> {
        let allocation = Allocation(&page.import_budget);
        if batch.is_empty() {
            return Ok(true);
        }
        let count = batch.len();
        let spans: Vec<_> = allocation
            .collect(
                batch
                    .iter()
                    .flat_map(|p| p.proposal.span_indices.iter().copied()),
            )
            .map_err(message)?;
        // Observed text extent of the frame, in page points. Layout modes that
        // place these paragraphs outside the frame use it as their measure.
        let lines = || batch.iter().flat_map(|p| p.proposal.lines.iter());
        let text_box = [
            lines().map(|l| l.left).fold(f32::MAX, f32::min),
            batch.first().map_or(0., |p| p.item.top),
            lines().map(|l| l.right).fold(f32::MIN, f32::max),
            batch.last().map_or(0., |p| p.item.bottom),
        ];
        // Each paragraph's widest source line: its own measure, which a
        // shared frame edge (a full-width question line above a boxed passage)
        // would overstate.
        let paragraph_rights: Vec<f32> = allocation
            .collect(batch.iter().map(|p| {
                p.proposal
                    .lines
                    .iter()
                    .map(|l| l.right)
                    .fold(f32::MIN, f32::max)
            }))
            .map_err(message)?;
        let mut owned = BTreeSet::new();
        let mut flow = Vec::new();
        for p in batch.drain(..) {
            allocation
                .extend_set(&mut owned, p.owned)
                .map_err(message)?;
            allocation.push(&mut flow, p.item).map_err(message)?;
        }
        let built = next_id
            .checked_add(1)
            .ok_or("body frame ID overflow".into())
            .and_then(|next| {
                frame(
                    doc, region, flow, &owned, controls, removed, *next_id, allocation,
                )
                .map(|c| (next, c))
            });
        allocation.0.check().map_err(|e| e.to_string())?;
        let committed = match built {
            Ok((next, control)) => {
                self.paragraphs += count;
                let backdrops = allocation
                    .collect(paints_before_body(page, controls, &owned, removed, &spans))
                    .map_err(message)?;
                allocation.push(&mut self.reports, request_json!(allocation, {"region":ri,"status":"paragraph_ir","instanceId":*next_id,"paragraphCount":count,"textBox":text_box,"paragraphRights":paragraph_rights,"backdrops":backdrops,"spans":spans})?).map_err(message)?;
                allocation
                    .push(&mut self.frames, control)
                    .map_err(message)?;
                allocation
                    .extend_set(
                        &mut self.beneath,
                        paints_beneath_body(controls, &owned, removed),
                    )
                    .map_err(message)?;
                allocation.extend_set(removed, owned).map_err(message)?;
                *next_id = next;
                true
            }
            Err(reason) => {
                rollback(doc, typography, cp);
                allocation.push(&mut self.reports, request_json!(allocation, {"region":ri,"status":"retained_positioned_spans","reason":reason,"spans":spans})?).map_err(message)?;
                false
            }
        };
        Ok(committed)
    }
}
pub(super) fn lower(
    page: &ExtractedPage,
    doc: &mut Document,
    controls: &[Control],
    span_controls: &[Option<usize>],
    shape_ids: &[Option<u32>],
    styles: &SourceStyles,
    typography: &std::cell::RefCell<Vec<Value>>,
    removed: &mut BTreeSet<usize>,
    next_id: &mut u32,
) -> Result<(Vec<Control>, Value, BTreeSet<usize>), String> {
    let allocation = Allocation(&page.import_budget);
    let mut output = Output::default();
    let unresolved_grid = page.snapshot["tableDetection"]["rejectedComponents"]
        .as_array()
        .is_some_and(|items| {
            items
                .iter()
                .any(|item| item["edgeCount"].as_u64().is_some_and(|n| n >= 8))
        });
    for (ri, region) in page.recognition.body.iter().enumerate() {
        // Numeric rows with multiple independent fields in an unresolved ruled
        // grid are not prose paragraphs. Keep their source positioned owners
        // (including the row labels) until the cell geometry can be recognized.
        let tabular = unresolved_grid
            && region
                .recognition
                .paragraphs
                .iter()
                .flat_map(|p| &p.lines)
                .filter(|line| {
                    line.indices
                        .iter()
                        .filter(|&&index| {
                            page.spans.get(index).is_some_and(|span| {
                                let text = span.text.trim();
                                text.chars().any(|c| c.is_ascii_digit())
                                    && text.chars().all(|c| {
                                        c.is_ascii_digit()
                                            || c.is_whitespace()
                                            || ".,%()+-△▲".contains(c)
                                    })
                            })
                        })
                        .take(5)
                        .count()
                        == 5
                })
                .take(2)
                .count()
                == 2;
        if tabular {
            for (pi, paragraph) in region.recognition.paragraphs.iter().enumerate() {
                allocation.push(&mut output.reports, request_json!(allocation, {
                    "region":ri,"paragraph":pi,"status":"retained_positioned_spans",
                    "reason":"unresolved ruled grid with independently positioned numeric fields",
                    "spans":paragraph.span_indices
                })?).map_err(message)?;
            }
            continue;
        }
        let mut batch = Vec::new();
        let mut batch_start = checkpoint(doc, typography);
        for (pi, p) in region.recognition.paragraphs.iter().enumerate() {
            let confirmed = p.status == ParagraphState::Confirmed && p.layout.is_some();
            // One frame repaints its paragraphs at a single layer. Close the
            // frame before a paragraph whose sources would interleave with
            // other paint, so the conflict retains only the paragraphs it
            // actually touches.
            let owned = allocation
                .set_from(p.span_indices.iter().filter_map(|&i| span_controls[i]))
                .map_err(message)?;
            let alone_conflicts = confirmed && paint_order(controls, &owned, removed).is_err();
            if confirmed && !alone_conflicts && !batch.is_empty() {
                let mut joined = allocation
                    .set_from(owned.iter().copied())
                    .map_err(message)?;
                allocation
                    .extend_set(
                        &mut joined,
                        batch
                            .iter()
                            .flat_map(|b: &Prepared<'_>| b.owned.iter().copied()),
                    )
                    .map_err(message)?;
                if paint_interleaves(controls, &joined, removed) {
                    output.commit(
                        ri,
                        region,
                        &mut batch,
                        batch_start,
                        doc,
                        typography,
                        controls,
                        removed,
                        next_id,
                        page,
                    )?;
                }
            }
            let before = checkpoint(doc, typography);
            let prepared = if alone_conflicts {
                Err("overlapping source paint interleaves body text; retain source owners".into())
            } else if confirmed {
                prepare(
                    page,
                    doc,
                    region,
                    p,
                    span_controls,
                    shape_ids,
                    styles,
                    typography,
                    removed,
                )
            } else {
                Err(allocation.string(&p.reason).map_err(message)?)
            };
            allocation.0.check().map_err(|e| e.to_string())?;
            match prepared {
                Ok(prepared) => {
                    // Frames stack paragraphs top to bottom. A paragraph box
                    // that starts above the previous one's end opens a new frame.
                    if batch
                        .last()
                        .is_some_and(|b| prepared.item.top < b.item.bottom - 0.5)
                    {
                        let committed = output.commit(
                            ri,
                            region,
                            &mut batch,
                            batch_start,
                            doc,
                            typography,
                            controls,
                            removed,
                            next_id,
                            page,
                        )?;
                        if !committed {
                            // The failed batch rolled back this paragraph's styles too.
                            allocation.push(&mut output.reports, request_json!(allocation, {"region":ri,"paragraph":pi,"status":"retained_positioned_spans","reason":"previous body frame was not representable","spans":p.span_indices})?).map_err(message)?;
                            continue;
                        }
                    }
                    if batch.is_empty() {
                        batch_start = before;
                    }
                    allocation.push(&mut batch, prepared).map_err(message)?;
                    if p.reason == "intervening_object" {
                        output.commit(
                            ri,
                            region,
                            &mut batch,
                            batch_start,
                            doc,
                            typography,
                            controls,
                            removed,
                            next_id,
                            page,
                        )?;
                    }
                }
                Err(reason) => {
                    rollback(doc, typography, before);
                    output.commit(
                        ri,
                        region,
                        &mut batch,
                        batch_start,
                        doc,
                        typography,
                        controls,
                        removed,
                        next_id,
                        page,
                    )?;
                    allocation.push(&mut output.reports, request_json!(allocation, {"region":ri,"paragraph":pi,"status":"retained_positioned_spans","reason":reason,"spans":p.span_indices})?).map_err(message)?;
                }
            }
        }
        output.commit(
            ri,
            region,
            &mut batch,
            batch_start,
            doc,
            typography,
            controls,
            removed,
            next_id,
            page,
        )?;
    }
    Ok((
        output.frames,
        request_json!(allocation, {"frames":output.reports,"semanticParagraphs":output.paragraphs,"policy":"owner-local representable proposals; original scalars/joins; cumulative frame LineSegs; ambiguous metrics and interleaved paint retained"})?,
        output.beneath,
    ))
}
