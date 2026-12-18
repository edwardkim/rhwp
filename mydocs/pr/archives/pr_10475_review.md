# PR #10475 리뷰 — fix(layout): 글자처럼 취급한 전폭 표 뒤의 글이 표 바로 아래에 놓이게 수정

## 최종 판정

**승인 — 원 PR의 해결 범위 로컬 검증 완료.**

## 접수 정보

- 원 PR [#10475](https://github.com/edwardkim/rhwp/pull/10475), @turbobit, devel, reviewer jangster77.
- 원 head `509b27b526d6c9fae0bdcda5971906d5197a7dc5`. 기준 devel `86920b7ac43a241b458f7e28ed1918a5f7d51b8d`. 통합 렌더러 빌드 `a0f4d057589ef417c1a04108672a6f0d4440414c`.
- 관련 이슈 관련 #10204·#10019, 별도 자동 종료 없음.
- 원 커밋 → 누적 적용 커밋:
  - `41fc637084f475daf9a190d6f3d1ebd91f0ed303` → `dc880db3018c373b1ba1c10604ecce2f076f0153`
  - `509b27b526d6c9fae0bdcda5971906d5197a7dc5` → `fa5b54afe84dc05b0ce6a922ccbee57031737594`

## 변경과 검토 범위

전폭 인라인 표 뒤 글줄이 표 바로 아래에 놓이도록 저장 줄의 실제 수용 폭과 높이를 함께 판단한다.

## 검증 입력과 결과

Native·fresh WASM 후보 모두 1쪽 100.00%. base의 표와 뒤 본문 순서가 어긋난 원인을 원 PR의 공통 stored-line 판정으로 해결한다.

- 회귀 모듈 `tac_table_leading_text_line`. 전체 최소 글꼴 nextest 및 Native Skia 검사 통과.
- [체리픽 증거](../assets/integration-9685-open-prs/cherry-pick.json).

### 전쪽 시각 검증

| 입력 | 쪽수 | 후보 Native 최저 | 후보 fresh WASM 최저 | 원 head 동일 조건 |
| --- | ---: | ---: | ---: | --- |
| [tac-table-leading-text](../assets/integration-9685-open-prs/claims/10475/tac-table-leading-text/verification.json) | 1 | 100.00% | 100.00% | 원 PR 제출값 대비 하락 0 |

[동일 조건 원 head 비교](../assets/integration-9685-open-prs/original-head-comparison.json) · [후보·입력 및 글꼴 공급 증적](../assets/integration-9685-open-prs/claims/).


**native 1쪽**

![review](../assets/integration-9685-open-prs/claims/10475/tac-table-leading-text/native/review-001.png)
![overlay](../assets/integration-9685-open-prs/claims/10475/tac-table-leading-text/native/overlay-001.png)

[raw](../assets/integration-9685-open-prs/claims/10475/tac-table-leading-text/native/raw-001.png) · [한컴 PDF PNG](../assets/integration-9685-open-prs/claims/10475/tac-table-leading-text/native/pdf-001.png) · [전쪽 TSV](../assets/integration-9685-open-prs/claims/10475/tac-table-leading-text/native/candidate.tsv)

**wasm 1쪽**

![review](../assets/integration-9685-open-prs/claims/10475/tac-table-leading-text/wasm/review-001.png)
![overlay](../assets/integration-9685-open-prs/claims/10475/tac-table-leading-text/wasm/overlay-001.png)

[raw](../assets/integration-9685-open-prs/claims/10475/tac-table-leading-text/wasm/raw-001.png) · [한컴 PDF PNG](../assets/integration-9685-open-prs/claims/10475/tac-table-leading-text/wasm/pdf-001.png) · [전쪽 TSV](../assets/integration-9685-open-prs/claims/10475/tac-table-leading-text/wasm/candidate.tsv)

## 공통 검사

- `Summary [ 486.893s] 15500 tests run: 15500 passed (1 slow), 43 skipped`. Native Skia, fmt, root/WASM/workspace Clippy, workspace build 및 검사 수집 계약 통과.
- 조판 영향 통합 후보의 정본 보호 Native·fresh WASM 24종씩 총 5,264쪽 하락 0, 기여자 공통 8건 통과. 새 샘플 16종의 별도 보안 검사도 통과.
- 원래 시각 검증 후 추가된 #10494 공개 Rust API 보정 세 제품 파일은 표 크기 편집 경로에 한정된다. 기존 렌더 출력 및 보호문서 증적을 재사용하며 `d4e543a0cb` 보정 후 전체 회귀를 다시 실행했다.
- GitHub CI 및 병합은 통합 PR에서 확인한다.

[최종 로컬 검사 기록](../assets/integration-9685-open-prs/final-local-validation.json)
