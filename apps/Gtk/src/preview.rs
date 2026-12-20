use crate::file_store::MAX_DOCUMENT_BYTES;
use crate::native::Worker;
use crate::thumbnail::page_png;
use anyhow::{Context, Result, ensure};
use gtk::gio::{self, prelude::*};
use std::ffi::OsString;
use std::io::{self, Read, Write};
use std::sync::atomic::AtomicBool;

// One process and one read-only document per Files preview. stdin requests are
// zero-based, big-endian u32 page numbers. Each reply is the document page
// count, PNG byte length (both u32, big-endian), then one PNG. No temp files.
pub fn serve(mut args: impl Iterator<Item = OsString>) -> Result<()> {
    let usage = "rhwp-gtk --preview-pages INPUT";
    let input = gio::File::for_commandline_arg(args.next().context(usage)?);
    ensure!(args.next().is_none(), "{usage}");
    let stop = AtomicBool::new(false);
    let mut worker = Worker::create()?;
    let first = if let Some(path) = input.path() {
        worker.open(&path, &stop)?
    } else {
        let stream = input.read(gio::Cancellable::NONE)?;
        let mut bytes = Vec::new();
        stream
            .into_read()
            .take(MAX_DOCUMENT_BYTES + 1)
            .read_to_end(&mut bytes)?;
        ensure!(
            !bytes.is_empty() && bytes.len() as u64 <= MAX_DOCUMENT_BYTES,
            "미리보기 문서 크기는 최대 128 MiB입니다."
        );
        worker.open_bytes(&bytes, None, &stop)?
    };
    let mut requests = io::stdin().lock();
    let mut replies = io::stdout().lock();
    loop {
        let mut index = [0; 4];
        match requests.read_exact(&mut index) {
            Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => return Ok(()),
            result => result?,
        }
        let index = u32::from_be_bytes(index);
        let page = if index == 0 {
            first
        } else {
            worker.page(index, &stop)?
        };
        let png = page_png(&worker, page, 1536, &stop)?;
        let length = u32::try_from(png.len())?;
        replies.write_all(&page.count().to_be_bytes())?;
        replies.write_all(&length.to_be_bytes())?;
        replies.write_all(&png)?;
        replies.flush()?;
    }
}
