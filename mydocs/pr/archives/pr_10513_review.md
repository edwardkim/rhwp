# PR #10513 리뷰 — 중첩 표의 행 높이 계산 재사용

## 최종 판정

**승인 — 중첩 표 캐시의 원 주장과 조판 보존 검증 완료.**

## 접수 정보

- 원 PR [#10513](https://github.com/edwardkim/rhwp/pull/10513), @planet6897, 원 head `b1e2a274f3dc5e4b9b873c99cbcd65c11d364377`, 통합 체리픽 `1423b68e13`.
- 외부 문서 이슈 Refs [#1094](https://github.com/planet6897/rhwp-issue-docs/issues/1094), 아직 측정하지 못한 3107475·34105가 남아 있다.

## 변경 및 검토

표를 빌린 범위에서 행 높이 결과를 보유하고 동일 표·스타일과 안쪽 여백, 호환 프로필, 본문 높이, 개체 크기 기준이 같은 질의에서 재사용한다. 임시 머리말·꼬리말의 주소 재사용은 guard의 borrow와 Weak 참조로 차단하며 재조판 출처 교체와 캐시 초기화 때 해제한다. 원 PR의 저장 경계 2개 테스트와 행 높이 풀이 횟수 상한을 검사한다.

## 동일 환경 시각 검증 및 성능

기존 한컴 2020 Hancom PDF 인쇄본 73498 56쪽·82846 20쪽을 재사용했다. 동일 입력, Print, 글꼴 설정, 96dpi로 이전 통합 후보(캐시 추가 전)와 최종 후보의 페이지별 PNG를 비교했다. Native 76쪽 전체 SHA-256 동일, 최저값 각각 99.13%, 98.79%다. 제출 TSV의 미세 차이가 이전 통합 후보에서도 재현되며 이번 조판 결과 변화가 없음을 확인했다.

fresh WASM 역시 76쪽 전체 PNG가 캐시 적용 전 후보와 일치했다. 최저 73498 99.18%, 82846 98.82%. [73498 Native TSV](../assets/integration-20261218-10501-10510-10512/claims/73498/native/silhouette.tsv) · [WASM TSV](../assets/integration-20261218-10501-10510-10512/claims/73498/wasm/silhouette.tsv) · [82846 Native TSV](../assets/integration-20261218-10501-10510-10512/claims/82846/native/silhouette.tsv) · [WASM TSV](../assets/integration-20261218-10501-10510-10512/claims/82846/wasm/silhouette.tsv).

동일 호스트에서 각 3회 교차 실행한 경과시간 중앙값(sec)을 비교했다. 당시 시스템 부하에 따른 차이를 포함한다.

| 문서 | info 이전 → 후보 | export-svg 이전 → 후보 | SVG 내용 SHA 일치 |
| --- | ---: | ---: | ---: |
| 73498 | 1.263 → 0.517 | 23.092 → 5.173 | 56/56 |
| 82846 | 11.752 → 0.708 | 62.273 → 34.384 | 21/21 |
| 31868 | 10.650 → 0.270 | 54.485 → 5.277 | 78/78 |

[실제 수행값·부하·SVG SHA](../assets/integration-20261218-10501-10510-10512/nested-cache-benchmark.json)

- 73498 native 32쪽 [raw](../assets/integration-20261218-10501-10510-10512/claims/73498/native/raw-032.png) · [PDF](../assets/integration-20261218-10501-10510-10512/claims/73498/native/pdf-032.png) · [review](../assets/integration-20261218-10501-10510-10512/claims/73498/native/review-032.png) · [overlay](../assets/integration-20261218-10501-10510-10512/claims/73498/native/overlay-032.png).
- 73498 wasm 32쪽 [raw](../assets/integration-20261218-10501-10510-10512/claims/73498/wasm/raw-032.png) · [PDF](../assets/integration-20261218-10501-10510-10512/claims/73498/wasm/pdf-032.png) · [review](../assets/integration-20261218-10501-10510-10512/claims/73498/wasm/review-032.png) · [overlay](../assets/integration-20261218-10501-10510-10512/claims/73498/wasm/overlay-032.png).
- 82846 native 10쪽 [raw](../assets/integration-20261218-10501-10510-10512/claims/82846/native/raw-010.png) · [PDF](../assets/integration-20261218-10501-10510-10512/claims/82846/native/pdf-010.png) · [review](../assets/integration-20261218-10501-10510-10512/claims/82846/native/review-010.png) · [overlay](../assets/integration-20261218-10501-10510-10512/claims/82846/native/overlay-010.png).
- 82846 wasm 10쪽 [raw](../assets/integration-20261218-10501-10510-10512/claims/82846/wasm/raw-010.png) · [PDF](../assets/integration-20261218-10501-10510-10512/claims/82846/wasm/pdf-010.png) · [review](../assets/integration-20261218-10501-10510-10512/claims/82846/wasm/review-010.png) · [overlay](../assets/integration-20261218-10501-10510-10512/claims/82846/wasm/overlay-010.png).

## 공통 검사

최종 코드 검증 SHA `c5747177cc4cead3b305d25d86a717aa27966d77`. 최소 글꼴 격리 Mac의 전체 nextest 15,524 PASS, 0 FAIL, 43 skip. Native Skia 4,257 PASS, 0 FAIL. fmt·일반/WASM Clippy·workspace build/Clippy 및 생성 suite·unit tier 검사 통과. 최종 Native/fresh WASM 빌드와 이전 공식 릴리스 재열기, 실제 Studio 백엔드·편집 API 검사 완료. 새 인쇄본 반영 후 쪽수 검증 17건 통과. 보호문서 24종 × 2,632쪽의 Native·fresh WASM 총 5,264쪽 공식 두 자리 표시값 하락 0쪽·상승 0쪽으로 기록했다. 마지막 칸 나누기 변경은 편집 호출에만 적용하며 최종 바이너리의 대표 46쪽 PNG·TSV가 전쪽 동일했다. [공통 검증](../assets/integration-20261218-10501-10510-10512/validation.json) · [보호 전쪽](../assets/integration-20261218-10501-10510-10512/protected-validation.json) · [최종 바이너리 보호 재대조](../assets/integration-20261218-10501-10510-10512/protected-final-reuse.json). [통합 #10521 코드 head CI](https://github.com/edwardkim/rhwp/actions/runs/50338798955)와 [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50344404321)를 포함한 34개 상태 성공, 6개 생략, 실패 0개. 정확한 원격 검증 SHA는 [코드 CI 증적](../assets/integration-20261218-10501-10510-10512/ci-code-head.json)에 고정했다. 문서 trailing head의 검사와 병합 확인을 이어간다.

## 병합 후 처리

통합 PR의 최종 병합 SHA에 고정된 개별 검토 및 실제 증적 링크를 원 PR 정식 리뷰로 게시한다. 연결된 해결 이슈와 원 PR의 리뷰 요청·종료 상태를 확인한다.
