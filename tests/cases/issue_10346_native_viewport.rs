//! Compare the first native edit after a viewport open with a synchronous open.
//! The two sessions use the same fonts, screen profile and physical page order.

#![cfg(not(target_arch = "wasm32"))]

use std::path::Path;
use std::time::Duration;

use rhwp::document_core::native_interaction::{NativeTextPosition, NativeTextSelection};
use rhwp::native_host::runtime::{
    NativeRuntime, NativeRuntimeCommand as Command, NativeRuntimeFailure, NativeRuntimeInfo,
    NativeRuntimeOutput as Output,
};
use rhwp::native_host::save::NativeSaveFormat;
use rhwp::paint::RenderProfile;
use rhwp::renderer::{layer_renderer::LayerRenderer, svg_layer::SvgLayerRenderer};
use rhwp::DocumentCore;

fn sample(name: &str) -> Vec<u8> {
    std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("samples")
            .join(name),
    )
    .unwrap()
}

fn request(worker: &mut NativeRuntime, command: Command) -> Result<Output, NativeRuntimeFailure> {
    let id = worker.try_submit(command).unwrap();
    loop {
        if let Some(reply) = worker.recv_timeout(Duration::from_secs(1)).unwrap() {
            assert_eq!(reply.request_id, id);
            return reply.result;
        }
    }
}

fn info(worker: &mut NativeRuntime, command: Command) -> NativeRuntimeInfo {
    let Output::Info(info) = request(worker, command).unwrap() else {
        panic!("expected document info");
    };
    info
}

#[derive(Debug, PartialEq)]
struct PageOutput {
    svg: blake3::Hash,
    #[cfg(feature = "native-skia")]
    rgba: blake3::Hash,
}

fn pages(worker: &mut NativeRuntime, current: &NativeRuntimeInfo) -> Vec<PageOutput> {
    assert!(current.page_count_complete);
    let target = current.target();
    let font_generation = current.font_generation;
    let mut pages = Vec::new();
    for page in 0..current.page_count {
        let command = Command::ExportRenderSnapshot {
            target,
            font_generation,
            page,
            profile: RenderProfile::Screen,
            limits: Default::default(),
        };
        let Output::RenderSnapshot { snapshot, .. } = request(worker, command).unwrap() else {
            panic!("expected page snapshot");
        };
        let mut svg = SvgLayerRenderer::new();
        svg.render_page(snapshot.tree()).unwrap();
        #[cfg(feature = "native-skia")]
        let rgba = {
            let command = Command::RenderRegion {
                target,
                font_generation,
                page,
                region: rhwp::native_host::runtime::NativeRuntimeRegion {
                    x: 0.0,
                    y: 0.0,
                    width: snapshot.tree().page_width,
                    height: snapshot.tree().page_height,
                },
                scale: 1.0,
            };
            let Output::Frame { frame, .. } = request(worker, command).unwrap() else {
                panic!("expected current page frame");
            };
            blake3::hash(&frame.pixels.bytes)
        };
        pages.push(PageOutput {
            svg: blake3::hash(svg.output().as_bytes()),
            #[cfg(feature = "native-skia")]
            rgba,
        });
    }
    pages
}

fn edit_exam(viewport: bool) -> (Vec<PageOutput>, Vec<PageOutput>, Box<[u8]>) {
    let mut worker = NativeRuntime::spawn(Default::default()).unwrap();
    let bytes = sample("exam_kor.hwp");
    let open = if viewport {
        Command::OpenViewport {
            replace: None,
            bytes,
            password: None,
        }
    } else {
        Command::Open {
            replace: None,
            bytes,
            password: None,
            pdf_layout: None,
        }
    };
    let opened = info(&mut worker, open);
    assert_eq!(opened.page_count_complete, !viewport);
    assert!(opened.page_count > 0);
    // Paragraph zero includes a table and header/footer controls. The first
    // plain paragraph is editable through the worker's scalar text interface.
    let point = NativeTextPosition {
        section: 0,
        paragraph: 1,
        scalar_offset: 0,
        cell_path: Vec::new(),
        inline_affinity: 0,
    };
    let editing = info(
        &mut worker,
        Command::BeginEdit {
            target: opened.target(),
            selection: NativeTextSelection {
                anchor: point.clone(),
                focus: point,
            },
        },
    );
    assert!(editing.editing && !editing.dirty);
    assert_eq!(editing.target(), opened.target());
    assert_eq!(editing.font_generation, opened.font_generation);
    if viewport {
        assert!(editing.page_count > opened.page_count);
        assert!(editing.layout_generation > opened.layout_generation);
    }
    let before = pages(&mut worker, &editing);
    let replace = Command::Replace {
        target: editing.target(),
        text: "가".into(),
    };
    let Output::Edited(edit) = request(&mut worker, replace).unwrap() else {
        panic!("expected a committed edit");
    };
    assert!(edit.document_changed);
    let edited = info(&mut worker, Command::Info {});
    assert!(edited.dirty);
    assert_eq!(edited.revision, edit.revision);
    let after = pages(&mut worker, &edited);
    let save = Command::PrepareSave {
        target: edited.target(),
        format: NativeSaveFormat::Hwp,
    };
    let Output::PreparedSave { prepared, .. } = request(&mut worker, save).unwrap() else {
        panic!("expected the edited HWP");
    };
    (before, after, prepared.bytes)
}

#[test]
fn native_viewport_first_edit_matches_every_synchronous_page_and_save() {
    let (before, after, saved) = edit_exam(true);
    let (original, edited, reference) = edit_exam(false);
    assert_eq!(before, original);
    assert_eq!(after, edited);
    assert!(
        saved == reference,
        "saved HWP differs from synchronous editing"
    );
    let reopened = DocumentCore::from_bytes(&saved).unwrap();
    let paragraph = &reopened.document().sections[0].paragraphs[1].text;
    assert!(paragraph.starts_with('가'));
    let resaved = reopened.export_hwp_native().unwrap();
    let round_trip = DocumentCore::from_bytes(&resaved).unwrap();
    assert_eq!(
        *paragraph,
        round_trip.document().sections[0].paragraphs[1].text
    );
}

#[test]
fn native_viewport_protected_file_uses_standard_open_and_preserves_owner_on_failure() {
    let mut worker = NativeRuntime::spawn(Default::default()).unwrap();
    let original = info(&mut worker, Command::New { replace: None });
    let open = |password: &[u8]| Command::OpenViewport {
        replace: Some(original.target()),
        bytes: sample("HWP5-password-123456.hwpx"),
        password: Some(password.to_vec()),
    };
    let failure = request(&mut worker, open(b"wrong")).unwrap_err();
    assert_eq!(failure.code, "documentError");
    assert_eq!(info(&mut worker, Command::Info {}), original);
    let protected = info(&mut worker, open(b"123456"));
    assert!(protected.page_count_complete && !protected.dirty);
    assert_ne!(protected.document_id, original.document_id);
    assert_eq!(protected.layout_generation, 0);
}
