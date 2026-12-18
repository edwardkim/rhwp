# PR #10489 리뷰 — fix(layout): 저장 줄이 있는 문단의 글자처럼 취급 표를 양수 세로 오프셋으로 밀지 않음 (#10465)

## 최종 판정

**승인 — 원 PR의 해결 범위 로컬 검증 완료.**

## 접수 정보

- 원 PR [#10489](https://github.com/edwardkim/rhwp/pull/10489), @johndoekim, devel, reviewer jangster77.
- 원 head `596b5cb5fcee25c6d7bfa9ee79290a492250c7d1`. 기준 devel `86920b7ac43a241b458f7e28ed1918a5f7d51b8d`. 통합 렌더러 빌드 `a0f4d057589ef417c1a04108672a6f0d4440414c`.
- 관련 이슈 Closes #10465.
- 원 커밋 → 누적 적용 커밋:
  - `6d7a0b01dacb5544c00a75d23d8a4f5218dd6d9e` → `c763d507bdd52ba989956a0ea3b0c06d64a1730e`
  - `5c84469d2cf13a31d5b781a5149b3dfd815779c8` → `a2ae81886d1260ddbbd8a5550102e2a694bcf3ad`
  - `4c1094ede38713d1a98d762183fb41bc0f7a0cb1` → `edea5900fdcc3500ae79f462ce1d328ae0d98694`
  - `596b5cb5fcee25c6d7bfa9ee79290a492250c7d1` → `b05055f3d972f7892cc966252a678089c55159cf`

## 변경과 검토 범위

저장 줄을 가진 글자처럼 취급 표의 양수 세로 오프셋에서 표 줄을 앞 본문으로 중복 출력하지 않는다.

## 검증 입력과 결과

2022 제출 비공식 기준은 실제 한컴 2024 Print 2종으로 재산출했다. Native·fresh WASM 모두 100.00%.

- 회귀 모듈 `issue_10465_tac_table_stored_line_offset`. 전체 최소 글꼴 nextest 및 Native Skia 검사 통과.
- [체리픽 증거](../assets/integration-9685-open-prs/cherry-pick.json).
- [실제 한컴 2024 Print 영수증](../assets/integration-9685-open-prs/print-receipts.json).

### 전쪽 시각 검증

| 입력 | 쪽수 | 후보 Native 최저 | 후보 fresh WASM 최저 | 원 head 동일 조건 |
| --- | ---: | ---: | ---: | --- |
| [tac-table-text-host-offset-0](../assets/integration-9685-open-prs/claims/10489/tac-table-text-host-offset-0/verification.json) | 1 | 100.00% | 100.00% | 원 PR 제출값 대비 하락 0 |
| [tac-table-text-host-offset-206](../assets/integration-9685-open-prs/claims/10489/tac-table-text-host-offset-206/verification.json) | 1 | 100.00% | 100.00% | 원 PR 제출값 대비 하락 0 |

[동일 조건 원 head 비교](../assets/integration-9685-open-prs/original-head-comparison.json) · [후보·입력 및 글꼴 공급 증적](../assets/integration-9685-open-prs/claims/).


**native 1쪽**

![review](../assets/integration-9685-open-prs/claims/10489/tac-table-text-host-offset-206/native/review-001.png)
![overlay](../assets/integration-9685-open-prs/claims/10489/tac-table-text-host-offset-206/native/overlay-001.png)

[raw](../assets/integration-9685-open-prs/claims/10489/tac-table-text-host-offset-206/native/raw-001.png) · [한컴 PDF PNG](../assets/integration-9685-open-prs/claims/10489/tac-table-text-host-offset-206/native/pdf-001.png) · [전쪽 TSV](../assets/integration-9685-open-prs/claims/10489/tac-table-text-host-offset-206/native/candidate.tsv)

**wasm 1쪽**

![review](../assets/integration-9685-open-prs/claims/10489/tac-table-text-host-offset-206/wasm/review-001.png)
![overlay](../assets/integration-9685-open-prs/claims/10489/tac-table-text-host-offset-206/wasm/overlay-001.png)

[raw](../assets/integration-9685-open-prs/claims/10489/tac-table-text-host-offset-206/wasm/raw-001.png) · [한컴 PDF PNG](../assets/integration-9685-open-prs/claims/10489/tac-table-text-host-offset-206/wasm/pdf-001.png) · [전쪽 TSV](../assets/integration-9685-open-prs/claims/10489/tac-table-text-host-offset-206/wasm/candidate.tsv)

## 공통 검사

- `Summary [ 486.893s] 15500 tests run: 15500 passed (1 slow), 43 skipped`. Native Skia, fmt, root/WASM/workspace Clippy, workspace build 및 검사 수집 계약 통과.
- 조판 영향 통합 후보의 정본 보호 Native·fresh WASM 24종씩 총 5,264쪽 하락 0, 기여자 공통 8건 통과. 새 샘플 16종의 별도 보안 검사도 통과.
- 원래 시각 검증 후 추가된 #10494 공개 Rust API 보정 세 제품 파일은 표 크기 편집 경로에 한정된다. 기존 렌더 출력 및 보호문서 증적을 재사용하며 `d4e543a0cb` 보정 후 전체 회귀를 다시 실행했다.
- GitHub CI 및 병합은 통합 PR에서 확인한다.

[최종 로컬 검사 기록](../assets/integration-9685-open-prs/final-local-validation.json)
