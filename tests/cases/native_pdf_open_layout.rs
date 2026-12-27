//! Native worker `Open` with an explicit PDF layout.
//!
//! Independent expectations: the page count of the source PDFs, the text a
//! PDF reader extracts from the exported copy, and the stable option spellings
//! shared with the CLI and the WASM API. Checks are relational: which document
//! the worker owns after a failed open, and which text survives edit, undo,
//! redo, save and reopen.
//! 검사 유형: 관계형.

#![cfg(all(not(target_arch = "wasm32"), feature = "pdf-import"))]

use std::thread;
use std::time::{Duration, Instant};

use rhwp::native_host::runtime::{
    NativeRuntime, NativeRuntimeCommand as Command, NativeRuntimeCompletion, NativeRuntimeConfig,
    NativeRuntimeInfo, NativeRuntimeOutput as Output, NativeRuntimeTarget,
};
use rhwp::native_host::save::NativeSaveFormat;
use rhwp::native_host::search::{NativeSearchRequest, NativeSearchResult};
use rhwp::native_host::{pdf_import_layouts, NativePdfImportLayout as Layout};
use rhwp::DocumentCore;

/// Three pages of tables. No frame of it is body flow in the editable layout.
const TABLE_PDF: &str = "pdf/hwp_table_test-hwp-2020.pdf";

fn sample(path: &str) -> Vec<u8> {
    std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

/// A text-only PDF with the same Helvetica lines on every A4 page.
fn text_pdf(pages: usize, lines: &[(u32, u32, &str)]) -> Vec<u8> {
    let content: String = lines
        .iter()
        .map(|(x, y, text)| format!("BT /F1 12 Tf {x} {y} Td ({text}) Tj ET\n"))
        .collect();
    let kids: String = (0..pages).map(|i| format!("{} 0 R ", 4 + 2 * i)).collect();
    let mut objects = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        format!("<< /Type /Pages /Kids [{kids}] /Count {pages} >>"),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
            .to_string(),
    ];
    for i in 0..pages {
        objects.push(format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] \
             /Resources << /Font << /F1 3 0 R >> >> /Contents {} 0 R >>",
            5 + 2 * i
        ));
        objects.push(format!(
            "<< /Length {} >>\nstream\n{content}endstream",
            content.len()
        ));
    }
    let mut pdf = b"%PDF-1.4\n".to_vec();
    let mut offsets = Vec::new();
    for (index, object) in objects.iter().enumerate() {
        offsets.push(pdf.len());
        pdf.extend_from_slice(format!("{} 0 obj\n{object}\nendobj\n", index + 1).as_bytes());
    }
    let xref = pdf.len();
    pdf.extend_from_slice(
        format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).as_bytes(),
    );
    for offset in offsets {
        pdf.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    pdf.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            objects.len() + 1
        )
        .as_bytes(),
    );
    pdf
}

fn complete(runtime: &mut NativeRuntime, command: Command) -> NativeRuntimeCompletion {
    let request = runtime.try_submit(command).unwrap();
    let deadline = Instant::now() + Duration::from_secs(120);
    loop {
        if let Some(completion) = runtime.try_recv().unwrap() {
            assert_eq!(completion.request_id, request);
            return completion;
        }
        assert!(Instant::now() < deadline, "worker completion deadline");
        thread::sleep(Duration::from_millis(2));
    }
}

fn info(runtime: &mut NativeRuntime, command: Command) -> NativeRuntimeInfo {
    match complete(runtime, command).result {
        Ok(Output::Info(info)) => info,
        Ok(_) => panic!("expected worker document info"),
        Err(error) => panic!("{}: {}", error.code, error.message),
    }
}

fn open(
    runtime: &mut NativeRuntime,
    replace: Option<NativeRuntimeTarget>,
    bytes: Vec<u8>,
    pdf_layout: Option<Layout>,
) -> NativeRuntimeCompletion {
    complete(
        runtime,
        Command::Open {
            replace,
            bytes,
            password: None,
            pdf_layout,
        },
    )
}

