# PR #11186 검토 — 수정: HWP 새 번호 지정이 제목 표 옆에 공백을 만드는 문제 (#9566)

## 최종 판정

**메인터너 보정 후 수용 가능 — 아래 검토 범위 검증 완료.** 새 번호 뒤 공백과 병합 칸이 다음 표에 미치는 영향을 반영했다. 실제 환경에서 원본 글꼴의 굵기와 선형 채우기의 물리 좌표도 바로잡았다.

보정 담당은 jangster77이다. 보정 커밋 [`20c5e523c2`](https://github.com/edwardkim/rhwp/commit/20c5e523c266b9de622e0a1324558464712c04cd), [`451e0348d2`](https://github.com/edwardkim/rhwp/commit/451e0348d24cb6b35f9cdb8634b10cd375d394ee), [`35b0f34cac`](https://github.com/edwardkim/rhwp/commit/35b0f34caca00995b9dc395c6b18919a16d2d049), [`416fa26c51`](https://github.com/edwardkim/rhwp/commit/416fa26c51b36a741b781598b8faad5e76ba85b8), [`e9bbb0bdfd`](https://github.com/edwardkim/rhwp/commit/e9bbb0bdfd0dbb625f9ddd84dd444385779edd3e)을 포함한 통합판에 한해 판정했다.

원 PR의 CI는 성공했다. GitHub가 보고한 병합 상태는 `MERGEABLE`이다. [통합 검증](../assets/integration_11148_11193_20261230/README.md)의 코드 `c28c1d7b6e39602f3fee9d26159624b674c04126`를 기준으로 검토했다. 통합 PR의 원격 CI와 병합은 별도 절차다.

## 접수 정보

- [원 PR #11186](https://github.com/edwardkim/rhwp/pull/11186) · @seo-rii · `devel` · 검토자 jangster77
- 원본 `d402920bc752046df8becd9d248a9acbd62df3dc` · 기준 `b0540a9e58e4acf35e74bce091184591ba80a75b`
- 적용 커밋 `10071fc919ff`, `84a31a52709c`, `425b2024c0cc` · 직접 인쇄 대조 빌드 `bfdf013f1f71a48d81718813d0cf9177e6183cec`
- 참조 [#9566](https://github.com/edwardkim/rhwp/issues/9566)

## 변경과 검토 범위

새 번호와 자동 번호를 구분한다. 실제 공백이 없는 제목 표를 편집하고 재저장한 뒤의 쪽 나눔을 실제 공백이 있는 과거 저장본과 대조한다.

공백이 없는 새 번호만 수정하면 이미 공백을 포함해 저장한 조직도에서 제목이 한 줄 밀린다. 공백을 지우지 않고 표와 각각 한 줄을 차지하도록 했다. 병합 칸을 다시 조판한 높이를 다음 표 시작 위치에 반영하고 원본과의 이동량을 검사한다.

## 검증 입력과 결과

검사 파일

- [auto_number_after_control.rs](../../../tests/cases/auto_number_after_control.rs)

| 입력 | 한컴 인쇄본 | 쪽수 |
|---|---|---:|
| [105-edited-no-phantom.hwpx](../../../mydocs/pr/assets/issue_9566/new-number/inputs/105-edited-no-phantom.hwpx) | [105-edited-no-phantom-hwpx-2020.pdf](../../../mydocs/pr/assets/issue_9566/new-number/print-2020/105-edited-no-phantom-hwpx-2020.pdf) | 2 |
| [105-edited-print.hwpx](../../../mydocs/pr/assets/issue_9566/new-number/inputs/105-edited-print.hwpx) | [105-edited-print-hwpx-2020.pdf](../../../mydocs/pr/assets/issue_9566/new-number/print-2020/105-edited-print-hwpx-2020.pdf) | 2 |
| [122-cell11-bottom-no-phantom.hwpx](../../../mydocs/pr/assets/issue_9566/new-number/inputs/122-cell11-bottom-no-phantom.hwpx) | [122-cell11-bottom-no-phantom-hwpx-2020.pdf](../../../mydocs/pr/assets/issue_9566/new-number/print-2020/122-cell11-bottom-no-phantom-hwpx-2020.pdf) | 2 |
| [122-cell11-bottom-print.hwpx](../../../mydocs/pr/assets/issue_9566/new-number/inputs/122-cell11-bottom-print.hwpx) | [122-cell11-bottom-print-hwpx-2020.pdf](../../../mydocs/pr/assets/issue_9566/new-number/print-2020/122-cell11-bottom-print-hwpx-2020.pdf) | 3 |
| [122-cell11-top-no-phantom.hwpx](../../../mydocs/pr/assets/issue_9566/new-number/inputs/122-cell11-top-no-phantom.hwpx) | [122-cell11-top-no-phantom-hwpx-2020.pdf](../../../mydocs/pr/assets/issue_9566/new-number/print-2020/122-cell11-top-no-phantom-hwpx-2020.pdf) | 2 |
| [122-cell11-top-print.hwpx](../../../mydocs/pr/assets/issue_9566/new-number/inputs/122-cell11-top-print.hwpx) | [122-cell11-top-print-hwpx-2020.pdf](../../../mydocs/pr/assets/issue_9566/new-number/print-2020/122-cell11-top-print-hwpx-2020.pdf) | 3 |
| [122-cell88-bottom-no-phantom.hwpx](../../../mydocs/pr/assets/issue_9566/new-number/inputs/122-cell88-bottom-no-phantom.hwpx) | [122-cell88-bottom-no-phantom-hwpx-2020.pdf](../../../mydocs/pr/assets/issue_9566/new-number/print-2020/122-cell88-bottom-no-phantom-hwpx-2020.pdf) | 2 |
| [122-cell88-bottom-print.hwpx](../../../mydocs/pr/assets/issue_9566/new-number/inputs/122-cell88-bottom-print.hwpx) | [122-cell88-bottom-print-hwpx-2020.pdf](../../../mydocs/pr/assets/issue_9566/new-number/print-2020/122-cell88-bottom-print-hwpx-2020.pdf) | 3 |
| [122-cell88-top-no-phantom.hwpx](../../../mydocs/pr/assets/issue_9566/new-number/inputs/122-cell88-top-no-phantom.hwpx) | [122-cell88-top-no-phantom-hwpx-2020.pdf](../../../mydocs/pr/assets/issue_9566/new-number/print-2020/122-cell88-top-no-phantom-hwpx-2020.pdf) | 2 |
| [122-cell88-top-print.hwpx](../../../mydocs/pr/assets/issue_9566/new-number/inputs/122-cell88-top-print.hwpx) | [122-cell88-top-print-hwpx-2020.pdf](../../../mydocs/pr/assets/issue_9566/new-number/print-2020/122-cell88-top-print-hwpx-2020.pdf) | 3 |
| [122-nested-narrow-no-phantom.hwpx](../../../mydocs/pr/assets/issue_9566/new-number/inputs/122-nested-narrow-no-phantom.hwpx) | [122-nested-narrow-no-phantom-hwpx-2020.pdf](../../../mydocs/pr/assets/issue_9566/new-number/print-2020/122-nested-narrow-no-phantom-hwpx-2020.pdf) | 3 |
| [122-nested-narrow-print.hwpx](../../../mydocs/pr/assets/issue_9566/new-number/inputs/122-nested-narrow-print.hwpx) | [122-nested-narrow-print-hwpx-2020.pdf](../../../mydocs/pr/assets/issue_9566/new-number/print-2020/122-nested-narrow-print-hwpx-2020.pdf) | 3 |
| [122-nested-wide-no-phantom.hwpx](../../../mydocs/pr/assets/issue_9566/new-number/inputs/122-nested-wide-no-phantom.hwpx) | [122-nested-wide-no-phantom-hwpx-2020.pdf](../../../mydocs/pr/assets/issue_9566/new-number/print-2020/122-nested-wide-no-phantom-hwpx-2020.pdf) | 3 |
| [122-nested-wide-print.hwpx](../../../mydocs/pr/assets/issue_9566/new-number/inputs/122-nested-wide-print.hwpx) | [122-nested-wide-print-hwpx-2020.pdf](../../../mydocs/pr/assets/issue_9566/new-number/print-2020/122-nested-wide-print-hwpx-2020.pdf) | 3 |
| [base-body.hwp](../../../mydocs/pr/assets/issue_9566/new-number/inputs/base-body.hwp) | [base-body-hwp-2020.pdf](../../../mydocs/pr/assets/issue_9566/new-number/print-2020/base-body-hwp-2020.pdf) | 2 |
| [base-body.hwpx](../../../mydocs/pr/assets/issue_9566/new-number/inputs/base-body.hwpx) | [base-body-hwpx-2020.pdf](../../../mydocs/pr/assets/issue_9566/new-number/print-2020/base-body-hwpx-2020.pdf) | 2 |
| [base-cell11-bottom.hwpx](../../../mydocs/pr/assets/issue_9566/new-number/inputs/base-cell11-bottom.hwpx) | [base-cell11-bottom-hwpx-2020.pdf](../../../mydocs/pr/assets/issue_9566/new-number/print-2020/base-cell11-bottom-hwpx-2020.pdf) | 3 |
| [base-cell11-top.hwp](../../../mydocs/pr/assets/issue_9566/new-number/inputs/base-cell11-top.hwp) | [base-cell11-top-hwp-2020.pdf](../../../mydocs/pr/assets/issue_9566/new-number/print-2020/base-cell11-top-hwp-2020.pdf) | 3 |
| [base-cell11-top.hwpx](../../../mydocs/pr/assets/issue_9566/new-number/inputs/base-cell11-top.hwpx) | [base-cell11-top-hwpx-2020.pdf](../../../mydocs/pr/assets/issue_9566/new-number/print-2020/base-cell11-top-hwpx-2020.pdf) | 3 |
| [base-cell88-bottom.hwpx](../../../mydocs/pr/assets/issue_9566/new-number/inputs/base-cell88-bottom.hwpx) | [base-cell88-bottom-hwpx-2020.pdf](../../../mydocs/pr/assets/issue_9566/new-number/print-2020/base-cell88-bottom-hwpx-2020.pdf) | 3 |
| [base-cell88-top.hwpx](../../../mydocs/pr/assets/issue_9566/new-number/inputs/base-cell88-top.hwpx) | [base-cell88-top-hwpx-2020.pdf](../../../mydocs/pr/assets/issue_9566/new-number/print-2020/base-cell88-top-hwpx-2020.pdf) | 3 |
| [candidate-body.hwp](../../../mydocs/pr/assets/issue_9566/new-number/inputs/candidate-body.hwp) | [candidate-body-hwp-2020.pdf](../../../mydocs/pr/assets/issue_9566/new-number/print-2020/candidate-body-hwp-2020.pdf) | 2 |
| [candidate-body.hwpx](../../../mydocs/pr/assets/issue_9566/new-number/inputs/candidate-body.hwpx) | [candidate-body-hwpx-2020.pdf](../../../mydocs/pr/assets/issue_9566/new-number/print-2020/candidate-body-hwpx-2020.pdf) | 2 |
| [candidate-cell11-bottom.hwpx](../../../mydocs/pr/assets/issue_9566/new-number/inputs/candidate-cell11-bottom.hwpx) | [candidate-cell11-bottom-hwpx-2020.pdf](../../../mydocs/pr/assets/issue_9566/new-number/print-2020/candidate-cell11-bottom-hwpx-2020.pdf) | 2 |
| [candidate-cell11-top.hwp](../../../mydocs/pr/assets/issue_9566/new-number/inputs/candidate-cell11-top.hwp) | [candidate-cell11-top-hwp-2020.pdf](../../../mydocs/pr/assets/issue_9566/new-number/print-2020/candidate-cell11-top-hwp-2020.pdf) | 2 |
| [candidate-cell11-top.hwpx](../../../mydocs/pr/assets/issue_9566/new-number/inputs/candidate-cell11-top.hwpx) | [candidate-cell11-top-hwpx-2020.pdf](../../../mydocs/pr/assets/issue_9566/new-number/print-2020/candidate-cell11-top-hwpx-2020.pdf) | 2 |
| [candidate-cell88-bottom.hwpx](../../../mydocs/pr/assets/issue_9566/new-number/inputs/candidate-cell88-bottom.hwpx) | [candidate-cell88-bottom-hwpx-2020.pdf](../../../mydocs/pr/assets/issue_9566/new-number/print-2020/candidate-cell88-bottom-hwpx-2020.pdf) | 2 |
| [candidate-cell88-top.hwpx](../../../mydocs/pr/assets/issue_9566/new-number/inputs/candidate-cell88-top.hwpx) | [candidate-cell88-top-hwpx-2020.pdf](../../../mydocs/pr/assets/issue_9566/new-number/print-2020/candidate-cell88-top-hwpx-2020.pdf) | 2 |
| [multi-table-001.hwp](../../../samples/multi-table-001.hwp) | [multi-table-001-2020.pdf](../../../pdf/issue9566/multi-table-001-2020.pdf) | 2 |

[입력·PDF 해시](../assets/integration_11148_11193_20261230/inputs.tsv) · [전쪽 수치](../assets/integration_11148_11193_20261230/scores.tsv) · [원 PR 대조](../assets/integration_11148_11193_20261230/recheck.tsv) · [검증 글꼴](../assets/integration_11148_11193_20261230/fonts.tsv)

| 문서 | 대표 쪽 | Native 최저 | fresh WASM 최저 |
|---|---:|---:|---:|
| 105-edited-no-phantom-hwpx-2020 | 2 | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-105-edited-no-phantom-hwpx-2020/native/review_001.png) | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-105-edited-no-phantom-hwpx-2020/wasm/review_001.png) |
| 105-edited-print-hwpx-2020 | 2 | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-105-edited-print-hwpx-2020/native/review_001.png) | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-105-edited-print-hwpx-2020/wasm/review_001.png) |
| 122-cell11-bottom-no-phantom-hwpx-2020 | 2 | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-122-cell11-bottom-no-phantom-hwpx-2020/native/review_001.png) | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-122-cell11-bottom-no-phantom-hwpx-2020/wasm/review_001.png) |
| 122-cell11-bottom-print-hwpx-2020 | 2 | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-122-cell11-bottom-print-hwpx-2020/native/review_001.png) | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-122-cell11-bottom-print-hwpx-2020/wasm/review_001.png) |
| 122-cell11-top-no-phantom-hwpx-2020 | 2 | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-122-cell11-top-no-phantom-hwpx-2020/native/review_001.png) | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-122-cell11-top-no-phantom-hwpx-2020/wasm/review_001.png) |
| 122-cell11-top-print-hwpx-2020 | 2 | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-122-cell11-top-print-hwpx-2020/native/review_001.png) | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-122-cell11-top-print-hwpx-2020/wasm/review_001.png) |
| 122-cell88-bottom-no-phantom-hwpx-2020 | 2 | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-122-cell88-bottom-no-phantom-hwpx-2020/native/review_001.png) | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-122-cell88-bottom-no-phantom-hwpx-2020/wasm/review_001.png) |
| 122-cell88-bottom-print-hwpx-2020 | 2 | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-122-cell88-bottom-print-hwpx-2020/native/review_001.png) | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-122-cell88-bottom-print-hwpx-2020/wasm/review_001.png) |
| 122-cell88-top-no-phantom-hwpx-2020 | 2 | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-122-cell88-top-no-phantom-hwpx-2020/native/review_001.png) | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-122-cell88-top-no-phantom-hwpx-2020/wasm/review_001.png) |
| 122-cell88-top-print-hwpx-2020 | 2 | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-122-cell88-top-print-hwpx-2020/native/review_001.png) | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-122-cell88-top-print-hwpx-2020/wasm/review_001.png) |
| 122-nested-narrow-no-phantom-hwpx-2020 | 2 | [99.37% (3쪽)](../assets/integration_11148_11193_20261230/cases/11186-122-nested-narrow-no-phantom-hwpx-2020/native/review_003.png) | [99.41% (3쪽)](../assets/integration_11148_11193_20261230/cases/11186-122-nested-narrow-no-phantom-hwpx-2020/wasm/review_003.png) |
| 122-nested-narrow-print-hwpx-2020 | 2 | [99.37% (3쪽)](../assets/integration_11148_11193_20261230/cases/11186-122-nested-narrow-print-hwpx-2020/native/review_003.png) | [99.41% (3쪽)](../assets/integration_11148_11193_20261230/cases/11186-122-nested-narrow-print-hwpx-2020/wasm/review_003.png) |
| 122-nested-wide-no-phantom-hwpx-2020 | 2 | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-122-nested-wide-no-phantom-hwpx-2020/native/review_001.png) | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-122-nested-wide-no-phantom-hwpx-2020/wasm/review_001.png) |
| 122-nested-wide-print-hwpx-2020 | 2 | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-122-nested-wide-print-hwpx-2020/native/review_001.png) | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-122-nested-wide-print-hwpx-2020/wasm/review_001.png) |
| base-body-hwp-2020 | 2 | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-base-body-hwp-2020/native/review_001.png) | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-base-body-hwp-2020/wasm/review_001.png) |
| base-body-hwpx-2020 | 2 | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-base-body-hwpx-2020/native/review_001.png) | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-base-body-hwpx-2020/wasm/review_001.png) |
| base-cell11-bottom-hwpx-2020 | 2 | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-base-cell11-bottom-hwpx-2020/native/review_001.png) | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-base-cell11-bottom-hwpx-2020/wasm/review_001.png) |
| base-cell11-top-hwp-2020 | 2 | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-base-cell11-top-hwp-2020/native/review_001.png) | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-base-cell11-top-hwp-2020/wasm/review_001.png) |
| base-cell11-top-hwpx-2020 | 2 | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-base-cell11-top-hwpx-2020/native/review_001.png) | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-base-cell11-top-hwpx-2020/wasm/review_001.png) |
| base-cell88-bottom-hwpx-2020 | 2 | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-base-cell88-bottom-hwpx-2020/native/review_001.png) | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-base-cell88-bottom-hwpx-2020/wasm/review_001.png) |
| base-cell88-top-hwpx-2020 | 2 | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-base-cell88-top-hwpx-2020/native/review_001.png) | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-base-cell88-top-hwpx-2020/wasm/review_001.png) |
| candidate-body-hwp-2020 | 2 | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-candidate-body-hwp-2020/native/review_001.png) | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-candidate-body-hwp-2020/wasm/review_001.png) |
| candidate-body-hwpx-2020 | 2 | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-candidate-body-hwpx-2020/native/review_001.png) | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-candidate-body-hwpx-2020/wasm/review_001.png) |
| candidate-cell11-bottom-hwpx-2020 | 2 | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-candidate-cell11-bottom-hwpx-2020/native/review_001.png) | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-candidate-cell11-bottom-hwpx-2020/wasm/review_001.png) |
| candidate-cell11-top-hwp-2020 | 2 | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-candidate-cell11-top-hwp-2020/native/review_001.png) | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-candidate-cell11-top-hwp-2020/wasm/review_001.png) |
| candidate-cell11-top-hwpx-2020 | 2 | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-candidate-cell11-top-hwpx-2020/native/review_001.png) | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-candidate-cell11-top-hwpx-2020/wasm/review_001.png) |
| candidate-cell88-bottom-hwpx-2020 | 2 | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-candidate-cell88-bottom-hwpx-2020/native/review_001.png) | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-candidate-cell88-bottom-hwpx-2020/wasm/review_001.png) |
| candidate-cell88-top-hwpx-2020 | 2 | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-candidate-cell88-top-hwpx-2020/native/review_001.png) | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-candidate-cell88-top-hwpx-2020/wasm/review_001.png) |
| original | 2 | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-original/native/review_001.png) | [99.75% (1쪽)](../assets/integration_11148_11193_20261230/cases/11186-original/wasm/review_001.png) |

