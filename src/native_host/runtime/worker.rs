//! Native worker가 소유하는 문서·명령 실행과 completion 수명 처리.

use super::*;
use crate::native_host::form_control::form_edit_selection;

#[path = "background.rs"]
mod background;
pub(super) use background::WorkerEvent;

enum DocumentOwner {
    Viewer(Box<NativeDocumentSession>),
    Editor(Box<NativeEditor>),
}
struct OwnedDocument {
    id: NativeRequestId,
    owner: DocumentOwner,
}
/// Turns the viewer into an editor. The document stays as it was on failure.
fn begin_edit(
    owner: &mut Option<OwnedDocument>,
    selection: NativeTextSelection,
) -> Result<(), NativeHostError> {
    let doc = document(owner)?;
    if matches!(&doc.owner, DocumentOwner::Editor(_)) {
        return Err(invalid("editor already active"));
    }
    doc.finish_layout();
    let OwnedDocument { id, owner: viewer } = owner.take().expect("validated document");
    let DocumentOwner::Viewer(session) = viewer else {
        unreachable!("validated viewer");
    };
    let (next, result) = match NativeEditor::try_new(*session, selection) {
        Ok(editor) => (DocumentOwner::Editor(Box::new(editor)), Ok(())),
        Err(failed) => {
            let (session, error) = *failed;
            (DocumentOwner::Viewer(Box::new(session)), Err(error))
        }
    };
    *owner = Some(OwnedDocument { id, owner: next });
    result
}

impl OwnedDocument {
    fn session(&self) -> &NativeDocumentSession {
        match &self.owner {
            DocumentOwner::Viewer(session) => session,
            DocumentOwner::Editor(editor) => editor.session(),
        }
    }
    fn editor(&mut self) -> Result<&mut NativeEditor, NativeHostError> {
        match &mut self.owner {
            DocumentOwner::Editor(editor) => Ok(editor),
            _ => Err(NativeHostError::Unsupported("beginEdit is required".into())),
        }
    }
    fn check(&self, target: NativeRuntimeTarget) -> Result<(), NativeHostError> {
        self.check_id(target.document_id)?;
        self.session().check_revision(target.revision)
    }
    fn check_id(&self, id: NativeRequestId) -> Result<(), NativeHostError> {
        if id == self.id {
            Ok(())
        } else {
            Err(NativeHostError::InvalidArgument(
                "stale or foreign document ID".into(),
            ))
        }
    }
    // Cross-page geometry, editing and exports require a settled document.
    // Always validate the target before spending work on the viewer's tail.
    fn finish_layout(&mut self) {
        if let DocumentOwner::Viewer(session) = &mut self.owner {
            session.finish_layout();
        }
    }
    fn layout_progress(&self) -> NativeRuntimeLayoutProgress {
        let session = self.session();
        let page_count_complete = !session.layout_pending();
        let page_count = if page_count_complete {
            session.document().page_count()
        } else {
            session.document().viewport_progress().ready_pages as u32
        };
        NativeRuntimeLayoutProgress {
            page_count,
            page_count_complete,
            layout_generation: session.layout_generation(),
        }
    }
    fn stamp(&self) -> Stamp {
        Stamp {
            target: NativeRuntimeTarget {
                document_id: self.id,
                revision: self.session().revision(),
            },
            font_generation: self.session().font_generation(),
            layout: self.layout_progress(),
        }
    }
    fn info(&self) -> NativeRuntimeInfo {
        let layout = self.layout_progress();
        let editor = match &self.owner {
            DocumentOwner::Editor(editor) => Some(editor.as_ref()),
            _ => None,
        };
        NativeRuntimeInfo {
            document_id: self.id,
            revision: self.session().revision(),
            font_generation: self.session().font_generation(),
            page_count: layout.page_count,
            page_count_complete: layout.page_count_complete,
            layout_generation: layout.layout_generation,
            dirty: self.session().is_dirty(),
            editing: editor.is_some(),
            selection: editor.map(|e| e.selection().clone()),
            composition_id: editor.and_then(NativeEditor::composition_id),
            can_undo: editor.is_some_and(NativeEditor::can_undo),
            can_redo: editor.is_some_and(NativeEditor::can_redo),
        }
    }
    fn cancel_save(&mut self, token: NativeSaveToken) -> Result<NativeSaveStatus, NativeHostError> {
        match &mut self.owner {
            DocumentOwner::Viewer(session) => session.cancel_save(token),
            DocumentOwner::Editor(editor) => editor.cancel_save(token),
        }
    }
}

fn invalid(message: &str) -> NativeHostError {
    NativeHostError::InvalidArgument(message.into())
}
fn document(owner: &mut Option<OwnedDocument>) -> Result<&mut OwnedDocument, NativeHostError> {
    owner.as_mut().ok_or_else(|| invalid("no document is open"))
}
fn replacement(
    owner: &Option<OwnedDocument>,
    target: Option<NativeRuntimeTarget>,
) -> Result<(), NativeHostError> {
    match (owner, target) {
        (None, None) => Ok(()),
        (Some(owner), Some(target)) => owner.check(target),
        _ => Err(invalid(
            "replacement must name the current document revision",
        )),
    }
}

