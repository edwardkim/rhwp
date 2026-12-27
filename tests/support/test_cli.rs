//! 통합 검사 전용 실행 파일 조회. 테스트 실행기가 Cargo가 반환한 세 경로를 전달한다.
//! nextest 아카이브에서도 빌드 호스트의 절대 경로나 PATH를 사용하지 않는다.
use std::path::Path;
use std::sync::OnceLock;

pub fn bin(name: &str) -> &'static str {
    static PATHS: OnceLock<std::collections::BTreeMap<String, String>> = OnceLock::new();
    let paths = PATHS.get_or_init(|| {
        let raw = std::env::var("RHWP_TEST_CLI").expect(
            "CLI 실행 경로가 없습니다. node scripts/with-test-cli.mjs cargo test ... 또는 node scripts/run-rust-test.mjs <case>를 사용하세요",
        );
        serde_json::from_str(&raw).expect("RHWP_TEST_CLI 실행 경로 목록")
    });
    let file = paths
        .get(name)
        .unwrap_or_else(|| panic!("실행 경로 누락: {name}"));
    let path = Path::new(file);
    assert!(
        path.is_absolute() && path.is_file(),
        "실행 파일을 찾을 수 없습니다: {file}"
    );
    file
}

// 각 검사 파일은 자동 배정된 모듈 또는 독립 통합 검사로 컴파일된다.
macro_rules! test_cli {
    ($name:literal) => {
        $crate::test_cli::bin($name)
    };
}
