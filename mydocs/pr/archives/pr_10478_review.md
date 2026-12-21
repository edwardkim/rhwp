# PR #10478 리뷰 — 굴림체 선 문자의 전각·반각 폭을 복원해 접수대장 열 경계 정렬 수정 (문서 이슈 #1199)

## 최종 판정

**승인 — 원 PR의 해결 범위 로컬 검증 완료.**

## 접수 정보

- 원 PR [#10478](https://github.com/edwardkim/rhwp/pull/10478), @planet6897, devel, reviewer jangster77.
- 원 head `6517fa7c49caf8616cbab72fb1b9fcbc2ab8a973`. 기준 devel `86920b7ac43a241b458f7e28ed1918a5f7d51b8d`. 통합 렌더러 빌드 `a0f4d057589ef417c1a04108672a6f0d4440414c`.
- 관련 이슈 외부 문서 이슈 #1199 참조.
- 원 커밋 → 누적 적용 커밋:
  - `9568626cd614688e41858543ec9ff0c021cca46e` → `e4b329de358981ebd394e6d1bf7adce38f58550a`
  - `f4070f36faa72cc061f0ec32997ab2f46d9acfa8` → `196a75d9412f9e4e4f43fcf62e18774c5a51ca39`
  - `7b166f00f668f8284d02c0eccd175e78f062c86c` → `cc61e82f9280c058be1b7a05428350d829e2ccce`
  - `6517fa7c49caf8616cbab72fb1b9fcbc2ab8a973` → `8f4fce67b8a75f998692587474c960386bb7d5c9`

## 변경과 검토 범위

굴림체 선 문자의 원래 반각 및 전각 폭을 보존하여 접수대장 열 경계를 복원한다.

## 검증 입력과 결과

Native·fresh WASM의 접수대장 전체 1쪽 100.00%.

- 회귀 모듈 `docs_1199_venue_register`. 전체 최소 글꼴 nextest 및 Native Skia 검사 통과.
- [체리픽 증거](../assets/integration-9685-open-prs/cherry-pick.json).

### 전쪽 시각 검증

| 입력 | 쪽수 | 후보 Native 최저 | 후보 fresh WASM 최저 | 원 head 동일 조건 |
| --- | ---: | ---: | ---: | --- |
| [venue-register](../assets/integration-9685-open-prs/claims/10478/venue-register/verification.json) | 1 | 100.00% | 100.00% | 원 PR 제출값 대비 하락 0 |

[동일 조건 원 head 비교](../assets/integration-9685-open-prs/original-head-comparison.json) · [후보·입력 및 글꼴 공급 증적](../assets/integration-9685-open-prs/claims/).


**native 1쪽**

![review](../assets/integration-9685-open-prs/claims/10478/venue-register/native/review-001.png)
![overlay](../assets/integration-9685-open-prs/claims/10478/venue-register/native/overlay-001.png)

[raw](../assets/integration-9685-open-prs/claims/10478/venue-register/native/raw-001.png) · [한컴 PDF PNG](../assets/integration-9685-open-prs/claims/10478/venue-register/native/pdf-001.png) · [전쪽 TSV](../assets/integration-9685-open-prs/claims/10478/venue-register/native/candidate.tsv)

**wasm 1쪽**

![review](../assets/integration-9685-open-prs/claims/10478/venue-register/wasm/review-001.png)
![overlay](../assets/integration-9685-open-prs/claims/10478/venue-register/wasm/overlay-001.png)

[raw](../assets/integration-9685-open-prs/claims/10478/venue-register/wasm/raw-001.png) · [한컴 PDF PNG](../assets/integration-9685-open-prs/claims/10478/venue-register/wasm/pdf-001.png) · [전쪽 TSV](../assets/integration-9685-open-prs/claims/10478/venue-register/wasm/candidate.tsv)

## 공통 검사

- `Summary [ 486.893s] 15500 tests run: 15500 passed (1 slow), 43 skipped`. Native Skia, fmt, root/WASM/workspace Clippy, workspace build 및 검사 수집 계약 통과.
- 조판 영향 통합 후보의 정본 보호 Native·fresh WASM 24종씩 총 5,264쪽 하락 0, 기여자 공통 8건 통과. 새 샘플 16종의 별도 보안 검사도 통과.
- 원래 시각 검증 후 추가된 #10494 공개 Rust API 보정 세 제품 파일은 표 크기 편집 경로에 한정된다. 기존 렌더 출력 및 보호문서 증적을 재사용하며 `d4e543a0cb` 보정 후 전체 회귀를 다시 실행했다.
- GitHub CI 및 병합은 통합 PR에서 확인한다.

[최종 로컬 검사 기록](../assets/integration-9685-open-prs/final-local-validation.json)