fn publish_open(
    owner: &mut Option<OwnedDocument>,
    id: NativeRequestId,
    session: NativeDocumentSession,
    phase: &RequestPhase,
) -> NativeRuntimeOutput {
    // Once the replacement wins, cancellation must report TooLate so the host
    // can still receive and adopt the newly published document.
    if !phase.try_publish() {
        return NativeRuntimeOutput::Cancelled;
    }
    let document = owner.insert(OwnedDocument {
        id,
        owner: DocumentOwner::Viewer(Box::new(session)),
    });
    NativeRuntimeOutput::Info(document.info())
}

fn compact_clipboard_payload(payload: NativeClipboardPayload) -> NativeClipboardPayload {
    // NativeEditor checks the combined UTF-8 length before cut mutates the
    // document. Remove allocator slack so the unread output fits its reservation.
    NativeClipboardPayload {
        plain_text: payload.plain_text.into_boxed_str().into_string(),
        html: payload.html.map(|html| html.into_boxed_str().into_string()),
    }
}

fn search(
    owner: &mut Option<OwnedDocument>,
    target: NativeRuntimeTarget,
    request: NativeSearchRequest,
    offset: usize,
) -> Result<NativeRuntimeOutput, NativeHostError> {
    let doc = document(owner)?;
    doc.check(target)?;
    doc.finish_layout();
    if matches!(
        &doc.owner,
        DocumentOwner::Editor(editor) if editor.composition_id().is_some()
    ) {
        return Err(NativeHostError::Unsupported(
            "finish or cancel composition before searching".into(),
        ));
    }
    Ok(NativeRuntimeOutput::SearchText {
        target,
        result: doc.session().search_text_page(&request, offset)?,
    })
}
fn execute(
    owner: &mut Option<OwnedDocument>,
    id: NativeRequestId,
    command: NativeRuntimeCommand,
    shared: &Shared,
    phase: &RequestPhase,
    reservation: &ByteReservation,
    open_timings: &mut Option<Box<NativeOpenTimings>>,
) -> Result<NativeRuntimeOutput, NativeHostError> {
    use NativeRuntimeCommand as C;
    use NativeRuntimeOutput as O;
    match command {
        C::New { replace } => {
            replacement(owner, replace)?;
            let session = NativeDocumentSession::new_blank()?;
            *owner = Some(OwnedDocument {
                id,
                owner: DocumentOwner::Viewer(Box::new(session)),
            });
            Ok(O::Info(document(owner)?.info()))
        }
        C::Open {
            replace,
            bytes,
            password,
            pdf_layout,
        } => {
            replacement(owner, replace)?;
            // The current document is replaced only after the import succeeds.
            let (session, timings) = NativeOpenTimings::capture(|| match pdf_layout {
                Some(layout) => {
                    NativeDocumentSession::open_pdf_bytes(&bytes, password.as_deref(), layout)
                }
                None => NativeDocumentSession::open_bytes(&bytes, password.as_deref()),
            })?;
            *open_timings = Some(Box::new(timings));
            Ok(publish_open(owner, id, session, phase))
        }
        C::OpenViewport {
            replace,
            bytes,
            password,
        } => {
            replacement(owner, replace)?;
            let (session, timings) = NativeOpenTimings::capture(|| {
                NativeDocumentSession::open_viewport_bytes(&bytes, password.as_deref(), || {
                    phase.is_cancelled() || shared.lifecycle.load(Ordering::Acquire) != RUNNING
                })
            })?;
            let Some(session) = session else {
                return Ok(O::Cancelled);
            };
            *open_timings = Some(Box::new(timings));
            Ok(publish_open(owner, id, session, phase))
        }
        C::OpenRecovery { replace, bytes } => {
            replacement(owner, replace)?;
            let session = NativeDocumentSession::open_recovery_bytes(&bytes)?;
            Ok(publish_open(owner, id, session, phase))
        }
        C::Info {} => Ok(O::Info(document(owner)?.info())),
        C::ExecuteCommand { target, command } => {
            let doc = document(owner)?;
            doc.check(target)?;
            // A form control is changed without a caret, so it may be the first edit.
            if let NativeEditCommand::SetFormControl { form, .. } = &command {
                if matches!(&doc.owner, DocumentOwner::Viewer(_)) {
                    doc.finish_layout();
                    let selection = form_edit_selection(doc.session(), form)?;
                    begin_edit(owner, selection)?;
                }
            }
            let (result, moved) = document(owner)?
                .editor()?
                .execute_command_with_picture(target.revision, command)?;
            Ok(match moved {
                Some(address) => O::PictureMoved { result, address },
                None => O::CommandExecuted(result),
            })
        }
        C::InsertPicture { target, bytes } => {
            let doc = document(owner)?;
            doc.check(target)?;
            doc.editor()?
                .insert_picture(target.revision, &bytes)
                .map(O::Edited)
        }
        C::EditableObjectAt { target, page, x, y } => {
            let doc = document(owner)?;
            doc.check(target)?;
            let session = doc.session();
            let editor_active = matches!(doc.owner, DocumentOwner::Editor(_));
            let hit = session.editable_object_at(target.revision, page, x, y, editor_active)?;
            Ok(O::EditableObject {
                target,
                font_generation: session.font_generation(),
                page,
                object: hit.object,
                picture_address: hit.picture_address,
                address: hit.address,
            })
        }
        C::ExportPictureOriginal {
            target,
            address,
            max_output_bytes,
        } => {
            let doc = document(owner)?;
            doc.check(target)?;
            let original = doc.session().picture_original(
                target.revision,
                &address,
                max_output_bytes.unwrap_or(MAX_DOCUMENT_BYTES),
                |bytes| reservation.grow_to(bytes),
            )?;
            Ok(O::PictureOriginal { target, original })
        }
        C::PictureObjectAt { target, page, x, y } => {
            let doc = document(owner)?;
            doc.check(target)?;
            let session = doc.session();
            Ok(O::PictureObject {
                target,
                font_generation: session.font_generation(),
                page,
                picture: session.picture_object_at(target.revision, page, x, y)?,
            })
        }
        C::PictureObject {
            target,
            page,
            address,
        } => {
            let doc = document(owner)?;
            doc.check(target)?;
            let session = doc.session();
            Ok(O::PictureObject {
                target,
                font_generation: session.font_generation(),
                page,
                picture: session.picture_object(target.revision, page, address)?,
            })
        }
        C::SelectionFormatting {
            target,
            font_generation,
            selection,
        } => {
            let doc = document(owner)?;
            doc.check(target)?;
            let formatting =
                doc.editor()?
                    .selection_formatting(target.revision, font_generation, &selection)?;
            Ok(O::SelectionFormatting {
                target,
                font_generation,
                selection,
                formatting,
            })
        }
        C::ParagraphStyles { target, selection } => {
            let doc = document(owner)?;
            doc.check(target)?;
            let paragraph_styles = doc
                .editor()?
                .paragraph_styles(target.revision, &selection)?;
            Ok(O::ParagraphStyles {
                target,
                selection,
                paragraph_styles,
            })
        }
        C::DocumentQuery { target, query } => {
            let doc = document(owner)?;
            doc.check(target)?;
            doc.finish_layout();
            let data = doc.session().document_query(target.revision, query)?;
            Ok(O::DocumentQuery { target, data })
        }
        C::PageBorderFill { target, page } => {
            let doc = document(owner)?;
            doc.check(target)?;
            let border_fill = doc.session().page_border_fill(target.revision, page)?;
            Ok(O::PageBorderFill {
                target,
                border_fill,
            })
        }
        C::Watermark { target, page } => {
            let doc = document(owner)?;
            doc.check(target)?;
            let watermark = doc.session().watermark(target.revision, page)?;
            Ok(O::Watermark { target, watermark })
        }
        C::PageSetup {
            target,
            page,
            section,
        } => {
            let doc = document(owner)?;
            doc.check(target)?;
            let page_setup = doc.session().page_setup(target.revision, page, section)?;
            Ok(O::PageSetup { target, page_setup })
        }
        C::TableObject {
            target,
            position,
            page,
        } => {
            let doc = document(owner)?;
            doc.check(target)?;
            let session = doc.session();
            Ok(O::TableObject {
                target,
                font_generation: session.font_generation(),
                page,
                table: session.table_object(target.revision, &position, page)?,
            })
        }
        C::TextShape {
            target,
            selection,
            cell_block,
            cells,
        } => {
            let doc = document(owner)?;
            doc.check(target)?;
            let (values, editable) = doc.editor()?.text_shape_for_cells(
                target.revision,
                &selection,
                cell_block,
                &cells,
            )?;
            Ok(O::TextShape {
                target,
                values,
                editable,
            })
        }
        C::TableCellAppearance {
            target,
            selection,
            all,
            cells,
        } => {
            let doc = document(owner)?;
            doc.check(target)?;
            Ok(O::TableCellAppearance {
                target,
                appearance: doc.session().table_cell_appearance_for_cells(
                    target.revision,
                    &selection,
                    all,
                    &cells,
                )?,
            })
        }
        C::TableCellSelection {
            target,
            font_generation,
            page,
            anchor,
            focus,
            point,
            grid_range,
            summary_only,
            outer_border_tolerance,
            movement,
            extend,
            all,
            cells,
        } => {
            let doc = document(owner)?;
            doc.check(target)?;
            let selection = doc.session().table_cell_selection(
                target.revision,
                crate::native_host::table_cell_selection::NativeTableCellQuery {
                    font_generation,
                    page,
                    anchor,
                    focus,
                    point,
                    grid_range,
                    summary_only,
                    outer_border_tolerance,
                    movement,
                    extend,
                    all,
                    cells,
                },
            )?;
            Ok(O::TableCellSelection {
                target,
                font_generation,
                page,
                selection,
            })
        }
        C::SystemFontFamilies { target } => {
            let doc = document(owner)?;
            doc.check(target)?;
            let families = doc.session().system_font_families(target.revision)?;
            Ok(O::SystemFontFamilies { target, families })
        }
        C::ImeContext { target } => {
            let doc = document(owner)?;
            doc.check(target)?;
            doc.editor()?
                .ime_context(target.revision)
                .map(O::ImeContext)
        }
        C::ImeEditContext { target } => {
            let doc = document(owner)?;
            doc.check(target)?;
            doc.editor()?
                .ime_edit_context(target.revision)
                .map(|context| O::ImeEditContext(Box::new(context)))
        }
        C::ApplyImeEdit {
            target,
            expected,
            edit,
        } => {
            let doc = document(owner)?;
            doc.check(target)?;
            doc.editor()?
                .apply_ime_edit(target.revision, &expected, edit)
                .map(O::Edited)
        }
        C::CopyFragment { target, source } => {
            let doc = document(owner)?;
            doc.check(target)?;
            if let DocumentOwner::Editor(editor) = &doc.owner {
                editor.check_edit_ready(target.revision)?;
            }
            let (payload, bytes) = doc.session().copy_fragment(target.revision, &source)?;
            Ok(O::ClipboardFragment {
                target,
                payload: compact_clipboard_payload(payload),
                bytes: bytes.into_boxed_slice(),
            })
        }
        C::RemoveFragment { target, source } => {
            let doc = document(owner)?;
            doc.check(target)?;
            doc.editor()?
                .remove_fragment(target.revision, source)
                .map(O::Edited)
        }
        C::PasteFragment { target, bytes } => {
            let doc = document(owner)?;
            doc.check(target)?;
            doc.editor()?
                .paste_fragment(target.revision, &bytes)
                .map(O::Edited)
        }
        C::CopySelection { target } => {
            let doc = document(owner)?;
            doc.check(target)?;
            let payload = doc.editor()?.copy_selection(target.revision)?;
            Ok(O::Clipboard {
                payload: compact_clipboard_payload(payload),
                outcome: None,
            })
        }
        C::CutSelection { target } => {
            let doc = document(owner)?;
            doc.check(target)?;
            let (payload, outcome) = doc.editor()?.cut_selection(target.revision)?;
            Ok(O::Clipboard {
                payload: compact_clipboard_payload(payload),
                outcome: Some(outcome),
            })
        }
        C::PasteText { target, text } => {
            let doc = document(owner)?;
            doc.check(target)?;
            doc.editor()?
                .paste_text(target.revision, &text)
                .map(O::Edited)
        }
        C::PasteHtml { target, html } => {
            let doc = document(owner)?;
            doc.check(target)?;
            doc.editor()?
                .paste_html(target.revision, &html)
                .map(O::Edited)
        }
        C::PasteHtmlObjects { target, html } => {
            let doc = document(owner)?;
            doc.check(target)?;
            doc.editor()?
                .paste_html_objects(target.revision, &html)
                .map(O::Edited)
        }
        C::PageSize { target, page } => {
            let doc = document(owner)?;
            doc.check(target)?;
            doc.session()
                .page_size(page)
                .map(|size| O::PageSize { target, page, size })
        }
        C::PageSizes {
            target,
            first_page,
            page_count,
        } => {
            let doc = document(owner)?;
            doc.check(target)?;
            Ok(O::PageSizes {
                target,
                first_page,
                sizes: doc.session().page_sizes(first_page, page_count)?,
            })
        }
        C::CaretRect {
            target,
            position,
            page,
        } => {
            let doc = document(owner)?;
            doc.check(target)?;
            doc.finish_layout();
            Ok(O::CaretRect {
                target,
                caret: Some(
                    doc.session()
                        .document()
                        .native_caret_rect_on(&position, page)?,
                ),
            })
        }
        C::HitTest {
            target,
            page,
            x,
            y,
            header_footer,
            within,
        } => {
            let doc = document(owner)?;
            doc.check(target)?;
            let core = doc.session().document();
            let story = match within {
                Some(position) => core.native_story_hit_test(&position, page, x, y)?,
                None if header_footer => core.native_header_footer_hit_test(page, x, y)?,
                None => None,
            };
            let hit = match story {
                Some(hit) => hit,
                None => core.native_hit_test(page, x, y)?,
            };
            Ok(O::HitTest { target, hit })
        }
        C::SelectionRects {
            target,
            selection,
            page,
        } => {
            let doc = document(owner)?;
            doc.check(target)?;
            doc.finish_layout();
            Ok(O::SelectionRects {
                target,
                rects: doc
                    .session()
                    .document()
                    .native_selection_rects_on(&selection, page)?,
            })
        }
        C::CloseDocument { target } => {
            document(owner)?.check(target)?;
            *owner = None;
            Ok(O::DocumentClosed)
        }
        C::ReplaceAllMatches {
            target,
            request,
            text,
        } => {
            let doc = document(owner)?;
            doc.check(target)?;
            let result = doc
                .editor()?
                .replace_all_matches(target.revision, &request, &text)?;
            Ok(O::ReplaceAllMatches { target, result })
        }
        C::SearchText { target, request } => search(owner, target, request, 0),
        C::SearchTextPage {
            target,
            request,
            offset,
        } => search(owner, target, request, offset),
        C::Accessibility { target, request } => {
            let doc = document(owner)?;
            doc.check(target)?;
            doc.finish_layout();
            let selection = match &doc.owner {
                DocumentOwner::Editor(editor) => Some(editor.selection()),
                DocumentOwner::Viewer(_) => None,
            };
            Ok(O::Accessibility {
                target,
                snapshot: doc.session().accessibility_snapshot(&request, selection)?,
            })
        }
        C::ExportRenderSnapshot {
            target,
            font_generation,
            page,
            profile,
            mut limits,
        } => {
            let doc = document(owner)?;
            doc.check(target)?;
            if doc.session().font_generation() != font_generation {
                return Err(invalid("stale font generation"));
            }
            // Presentation snapshots can outlive the worker queue. Their
            // immutable stamp has no provisional layout generation.
            doc.finish_layout();
            limits.max_payload_bytes = limits.max_payload_bytes.min(shared.budget.max_bytes);
            let snapshot = doc
                .session()
                .render_snapshot_with_limits(page, profile, limits)?;
            Ok(O::RenderSnapshot {
                document_id: doc.id,
                snapshot: Arc::new(snapshot),
            })
        }
        C::ExportDocumentMarkup {
            target,
            format,
            max_output_bytes,
        } => {
            let doc = document(owner)?;
            doc.check(target)?;
            if matches!(&doc.owner, DocumentOwner::Editor(editor) if editor.composition_id().is_some())
            {
                return Err(NativeHostError::Unsupported(
                    "complete the active composition before exporting document markup".into(),
                ));
            }
            let is_active =
                || !phase.is_cancelled() && shared.lifecycle.load(Ordering::Acquire) == RUNNING;
            let document = doc.session().document();
            let bytes = match format {
                NativeMarkupFormat::Docx => document
                    .export_docx(max_output_bytes, || !is_active())?
                    .map(Vec::into_boxed_slice),
                NativeMarkupFormat::Html | NativeMarkupFormat::WordHtml => document
                    .export_document_markup(
                        format == NativeMarkupFormat::WordHtml,
                        max_output_bytes,
                        is_active,
                    )?,
            };
            Ok(match bytes {
                Some(bytes) => O::ExportedDocumentMarkup {
                    target,
                    format,
                    bytes,
                },
                None => O::Cancelled,
            })
        }
        C::ExportPdf {
            target,
            font_generation,
            first_page,
            page_count,
            max_output_bytes,
            tagged,
        } => {
            let doc = document(owner)?;
            doc.check(target)?;
            if doc.session().font_generation() != font_generation {
                return Err(invalid("stale font generation"));
            }
            #[cfg(feature = "native-skia")]
            {
                doc.finish_layout();
                if matches!(&doc.owner, DocumentOwner::Editor(editor) if editor.composition_id().is_some())
                {
                    return Err(NativeHostError::Unsupported(
                        "complete the active composition before exporting PDF".into(),
                    ));
                }
                let bytes =
                    doc.session()
                        .export_pdf(first_page, page_count, tagged, max_output_bytes)?;
                Ok(O::ExportedPdf {
                    target,
                    font_generation,
                    first_page,
                    page_count,
                    bytes,
                })
            }
            #[cfg(not(feature = "native-skia"))]
            {
                let _ = (first_page, page_count, max_output_bytes, tagged);
                Err(NativeHostError::FeatureDisabled)
            }
        }
        C::RenderRegion {
            target,
            font_generation,
            page,
            region,
            scale,
        }
        | C::RenderPatch {
            target,
            font_generation,
            page,
            region,
            scale,
        }
        | C::RenderTiledRegion {
            target,
            font_generation,
            page,
            region,
            scale,
        } => {
            let doc = document(owner)?;
            doc.check(target)?;
            let session = doc.session();
            if session.font_generation() != font_generation {
                return Err(invalid("stale font generation"));
            }
            let region = region.into();
            #[cfg(feature = "native-skia")]
            let frame = {
                let should_continue = || {
                    !phase.is_cancelled()
                        && shared.lifecycle.load(Ordering::Acquire) == RUNNING
                        && !shared.superseded(id)
                };
                match command {
                    C::RenderRegion { .. } => {
                        session.render_region_cancellable(page, region, scale, should_continue)
                    }
                    C::RenderPatch { .. } => {
                        session.render_patch_cancellable(page, region, scale, should_continue)
                    }
                    _ => session.render_tiled_region_cancellable(
                        page,
                        region,
                        scale,
                        should_continue,
                    ),
                }
            }?;
            // Preserve the synchronous entry points' validation order when
            // Skia is unavailable, including the tiled feature-disabled error.
            #[cfg(not(feature = "native-skia"))]
            let frame = match command {
                C::RenderRegion { .. } => session.render_region(page, region, scale),
                C::RenderPatch { .. } => session.render_patch(page, region, scale),
                _ => Err(NativeHostError::FeatureDisabled),
            }
            .map(Some)?;
            match frame {
                Some(frame) => Ok(O::Frame {
                    document_id: doc.id,
                    layout_generation: session.layout_generation(),
                    frame,
                }),
                None if phase.is_cancelled() => Ok(O::Cancelled),
                None => Ok(O::Skipped(NativeRuntimeSkipReason::SupersededRender)),
            }
        }
        C::ClearCaches { target } => {
            let doc = document(owner)?;
            doc.check(target)?;
            doc.session().clear_caches();
            Ok(O::CachesCleared { target })
        }
        C::SetRasterCacheLimit { target, max_bytes } => {
            let doc = document(owner)?;
            doc.check(target)?;
            #[cfg(feature = "native-skia")]
            {
                doc.session().set_region_cache_limit(max_bytes)?;
                Ok(O::RasterCacheLimit { target, max_bytes })
            }
            #[cfg(not(feature = "native-skia"))]
            {
                let _ = max_bytes;
                Err(NativeHostError::FeatureDisabled)
            }
        }
        C::RasterCacheStats { target } => {
            let doc = document(owner)?;
            doc.check(target)?;
            #[cfg(feature = "native-skia")]
            {
                Ok(O::RasterCacheStats {
                    target,
                    stats: doc.session().region_cache_stats(),
                })
            }
            #[cfg(not(feature = "native-skia"))]
            {
                Err(NativeHostError::FeatureDisabled)
            }
        }
        C::BeginEdit { target, selection } => {
            document(owner)?.check(target)?;
            begin_edit(owner, selection)?;
            Ok(O::Info(document(owner)?.info()))
        }
        C::SetSelection { target, selection } => {
            let doc = document(owner)?;
            doc.check(target)?;
            doc.editor()?
                .set_selection(target.revision, selection)
                .map(O::Edited)
        }
        C::ReplaceRange {
            target,
            selection,
            text,
        } => {
            let doc = document(owner)?;
            doc.check(target)?;
            Ok(O::Edited(doc.editor()?.replace_range(
                target.revision,
                &selection,
                &text,
            )?))
        }
        C::Replace { target, text } => {
            let doc = document(owner)?;
            doc.check(target)?;
            doc.editor()?
                .replace_selection(target.revision, &text)
                .map(O::Edited)
        }
        C::BeginComposition { target } => {
            let doc = document(owner)?;
            doc.check(target)?;
            doc.editor()?
                .begin_composition(target.revision)
                .map(O::Edited)
        }
        C::BeginOverwriteComposition { target } => {
            let doc = document(owner)?;
            doc.check(target)?;
            doc.editor()?
                .begin_overwrite_composition(target.revision)
                .map(O::Edited)
        }
        C::UpdateComposition {
            target,
            composition_id,
            text,
        } => {
            let doc = document(owner)?;
            doc.check(target)?;
            doc.editor()?
                .update_composition(target.revision, composition_id, &text)
                .map(O::Edited)
        }
        C::CommitComposition {
            target,
            composition_id,
        } => {
            let doc = document(owner)?;
            doc.check(target)?;
            doc.editor()?
                .commit_composition(target.revision, composition_id)
                .map(O::Edited)
        }
        C::CancelComposition {
            target,
            composition_id,
        } => {
            let doc = document(owner)?;
            doc.check(target)?;
            doc.editor()?
                .cancel_composition(target.revision, composition_id)
                .map(O::Edited)
        }
        C::Undo { target } => {
            let doc = document(owner)?;
            doc.check(target)?;
            doc.editor()?.undo(target.revision).map(O::Edited)
        }
        C::Redo { target } => {
            let doc = document(owner)?;
            doc.check(target)?;
            doc.editor()?.redo(target.revision).map(O::Edited)
        }
        C::ExportPdfBackground { .. } | C::PrepareSaveBackground { .. } => {
            Err(invalid("missing background export state"))
        }
        C::ExportRecoverySnapshot { target, format } => {
            let doc = document(owner)?;
            doc.check(target)?;
            if matches!(&doc.owner, DocumentOwner::Editor(editor) if editor.composition_id().is_some())
            {
                return Err(invalid(
                    "finish composition before creating a recovery snapshot",
                ));
            }
            doc.finish_layout();
            if phase.is_cancelled() || shared.lifecycle.load(Ordering::Acquire) != RUNNING {
                return Ok(O::Cancelled);
            }
            // Use the stored document state. Even a prepare followed by cancel
            // would replace a pending user-save checkpoint.
            let core = doc.session().document();
            let serialized = match format {
                NativeSaveFormat::Hwp => core.export_hwp_with_adapter_snapshot_with_report(),
                NativeSaveFormat::Hwpx => core.export_hwpx_native_with_report(),
            }?;
            if serialized.bytes().len() > MAX_DOCUMENT_BYTES {
                return Err(NativeHostError::LimitExceeded(
                    "runtime recovery snapshot exceeds its reserved byte limit".into(),
                ));
            }
            let (bytes, content_loss) = serialized.into_parts();
            Ok(O::RecoverySnapshot {
                target,
                format,
                bytes: bytes.into_boxed_slice(),
                content_loss,
            })
        }
        C::PrepareSave { target, format } => {
            let doc = document(owner)?;
            doc.check(target)?;
            doc.finish_layout();
            let prepared = match &mut doc.owner {
                DocumentOwner::Viewer(session) => {
                    session.prepare_save_bounded(format, MAX_DOCUMENT_BYTES)
                }
                DocumentOwner::Editor(editor) => {
                    editor.prepare_save_bounded(format, MAX_DOCUMENT_BYTES)
                }
            }?;
            Ok(O::PreparedSave {
                document_id: doc.id,
                prepared: NativeRuntimePreparedSave::from_prepared(prepared),
            })
        }
        C::AcknowledgeSave { document_id, token } => {
            let doc = document(owner)?;
            doc.check_id(document_id)?;
            let status = match &mut doc.owner {
                DocumentOwner::Viewer(session) => session.acknowledge_save(token),
                DocumentOwner::Editor(editor) => editor.acknowledge_save(token),
            }?;
            Ok(O::SaveStatus {
                document_id,
                status,
            })
        }
        C::CancelSave { document_id, token } => {
            let doc = document(owner)?;
            doc.check_id(document_id)?;
            doc.cancel_save(token).map(|status| O::SaveStatus {
                document_id,
                status,
            })
        }
    }
}