인쇄 대조 빌드는 `bfdf013f1f71a48d81718813d0cf9177e6183cec`, Studio의 CanvasKit 준비 보정 빌드는 `e9bbb0bdfd0dbb625f9ddd84dd444385779edd3e`이다.

## 시각 증적과 남은 차이

[조직도 제목과 그러데이션](../../tech/investigations/integration_11148_11193_20261230/studio-linear.md)을 별도로 검증했다. [인쇄 조건별 결과](../assets/integration_11148_11193_20261230/studio-print.tsv)에서 기본 설정과 대조 설정을 구별했다.

[편집·재저장 대조](../../tech/investigations/integration_11148_11193_20261230/11186.md)에서 실제 공백, 새 번호와 자동 번호의 차이를 확인했다.

기준판의 [쪽수 불일치](../assets/integration_11148_11193_20261230/base-page-counts.tsv)는 쪽별 점수와 따로 기록했다. 기준판에 없는 쪽은 점수를 비워 두고 양쪽에 있는 쪽만 하락 집계에 포함했다. 통합 후보는 인쇄본의 모든 쪽을 대조했다.

- Native 71쪽 중 최저 99.37%는 `11186-122-nested-narrow-no-phantom-hwpx-2020` 3쪽이다. 동일 기준판 대비 하락 0쪽, 2%p 초과 하락 0쪽.
- fresh WASM 71쪽 중 최저 99.41%는 `11186-122-nested-narrow-no-phantom-hwpx-2020` 3쪽이다. 동일 기준판 대비 하락 0쪽, 2%p 초과 하락 0쪽.

## Merge 후 contributor PR comment 계획

[전쪽 판정](../assets/integration_11148_11193_20261230/scores.tsv)과 위 표의 문서별 대표 쪽을 원 PR 주장과 연결한다. 두 출력 경로의 비교·겹침 그림을 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_11148_11193_20261230/cases/<문서>/<경로>/overlay_NNN.png` 형식으로 고정한다. 병합 뒤 파일 접근을 확인하고 직접 판독한 결과를 `--body-file`로 게시한 뒤 API로 다시 읽어 확인한다.
