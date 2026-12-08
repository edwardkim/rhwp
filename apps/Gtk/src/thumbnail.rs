use crate::native::{Page, Worker};
use crate::viewport::{MAX_FRAME_DIMENSION, Rect, Viewport};
use anyhow::{Context, Result, ensure};
use gtk::gio;
use gtk::gio::prelude::FileExt;
use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

pub fn write(mut args: impl Iterator<Item = OsString>) -> Result<()> {
    let usage = "rhwp-gtk --thumbnail SIZE INPUT OUTPUT";
    let size = args
        .next()
        .and_then(|s| s.to_str()?.parse::<i32>().ok())
        .context(usage)?;
    let input = gio::File::for_commandline_arg(args.next().context(usage)?)
        .path()
        .context("the thumbnail input must be a local file")?;
    let output = PathBuf::from(args.next().context(usage)?);
    ensure!(
        args.next().is_none() && (1..=MAX_FRAME_DIMENSION).contains(&size),
        "{usage}"
    );

    let stop = AtomicBool::new(false);
    let mut worker = Worker::create()?;
    let page = worker.open(&input, &stop)?;
    let png = page_png(&worker, page, size, &stop)?;
    let directory = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut temp = tempfile::NamedTempFile::new_in(directory)?;
    temp.write_all(&png)?;
    temp.persist(output)?;
    Ok(())
}

pub fn page_png(worker: &Worker, page: Page, size: i32, stop: &AtomicBool) -> Result<Vec<u8>> {
    let scale = f64::from(size) / page.size.width.max(page.size.height);
    let view = Viewport {
        region: Rect {
            x: 0.0,
            y: 0.0,
            width: page.size.width,
            height: page.size.height,
        },
        scale,
        zoom: scale,
    };
    let mut frame = worker.render(page, view, stop)?;
    // Skia rounds native page edges outwards, sometimes by one extra pixel.
    let width = frame.width.min(size) as u32;
    let height = frame.height.min(size) as u32;
    let mut image = Vec::new();
    let mut encoder = png::Encoder::new(&mut image, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    let mut stream = writer.stream_writer()?;
    for row in frame
        .pixels
        .chunks_exact_mut(frame.stride)
        .take(height as usize)
    {
        let row = &mut row[..width as usize * 4];
        // Native renders premultiplied RGBA. Composite over white paper.
        for pixel in row.chunks_exact_mut(4) {
            let white = 255 - pixel[3];
            for component in &mut pixel[..3] {
                *component = component.saturating_add(white);
            }
            pixel[3] = 255;
        }
        stream.write_all(row)?;
    }
    stream.finish()?;
    writer.finish()?;
    Ok(image)
}
