//! 같은 실행 파일에서 각 요청을 한 번 예열하고, 같은 문서를 읽는 11회 중앙값과
//! 전체 트리 복사 수를 출력한다. 시간은 참고용이고 성패 기준에 포함하지 않는다.
use rhwp::{diagnostics::perf_counters::WorkCounters, DocumentCore};
use std::{fs, hint::black_box, time::Instant};

fn measure<T: Eq>(name: &str, operation: &str, mut read: impl FnMut() -> T) {
    let reference = read();
    let before = WorkCounters::current();
    let mut elapsed = [0u128; 11];
    for sample in &mut elapsed {
        let start = Instant::now();
        let output = black_box(read());
        *sample = start.elapsed().as_nanos();
        assert!(output == reference);
    }
    let delta = WorkCounters::current().since(before);
    elapsed.sort_unstable();
    println!(
        "{name}\t{operation}\t{}\t{}\t{}",
        elapsed[elapsed.len() / 2],
        delta.page_tree_copies,
        delta.layer_tree_builds
    );
}

fn main() {
    println!("sample\toperation\tmedian_ns\tpage_tree_copies\tlayer_tree_builds");
    for (name, file, para) in [
        (
            "kmcc",
            "hwpx/korean-public-institutions/kmcc-meeting-results-2026.hwpx",
            0,
        ),
        (
            "nifs",
            "hwp/korean-public-institutions/nifs-fisheries-climate-2024-script-free.hwp",
            3,
        ),
        (
            "south",
            "hwp/korean-public-institutions/seoul-south-program-form-2026-script-free.hwp",
            2,
        ),
        (
            "west",
            "hwp/korean-public-institutions/seoul-west-delegation-rules-2023-script-free.hwp",
            0,
        ),
    ] {
        let core = DocumentCore::from_bytes(&fs::read(format!("samples/{file}")).unwrap()).unwrap();
        measure(name, "caret", || {
            core.get_cursor_rect_native(0, para, 0).unwrap()
        });
        measure(name, "form_hit", || {
            core.get_form_object_at_native(0, 1.0, 1.0).unwrap()
        });
        measure(name, "canvas", || {
            core.render_page_canvas_native(0).unwrap()
        });
        measure(name, "svg", || core.render_page_svg_native(0).unwrap());
    }
}
