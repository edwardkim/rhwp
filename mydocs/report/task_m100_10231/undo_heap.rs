//! #10231. 본문 편집 후 clear_history 호출 중 Rust 힙에서 해제한 순바이트를 측정한다.
//! 독립 프로세스로 실행한다. 유지되는 컨테이너 용량과 C++ 할당, RSS는 측정하지 않는다.

use rhwp::diagnostics::perf_counters::WorkCounters;
use rhwp::document_core::native_interaction::{NativeTextPosition, NativeTextSelection};
use rhwp::native_host::{editor::NativeEditor, NativeDocumentSession};
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

struct CountingSystem;
static LIVE: AtomicUsize = AtomicUsize::new(0);

#[global_allocator]
static ALLOC: CountingSystem = CountingSystem;

// SAFETY: 같은 System에 원래의 포인터와 레이아웃을 전달한다.
// 카운터 갱신은 할당을 일으키지 않으며 실패한 할당은 집계하지 않는다.
unsafe impl GlobalAlloc for CountingSystem {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null() {
            LIVE.fetch_add(layout.size(), Relaxed);
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) };
        LIVE.fetch_sub(layout.size(), Relaxed);
    }
}

fn main() {
    let path = std::env::args_os().nth(1).expect("HWP 또는 HWPX 경로");
    let data = std::fs::read(path).unwrap();
    let position = NativeTextPosition {
        section: 0,
        paragraph: std::env::args()
            .nth(2)
            .unwrap_or_else(|| "0".into())
            .parse()
            .expect("0 구역의 편집할 문단 번호"),
        scalar_offset: 0,
        cell_path: Vec::new(),
    };
    println!("edits\tsnapshots\tclear_net_freed_bytes\trepeat_clear_net_freed_bytes");
    for edits in [0, 1, 2, 8] {
        let session = NativeDocumentSession::open_bytes(&data, None).unwrap();
        let mut revision = session.revision();
        let mut editor = NativeEditor::new(
            session,
            NativeTextSelection {
                anchor: position.clone(),
                focus: position.clone(),
            },
        )
        .unwrap();
        let before = WorkCounters::current();
        for _ in 0..edits {
            revision = editor.replace_selection(revision, "가").unwrap().revision;
        }
        let snapshots = WorkCounters::current().since(before).document_snapshots;
        let clear = |editor: &mut NativeEditor| {
            let start = LIVE.load(Relaxed);
            editor.clear_history(revision).unwrap();
            start as i128 - LIVE.load(Relaxed) as i128
        };
        let freed = clear(&mut editor);
        assert!(!editor.can_undo() && !editor.can_redo());
        let again = clear(&mut editor);
        println!("{edits}\t{snapshots}\t{freed}\t{again}");
    }
}
