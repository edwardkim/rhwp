//! [#10177] 미주 단 재생 이어 하기의 동작 모드.
//!
//! 기본은 [`Mode::On`] 이다. 환경 변수 `RHWP_ENDNOTE_REPLAY_RESUME` 로 프로세스 전체의 모드를
//! 바꾼다(`0`/`off`: 끔, `check`: 검증). 테스트는 환경 변수 대신 [`set_thread_mode`] 를 쓴다.

use std::cell::Cell;
use std::sync::OnceLock;

/// 이어 하기의 동작 모드.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// 재생마다 단의 첫 항목부터 놓는다.
    Off,
    /// 조건이 맞으면 앞 재생의 상태에서 이어 간다.
    On,
    /// 이어 간 재생마다 처음부터 놓는 재생을 한 번 더 돌려 결과를 비교하고, 다르면 멈춘다.
    Check,
}

thread_local! {
    static THREAD_MODE: Cell<Option<Mode>> = const { Cell::new(None) };
}

/// 현재 스레드의 모드를 정한다. `None` 이면 환경 변수를 따른다.
pub fn set_thread_mode(mode: Option<Mode>) {
    THREAD_MODE.with(|current| current.set(mode));
}

pub(crate) fn mode() -> Mode {
    THREAD_MODE.with(Cell::get).unwrap_or_else(|| {
        static FROM_ENV: OnceLock<Mode> = OnceLock::new();
        *FROM_ENV.get_or_init(
            || match std::env::var("RHWP_ENDNOTE_REPLAY_RESUME").as_deref() {
                Ok("0") | Ok("off") => Mode::Off,
                Ok("check") => Mode::Check,
                _ => Mode::On,
            },
        )
    })
}
