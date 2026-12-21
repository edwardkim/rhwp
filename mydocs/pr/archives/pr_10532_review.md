# PR #10532 리뷰 — 본문 표의 행 편집 높이와 저장 줄 보존

## 최종 판정

**메인터너 보정 후 수용 가능 — #8853 해결 범위의 로컬 검증 완료.**

## 접수 및 해결 범위

- 원 PR [#10532](https://github.com/edwardkim/rhwp/pull/10532), anthem82, head `3da055671f1e72c27616a3d554dcd42b00d283c8`.
- #8853의 글자처럼 취급 표 행 삽입 직후 페이지 재조판, #9803의 행 넣기·지우기 1~4번.
- #9803의 나머지 편집 동작은 별도 범위다.
- 원 기여의 `with_path_heights`, 선언 높이 변화, 저장 줄과 뒤 문단 이동 및 수식 공유 줄의 소유권 조건을 체리픽했다.

## 메인터너 보정 이유

Dot 검토는 기존 회귀가 편집 직후와 재열기 쪽수의 동등성만 검사하여 두 결과가 모두 1쪽이어도
쪽수 단언을 통과할 수 있다는 점을 확인했다. `26160938ea`에서
`edited_pages == 2`라는 독립 기대값을 추가했다. 기존 저장 검증·재열기·줄 소유권 단언을 유지했다.

## 실제 편집·반복 저장

기존 devel의 재현은 1→1→2쪽이었다. 통합 후보의 fresh WASM에서는 1→2→2쪽이고
`exportHwpVerify` 결과도 2→2 및 `recovered: true`다. HWP와 HWPX 모두 두 번 저장하고
다시 열어 2쪽을 유지한다.

| 조작 | 행×열 | 높이(HU) | 이후 문단 vpos(HU) |
| --- | --- | ---: | ---: |
| 원본 | 2×2 | 9176 | 11342 |
| 위에 삽입 | 3×2 | 10458 | 12624 |
| 아래에 삽입 | 3×2 | 10458 | 12624 |
| 아래에 두 번 삽입 | 4×2 | 11740 | 13906 |
| 행 삭제 | 1×2 | 1282 | 3448 |

HWP·HWPX 두 차례 저장·재열기의 15개 구조 검사에서 한컴 저장본의 기대값과 일치했다. 마지막 fresh WASM 재실행에서 생성한 30개 파일은 이미 확인한 한컴 Print 입력과 바이트 단위로 일치했다. 최소 글꼴 환경의 해당 회귀 4건 및 전체 nextest 15,562건도 통과했다. [최종 저장 파일 비교](../assets/integration_20261219_10519_10532/pr10532/final-saved-byte-identity.json).

## 독립 인쇄 대조

MCP 데스크톱 한컴 2020 11.0.0.9172, Hancom PDF 1.3.0.550 Print로 생성한 기준 PDF와
공식 저장 위치에 보관한 동일 입력을 비교했다. 다섯 입력 합계 6쪽을 각각 Native와 fresh WASM으로
검사했고 12쪽 raw가 100.00%였다. 재저장 원본과 PDF는 `samples/issue8853/` 및 `pdf/issue8853/`에 있다.

- [실제 편집·재열기 결과](../assets/integration_20261219_10519_10532/pr10532/candidate-row-edit.jsonl)
- [구조 검사](../assets/integration_20261219_10519_10532/pr10532/candidate-structural-values.json)
- [인쇄 영수증·입력 해시](../assets/integration_20261219_10519_10532/pr10532/mcp-print-receipts.json)
- [Native 2쪽 review](../assets/integration_20261219_10519_10532/pr10532/tac-row/native/review_002.png) · [overlay](../assets/integration_20261219_10519_10532/pr10532/tac-row/native/overlay_002.png)
- [WASM 2쪽 review](../assets/integration_20261219_10519_10532/pr10532/tac-row/wasm/review_002.png) · [overlay](../assets/integration_20261219_10519_10532/pr10532/tac-row/wasm/overlay_002.png)

## 접수·적용 기록

[원 head와 체리픽 SHA 매핑](../assets/integration_20261219_10519_10532/cherry-pick-map.json). 리뷰어 jangster77로 지정한 뒤 동일 원 head를 적용했으며, 통합 전 merge-tree 충돌 없음과 실제 체리픽을 확인했다.

## 병합 후 처리

통합 병합 SHA와 실제 CI 결과를 확인한 후 원 PR에 검증한 편집 경로와 메인터너 회귀 보강,
고정 raw 이미지 증거를 존댓말 코멘트로 기록한다. #8853 해결을 연결하고 #9803은 남은 범위를 보존한다.
