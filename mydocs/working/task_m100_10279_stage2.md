# #10279 단계 2 · 쪽 그림과 래스터의 보관량

이웃 영역 요청에서 타일을 그릴 때마다 같은 그림이 다시 만들어졌다. 세션은 마지막
쪽의 기록 한 개를 쪽 세대와 글꼴, 배율 조건이 맞을 때 재사용한다. 래스터 적중에는
기록을 새로 만들지 않는다. 명시적 캐시 회수와 한도 변경은 기록도 버린다.

기본 8 MiB, 최대 64 MiB 예산 안에서 래스터를 먼저 보관한다. 쪽 그림의 추정치는
Skia 기록 크기에 참조 이미지, SVG와 인라인 자원을 더한다. SVG 그림은 축소해도
최소 1배로 래스터하는 경로가 있어 비용도 최소 1배로 계산한다. 자원이 크면 타일별
직접 경로를 유지한다. 이 수치는 공유 자원과 내부 할당 때문에 실제 RSS와 다르다.

합성 문서에서 서로 다른 타일을 차례로 요청해 트리 재생 1회, 그림 적중 1회,
타일 2개를 확인했다. 한도를 타일 하나의 크기로 낮추면 기록을 버리고 타일 하나가
남았다. 한도가 0일 때 여러 타일에 임시 그림 하나를 쓰고 요청이 끝나면 모두 버렸다.

## 검증

Linux x86_64, Rust 1.93.1, skia-safe 0.158.0에서 이 단계의 소스와 테스트만
별도 경로에 펼쳐 빌드했다. 각 모듈은 같은 라이브러리에 `rustc --edition=2021 --test`로
연결하고 한 스레드에서 실행했다. 모듈별 2, 2, 48, 3, 5건으로 총 60건을 통과했다.

저장소 도구로 같은 모듈을 실행하는 방법은 다음과 같다.

```bash
node scripts/rust-test-suite-manifest.mjs --prepare
for t in issue_10279_picture_tiles issue_10279_picture_pixels issue_536_native_region_cache issue_10262_replay_index issue_10269_page_generations; do
  node scripts/run-rust-test.mjs --cargo-test "$t" -- --profile release-test --features native-skia
done
```
