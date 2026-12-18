# PR #10484 리뷰 — fix: 칸 안 쪽 번호 위치·인쇄 EPS 생략·칸 기준 그림 상대 크기 (#10455, #10456, #10460)

## 최종 판정

**메인터너 보정 후 수용 가능 — 원 PR의 해결 범위 로컬 검증 완료.**

## 접수 정보

- 원 PR [#10484](https://github.com/edwardkim/rhwp/pull/10484), @planet6897, devel, reviewer jangster77.
- 원 head `265fb3ba3c24dcdb93e56c1831673ede84e7dc51`. 기준 devel `86920b7ac43a241b458f7e28ed1918a5f7d51b8d`. 통합 렌더러 빌드 `a0f4d057589ef417c1a04108672a6f0d4440414c`.
- 관련 이슈 Closes #10455, #10456, #10460.
- 원 커밋 → 누적 적용 커밋:
  - `1e4c4c096b1c6d484daa3e22efc623505936ba96` → `420c97a094ff53e44b597e3aab8b9fe4dbdc459e` (메인터너 충돌 해소)
  - `265fb3ba3c24dcdb93e56c1831673ede84e7dc51` → `f00db80da03906e9682a073a87895e20ff2d37b5`

## 변경과 검토 범위

칸 안 쪽 번호 숨김, 인쇄에서 생략되는 EPS, 셀 기준 상대 크기를 분리한다.

## 검증 입력과 결과

원본 252쪽과 독립 한컴 2020 진단 Print를 추가 확보했다. 발췌본 p110·p177의 고친 1쪽 Native·fresh WASM 100.00% 및 앞쪽 로마 숫자 제거 관계를 확인했다. 동일 조건 원 head와 282쪽 두 backend PNG가 모두 일치했다. #10482와 column_resume.rs의 충돌에서 두 상태 필드를 함께 보존했다.

- 회귀 모듈 `issue_10455_cell_page_number_print`. 전체 최소 글꼴 nextest 및 Native Skia 검사 통과.
- [체리픽 증거](../assets/integration-9685-open-prs/cherry-pick.json).
- [충돌 분석](../assets/integration-9685-open-prs/conflict-analysis.md).
- [원본 252쪽 진단 Print 영수증](../assets/integration-9685-open-prs/cheonan-full-print-diagnostic-receipt.json).

### 전쪽 시각 검증

| 입력 | 쪽수 | 후보 Native 최저 | 후보 fresh WASM 최저 | 원 head 동일 조건 |
| --- | ---: | ---: | ---: | --- |
| [cheonan-waste-plan-p1-22](../assets/integration-9685-open-prs/claims/10484/cheonan-waste-plan-p1-22/verification.json) | 24 | 94.28% | 94.20% | 동일 PNG 48쪽, 하락 0 |
| [cheonan-waste-plan-p110](../assets/integration-9685-open-prs/claims/10484/cheonan-waste-plan-p110/verification.json) | 3 | 99.82% | 99.82% | 동일 PNG 6쪽, 하락 0 |
| [cheonan-waste-plan-p177](../assets/integration-9685-open-prs/claims/10484/cheonan-waste-plan-p177/verification.json) | 3 | 99.82% | 99.82% | 동일 PNG 6쪽, 하락 0 |
| [cheonan-waste-plan-full-252p](../assets/integration-9685-open-prs/claims/10484/cheonan-waste-plan-full-252p/verification.json) | 252 | 92.88% | 92.88% | 동일 PNG 504쪽, 하락 0 |

[동일 조건 원 head 비교](../assets/integration-9685-open-prs/original-head-comparison.json) · [후보·입력 및 글꼴 공급 증적](../assets/integration-9685-open-prs/claims/).


**native 1쪽**

![review](../assets/integration-9685-open-prs/claims/10484/cheonan-waste-plan-p110/native/review-001.png)
![overlay](../assets/integration-9685-open-prs/claims/10484/cheonan-waste-plan-p110/native/overlay-001.png)

[raw](../assets/integration-9685-open-prs/claims/10484/cheonan-waste-plan-p110/native/raw-001.png) · [한컴 PDF PNG](../assets/integration-9685-open-prs/claims/10484/cheonan-waste-plan-p110/native/pdf-001.png) · [전쪽 TSV](../assets/integration-9685-open-prs/claims/10484/cheonan-waste-plan-p110/native/candidate.tsv)

**wasm 1쪽**

![review](../assets/integration-9685-open-prs/claims/10484/cheonan-waste-plan-p110/wasm/review-001.png)
![overlay](../assets/integration-9685-open-prs/claims/10484/cheonan-waste-plan-p110/wasm/overlay-001.png)

[raw](../assets/integration-9685-open-prs/claims/10484/cheonan-waste-plan-p110/wasm/raw-001.png) · [한컴 PDF PNG](../assets/integration-9685-open-prs/claims/10484/cheonan-waste-plan-p110/wasm/pdf-001.png) · [전쪽 TSV](../assets/integration-9685-open-prs/claims/10484/cheonan-waste-plan-p110/wasm/candidate.tsv)

남은 98% 미만 쪽은 원 PR에서 기재한 기존 목차 인쇄 겹침, 그림·패턴·차트 차이 및 희소 발췌 24쪽 꼬리말 차이다. 실제 전체 원본 24쪽은 99.85/99.86%이고, 원 head와 후보 전쪽이 일치했다. 전체 252쪽의 MCP 영수증은 스크립트 비활성화 전처리가 있는 진단용 기준이며 원 PR의 별도 Print 발췌본은 유지한다.

## 공통 검사

- `Summary [ 486.893s] 15500 tests run: 15500 passed (1 slow), 43 skipped`. Native Skia, fmt, root/WASM/workspace Clippy, workspace build 및 검사 수집 계약 통과.
- 조판 영향 통합 후보의 정본 보호 Native·fresh WASM 24종씩 총 5,264쪽 하락 0, 기여자 공통 8건 통과. 새 샘플 16종의 별도 보안 검사도 통과.
- 원래 시각 검증 후 추가된 #10494 공개 Rust API 보정 세 제품 파일은 표 크기 편집 경로에 한정된다. 기존 렌더 출력 및 보호문서 증적을 재사용하며 `d4e543a0cb` 보정 후 전체 회귀를 다시 실행했다.
- GitHub CI 및 병합은 통합 PR에서 확인한다.

[최종 로컬 검사 기록](../assets/integration-9685-open-prs/final-local-validation.json)
