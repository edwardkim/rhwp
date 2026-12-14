# PR #10324 리뷰 — 조판: 표가 첫 줄이 아닌 문단의 제어만 담은 꼬리 줄도 줄 상자를 쌓는다 (#10289)

## 최종 판정

**메인터너 보정 후 수용 가능 — #10289 해결 범위와 추가 공개 원본의 표 원점의 로컬 검증 완료.**

통합 PR의 정확한 head에 대한 CI 결과와 병합 기록은 후속 기록에 반영합니다. [통합 검토](../assets/integration_20261214_unassigned/README.md)

## 접수와 적용

- [원 PR](https://github.com/edwardkim/rhwp/pull/10324) · 작성자 `planet6897` · reviewer `jangster77`
- 원 head `2644efd5064ced42100966c8aa138912b198d37d`, 체리픽 순서 16/16, 적용 전 `411063b05407eb0c87051a282538b62cd9dd5178`, 적용 후 `136071543affb5895b190f40db3f002f0628608a`.
- 최종 보정의 시각 검증 코드 `0919eea10a4b8a259889ae7f88af006e17e0ea44`. [적용 커밋](../assets/integration_20261214_unassigned/10324/applied-commits.txt)

## 변경과 검토 범위

표가 첫 줄에 있지 않은 문단에서 제어만 가진 꼬리 줄의 저장 높이를 보존합니다. 표와 본문의 수직 위치 및 제어 줄이 없는 원래 케이스를 대조합니다. 원 PR에서 별도로 확인한 공개 문서 156488812 3쪽의 하락도 함께 검증했습니다.

## 메인터너 보정

표 앞 제어 줄의 중복 높이가 후속 문단 원점을 약 27px 당기는 공개 원본을 확인했습니다. 원본에 저장된 표와 제어 문단의 좌표가 서로 맞는 경우에만 후속 문단의 원점을 복원했습니다. 보정 커밋 `0919eea10a`입니다.

## 검증

검사 항목은 `issue_10289_control_only_tail_line`입니다.

- [독립 인쇄와 저장 원점의 원인 분석](../assets/integration_20261214_unassigned/10324/verification/cause.md)

- [3쪽 원점 보정과 Print 영수증](../assets/integration_20261214_unassigned/10324/verification/closed-anchor-receipt.json)

- [최소 글꼴 환경 집중 회귀](../assets/integration_20261214_unassigned/10324/verification/final-control-tail-regression.log)

### animal_test_reannouncement_control_only_tail

Hwp 2024 13.0.0.564 / Hancom PDF 1.3.0.404 · compat 2024 · 96 DPI. [원본](../../../samples/issue10289/animal_test_reannouncement_control_only_tail.hwp) · [한컴 Print PDF](../../../pdf/issue10289/animal_test_reannouncement_control_only_tail-2024.pdf)

#### Native

전 2쪽의 최저 점수는 98.85%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10324/animal/native/silhouette.tsv)
제출 TSV보다 낮은 쪽 0개를 기록했습니다. [원 PR 제출 TSV](../assets/issue_10289/native/animal_silhouette.tsv)

- 1쪽 [RHWP raw](../assets/integration_20261214_unassigned/10324/animal/native/raw-001.png) · [PDF raster](../assets/integration_20261214_unassigned/10324/animal/native/pdf-001.png) · [review](../assets/integration_20261214_unassigned/10324/animal/native/review-001.png) · [overlay](../assets/integration_20261214_unassigned/10324/animal/native/overlay-001.png)

#### fresh WASM

전 2쪽의 최저 점수는 98.94%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10324/animal/wasm/silhouette.tsv)
제출 TSV보다 낮은 쪽 0개를 기록했습니다. [원 PR 제출 TSV](../assets/issue_10289/wasm/animal_silhouette.tsv)

- 1쪽 [RHWP raw](../assets/integration_20261214_unassigned/10324/animal/wasm/raw-001.png) · [PDF raster](../assets/integration_20261214_unassigned/10324/animal/wasm/pdf-001.png) · [review](../assets/integration_20261214_unassigned/10324/animal/wasm/review-001.png) · [overlay](../assets/integration_20261214_unassigned/10324/animal/wasm/overlay-001.png)

### installment-provider-disclosure

[공정거래위원회 공개 첨부](https://www.korea.kr/news/pressReleaseView.do?newsId=156488812)와 같은 원본의 한컴 2020 Print를 썼습니다. [HWP](../../../samples/issue10289/installment-provider-disclosure.hwp) · [Print PDF](../../../pdf/issue10289/installment-provider-disclosure-2020.pdf)

#### Native

전 17쪽의 최저 점수는 99.50%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10324/installment/native/silhouette.tsv)

- 3쪽 [RHWP raw](../assets/integration_20261214_unassigned/10324/installment/native/raw-003.png) · [PDF raster](../assets/integration_20261214_unassigned/10324/installment/native/pdf-003.png) · [review](../assets/integration_20261214_unassigned/10324/installment/native/review-003.png) · [overlay](../assets/integration_20261214_unassigned/10324/installment/native/overlay-003.png)

#### fresh WASM

전 17쪽의 최저 점수는 99.52%입니다. 전쪽이 98.00% 이상입니다. [전쪽 TSV](../assets/integration_20261214_unassigned/10324/installment/wasm/silhouette.tsv)

