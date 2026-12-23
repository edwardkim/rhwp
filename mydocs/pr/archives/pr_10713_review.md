# PR #10713 리뷰 — 편집으로 삽입한 본문 표의 쪽 나눔

## 최종 판정

**승인.** 원 PR 수정의 실제 생성·편집·저장 경로를 재현했다. 메인터너 제품 코드 보정은 필요하지 않다. 통합 전체 로컬 검사 및 통합 PR #10733의 code head CI가 모두 통과했다.

## 접수 및 검토

- [원 PR #10713](https://github.com/edwardkim/rhwp/pull/10713), anthem82, 원 head `38d0bdba652692b19f5873f839941017c89617a9`. 리뷰어 `jangster77` 지정. 원 PR의 기능 커밋 2개를 적용했다.
- 기존 [#7216](https://github.com/edwardkim/rhwp/issues/7216)의 후속 범위다. 새 본문 표의 IR과 HWP5 TABLE 원시 속성에서 쪽 나눔과 제목 줄 반복의 기본값이 서로 다르던 문제를 수정했다. 60문단을 입력하면 표가 다음 쪽에서 이어지고 짧은 표는 한 쪽에 유지되는 경계를 검토했다.

최신 devel `6ec1a81de9a0f0e4c1e7207be5cdf3101148165b` 위에 재정렬한 원 PR 체리픽은 `1935bf6d91`, `b2360199be`이다. 리베이스 전 제품 및 테스트 소스와 동일하고 병합 시뮬레이션과 최종 tree가 일치했다. 전체 nextest 15,932건, Ubuntu Native Skia 279건 및 보호 전 5,264쪽 통과. [최종 사전검증](../assets/issues-oldest-batch26-20261224/local-validation.json).

## 실제 WASM 저장과 독립 인쇄

`createTable` 및 `createTableEx`로 각각 3행 1열을 만들고 가운데 칸에 본문 60문단을 넣어 HWP와 HWPX로 저장했다. 편집 즉시와 저장·재열기 후의 쪽 수는 두 경로 모두 2쪽이다. 저장 후 쪽 나눔 속성 2, 제목 반복 true와 표 폭 41954 HU도 유지된다. [실제 생성·재열기 결과](../assets/issues-oldest-batch26-20261224/10713/create-results.json).

최종 WASM에서 같은 두 API를 다시 실행한 HWP와 HWPX의 바이트 및 반환 JSON은 앞선 독립 인쇄 때와 동일하다. API별 HWP 파일과 HWPX 파일은 각각 동일하므로 실제 4개 인쇄 중 고유한 두 형식의 대조를 다시 실행했다. `samples/issue7216/inserted-table-60.hwp` 및 `.hwpx`, `pdf/issue7216/inserted-table-60-hwp-2024.pdf` 및 `-hwpx-2024.pdf`. 최종 Native·fresh WASM 두 형식 각 2쪽 모두 **100.00%**였다.

![HWPX WASM 2쪽](../assets/issues-oldest-batch26-20261224/10713/wasm/createTable-hwpx/review/review_002.png)

## 통합 CI

[통합 PR #10733](https://github.com/edwardkim/rhwp/pull/10733)의 code head `d9e205f51894bda3e7cf3be678cd206d32665bfc` [CI](https://github.com/edwardkim/rhwp/actions/runs/51415409150), [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/51415408788), [최종 정책 판정](https://github.com/edwardkim/rhwp/actions/runs/51422526039)을 포함한 검사 34개가 성공했다. 7개는 정책상 skip이었다. trailing head 판정 후 병합 및 원 PR 종료를 수행한다.
