# PR #9733 검토 — 잘못된 셀 주소로 첫 양식 값이 바뀌는 문제

## 최종 판정

**승인.** 통합 후보의 공개 WASM API는 잘못된 주소와 값을 문서 변경 전에 거절했다. 정상 요청으로 둘째 셀의 캡션을 바꾸면 첫 셀의 값은 두 차례 저장한 뒤에도 유지됐다.

[통합 검증 기록](../assets/turbobit-20261202/validation.json) · [보호문서 전쪽 비교](../assets/turbobit-20261202/protected-comparison.tsv)

## 접수 정보

| 항목 | 내용 |
| --- | --- |
| 원 PR · 이슈 | [turbobit의 #9733](https://github.com/edwardkim/rhwp/pull/9733) · [#9696](https://github.com/edwardkim/rhwp/issues/9696) |
| 검토 커밋 | 원 head `aa2905fd4104ac0155c95a40bf84f3b7db8a8698` · 기준 devel `ca27cfa3a9fa` · 통합 후보 `b12c034fd267` |
| 접수 상태 | 2026-12-02T22:09:53.051233+09:00 · `devel` 대상 · reviewer `jangster77` · MERGEABLE · [원 head Build & Test SUCCESS](https://github.com/edwardkim/rhwp/actions/runs/46701013089/job/142860130244) |
| 입력 | [공개 양식 원본](../../../samples/form-02.hwp)의 단추를 한 행 두 열 표에 복사했다. [HWP](../assets/turbobit-20261202/pr-9733/input.hwp)와 [HWPX](../assets/turbobit-20261202/pr-9733/input.hwpx)를 기준·후보에서 같은 바이트로 열었다. |
| 리뷰 의견 | [postmelee 리뷰](https://github.com/edwardkim/rhwp/pull/9733#pullrequestreview-6151061037)의 WASM 브라우저 검증 요청에 따라 아래의 잘못된 입력을 두 형식에서 각각 실행했다. |

## 원 PR 주장과 통합 후보 대조

잘못된 입력 45가지의 명시적 거절과 정상 셀 저장 결과 유지가 원 PR의 판정 기준이다. 조판 변경이나 인쇄 픽셀 점수를 주장한 PR이 아니어서, 잘못된 호출 전후의 값과 정상 호출 후 전체 페이지 해시로 비교했다.

## 실행 결과

Chrome/158.0.8127.89에서 여섯 주소 각각의 누락·문자열·음수·분수·범위 초과·null, 잘못된 JSON, 잘못된 `value`를 전달했다. 각 호출 뒤 같은 형식으로 저장·재열기해 두 단추의 캡션을 읽었다.

| 입력 | 기준에서 캡션이 바뀐 잘못된 호출 | 후보에서 거절 및 양쪽 값 보존 | 정상 요청 후 교차 저장·재열기 |
| --- | ---: | ---: | ---: |
| HWP | 27/45 | 45/45 | 4/4 |
| HWPX | 27/45 | 45/45 | 4/4 |

`cellIdx`를 생략한 경우에 기준은 첫 캡션을 `NEW`로 바꿨고 후보는 `LEFT / RIGHT`를 유지했다. 정상 주소 `cellIdx: 1`의 8개 저장 경로는 모두 `LEFT / NEW`였고 저장본의 전체 페이지 SVG 해시도 기준과 후보가 일치했다. 변경 범위는 공개 옵션 해석이며, 메인터너 코드 보정은 없었다. [호출별 결과와 입력·WASM SHA-256](../assets/turbobit-20261202/pr-9733/browser.json)

| 주소 누락 후 기준 1쪽 | 같은 요청 후 통합 후보 1쪽 |
| --- | --- |
| ![기준 첫 셀 NEW](../assets/turbobit-20261202/pr-9733/before-missing-cell-p001.png) | ![후보 첫 셀 LEFT](../assets/turbobit-20261202/pr-9733/after-missing-cell-p001.png) |

정상 주소로 수정한 뒤의 둘째 셀은 [후보 Canvas 원본](../assets/turbobit-20261202/pr-9733/after-valid-p001.png)에서 볼 수 있다.

## Merge 후 contributor PR comment 계획

원 PR과 [이슈 #9696](https://github.com/edwardkim/rhwp/issues/9696)에 HWP·HWPX 각각 45건 거절, 기존 캡션 유지, 정상 교차 저장 8건을 알린다. 셀 번호 `cellIdx`를 생략한 대조와 정상 주소를 입력한 대조를 구분한다. 1쪽 첫 단추의 [기준 NEW / RIGHT](../assets/turbobit-20261202/pr-9733/before-missing-cell-p001.png), [통합 후보 LEFT / RIGHT](../assets/turbobit-20261202/pr-9733/after-missing-cell-p001.png), 정상 주소의 [후보 LEFT / NEW](../assets/turbobit-20261202/pr-9733/after-valid-p001.png)를 각각 인라인으로 게시한다. [검증 기록](../assets/turbobit-20261202/pr-9733/browser.json)에 호출별 주소와 두 셀의 값이 있다.

통합 PR에 기록된 실제 병합 SHA에 이미지를 고정하고, 종료 확인한 이슈와 해당 CI 실행을 연결한다.