- 3쪽 [RHWP raw](../assets/integration_20261214_unassigned/10324/installment/wasm/raw-003.png) · [PDF raster](../assets/integration_20261214_unassigned/10324/installment/wasm/pdf-003.png) · [review](../assets/integration_20261214_unassigned/10324/installment/wasm/review-003.png) · [overlay](../assets/integration_20261214_unassigned/10324/installment/wasm/overlay-003.png)

![3쪽 native overlay](../assets/integration_20261214_unassigned/10324/installment/native/overlay-003.png)

![3쪽 wasm overlay](../assets/integration_20261214_unassigned/10324/installment/wasm/overlay-003.png)

## Merge 후 contributor PR comment 계획

1쪽 제목 표 뒤 제어 꼬리 줄 개선을 반영했습니다. 이어서 공개 원본 3쪽에서 제목 표 사이가 약 27px 좁아지는 원인을 확인해 저장 전진 경계를 메인터너가 보정했습니다.

| 확인 쪽 | 출력 | raw 점수 | 증적 |
| --- | --- | ---: | --- |
| 실험동물법 재입법예고 1쪽 | Native | 98.85% | [raw](../assets/integration_20261214_unassigned/10324/animal/native/raw-001.png) · [pdf](../assets/integration_20261214_unassigned/10324/animal/native/pdf-001.png) · [review](../assets/integration_20261214_unassigned/10324/animal/native/review-001.png) · [overlay](../assets/integration_20261214_unassigned/10324/animal/native/overlay-001.png) |
| 실험동물법 재입법예고 1쪽 | fresh WASM | 98.94% | [raw](../assets/integration_20261214_unassigned/10324/animal/wasm/raw-001.png) · [pdf](../assets/integration_20261214_unassigned/10324/animal/wasm/pdf-001.png) · [review](../assets/integration_20261214_unassigned/10324/animal/wasm/review-001.png) · [overlay](../assets/integration_20261214_unassigned/10324/animal/wasm/overlay-001.png) |
| 할부거래업자 주요정보 공개의 두 연속 표 3쪽 | Native | 99.69% | [raw](../assets/integration_20261214_unassigned/10324/installment/native/raw-003.png) · [pdf](../assets/integration_20261214_unassigned/10324/installment/native/pdf-003.png) · [review](../assets/integration_20261214_unassigned/10324/installment/native/review-003.png) · [overlay](../assets/integration_20261214_unassigned/10324/installment/native/overlay-003.png) |
| 할부거래업자 주요정보 공개의 두 연속 표 3쪽 | fresh WASM | 99.68% | [raw](../assets/integration_20261214_unassigned/10324/installment/wasm/raw-003.png) · [pdf](../assets/integration_20261214_unassigned/10324/installment/wasm/pdf-003.png) · [review](../assets/integration_20261214_unassigned/10324/installment/wasm/review-003.png) · [overlay](../assets/integration_20261214_unassigned/10324/installment/wasm/overlay-003.png) |

## 조판 원칙 준수 검토

| 검토 항목 | 판정 | 확인 근거 |
| --- | --- | --- |
| 제출 전 검증 | 충족 | [통합 검증](../assets/integration_20261214_unassigned/README.md)의 고정한 코드, 최소 글꼴 회귀와 호스트 fresh WASM을 확인했습니다. |
| 선행 분석 | 충족 | 원 head와 적용 커밋, 원 제출 TSV, 검증 절의 독립 Print를 대조했습니다. [devel 대조](../assets/integration_20261214_unassigned/devel-comparison.json) |
| 구현 근거와 일반성 | 충족 | 제어 전용 꼬리 줄의 높이를 보존합니다. 2022 호환 저장 앵커·표·꼬리·다음 문단의 좌표가 이어지는 경우 다음 원점을 복원합니다. |
| 측정·배치 일관성 | 충족 | typeset의 저장 위치에서 tac_reconcile·layout의 높이 및 뒤 문단 배치까지 확인했습니다. |
| 리베이스 반영 PR의 기능 보존 | 비해당 | 고정한 devel 위에 원 PR을 순서대로 적용했습니다. |
| 최종 출력 소비 계약 | 충족 | 검증 절에서 Native와 fresh WASM을 각각 출력하고 raw·PDF·review·overlay를 연결했습니다. |
| 분할·이어받기 계약 | 충족 | 제어 꼬리의 점유, 다음 제목 표와 이후 본문을 대조했습니다. |
| 줄 소속과 점유 높이 | 충족 | 저장좌표 9464 HU와 독립 한컴 2020 Print에서 관측한 둘째 표 위치를 대조했습니다. |
| 사례와 증거의 독립성 | 충족 | 실제 입력을 독립 Hancom PDF 인쇄물과 대조했습니다. 합성·편집 경계는 해당 회귀 모듈에서 검사했습니다. |
| 기준값 변경 | 비해당 | 기존 기준 PDF, 판정 방식과 공식 보호 TSV를 사용했습니다. |
| 회귀 추가·변경의 선행 조건 | 충족 | 검증 절에 연결한 독립 Print 대비 Native와 fresh WASM의 관련 페이지가 98.00% 이상입니다. |
| 90% 통과 후 확대 판독 | 충족 | 해당 쪽의 review·overlay로 원 PR의 경계와 메인터너 보정 부위를 대조했습니다. |
| 주장과 검증 범위 | 충족 | 원 PR 주장, 실제 적용 SHA, 재현 시험과 전쪽 결과를 연결했습니다. |
