# PR #10490 리뷰 — fix(layout): 쪽을 넘어가는 표의 칸에서 음수 세로 오프셋 자리차지 그림을 0 과 같이 놓음 (#10466)

## 최종 판정

**승인 — 원 PR의 해결 범위 로컬 검증 완료.**

## 접수 정보

- 원 PR [#10490](https://github.com/edwardkim/rhwp/pull/10490), @johndoekim, devel, reviewer jangster77.
- 원 head `1caf1ac32a2fae206b4085ae376935b9e23f6580`. 기준 devel `86920b7ac43a241b458f7e28ed1918a5f7d51b8d`. 통합 렌더러 빌드 `a0f4d057589ef417c1a04108672a6f0d4440414c`.
- 관련 이슈 Closes #10466.
- 원 커밋 → 누적 적용 커밋:
  - `073add252a8041946dfd26e053e0614d14b41f31` → `dd6928f6646d5431e81c5126bfa633d26b73ef3f`
  - `297c2db7155474a9d1922a8a6bbdd3599d0bf767` → `8c18ef76cf7ab9f315be698e428c8f601878cdb1`
  - `b6c1cedd3f979d0bebbcacd97d303f4ec87d61b6` → `674bc6959d2e907b3971704ed3b86d4324e1c4f6`
  - `1caf1ac32a2fae206b4085ae376935b9e23f6580` → `6447861a8a6f1c061645ecbdf1f3eb98c9021439`

## 변경과 검토 범위

쪽을 넘어가는 표 칸의 음수 오프셋 그림을 0과 같이 처리하고 뒤 저장 줄이 띠를 닫도록 한다.

## 검증 입력과 결과

한컴 2024 Print 2종 3쪽을 독립 재산출했고, Native·fresh WASM 전쪽 100.00%.

- 회귀 모듈 `issue_10466_cell_picture_negative_offset`. 전체 최소 글꼴 nextest 및 Native Skia 검사 통과.
- [체리픽 증거](../assets/integration-9685-open-prs/cherry-pick.json).
- [실제 한컴 2024 Print 영수증](../assets/integration-9685-open-prs/print-receipts.json).

### 전쪽 시각 검증

| 입력 | 쪽수 | 후보 Native 최저 | 후보 fresh WASM 최저 | 원 head 동일 조건 |
| --- | ---: | ---: | ---: | --- |
| [cell-picture-negative-offset-one-page-table](../assets/integration-9685-open-prs/claims/10490/cell-picture-negative-offset-one-page-table/verification.json) | 1 | 100.00% | 100.00% | 원 PR 제출값 대비 하락 0 |
| [cell-picture-negative-offset-row-boundary](../assets/integration-9685-open-prs/claims/10490/cell-picture-negative-offset-row-boundary/verification.json) | 2 | 100.00% | 100.00% | 원 PR 제출값 대비 하락 0 |

[동일 조건 원 head 비교](../assets/integration-9685-open-prs/original-head-comparison.json) · [후보·입력 및 글꼴 공급 증적](../assets/integration-9685-open-prs/claims/).


**native 2쪽**

![review](../assets/integration-9685-open-prs/claims/10490/cell-picture-negative-offset-row-boundary/native/review-002.png)
![overlay](../assets/integration-9685-open-prs/claims/10490/cell-picture-negative-offset-row-boundary/native/overlay-002.png)

[raw](../assets/integration-9685-open-prs/claims/10490/cell-picture-negative-offset-row-boundary/native/raw-002.png) · [한컴 PDF PNG](../assets/integration-9685-open-prs/claims/10490/cell-picture-negative-offset-row-boundary/native/pdf-002.png) · [전쪽 TSV](../assets/integration-9685-open-prs/claims/10490/cell-picture-negative-offset-row-boundary/native/candidate.tsv)

**wasm 2쪽**

![review](../assets/integration-9685-open-prs/claims/10490/cell-picture-negative-offset-row-boundary/wasm/review-002.png)
![overlay](../assets/integration-9685-open-prs/claims/10490/cell-picture-negative-offset-row-boundary/wasm/overlay-002.png)

[raw](../assets/integration-9685-open-prs/claims/10490/cell-picture-negative-offset-row-boundary/wasm/raw-002.png) · [한컴 PDF PNG](../assets/integration-9685-open-prs/claims/10490/cell-picture-negative-offset-row-boundary/wasm/pdf-002.png) · [전쪽 TSV](../assets/integration-9685-open-prs/claims/10490/cell-picture-negative-offset-row-boundary/wasm/candidate.tsv)

## 공통 검사

- `Summary [ 486.893s] 15500 tests run: 15500 passed (1 slow), 43 skipped`. Native Skia, fmt, root/WASM/workspace Clippy, workspace build 및 검사 수집 계약 통과.
- 조판 영향 통합 후보의 정본 보호 Native·fresh WASM 24종씩 총 5,264쪽 하락 0, 기여자 공통 8건 통과. 새 샘플 16종의 별도 보안 검사도 통과.
- 원래 시각 검증 후 추가된 #10494 공개 Rust API 보정 세 제품 파일은 표 크기 편집 경로에 한정된다. 기존 렌더 출력 및 보호문서 증적을 재사용하며 `d4e543a0cb` 보정 후 전체 회귀를 다시 실행했다.
- GitHub CI 및 병합은 통합 PR에서 확인한다.

[최종 로컬 검사 기록](../assets/integration-9685-open-prs/final-local-validation.json)
