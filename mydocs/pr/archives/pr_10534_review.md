# PR #10534 리뷰 — 한글 클립보드 모델 제어문자 변환

## 최종 판정

**승인**. 아래 실제 검증과 독립 기준을 근거로 통합 반영할 수 있다.

## 접수 및 해결 범위

- 원 PR [#10534](https://github.com/edwardkim/rhwp/pull/10534), anthem82, head `fb7b21fd7eab4988515d77e5ead9864fa54304f3`.
- #9172의 각주, 미주, 자동 번호, 머리말, 수식, 책갈피, 글자 겹치기, 감추기 8종 변환과 Studio 사전 거르개.
- 메모·꼬리말과 나머지 필드는 #9172의 미완료 부분이다.

## 실제 붙여넣기와 저장

원 PR의 `s14-controls.json`에서 메모 시작·끝 표식만 제거한 모델을 실제 Studio ClipboardEvent로 입력했다. HTML 폴백 표식은 들어오지 않았고 원 모델의 본문과 개체가 붙었다. 메모를 보존한 원 모델에서는 기존 HTML 폴백이 동작했다.

| 제어문자 | 저장·재열기에서 확인한 개수 |
| --- | ---: |
| 각주·미주 | 각 1 |
| 자동 번호 | 2 |
| 머리말·수식·책갈피·글자 겹치기 | 각 1 |
| 표·그림 | 12·1 |
| 감추기 | 독립 1쪽 모델 1, 쪽 번호 감춤 유지 |

HWP와 HWPX 양쪽의 세 번 반복 재열기에서 각각 구조 개수를 확인했다. 원 PR 모델과 독립 감추기 모델의 총 12개 XML 검사 모두 통과했다. HWP는 6·6·6쪽, HWPX는 첫 저장본을 열면 4·4·4쪽이다.

[Studio 실제 붙여넣기](../assets/integration_20261219_10534_10535/pr10534/studio-pasted.png) · [반복 재열기](../assets/integration_20261219_10534_10535/pr10534/repeated-save-results.json) · [제어문자 수](../assets/integration_20261219_10534_10535/pr10534/repeated-control-counts.json).

## 기준판의 기존 문제

새 제어문자 8종의 참조를 제거한 공통 모델을 기준판과 후보에 각각 넣어 비교했다. 최초 6쪽과 HWPX 재열기 4쪽 차이는 양쪽에 동일하게 존재한다. 실제 HWP 인쇄 자동화 거절도 기준판 공통 모델과 후보 모델에서 각각 발생했다. 해당 파일에 대해 무인 반복 요청하지 않았다.

같은 실제 후보 HWPX를 데스크톱 한컴 2020 Hancom PDF로 인쇄하면 4쪽이며, 기준판과 후보의 Native 및 fresh WASM 각각 4쪽 PNG는 모두 바이트 단위로 같다. 최저 raw는 Native 88.48%, WASM 88.51%로 양쪽의 기존 조판 차이를 확인했다. 이 출력을 98% 시각 검증 통과로 기록하지 않는다. 이 PR은 8종 제어문자 변환을 추가하며 그 내용과 형식의 보존을 검증했다.

- [기존 차이의 기준판 대조](../assets/integration_20261219_10534_10535/pr10534/existing-behavior.json).
- [한컴 2020 Print 영수증](../assets/integration_20261219_10534_10535/pr10534/mcp-print-receipt.json).
- [동일 입력과 실제 저장본](../assets/integration_20261219_10534_10535/pr10534/saved/).

## Merge 후 contributor PR comment 계획

원 head와 8종 변환 검토 결과를 한국어 존댓말로 안내한다. 통합 PR과 merge SHA, 실제 Studio 붙여넣기 및 12개 반복 저장 검사, 동일 입력의 Native/WASM PNG 동등성, #9172의 부분 해결을 명시한다. 실제 후보 HWPX 인쇄 1쪽의 [Native review](../assets/integration_20261219_10534_10535/pr10534/native/review_001.png)·[overlay](../assets/integration_20261219_10534_10535/pr10534/native/overlay_001.png), [WASM review](../assets/integration_20261219_10534_10535/pr10534/wasm/review_001.png)·[overlay](../assets/integration_20261219_10534_10535/pr10534/wasm/overlay_001.png)를 merge SHA raw 이미지로 표시한다. [동일 입력 전쪽 대조](../assets/integration_20261219_10534_10535/pr10534/same-input-visual-comparison.json). 두 backend의 기존 최저값과 나머지 이슈 범위를 함께 설명하고 #9172는 유지한다.

## 공통 검증 증적

[최종 검증 기록](../assets/integration_20261219_10534_10535/local-validation.json) · [보호 전쪽 5,264쪽 하락 0쪽](../assets/integration_20261219_10534_10535/protected-validation.json) · [기여자 공통 8조건](../assets/integration_20261219_10534_10535/contributor-gate.json).

#10538 리베이스 후 동일한 기능과 실제 출력의 보존을 확인했다. [최신 검증 및 증적 재사용 근거](../assets/integration_20261219_10534_10535/rebase-10538.md).
