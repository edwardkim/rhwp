# PR #9740 검토 — 뒤 구역 머리말·꼬리말 편집에 전역 쪽 번호 적용

## 최종 판정

**승인.** 두 쪽짜리 첫 구역 다음에 오는 둘째 구역의 편집 미리보기가 해당 구역의 본문을 표시했다. 일반 화면, 인쇄용 SVG, 저장 후 재열기 결과도 확인했다.

[통합 검증 기록](../assets/turbobit-20261202/validation.json) · [보호문서 전쪽 비교](../assets/turbobit-20261202/protected-comparison.tsv)

## 접수 정보

| 항목 | 내용 |
| --- | --- |
| 원 PR · 이슈 | [turbobit의 #9740](https://github.com/edwardkim/rhwp/pull/9740) · [#9691](https://github.com/edwardkim/rhwp/issues/9691) |
| 검토 커밋 | 원 head `62f1b85a4030239e9590000cd8314791cbfa2a2c` · 기준 devel `ca27cfa3a9fa` · 통합 후보 `b12c034fd267` |
| 접수 상태 | 2026-12-02T22:09:53.051233+09:00 · `devel` 대상 · reviewer `jangster77` · MERGEABLE · [원 head Build & Test SUCCESS](https://github.com/edwardkim/rhwp/actions/runs/46720767379/job/142925333161) |
| 입력 | 공개 API로 만든 두 구역·세 쪽의 [HWP](../assets/turbobit-20261202/pr-9740/input.hwp)와 [HWPX](../assets/turbobit-20261202/pr-9740/input.hwpx). 각 쪽에 다른 본문 표식을 넣고 둘째 구역에 홀수·짝수 머리말과 짝수 꼬리말을 넣었다. |
| 리뷰 의견 | [postmelee 리뷰](https://github.com/edwardkim/rhwp/pull/9740#pullrequestreview-6151061353)가 확인한 셋째 쪽 인덱스와 본문 표식을 실제 브라우저에서도 함께 검사했다. |

## 원 PR 주장과 통합 후보 대조

원 PR은 뒤 구역의 대표 쪽 인덱스 2와 편집 Canvas의 본문 소유 구역을 검증한다. 일반 조판과 인쇄본에는 변화가 없어야 하므로 두 형식의 세 쪽을 모두 같은 기준 WASM과 대조했다.

## 실행 결과

Chrome/158.0.8127.89에서 `getHeaderFooterPreviewPage(1)`가 반환한 쪽을 `renderHeaderFooterEditPreviewToCanvas`에 그대로 전달했다. 캡처와 Canvas가 그린 실제 텍스트를 함께 확인했다.

| 입력 · 대상 | 기준 대표 쪽 · 본문 | 후보 대표 쪽 · 본문 | 후보 편집 표식 |
| --- | --- | --- | --- |
| HWP·HWPX 짝수 머리말 | 1쪽 · FIRST-BODY | 3쪽 · THIRD-BODY | EVEN-HEADER |
| HWP·HWPX 짝수 꼬리말 | 1쪽 · FIRST-BODY | 3쪽 · THIRD-BODY | EVEN-FOOTER와 편집 범위 밖의 일반 ODD-HEADER |

대표 쪽의 API 인덱스는 0에서 2가 됐고, 후보는 둘째 구역에 앞 구역의 인덱스 0을 강제한 요청을 거절했다. 두 형식의 일반 3쪽 모두 화면 SVG·Canvas와 인쇄 SVG가 변경 전과 동일했다. 미리보기를 연 뒤 HWP·HWPX로 다시 저장한 8건에서 3쪽, `THIRD-BODY`와 일반 `ODD-HEADER`가 유지됐다. 수정은 편집 미리보기의 대표 쪽 조회에 국한되며 메인터너 코드 보정은 없었다. [쪽별 출력 해시·Canvas 텍스트·재열기 결과](../assets/turbobit-20261202/pr-9740/browser.json)

| 기준 머리말 미리보기 | 후보 머리말 미리보기 |
| --- | --- |
| ![기준 첫 구역 본문](../assets/turbobit-20261202/pr-9740/before-header-p001.png) | ![후보 둘째 구역 본문](../assets/turbobit-20261202/pr-9740/after-header-p003.png) |

짝수 꼬리말 캡처는 [기준 1쪽](../assets/turbobit-20261202/pr-9740/before-footer-p001.png)과 [후보 3쪽](../assets/turbobit-20261202/pr-9740/after-footer-p003.png)에서 확인할 수 있다.

## Merge 후 contributor PR comment 계획

원 PR과 [이슈 #9691](https://github.com/edwardkim/rhwp/issues/9691)에 HWP·HWPX 각 2개 미리보기의 0→2 인덱스, 8회 저장·재열기, 일반·인쇄 결과 동일 여부를 알린다. 머리말은 [기준 첫째 쪽](../assets/turbobit-20261202/pr-9740/before-header-p001.png)과 [후보 셋째 쪽](../assets/turbobit-20261202/pr-9740/after-header-p003.png), 꼬리말은 [기준 첫째 쪽](../assets/turbobit-20261202/pr-9740/before-footer-p001.png)과 [후보 셋째 쪽](../assets/turbobit-20261202/pr-9740/after-footer-p003.png)의 편집 Canvas를 인라인으로 게시한다. [검증 기록](../assets/turbobit-20261202/pr-9740/browser.json)의 본문 표식과 표시 쪽을 함께 적는다.

통합 PR에 기록된 실제 병합 SHA에 이미지를 고정하고, 종료 확인한 이슈와 해당 CI 실행을 연결한다.
