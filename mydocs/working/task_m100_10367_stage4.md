# #10367 4단계 — Windows D3D12 생산자 펜스 대기

## 동작과 수명

기존 `wait_producer_fence`는 전용 큐에 신호를 넣은 뒤 1ms씩 잠들며
펜스 값과 장치 상태를 반복 조회했다. 변경 후 이미 완료된 경우에는 한 번만
조회한다. 미완료이면 [SetEventOnCompletion](https://learn.microsoft.com/en-us/windows/win32/api/d3d12/nf-d3d12-id3d12fence-seteventoncompletion)을
한 번 등록하고 기존 5초 기한 중 남은 시간만큼
[WaitForSingleObject](https://learn.microsoft.com/en-us/windows/win32/api/synchapi/nf-synchapi-waitforsingleobject)를 한 번 호출한다.
등록 실패, 시간 초과, 대기 실패, 예상 밖 반환값은 모두 격리 사유다.

[장치 제거 시 모든 펜스에 최댓값이 기록된다](https://learn.microsoft.com/en-us/windows/win32/api/d3d12/nf-d3d12-id3d12device-getdeviceremovedreason).
이 값은 프레임 번호에서 제외했다. 대기가 성공해도 펜스 값이 목표 이상이며
최댓값이 아닌지, 장치가 정상인지, 기한 내인지 다시 검사한다.
확인 전에는 `pending_gpu`를 해제하지 않는다. D3D11 소비 완료와
텍스처 재활용 조건은 그대로 둔다.

프레젠터마다 [익명 자동 초기화 이벤트](https://learn.microsoft.com/en-us/windows/win32/api/synchapi/nf-synchapi-createeventw)
하나를 만들고 같은 소유 스레드에서 순서대로 쓴다. 정상 파기 시
`windows` 0.62.2의 `Owned<HANDLE>`이 핸들을 닫는다. 시간 초과 등으로
완료 여부가 불명확하면 등록이 남아 있을 수 있어 기존 격리 경로에서
펜스와 이벤트를 프로세스 종료까지 유지한다. 격리된 프레젠터는 재사용하지
않으며 기존 컨텍스트 상한 4개를 적용한다.

## 회귀 검사와 검증

Windows API 호출과 대기 결과 매핑은 `gpu_d3d.rs`에 둔다.
`gpu_d3d/fence_wait.rs`는 상태 조회, 이벤트 등록, 대기와 경과 시간 읽기를
인자로 받는다. `tests/cases/issue_10367_fence.rs`에서 이 비공개 모듈의
원본을 `include!`로 불러온다. 모의 시계로 등록에 걸린 시간의 차감과
5초 기한을 검사하고, 즉시 완료·장치 제거·신호 뒤 미완료·등록 실패·대기
오류에 대한 호출과 진단을 검증한다. 실제 소요 시간은 판정에 쓰지 않는다.

- Linux x86_64에서 Rust 1.93.1의 `rustfmt --check`와 `git diff --check` 통과.
  통합 검사 원본 단독 실행과 모듈 형태 실행에서 각각 3/3 통과했다.
- 축소 checkout에 없는 검사 원본과 정책 파일을 같은 기준 커밋에서 임시 경로로
  복원하고 새 검사를 넣어 `node --test scripts/tests/rust-test-suite-manifest.test.mjs`를
  실행했다. 24/24 통과했고, 메모리에서 계산한 manifest에서 새 검사 3개가
  일반 회귀 suite에 배정됨을 확인했다.
- 임시 크레이트에서 실제 `windows` 0.62.2와 이벤트 생성 코드,
  `wait_producer_fence`, 대기 모듈, 통합 검사를 함께 검사했다. Skia 컨텍스트는
  장치와 큐를 보관하는 최소 구조체로 대체했다. 설치된 Rust 1.94.0에서
  `cargo +stable clippy --offline --tests --target <target> -- -Dwarnings`를
  `x86_64-pc-windows-msvc`, `x86_64-pc-windows-gnu`에 각각 실행해 통과했다.
- 전체 Windows 빌드, 실제 이벤트와 장치 손실, 물리 GPU의 프레임 시간과 VRAM은
  미측정이다.

저장소 루트에서 GPU 없이 검사하는 명령은 다음과 같다.

```bash
out=$(mktemp -d)
CARGO_MANIFEST_DIR="$PWD" rustc +1.93.1 --edition 2021 -D warnings --test \
  tests/cases/issue_10367_fence.rs -o "$out/contract"
"$out/contract"
```