/// Snapshot nodes contain variable text, keys and nested structural addresses;
/// counting only the outer node vector would leave queued completions uncharged.
fn accessibility_retained_bytes(snapshot: &NativeAccessibilitySnapshot) -> usize {
    let position_bytes = |position: &NativeTextPosition| {
        position
            .cell_path
            .capacity()
            .saturating_mul(std::mem::size_of::<
                crate::document_core::native_interaction::NativeCellPathEntry,
            >())
    };
    let mut bytes = std::mem::size_of::<NativeAccessibilitySnapshot>()
        .saturating_add(
            snapshot
                .nodes
                .capacity()
                .saturating_mul(std::mem::size_of::<
                    crate::native_host::accessibility::NativeAccessibilityNode,
                >()),
        )
        .saturating_add(
            snapshot
                .limitations
                .capacity()
                .saturating_mul(std::mem::size_of::<
                    crate::native_host::accessibility::NativeAccessibilityLimitation,
                >()),
        );
    for node in &snapshot.nodes {
        bytes = bytes
            .saturating_add(node.key.capacity())
            .saturating_add(node.text.capacity())
            .saturating_add(position_bytes(&node.start))
            .saturating_add(position_bytes(&node.end))
            .saturating_add(
                node.page_bounds
                    .capacity()
                    .saturating_mul(std::mem::size_of::<
                        crate::document_core::native_interaction::NativeInteractionBounds,
                    >()),
            )
            .saturating_add(node.page_fragment.as_ref().map_or(0, |fragment| {
                fragment
                    .inline_offsets
                    .capacity()
                    .saturating_mul(std::mem::size_of::<u32>())
            }));
    }
    if let Some(selection) = &snapshot.selection {
        bytes = bytes
            .saturating_add(position_bytes(&selection.anchor))
            .saturating_add(position_bytes(&selection.focus));
    }
    if let Some(geometry) = &snapshot.selection_geometry {
        bytes = bytes.saturating_add(
            geometry
                .rectangles
                .capacity()
                .saturating_mul(std::mem::size_of::<NativeSelectionRect>()),
        );
    }
    bytes
}

