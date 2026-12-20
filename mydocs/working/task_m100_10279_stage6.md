# #10279 단계 6 · 가시 쪽 범위

쪽 사각형의 아랫변이 순서대로 증가하므로 `partition_point`로 뷰 위에 있는 쪽을 건너뛴다.
윗변이 뷰의 하단에 닿으면 탐색을 끝낸다. 남은 쪽에서 기존의 가로·세로 교차와
좌표 계산을 적용한다. 혼합 크기, 여백, 경계, 배율, 스크롤과 최대 길이 문서를
종전 전체 순회의 결과와 비교했다.

두 버전의 `src/native_host/view.rs` 사본에만 카운터를 붙여
`last_page_of_maximum_length_view_matches_full_scan`을 실행했다. 각 교차 계산
직전과 이분 탐색 비교식 안에서 한 번씩 세었다. 마지막 화면에서 교차 계산은
10,000회에서 1회가 됐고, 이분 탐색 비교는 15회였다. 제품 코드에 계측 출력을
남기지 않았다.

## 검증

Linux x86_64, Rust 1.93.1, skia-safe 0.158.0에서 이 단계의 소스와 테스트만
별도 경로에 펼쳐 빌드했다. 각 모듈은 같은 라이브러리에 `rustc --edition=2021 --test`로
연결하고 한 스레드에서 실행했다. 모듈별 3, 12, 5, 2건으로 총 22건을 통과했다.

저장소 도구로 같은 모듈을 실행하는 방법은 다음과 같다.

```bash
node scripts/rust-test-suite-manifest.mjs --prepare
for t in issue_10279_visible_regions issue_536_native_view issue_10279_picture_tiles issue_10279_region_cancellation; do
  node scripts/run-rust-test.mjs --cargo-test "$t" -- --profile release-test --features native-skia
done
```
