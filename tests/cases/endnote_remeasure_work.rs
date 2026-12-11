//! 검사 유형: 관계형(작업량 계수). 시계·절대 좌표·golden 핀 없음.
//! 주석 갱신: 2026-12-11 KST (새 파일)
//!
//! [#10177] 미주 단 맞춤 판정은 같은 단을 실제 배치 경로로 여러 번 재생한다. 재생 한 번의
//! 준비 작업이 문서 크기가 아니라 그 단에 놓인 문단 수를 따르는지, 이미 보관한 수식을 다시
//! 찾을 때 키 문자열을 복제하지 않는지를 현재 스레드의 작업량 계수기로 고정한다.
//!
//! 2026-12-11 계수(devel 3e53eba9f0 과 비교, `rhwp info`):
//! `samples/3-10월_교육_통합_2022.hwpx` 는 단 재생 686회에서 문단 12,177개를 놓는다. 수정 전에는
//! 재생마다 구역의 모든 문단 자리를 새로 만들고 구성해 478,887자리를 준비했고, 수정 후에는
//! 13,158자리를 준비한다. 같은 문서의 수식 캐시 조회 604,354회는 수정 전 조회마다 키 문자열을
//! 복제했고, 수정 후에는 새 결과를 보관하는 3,957회만 복제한다.
//! 두 변경은 조판 결과를 바꾸지 않는다. 이 테스트는 작업량만 본다.
#![cfg(not(target_arch = "wasm32"))]

use rhwp::diagnostics::perf_counters;
use rhwp::document_core::DocumentCore;

fn read_fixture(path: &str) -> Vec<u8> {
    std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
        .unwrap_or_else(|error| panic!("read {path}: {error}"))
}

fn all_pages_svg(core: &DocumentCore) -> Vec<String> {
    (0..core.page_count())
        .map(|page| core.render_page_svg_native(page).expect("render page"))
        .collect()
}

#[test]
fn endnote_column_replay_prepares_only_the_paragraphs_it_places() {
    let bytes = read_fixture("samples/3-10월_교육_통합_2022.hwpx");
    let prepared_before = perf_counters::thread_endnote_replay_slots_prepared();
    let placed_before = perf_counters::thread_endnote_replay_paragraphs_placed();
    let core = DocumentCore::from_bytes(&bytes).expect("parse fixture");
    assert!(core.page_count() > 0);
    let prepared = perf_counters::thread_endnote_replay_slots_prepared() - prepared_before;
    let placed = perf_counters::thread_endnote_replay_paragraphs_placed() - placed_before;

    assert!(
        placed > 1_000,
        "표본은 미주 단을 여러 번 재생해야 한다: 놓은 문단 {placed}"
    );
    // 재생마다 구역의 모든 문단 자리를 준비하면 놓은 문단의 수십 배가 된다.
    assert!(
        prepared < placed * 2,
        "재생이 준비한 자리는 놓은 문단 수를 따라야 한다: 준비 {prepared}, 놓은 문단 {placed}"
    );
}

#[test]
fn stored_equations_are_found_again_without_copying_their_keys() {
    let bytes = read_fixture("samples/eq-01.hwp");
    let before = perf_counters::thread_equation_key_copies();
    let first = DocumentCore::from_bytes(&bytes).expect("parse fixture");
    let first_pages = all_pages_svg(&first);
    let stored = perf_counters::thread_equation_key_copies();
    assert!(stored > before, "표본의 수식 결과를 보관해야 한다");

    // 같은 수식을 다시 조판하고 그려도 보관한 결과를 찾을 뿐 키를 새로 만들지 않는다.
    let again = DocumentCore::from_bytes(&bytes).expect("parse fixture again");
    assert_eq!(all_pages_svg(&again), first_pages);
    assert_eq!(perf_counters::thread_equation_key_copies(), stored);
}
