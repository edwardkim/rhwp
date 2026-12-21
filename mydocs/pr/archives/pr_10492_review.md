# PR #10492 리뷰 — 강제 줄 나눔 문단의 높이와 오른쪽 정렬 인라인 표의 말미 공백 처리 수정 (문서 이슈 #1198)

## 최종 판정

**승인 — 원 PR의 해결 범위 로컬 검증 완료.**

## 접수 정보

- 원 PR [#10492](https://github.com/edwardkim/rhwp/pull/10492), @planet6897, devel, reviewer jangster77.
- 원 head `290e45d623ac0a13718ac63b6da1981b18f47bc5`. 기준 devel `86920b7ac43a241b458f7e28ed1918a5f7d51b8d`. 통합 렌더러 빌드 `a0f4d057589ef417c1a04108672a6f0d4440414c`.
- 관련 이슈 외부 문서 이슈 #1198 참조.
- 원 커밋 → 누적 적용 커밋:
  - `28777f007e8f17c60f7e290102ba9aeb187a6986` → `fee33e8ca53958cfbb5dcb2d8f07d59d41cf0d44`
  - `335fa4af5728c23adae015e3fc6274a61d5cc0fc` → `38308d24c47dfb11ea975e298e1a451a09e5a0f6`
  - `45ec138017d71aba5c77582e78438f37dd66ac49` → `ee5cab6fde57146776d7962c50495a3ede9e1fe9`
  - `290e45d623ac0a13718ac63b6da1981b18f47bc5` → `0a6ffb6bf7768cc42ae433b6f94363c998f4a1ea`

## 변경과 검토 범위

강제 줄바꿈이 있는 빈 문단의 높이를 보존하고 오른쪽 정렬 인라인 표의 뒤 공백만 정렬 폭에서 제외한다.

## 검증 입력과 결과

원 PDF가 문서 선언 대체 글꼴 한컴바탕을 실제 인쇄했음을 확인했다. 같은 공급 환경에서 Native 6쪽 최저 99.66%. fresh WASM 최저 99.66%. 동일 조건 원 head와 두 backend 전쪽 PNG가 일치했다.

- 회귀 모듈 `docs_1198_fund_forms`. 전체 최소 글꼴 nextest 및 Native Skia 검사 통과.
- [체리픽 증거](../assets/integration-9685-open-prs/cherry-pick.json).
- [한컴바탕 공급 근거](../assets/integration-9685-open-prs/fund-forms-font-cause.md).

### 전쪽 시각 검증

| 입력 | 쪽수 | 후보 Native 최저 | 후보 fresh WASM 최저 | 원 head 동일 조건 |
| --- | ---: | ---: | ---: | --- |
| [fund-forms](../assets/integration-9685-open-prs/claims/10492/fund-forms/verification.json) | 6 | 99.66% | 99.66% | 동일 PNG 12쪽, 하락 0 |

[동일 조건 원 head 비교](../assets/integration-9685-open-prs/original-head-comparison.json) · [후보·입력 및 글꼴 공급 증적](../assets/integration-9685-open-prs/claims/).


**native 2쪽**

![review](../assets/integration-9685-open-prs/claims/10492/fund-forms/native/review-002.png)
![overlay](../assets/integration-9685-open-prs/claims/10492/fund-forms/native/overlay-002.png)

[raw](../assets/integration-9685-open-prs/claims/10492/fund-forms/native/raw-002.png) · [한컴 PDF PNG](../assets/integration-9685-open-prs/claims/10492/fund-forms/native/pdf-002.png) · [전쪽 TSV](../assets/integration-9685-open-prs/claims/10492/fund-forms/native/candidate.tsv)

**wasm 2쪽**

![review](../assets/integration-9685-open-prs/claims/10492/fund-forms/wasm/review-002.png)
![overlay](../assets/integration-9685-open-prs/claims/10492/fund-forms/wasm/overlay-002.png)

[raw](../assets/integration-9685-open-prs/claims/10492/fund-forms/wasm/raw-002.png) · [한컴 PDF PNG](../assets/integration-9685-open-prs/claims/10492/fund-forms/wasm/pdf-002.png) · [전쪽 TSV](../assets/integration-9685-open-prs/claims/10492/fund-forms/wasm/candidate.tsv)

## 공통 검사

- `Summary [ 486.893s] 15500 tests run: 15500 passed (1 slow), 43 skipped`. Native Skia, fmt, root/WASM/workspace Clippy, workspace build 및 검사 수집 계약 통과.
- 조판 영향 통합 후보의 정본 보호 Native·fresh WASM 24종씩 총 5,264쪽 하락 0, 기여자 공통 8건 통과. 새 샘플 16종의 별도 보안 검사도 통과.
- 원래 시각 검증 후 추가된 #10494 공개 Rust API 보정 세 제품 파일은 표 크기 편집 경로에 한정된다. 기존 렌더 출력 및 보호문서 증적을 재사용하며 `d4e543a0cb` 보정 후 전체 회귀를 다시 실행했다.
- GitHub CI 및 병합은 통합 PR에서 확인한다.

[최종 로컬 검사 기록](../assets/integration-9685-open-prs/final-local-validation.json)
