# #10279 단계 1 · 고정 격자와 쪽 그림

기존 세션은 고정 격자의 각 타일에 쪽 트리를 다시 그렸다. 여러 타일이 필요한 요청은
첫 누락에서 `PictureRecorder::begin_recording(bounds, true)`로 화면 배율의 쪽을 기록한다.
저장소가 고정한 skia-safe 소스에서 두 번째 인자가 공간 인덱스를 켜는지 확인했다.
기록용 캔버스의 픽셀 형식과 관계없이 N32 래스터 정책을 유지한다. 각 타일에는
기존과 같은 정수 이동과 최대 2픽셀 여유를 적용한다.

기존 직접 타일 API를 대조군으로 유지했다. 합성 도형 두 개를 타일 네 개의 교차점에 놓고
1배와 1.125배, 좁은 이음매 및 원래 배율로 돌아온 뒤를 비교했다. 합성 글꼴의 본문은
1.25배에서 좁은 창을 먼저 채운 뒤 창을 넓혔다. 두 시험은 변경 전에도 통과했다.
새 계수는 트리 순회와 결과 타일 수를 구분한다. 768 × 960 창의 첫 요청에서
트리 재생 1회와 타일 4개를 확인했다. 같은 창을 다시 읽을 때 두 값은 늘지 않았다.

## 검증

Linux x86_64, Rust 1.93.1, skia-safe 0.158.0에서 이 단계의 소스와 테스트만
별도 경로에 펼쳐 빌드했다. 각 모듈은 같은 라이브러리에 `rustc --edition=2021 --test`로
연결하고 한 스레드에서 실행했다. 각 모듈에서 1, 2, 3, 48, 10건으로 총 64건을 통과했다.

저장소 도구로 같은 모듈을 실행하는 방법은 다음과 같다.

```bash
node scripts/rust-test-suite-manifest.mjs --prepare
for t in issue_10279_picture_tiles issue_10279_picture_pixels issue_10262_replay_index issue_536_native_region_cache skia_region_plan; do
  node scripts/run-rust-test.mjs --cargo-test "$t" -- --profile release-test --features native-skia
done
```
