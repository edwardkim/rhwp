# PR #10670 리뷰 — fix(renderer): 반각 문자 추정 폭의 진단 출처 분류 (#4962)

## 최종 판정

**승인.** 반각 추정 폭의 진단 집계 수정과 실제 폭 계산 보존을 확인했다. 공통 CI 성공 후 수용한다.

Node 커버리지 계약 11건 통과, 조건부 1건 SKIP, Rust 공개 font metric coverage 테스트 8건 통과. 글꼴이 존재하고 문자가 없을 때는 glyph 결측으로, 글꼴 자체가 없을 때는 font 결측으로 분류해 진단 집계에 포함한다. actual width/paint 결정은 변경하지 않는다. 통합 후보 보호 Native 및 fresh WASM 전 5264쪽은 공식 표시값과 모두 일치했다. 별도 제품 보정은 필요하지 않았다.

## 접수와 적용 범위

[원 PR #10670](https://github.com/edwardkim/rhwp/pull/10670), seo-rii, 원 head `c593a8229d81ebedb1b2337d0ec9fe3e213515d7`. 기준 devel `05615001a3d4bd24b3fab6f28410cd028850627c`. 원 저자의 커밋을 순서대로 충돌 없이 적용했다. 최종 통합 제품 SHA `d62de3650feb17665c3a0b93ce4d9656017f2ee5`.

[공통 보호 검증](../assets/issues-oldest-batch21-20261223/protected-validation.json).

## Merge 후 contributor PR comment 계획

[통합 PR #10673](https://github.com/edwardkim/rhwp/pull/10673), 병합 SHA `9c0c76ff4864dd0030b2510c521905598521af0d` 및 [통합 리뷰](pr_10673_review.md)의 실제 최종 CI를 연결한다. 승인·Node 계약 11건, Rust 8건 및 진단 출처 분류를 기록한다. [공통 보호 검증](../assets/issues-oldest-batch21-20261223/protected-validation.json)의 양 backend 5,264쪽 하락 0으로 폭·paint 보존을 확인했다. 원 PR의 기준은 진단 집계 계약이다. 원 기여 코드는 추가 메인터너 제품 보정 없이 수용했다. 지정 리뷰어가 Comment 리뷰 제출 후 대기 리뷰 요청이 빈 상태임을 확인하고 원 PR을 종료한다.
