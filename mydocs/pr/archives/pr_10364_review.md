# PR #10364 통합 리뷰 — 캐시 세대 보호와 표·다단 조판 및 페이지 트리 재사용

## 최종 판정

검토한 원 PR 6건을 통합했다. #10341은 신명 태명조 굵은 글자 전진, #10342는 저장 버전별 조판 조건을 보정해 반영했다.

| 원 PR | 기록 |
| --- | --- |
| [#10338](https://github.com/edwardkim/rhwp/pull/10338) | [개별 리뷰](pr_10338_review.md) |
| [#10341](https://github.com/edwardkim/rhwp/pull/10341) | [개별 리뷰](pr_10341_review.md) |
| [#10342](https://github.com/edwardkim/rhwp/pull/10342) | [개별 리뷰](pr_10342_review.md) |
| [#10344](https://github.com/edwardkim/rhwp/pull/10344) | [개별 리뷰](pr_10344_review.md) |
| [#10347](https://github.com/edwardkim/rhwp/pull/10347) | [개별 리뷰](pr_10347_review.md) |
| [#10355](https://github.com/edwardkim/rhwp/pull/10355) | [개별 리뷰](pr_10355_review.md) |

## 검증

- 집중 회귀 128건, 전체 회귀 15,229건, Native Skia 314건, SVG 스냅샷 4건 통과.
- 보호 문서 24종의 Native·fresh WASM 5,264개 쪽·출력 경로 조합에서 하락·누락 0건.
- 같은 조건으로 원 head를 재출력한 822개 쪽·출력 경로 조합에서 하락 0건.
- FFI와 Qt, Studio 타입 검사와 npm 테스트 2,933건, 신규 샘플 검사 완료. [검증과 증적](../assets/integration_20261215_unassigned/README.md)

## 통합 병합과 CI

[통합 PR #10364](https://github.com/edwardkim/rhwp/pull/10364)의 최종 head `ac1d493eb94e41a93eb54ae49fe3eb9b9e15b008`에서 [Full CI](https://github.com/edwardkim/rhwp/actions/runs/49519745869)를 확인했다.
병합 커밋은 [`39e7ec4f1ec7d7fc591b7f1cd3bc10ffb152b0db`](https://github.com/edwardkim/rhwp/commit/39e7ec4f1ec7d7fc591b7f1cd3bc10ffb152b0db)다. 캐시 CI 변경이 포함되어 병합 후 기록은 옵션 2로 반영한다.

[실행 시간 자료 게시](https://github.com/edwardkim/rhwp/actions/runs/49526947175)는 `published`, 메타데이터 커밋 `cffaa595003466ff514fd2eee22dc11fd99444d6`로 확인했다.

## 병합 직전 devel 확인

[#10354](https://github.com/edwardkim/rhwp/pull/10354)가 반영된 `514c5c68e791d3f8c889cb1661e1d0af7d873077`과 충돌 없이 합쳐진 트리 `6260779d65ba022b919ad43ae9a09b0406c1d9d9`에서 Studio 단위 검사 1건과 글상자 E2E 2건을 통과했다. 두 브라우저가 초기화에 사용한 WASM 바이트는 기존 검증 후보 `ec8e5129f3f17374d79805e37c0d812678b25b0e75de57309e3151adcb179898`과 일치했다.