fn opened(
    runtime: &mut NativeRuntime,
    bytes: Vec<u8>,
    layout: Option<Layout>,
) -> NativeRuntimeInfo {
    let current = match complete(runtime, Command::Info {}).result {
        Ok(Output::Info(info)) => Some(info.target()),
        _ => None,
    };
    match open(runtime, current, bytes, layout).result {
        Ok(Output::Info(info)) => info,
        Ok(_) => panic!("expected worker document info"),
        Err(error) => panic!("{}: {}", error.code, error.message),
    }
}

fn search(
    runtime: &mut NativeRuntime,
    target: NativeRuntimeTarget,
    query: &str,
) -> NativeSearchResult {
    let request = NativeSearchRequest {
        query: query.into(),
        case_sensitive: true,
        include_stories: false,
        max_matches: 64,
        range: None,
    };
    match complete(runtime, Command::SearchText { target, request }).result {
        Ok(Output::SearchText { result, .. }) => result,
        Ok(_) => panic!("expected a search result"),
        Err(error) => panic!("{}: {}", error.code, error.message),
    }
}

fn runtime() -> NativeRuntime {
    NativeRuntime::spawn(NativeRuntimeConfig::default()).unwrap()
}

#[test]
fn layouts_are_advertised_with_the_cli_spelling_and_parse_from_the_transport() {
    assert_eq!(pdf_import_layouts(), ["fidelity", "editable"]);
    let request = |layout: serde_json::Value| {
        let mut command = serde_json::json!({"op": "open", "replace": null, "bytes": [37, 80]});
        if !layout.is_null() {
            command["pdfLayout"] = layout;
        }
        serde_json::from_value::<Command>(command)
    };
    for (name, expected) in [
        ("fidelity", Layout::Fidelity),
        ("editable", Layout::Editable),
    ] {
        let Ok(Command::Open { pdf_layout, .. }) = request(name.into()) else {
            panic!("{name} was not accepted");
        };
        assert_eq!(pdf_layout, Some(expected));
    }
    // Omitted: the existing format auto-detection.
    let Ok(Command::Open { pdf_layout, .. }) = request(serde_json::Value::Null) else {
        panic!("an open without a layout was rejected");
    };
    assert_eq!(pdf_layout, None);
    for invalid in ["reflow", "Editable", ""] {
        assert!(request(invalid.into()).is_err(), "{invalid:?} was accepted");
    }
    assert!(request(true.into()).is_err());
}

#[test]
fn pdf_without_body_flow_opens_every_page_in_both_layouts() {
    let mut runtime = runtime();
    for layout in [None, Some(Layout::Fidelity), Some(Layout::Editable)] {
        // The table PDF once stopped the worker thread in the editable layout:
        // no frame was left to measure the body top from.
        let info = opened(&mut runtime, sample(TABLE_PDF), layout);
        assert_eq!(info.page_count, 3, "{layout:?}");
        assert!(!info.dirty && !info.can_undo, "{layout:?}");
    }
    // One short line at one height on every page is a running header, not body.
    let short = text_pdf(2, &[(72, 770, "Draft")]);
    for layout in [Layout::Fidelity, Layout::Editable] {
        assert_eq!(
            opened(&mut runtime, short.clone(), Some(layout)).page_count,
            2
        );
    }
}

#[test]
fn editable_layout_makes_recognized_body_text_editable() {
    let lines: Vec<(u32, u32, String)> = (0..12)
        .map(|row| {
            let text = format!(
                "Draft line {row} of the body paragraph that is long enough to be a text row."
            );
            (72, 770 - 18 * row, text)
        })
        .collect();
    let lines: Vec<(u32, u32, &str)> = lines.iter().map(|(x, y, t)| (*x, *y, t.as_str())).collect();
    let pdf = text_pdf(2, &lines);
    let mut runtime = runtime();

    // Positioned text boxes keep the page; their text is outside the search range.
    let fidelity = opened(&mut runtime, pdf.clone(), Some(Layout::Fidelity));
    assert_eq!(fidelity.page_count, 2);
    let positioned = search(&mut runtime, fidelity.target(), "Draft");
    assert!(positioned.matches.is_empty() && positioned.omitted_content);

    let editable = opened(&mut runtime, pdf, Some(Layout::Editable));
    assert_eq!(editable.page_count, 2);
    let body = search(&mut runtime, editable.target(), "Draft");
    assert_eq!(body.matches.len(), 24);
    assert!(body.matches.iter().all(|found| found.editable));
    assert!(body
        .matches
        .iter()
        .all(|found| found.selection.anchor.cell_path.is_empty()));
}

