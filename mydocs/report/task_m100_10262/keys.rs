//! Print warm key/setup/replay medians using the instrumented renderer.
use rhwp::native_host::NativeDocumentSession;
use std::{env, fs};

fn main() {
    for path in env::args().skip(1) {
        let session = NativeDocumentSession::open_bytes(&fs::read(&path).unwrap(), None).unwrap();
        for pass in 0..12 {
            print!("{path}\t{pass}\t");
            let pixels = session.render_page(0, 1.).unwrap().pixels;
            std::hint::black_box(pixels);
        }
    }
}
