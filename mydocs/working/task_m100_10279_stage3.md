# #10279 단계 3 · 두 타일의 병렬 재생과 취소

공간 인덱스가 있는 불변 그림, 타일 좌표와 배경색만 보조 스레드에 전달한다.
다음 타일도 캐시에 없고 보관 중인 래스터, 출력과 두 작업 표면이 128 MiB 안에
들어갈 때만 보조 스레드 하나를 쓴다. 스레드를 만들 수 없으면 순서대로 처리한다.
세션과 렌더러 상태는 소유 스레드에 남는다.

완성된 두 번째 타일은 다음 취소 확인을 지나야 캐시에 들어간다. 첫 타일 직후
취소하는 입력에서 병렬 실행 한 쌍을 관찰했고 캐시에는 하나만 남았다. 재시도하면
첫 타일이 적중했고 병렬 실행은 누적 두 쌍이었다. 쪽 트리 재생은 누적 1회였고
완성된 프레임은 새 세션에서 중단 없이 그린 결과와 같았다. 스레드 생성 성공을
환경 독립적인 통과 조건으로 삼지 않는다.

## 검증

Linux x86_64, Rust 1.93.1, skia-safe 0.158.0에서 이 단계의 소스와 테스트만
별도 경로에 펼쳐 빌드했다. 각 모듈은 같은 라이브러리에 `rustc --edition=2021 --test`로
연결하고 한 스레드에서 실행했다. 모듈별 3, 2, 48건으로 총 53건을 통과했다.

저장소 도구로 같은 모듈을 실행하는 방법은 다음과 같다.

```bash
node scripts/rust-test-suite-manifest.mjs --prepare
for t in issue_10279_picture_tiles issue_10279_picture_pixels issue_536_native_region_cache; do
  node scripts/run-rust-test.mjs --cargo-test "$t" -- --profile release-test --features native-skia
done
```