#[test]
fn rejected_open_keeps_the_current_document() {
    let mut runtime = runtime();
    let current = info(&mut runtime, Command::New { replace: None });
    let mut blank = DocumentCore::new_empty();
    blank.create_blank_document_native().unwrap();
    let hwpx = blank.export_hwpx_native().unwrap();

    // A named layout is a PDF request; another format is not opened instead.
    let wrong_format = open(
        &mut runtime,
        Some(current.target()),
        hwpx,
        Some(Layout::Editable),
    );
    assert_eq!(wrong_format.result.unwrap_err().code, "invalidArgument");
    for layout in [Layout::Fidelity, Layout::Editable] {
        let damaged = b"%PDF-1.7\nnot a document\n%%EOF\n".to_vec();
        let failed = open(&mut runtime, Some(current.target()), damaged, Some(layout));
        assert_eq!(failed.result.unwrap_err().code, "documentError");
        let empty = open(
            &mut runtime,
            Some(current.target()),
            Vec::new(),
            Some(layout),
        );
        assert_eq!(empty.result.unwrap_err().code, "invalidArgument");
    }
    // The replacement must name the current revision even for a valid PDF.
    let stale = NativeRuntimeTarget {
        revision: current.revision + 1,
        ..current.target()
    };
    for replace in [None, Some(stale)] {
        let refused = open(
            &mut runtime,
            replace,
            sample(TABLE_PDF),
            Some(Layout::Fidelity),
        );
        assert!(refused.result.is_err());
    }
    assert_eq!(info(&mut runtime, Command::Info {}), current);

    let replaced = open(
        &mut runtime,
        Some(current.target()),
        sample(TABLE_PDF),
        Some(Layout::Fidelity),
    );
    let Ok(Output::Info(replaced)) = replaced.result else {
        panic!("a valid PDF did not replace the named document");
    };
    assert_ne!(replaced.document_id, current.document_id);
    assert_eq!(replaced.page_count, 3);
}

#[test]
fn edited_pdf_text_survives_undo_redo_and_a_new_hwpx() {
    let mut runtime = runtime();
    let source = opened(&mut runtime, sample(TABLE_PDF), Some(Layout::Editable));
    let found = search(&mut runtime, source.target(), "편집");
    assert_eq!(found.matches.len(), 2);
    assert!(search(&mut runtime, source.target(), "교정")
        .matches
        .is_empty());
    let cell = found.matches[0].clone();
    assert!(cell.editable && !cell.selection.anchor.cell_path.is_empty());

    info(
        &mut runtime,
        Command::BeginEdit {
            target: source.target(),
            selection: cell.selection,
        },
    );
    let replaced = complete(
        &mut runtime,
        Command::Replace {
            target: source.target(),
            text: "교정".into(),
        },
    );
    assert!(matches!(replaced.result, Ok(Output::Edited(_))));
    let edited = info(&mut runtime, Command::Info {});
    assert!(edited.dirty && edited.can_undo && !edited.can_redo);
    let count = |runtime: &mut NativeRuntime, query: &str| {
        let target = info(runtime, Command::Info {}).target();
        search(runtime, target, query).matches.len()
    };
    assert_eq!(
        (count(&mut runtime, "편집"), count(&mut runtime, "교정")),
        (1, 1)
    );

    let undone = complete(
        &mut runtime,
        Command::Undo {
            target: edited.target(),
        },
    );
    assert!(matches!(undone.result, Ok(Output::Edited(_))));
    assert_eq!(
        (count(&mut runtime, "편집"), count(&mut runtime, "교정")),
        (2, 0)
    );
    let target = info(&mut runtime, Command::Info {}).target();
    let redone = complete(&mut runtime, Command::Redo { target });
    assert!(matches!(redone.result, Ok(Output::Edited(_))));
    assert_eq!(
        (count(&mut runtime, "편집"), count(&mut runtime, "교정")),
        (1, 1)
    );

    let live = info(&mut runtime, Command::Info {});
    assert!(live.dirty && live.can_undo);
    let prepared = complete(
        &mut runtime,
        Command::PrepareSave {
            target: live.target(),
            format: NativeSaveFormat::Hwpx,
        },
    );
    let Ok(Output::PreparedSave {
        prepared: saved, ..
    }) = prepared.result
    else {
        panic!("expected prepared HWPX bytes");
    };
    // The save is a new HWPX document, never the PDF it was imported from.
    assert!(saved.bytes.starts_with(b"PK\x03\x04"));
    assert_eq!(saved.revision, live.revision);
    let hwpx = saved.bytes.to_vec();
    // Preparing bytes neither saves nor rewrites the open document.
    assert_eq!(info(&mut runtime, Command::Info {}), live);

    let mut reader = self::runtime();
    let reopened = opened(&mut reader, hwpx, None);
    assert_eq!(reopened.page_count, 3);
    assert_eq!(
        (count(&mut reader, "편집"), count(&mut reader, "교정")),
        (1, 1)
    );
}

