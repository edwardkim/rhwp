// 한 검사의 CLI 자식끼리만 경로 잠금을 공유한다. 호출자가 모든 자식이
// 종료될 때까지 임시 폴더를 소유하며 테스트 프로세스의 환경은 건드리지 않는다.
pub(super) fn command(dir: &tempfile::TempDir) -> std::process::Command {
    let bin =
        std::env::var_os("CARGO_BIN_EXE_rhwp").unwrap_or_else(|| env!("CARGO_BIN_EXE_rhwp").into());
    let mut command = std::process::Command::new(bin);
    command
        .env("TMPDIR", dir.path())
        .env("TMP", dir.path())
        .env("TEMP", dir.path());
    command
}