fn discard_prepared(
    owner: &mut Option<OwnedDocument>,
    result: &Result<NativeRuntimeOutput, NativeRuntimeFailure>,
) {
    if let Ok(NativeRuntimeOutput::PreparedSave {
        document_id,
        prepared,
    }) = result
    {
        if let Some(doc) = owner.as_mut().filter(|doc| doc.id == *document_id) {
            let _ = doc.cancel_save(prepared.token);
        }
    }
}

// The owner is also the idle scheduler. Check the FIFO before every batch;
// never reserve a request or publish a completion for background progress.
fn next_request(
    requests: &Receiver<WorkerEvent>,
    owner: &mut Option<OwnedDocument>,
    shared: &Shared,
    mut yield_to_viewport: bool,
) -> Option<WorkerEvent> {
    while shared.lifecycle.load(Ordering::Acquire) == RUNNING {
        let Some(doc) = owner.as_mut().filter(|doc| doc.session().layout_pending()) else {
            return requests.recv().ok();
        };
        // Let the host hand off its first visible request after opening or
        // querying dimensions. This wait ends immediately on input or close.
        if yield_to_viewport {
            yield_to_viewport = false;
            match requests.recv_timeout(Duration::from_millis(2)) {
                Ok(request) => return Some(request),
                Err(RecvTimeoutError::Disconnected) => return None,
                Err(RecvTimeoutError::Timeout) => (),
            }
        } else {
            match requests.try_recv() {
                Ok(request) => return Some(request),
                Err(TryRecvError::Disconnected) => return None,
                Err(TryRecvError::Empty) => (),
            }
        }
        let DocumentOwner::Viewer(session) = &mut doc.owner else {
            return requests.recv().ok();
        };
        session.step_layout();
        shared.set_current(Some(doc.stamp()));
    }
    None
}

