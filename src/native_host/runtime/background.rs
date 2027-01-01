//! One completion credit travels from snapshot through publication. Only owned
//! export data crosses the boundary. Keep all session state on the owner.
use super::*;
use crate::native_host::save::SerializedSave;
use NativeRuntimeCommand as C;
use NativeRuntimeOutput as O;

pub(in crate::native_host::runtime) enum WorkerEvent {
    Command(Request),
    Finished(Result<Product, NativeHostError>),
}

pub(in crate::native_host::runtime) enum Product {
    Cancelled,
    Save(SerializedSave),
    #[cfg(feature = "native-skia")]
    Pdf(Box<[u8]>),
}

pub(super) fn start<'scope, 'env: 'scope>(
    scope: &'scope thread::Scope<'scope, 'env>,
    shared: &'env Shared,
    owner: &mut Option<OwnedDocument>,
    request: &Request,
    progress: NativeExportProgress,
) -> Result<(), NativeHostError> {
    let doc = document(owner)?;
    let phase = Arc::clone(&request.phase);
    let mailbox = shared
        .mailbox
        .upgrade()
        .ok_or_else(|| invalid("runtime closed"))?;
    let active =
        move || shared.lifecycle.load(Ordering::Acquire) == RUNNING && !phase.is_cancelled();
    match request.command {
        C::PrepareSaveBackground {
            target,
            format,
            max_output_bytes,
        } => {
            doc.check(target)?;
            doc.finish_layout();
            let snapshot = match &doc.owner {
                DocumentOwner::Viewer(session) => session.save_snapshot(format),
                DocumentOwner::Editor(editor) => editor.save_snapshot(format),
            }?;
            progress.report(1, 2);
            launch(scope, mailbox, move || {
                if !active() {
                    return Ok(Product::Cancelled);
                }
                let save = snapshot.serialize(max_output_bytes)?;
                progress.report(2, 2);
                Ok(Product::Save(save))
            })
        }
        C::ExportPdfBackground {
            target,
            font_generation,
            first_page,
            page_count,
            max_output_bytes,
            tagged,
        } => {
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
                let snapshot = doc
                    .session()
                    .pdf_snapshot(first_page, page_count, tagged, &active)?;
                launch(scope, mailbox, move || {
                    let output = snapshot.export(max_output_bytes, active, |done, total| {
                        progress.report(done, total)
                    })?;
                    Ok(output.map_or(Product::Cancelled, Product::Pdf))
                })
            }
            #[cfg(not(feature = "native-skia"))]
            {
                let _ = (first_page, page_count, max_output_bytes, tagged);
                Err(NativeHostError::FeatureDisabled)
            }
        }
        _ => Err(invalid("unexpected background command")),
    }
}

fn launch<'scope, 'env: 'scope>(
    scope: &'scope thread::Scope<'scope, 'env>,
    mailbox: Arc<SyncSender<WorkerEvent>>,
    export: impl FnOnce() -> Result<Product, NativeHostError> + Send + 'scope,
) -> Result<(), NativeHostError> {
    thread::Builder::new()
        .name("rhwp-native-export".into())
        .spawn_scoped(scope, move || {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(export))
                .unwrap_or_else(|_| Err(invalid("background export failed")));
            // The original request still owns a queue credit. Completion wakes
            // an idle owner without a timeout. A closed owner needs no reply.
            let _ = mailbox.send(WorkerEvent::Finished(result));
        })
        .map(|_| ())
        .map_err(|err| NativeHostError::LimitExceeded(format!("export thread unavailable: {err}")))
}

pub(super) fn publish(
    owner: &mut Option<OwnedDocument>,
    request: &Request,
    product: Result<Product, NativeHostError>,
) -> Result<O, NativeHostError> {
    if !request.phase.try_publish() {
        return Ok(O::Cancelled);
    }
    let doc = document(owner)?;
    match (&request.command, product?) {
        (_, Product::Cancelled) => Ok(O::Cancelled),
        (C::PrepareSaveBackground { target, .. }, Product::Save(save)) => {
            // A later edit is allowed. A replacement document is not.
            doc.check_id(target.document_id)?;
            let prepared = match &mut doc.owner {
                DocumentOwner::Viewer(session) => session.accept_save(save),
                DocumentOwner::Editor(editor) => editor.accept_save(save),
            }?;
            Ok(O::PreparedSave {
                document_id: doc.id,
                prepared: NativeRuntimePreparedSave::from_prepared(prepared),
            })
        }
        #[cfg(feature = "native-skia")]
        (
            C::ExportPdfBackground {
                target,
                font_generation,
                first_page,
                page_count,
                ..
            },
            Product::Pdf(bytes),
        ) => {
            doc.check_id(target.document_id)?;
            Ok(O::ExportedPdf {
                target: *target,
                font_generation: *font_generation,
                first_page: *first_page,
                page_count: *page_count,
                bytes,
            })
        }
        _ => Err(invalid("unexpected export completion")),
    }
}
