# PR #10444의 Vulkan probe 잠금 파일 보정

2026-12-17, 통합 코드 후보 `04078194f54bf459e4d23783a18892256f86d274`의 Linux 검증에서
`tools/skia-surface-probe`의 `cargo build --locked`가 잠금 파일 갱신 요구로 실패했다.

원 PR #10444는 독립 Vulkan probe의 Skia 버전을 루트의 0.158.0으로 정렬했다. 루트 `native-skia` 기능에 이미 포함된 `image/webp`는 Vulkan 경로에서도 활성화된다. 그러나 독립 probe 잠금 파일의 `image` 패키지 의존성 목록에는 `image-webp`가 빠져 있었다.

Ubuntu에서 기존 잠금 파일을 보존한 다음 `cargo metadata --format-version 1`을 실행하고 차이를 확인했다. Cargo가 요구한 수정은 기존 `image-webp` 패키지를 `image`의 의존성 목록에 연결하는 한 줄이다. 버전, 체크섬, 루트 잠금 파일, 렌더링 구현과 테스트 기대값은 그대로다.

보정 뒤 독립 probe의 잠금 빌드와 실제 Vulkan 표면 검증을 다시 수행한다.