// Return false only for an impossible full completion queue. Disconnect/close
// is normal; neither path blocks or leaks an undisclosed save checkpoint.
pub(super) fn worker_loop<'scope, 'env: 'scope>(
    requests: Receiver<WorkerEvent>,
    results: SyncSender<NativeRuntimeTimedCompletion>,
    shared: &'env Shared,
    scope: &'scope thread::Scope<'scope, 'env>,
) -> bool {
    let mut pending = None;
    let mut owner = None; // All !Send document/renderer state is born here.
    let mut yield_to_viewport = false;
    while let Some(event) = next_request(&requests, &mut owner, shared, yield_to_viewport) {
        if shared.lifecycle.load(Ordering::Acquire) != RUNNING {
            break;
        }
        let (request, finished) = match event {
            WorkerEvent::Command(request) => (request, None),
            WorkerEvent::Finished(output) => {
                let Some(request) = pending.take() else {
                    return false;
                };
                (request, Some(output))
            }
        };
        let render = request.command.is_render();
        yield_to_viewport = matches!(
            &request.command,
            NativeRuntimeCommand::OpenViewport { .. }
                | NativeRuntimeCommand::PageSize { .. }
                | NativeRuntimeCommand::PageSizes { .. }
        );
        let grows_output_reservation = matches!(
            &request.command,
            NativeRuntimeCommand::ExportRenderSnapshot { .. }
                | NativeRuntimeCommand::ParagraphStyles { .. }
                | NativeRuntimeCommand::TextShape { .. }
                | NativeRuntimeCommand::PageBorderFill { .. }
                | NativeRuntimeCommand::Watermark { .. }
                | NativeRuntimeCommand::TableCellAppearance { .. }
        );
        let mut open_timings = None;
        let mut result = if let Some(output) = finished {
            background::publish(&mut owner, &request, output).map_err(NativeRuntimeFailure::from)
        } else if !request.phase.try_claim() {
            Ok(NativeRuntimeOutput::Cancelled)
        } else if let Some(progress) = &request.progress {
            let started = background::start(scope, shared, &mut owner, &request, progress.clone());
            if let Err(error) = started {
                Err(error.into())
            } else {
                shared.set_current(owner.as_ref().map(OwnedDocument::stamp));
                pending = Some(request);
                continue;
            }
        } else if render && shared.superseded(request.id) {
            Ok(NativeRuntimeOutput::Skipped(
                NativeRuntimeSkipReason::SupersededRender,
            ))
        } else {
            execute(
                &mut owner,
                request.id,
                request.command,
                shared,
                &request.phase,
                &request.reservation,
                &mut open_timings,
            )
            .map_err(NativeRuntimeFailure::from)
        };
        shared.set_current(owner.as_ref().map(OwnedDocument::stamp));
        let retained = match &result {
            Ok(NativeRuntimeOutput::ImeEditContext(context)) => context
                .context
                .text
                .capacity()
                .saturating_add(context.context.selected_text.capacity()),
            Ok(NativeRuntimeOutput::ClipboardFragment { bytes, payload, .. }) => bytes
                .len()
                .saturating_add(payload.plain_text.capacity())
                .saturating_add(payload.html.as_ref().map_or(0, String::capacity)),
            Ok(NativeRuntimeOutput::Frame { frame, .. }) => frame.pixels.bytes.capacity(),
            Ok(NativeRuntimeOutput::PageSizes { sizes, .. }) => {
                std::mem::size_of_val(sizes.as_ref())
            }
            Ok(NativeRuntimeOutput::PictureOriginal { original, .. }) => original.bytes.len(),
            Ok(
                NativeRuntimeOutput::ExportedPdf { bytes, .. }
                | NativeRuntimeOutput::ExportedDocumentMarkup { bytes, .. }
                | NativeRuntimeOutput::RecoverySnapshot { bytes, .. },
            ) => bytes.len(),
            Ok(NativeRuntimeOutput::EditableObject {
                object,
                picture_address,
                ..
            }) => object
                .as_ref()
                .map_or(0, |o| o.retained_bytes())
                .saturating_add(picture_address.as_ref().map_or(0, |a| a.retained_bytes())),
            Ok(NativeRuntimeOutput::PictureMoved { address, .. }) => address.retained_bytes(),
            Ok(NativeRuntimeOutput::PictureObject { picture, .. }) => {
                picture.as_ref().map_or(0, |p| p.address.retained_bytes())
            }
            Ok(NativeRuntimeOutput::PreparedSave { prepared, .. }) => prepared.bytes.len(),
            Ok(NativeRuntimeOutput::SelectionRects { rects, .. }) => rects
                .capacity()
                .checked_mul(std::mem::size_of::<NativeSelectionRect>())
                .unwrap_or(usize::MAX),
            Ok(NativeRuntimeOutput::Accessibility { snapshot, .. }) => {
                accessibility_retained_bytes(snapshot)
            }
            Ok(NativeRuntimeOutput::TextShape { values, .. }) => values.retained_bytes(),
            Ok(NativeRuntimeOutput::PageBorderFill { border_fill, .. }) => {
                border_fill.retained_bytes()
            }
            Ok(NativeRuntimeOutput::TableCellAppearance { appearance, .. }) => {
                appearance.retained_bytes()
            }
            Ok(NativeRuntimeOutput::TableCellSelection { selection, .. }) => {
                selection.as_ref().map_or(0, |s| {
                    s.bounds
                        .capacity()
                        .saturating_mul(std::mem::size_of::<
                            crate::document_core::native_interaction::NativeInteractionBounds,
                        >())
                        .saturating_add(
                            s.cell_indices
                                .capacity()
                                .saturating_mul(std::mem::size_of::<u32>()),
                        )
                        .saturating_add(
                            (s.anchor.cell_path.capacity() + s.focus.cell_path.capacity())
                                .saturating_mul(std::mem::size_of::<
                                    crate::document_core::native_interaction::NativeCellPathEntry,
                                >()),
                        )
                })
            }
            Ok(NativeRuntimeOutput::SearchText { result, .. }) => result.retained_bytes(),
            Ok(NativeRuntimeOutput::Watermark { watermark, .. }) => watermark.retained_bytes(),
            Ok(NativeRuntimeOutput::ParagraphStyles {
                paragraph_styles, ..
            }) => paragraph_styles.retained_bytes(),
            Ok(NativeRuntimeOutput::RenderSnapshot { snapshot, .. }) => {
                snapshot.usage().estimated_bytes
            }
            _ => 0,
        };
        let covered = if grows_output_reservation {
            request.reservation.grow_to(retained)
        } else {
            request.reservation.covers(retained)
        };
        if !covered {
            discard_prepared(&mut owner, &result);
            result = Err(NativeHostError::LimitExceeded(
                "runtime output exceeds its reserved byte limit".into(),
            )
            .into());
        } else if render
            && shared.superseded(request.id)
            && !matches!(&result, Ok(NativeRuntimeOutput::Cancelled))
        {
            result = Ok(NativeRuntimeOutput::Skipped(
                NativeRuntimeSkipReason::SupersededRender,
            ));
        }
        // Opens exclude cancellation at publication. Renders and recovery
        // exports can still discard their output at this final transition.
        if request.phase.complete() {
            result = Ok(NativeRuntimeOutput::Cancelled);
        }
        if shared.lifecycle.load(Ordering::Acquire) != RUNNING {
            discard_prepared(&mut owner, &result);
            break;
        }
        if !matches!(&result, Ok(NativeRuntimeOutput::Info(_))) {
            open_timings = None;
        }
        let completion = NativeRuntimeCompletion {
            request_id: request.id,
            result,
        };
        match results.try_send((completion, open_timings)) {
            Ok(()) => (),
            Err(TrySendError::Disconnected((completion, _))) => {
                discard_prepared(&mut owner, &completion.result);
                break;
            }
            Err(TrySendError::Full((completion, _))) => {
                discard_prepared(&mut owner, &completion.result);
                return false;
            }
        }
    }
    true
}
