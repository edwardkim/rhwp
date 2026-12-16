# #10279 단계 5 · 영역과 패치의 협력적 취소

worker가 받아들인 일반 영역과 편집 패치 요청도 완료 전까지 취소할 수 있도록 했다.
트리 준비와 래스터, 결과 읽기 사이에서 상태를 확인한다. 이미 시작된 동기 Skia 호출은
소유 스레드에서 끝낸다. 완성된 쪽은 보관할 수 있지만 취소된 프레임은 내보내지 않는다.
취소해도 결과를 받거나 세션을 닫을 때까지 예약량을 유지한다.

작은 편집 영역은 `RenderPatch`에서 요청 창에 여유를 더해 그린다. 기존 `RenderRegion`은
쪽 전체를 그린 뒤 잘라낸 픽셀과 일치해야 한다. 기기 원점이 바뀌면 경계 픽셀이 달라질
수 있어 이 API에서는 쪽 캐시가 비었을 때 전체 래스터를 유지했다. 고정 타일과 패치의
원점 계약을 이 API에 적용하지 않았다.

단계별 중단과 재시도를 검사했다. worker에서는 취소가 먼저 수락된 경우와 완료가 먼저인
경우를 구분했다. 거부된 후속 요청이 기존 요청을 대체하거나 바이트 예약을 지우지 않는지
확인했다. 스레드가 요청을 가져가는 시각을 고정하지 않는다.

## 검증

Linux x86_64, Rust 1.93.1, skia-safe 0.158.0에서 이 단계의 소스와 테스트만
별도 경로에 펼쳐 빌드했다. 각 모듈은 같은 라이브러리에 `rustc --edition=2021 --test`로
연결하고 한 스레드에서 실행했다. 모듈별 2, 5, 3, 18, 48, 22건으로 총 98건을 통과했다.

저장소 도구로 같은 모듈을 실행하는 방법은 다음과 같다.

```bash
node scripts/rust-test-suite-manifest.mjs --prepare
for t in issue_10279_region_cancellation issue_10279_picture_tiles issue_10279_picture_pixels issue_536_native_runtime issue_536_native_region_cache issue_536_native_ime_edit; do
  node scripts/run-rust-test.mjs --cargo-test "$t" -- --profile release-test --features native-skia
done
```
