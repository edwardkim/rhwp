# #10279 단계 4 · 본문 확대와 미리보기

화면용 일반 본문과 단색 종이는 쪽 단위로 기록하고 각 타일을 그릴 때 배율을 적용한다.
이미지, 변환, 외곽선 글자와 내용이 있는 정적 그룹 등은 배율별로 기록한다.
글자 외곽선은 기기 픽셀의 최소 굵기가 있으므로 1배 기록을 확대하면 굵기가 바뀔 수 있다.

첫 검사에서 1.25배를 0.75배로 바꿀 때 트리 재생이 누적 2회였다. 트리를 출력해 보니
내용이 없는 머리말과 꼬리말도 정적 그룹이었다. 자식이 없는 그룹은 그릴 내용이
없으므로 판정에서 건너뛰었다. 1.25배, 0.75배, 1배 순으로 그린 뒤 누적 재생은
1회이고 각 프레임은 직접 타일 재생과 바이트까지 일치했다. 합성 글꼴 외곽선의
1배, 0.75배, 2배 픽셀과 적중 결과도 같은 방법으로 확인했다.

Rust 세션의 `cached_tiled_preview`는 요청보다 낮은 배율 중 모든 타일이 남아 있는
가장 큰 배율과 해당 프레임을 반환한다. 0.5배 전체와 1배 일부를 보관한 상태에서
창 크기에 맞는 결과를 선택했고 누락된 타일을 새로 그리지 않았다.

## 검증

Linux x86_64, Rust 1.93.1, skia-safe 0.158.0에서 이 단계의 소스와 테스트만
별도 경로에 펼쳐 빌드했다. 각 모듈은 같은 라이브러리에 `rustc --edition=2021 --test`로
연결하고 한 스레드에서 실행했다. 모듈별 5, 3, 48, 3건으로 총 59건을 통과했다.

저장소 도구로 같은 모듈을 실행하는 방법은 다음과 같다.

```bash
node scripts/rust-test-suite-manifest.mjs --prepare
for t in issue_10279_picture_tiles issue_10279_picture_pixels issue_536_native_region_cache issue_10262_replay_index; do
  node scripts/run-rust-test.mjs --cargo-test "$t" -- --profile release-test --features native-skia
done
```