#[cfg(feature = "native-skia")]
#[test]
fn new_pdf_carries_unsaved_edits_and_leaves_history_untouched() {
    use rhwp::native_host::runtime::{MAX_LIVE_PDF_BYTES, MAX_LIVE_PDF_PAGES};

    let mut runtime = runtime();
    let source = opened(&mut runtime, sample(TABLE_PDF), Some(Layout::Editable));
    let cell = search(&mut runtime, source.target(), "편집").matches[0].clone();
    info(
        &mut runtime,
        Command::BeginEdit {
            target: source.target(),
            selection: cell.selection,
        },
    );
    let marker = "PdfCopyMarker";
    let replaced = complete(
        &mut runtime,
        Command::Replace {
            target: source.target(),
            text: marker.into(),
        },
    );
    assert!(matches!(replaced.result, Ok(Output::Edited(_))));
    let live = info(&mut runtime, Command::Info {});
    assert!(live.dirty && live.can_undo);

    let export = |target, page_count| Command::ExportPdf {
        target,
        font_generation: live.font_generation,
        first_page: 0,
        page_count,
        max_output_bytes: MAX_LIVE_PDF_BYTES,
        tagged: false,
    };
    // More pages than the document or the transport has: nothing is produced.
    let beyond = complete(&mut runtime, export(live.target(), live.page_count + 1));
    assert!(beyond.result.is_err());
    assert!(runtime
        .try_submit(export(live.target(), MAX_LIVE_PDF_PAGES + 1))
        .is_err());

    let exported = complete(&mut runtime, export(live.target(), live.page_count));
    let Ok(Output::ExportedPdf {
        target,
        page_count,
        bytes,
        ..
    }) = exported.result
    else {
        panic!("expected PDF bytes");
    };
    assert_eq!((target, page_count), (live.target(), 3));
    assert!(bytes.starts_with(b"%PDF-"));
    // Exporting is read-only: the unsaved mark and the edit history remain.
    assert_eq!(info(&mut runtime, Command::Info {}), live);

    let document =
        pdf_oxide::PdfDocument::from_bytes_with_limits(bytes.to_vec(), Default::default()).unwrap();
    assert_eq!(document.page_count().unwrap(), 3);
    let text: String = (0..3)
        .map(|page| document.extract_text(page).unwrap())
        .collect::<String>()
        .split_whitespace()
        .collect();
    assert!(text.contains(marker), "{text}");

    // The copy is an ordinary PDF: it imports again with the edit in place.
    let mut reader = self::runtime();
    let copy = opened(&mut reader, bytes.to_vec(), Some(Layout::Editable));
    assert_eq!(copy.page_count, 3);
    assert_eq!(search(&mut reader, copy.target(), marker).matches.len(), 1);
}
