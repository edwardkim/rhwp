# PR #10482 리뷰 — 수정: 빈 앵커 자리차지 표의 원점을 저장 줄이 아닌 문단 윗변에서 잰다 (#9817)

## 최종 판정

**승인 — 원 PR의 해결 범위 로컬 검증 완료.**

## 접수 정보

- 원 PR [#10482](https://github.com/edwardkim/rhwp/pull/10482), @planet6897, devel, reviewer jangster77.
- 원 head `f65764ce993f0de493158d689defbb8d639de798`. 기준 devel `86920b7ac43a241b458f7e28ed1918a5f7d51b8d`. 통합 렌더러 빌드 `a0f4d057589ef417c1a04108672a6f0d4440414c`.
- 관련 이슈 Refs #9817, 미해결 원본 3종이 있어 유지.
- 원 커밋 → 누적 적용 커밋:
  - `687c4badb00e6ee0e39764e08f07ae2307814904` → `85746ec962e5c68c25195a11a94e280629f0a39a`
  - `f65764ce993f0de493158d689defbb8d639de798` → `edcc8fe44b7a80712d53ab3581a8f29f6e8ff353`

## 변경과 검토 범위

자리차지 표의 빈 앵커 원점을 문단 윗변으로 복원하고 뒤 문단 전진·쪽 경계를 공유한다.

## 검증 입력과 결과

공개 문서 5종 32쪽 양쪽 경로의 모든 쪽 98% 이상. 원 head의 동일 조건 재출력에서 32쪽 Native·32쪽 fresh WASM의 모든 PNG SHA와 점수가 최종 통합 후보와 일치했다. 원 제출 TSV에 대한 차이는 원 head에서도 동일하게 재현되어 통합 후퇴가 0쪽이다.

- 회귀 모듈 `issue_9817_empty_anchor_box_origin`. 전체 최소 글꼴 nextest 및 Native Skia 검사 통과.
- [체리픽 증거](../assets/integration-9685-open-prs/cherry-pick.json).

- [동일 조건 원 head 대조](../assets/integration-9685-open-prs/claims/10482/same-condition-audit.json).

### 전쪽 시각 검증

| 입력 | 쪽수 | 후보 Native 최저 | 후보 fresh WASM 최저 | 원 head 동일 조건 |
| --- | ---: | ---: | ---: | --- |
| [156488864_bar_exam](../assets/integration-9685-open-prs/claims/10482/156488864_bar_exam/verification.json) | 2 | 99.64% | 99.63% | 동일 PNG 4쪽, 하락 0 |
| [18287769_food_truck_form](../assets/integration-9685-open-prs/claims/10482/18287769_food_truck_form/verification.json) | 2 | 98.86% | 98.85% | 동일 PNG 4쪽, 하락 0 |
| [79536_reason](../assets/integration-9685-open-prs/claims/10482/79536_reason/verification.json) | 2 | 99.53% | 99.53% | 동일 PNG 4쪽, 하락 0 |
| [81734_reason](../assets/integration-9685-open-prs/claims/10482/81734_reason/verification.json) | 5 | 99.66% | 99.66% | 동일 PNG 10쪽, 하락 0 |
| [unmunsan_ch5](../assets/integration-9685-open-prs/claims/10482/unmunsan_ch5/verification.json) | 21 | 98.95% | 98.95% | 동일 PNG 42쪽, 하락 0 |

[동일 조건 원 head 비교](../assets/integration-9685-open-prs/original-head-comparison.json) · [후보·입력 및 글꼴 공급 증적](../assets/integration-9685-open-prs/claims/).


**native 1쪽**

![review](../assets/integration-9685-open-prs/claims/10482/156488864_bar_exam/native/review-001.png)
![overlay](../assets/integration-9685-open-prs/claims/10482/156488864_bar_exam/native/overlay-001.png)

[raw](../assets/integration-9685-open-prs/claims/10482/156488864_bar_exam/native/raw-001.png) · [한컴 PDF PNG](../assets/integration-9685-open-prs/claims/10482/156488864_bar_exam/native/pdf-001.png) · [전쪽 TSV](../assets/integration-9685-open-prs/claims/10482/156488864_bar_exam/native/candidate.tsv)

**wasm 1쪽**

![review](../assets/integration-9685-open-prs/claims/10482/156488864_bar_exam/wasm/review-001.png)
![overlay](../assets/integration-9685-open-prs/claims/10482/156488864_bar_exam/wasm/overlay-001.png)

[raw](../assets/integration-9685-open-prs/claims/10482/156488864_bar_exam/wasm/raw-001.png) · [한컴 PDF PNG](../assets/integration-9685-open-prs/claims/10482/156488864_bar_exam/wasm/pdf-001.png) · [전쪽 TSV](../assets/integration-9685-open-prs/claims/10482/156488864_bar_exam/wasm/candidate.tsv)

## 공통 검사

- `Summary [ 486.893s] 15500 tests run: 15500 passed (1 slow), 43 skipped`. Native Skia, fmt, root/WASM/workspace Clippy, workspace build 및 검사 수집 계약 통과.
- 조판 영향 통합 후보의 정본 보호 Native·fresh WASM 24종씩 총 5,264쪽 하락 0, 기여자 공통 8건 통과. 새 샘플 16종의 별도 보안 검사도 통과.
- 원래 시각 검증 후 추가된 #10494 공개 Rust API 보정 세 제품 파일은 표 크기 편집 경로에 한정된다. 기존 렌더 출력 및 보호문서 증적을 재사용하며 `d4e543a0cb` 보정 후 전체 회귀를 다시 실행했다.
- GitHub CI 및 병합은 통합 PR에서 확인한다.

[최종 로컬 검사 기록](../assets/integration-9685-open-prs/final-local-validation.json)
