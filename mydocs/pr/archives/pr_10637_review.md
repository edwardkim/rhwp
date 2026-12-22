# PR #10637 리뷰 — HWPX RowBreak 표 쪽 끝 걸침 칸 닫힘

## 최종 판정

**메인터너 보정 후 승인.** 로컬 공통 검증 및 최종 리베이스 증적을 확인했다.

## 접수 정보

| 항목 | 값 |
|---|---|
| 원 PR·작성자 | [#10637](https://github.com/edwardkim/rhwp/pull/10637) / planet6897 |
| 원 head | `c83cb323c5f35d1278cb334d349d965eaec2b27e` |
| 최신 기준 | `962a25fa1499cf9fce808042050c692f27bca713` |
| 검토 브랜치 | `review/integration-20261222-batch17` |
| 리뷰어 | jangster77 |

| 원 커밋 | 체리픽 커밋 |
|---|---|
| `ff5e5f0f744e8b88bd3615e4b8091feddd546f0c` | `e93f83c16737e9499c3bc6b3afbff79ac2cbf3a4` |
| `9ca58b7cf8e3dab236b3b3077a1cdf32c198d6f0` | `ab418d5a1a01edaeec75af26892e21e65f50e2f4` |
| `c83cb323c5f35d1278cb334d349d965eaec2b27e` | `bf775df1b24897f08e0bb97c6bd5b27fb0fec0b4` |

## 변경 검토와 증적

원 PR의 72→71쪽 닫힘과 반례 조건을 수용했다. 같은 Mac에서 원 head와 통합 후보를 직접 전쪽 대조한 결과 원 head 97.06%, 통합 후보 99.70%/99.72%(Native/fresh WASM)이다. 30·33·34쪽의 기호 전진 차이는 원본 글꼴 슬롯 및 한컴 PDF의 U+22C5 1em 전진에서 원인을 확인하여 보정했다. 동일 환경 원 head보다 낮아진 Native 쪽은 0이다. 작성자 환경의 Native 표시 최저는 99.71%이었다.

[원인 및 전쪽 TSV](../assets/issues-oldest-batch17-20261222/10637-dot-operator.md) · [Native 58쪽](../assets/issues-oldest-batch17-20261222/10637/native/overlay_058.png) · [WASM 59쪽](../assets/issues-oldest-batch17-20261222/10637/wasm/overlay_059.png) · [보정 Native 34쪽](../assets/issues-oldest-batch17-20261222/10637/native/overlay_034.png) · [보정 WASM 34쪽](../assets/issues-oldest-batch17-20261222/10637/wasm/overlay_034.png)

## 최종 공통 검증

최종 기준 `02f7c52404c486d5f1e96bf14dac6257ca424ff4`에서 29개 커밋의 patch가 전부 동일하고 제품·회귀 소스의 변경이 없음을 확인했다. [리베이스 및 검증 내역](../assets/issues-oldest-batch17-20261222/final-rebase-validation.json).

[통합 검증](../assets/issues-oldest-batch17-20261222/README.md)에 검증 head·결과 및 CI 상태를 기록한다.

## Merge 후 contributor PR comment 계획

원 head `c83cb323c5f35d1278cb334d349d965eaec2b27e`의 반영 범위와 개별 검증 결과, 실제 메인터너 보정의 원인 및 대조 자료를 최종 병합 SHA에 고정하여 연결한다. 통합 PR의 CI 및 후속처리 기록을 연결하고 원 PR의 리뷰·종료를 확인한다.
