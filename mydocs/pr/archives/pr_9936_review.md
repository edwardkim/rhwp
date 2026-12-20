# PR #9936 검토 — Archive A 첫 checkout에서 리뷰 PNG 제외

## 최종 판정

**승인**

[원 PR #9936](https://github.com/edwardkim/rhwp/pull/9936) · postmelee · 원 head `7f3b604bc0c0d398e8ec3b88c5c1615e806b7df9`.
Archive B의 캐시 저장 변경 뒤 `1ac101726f`에 충돌 없이 적용했다. 기준은 `4b1fd7c080)이다.

## 주장과 검증

- `lib` 대상 첫 checkout에만 non-cone sparse 패턴 `/*`와 `!/mydocs/pr/assets/**/*.png`가 적용된다.
  실제 로컬 Git 테스트에서 해당 PNG만 skip-worktree로 표시됐고 같은 트리의 HWP와 그 경로 바깥 PNG가 남았다.
  현재 통합 후보의 경로를 셌을 때 해당 범위의 PNG 36,684개와 보존되는 HWP·HWPX 1,069개를 확인했다.
- B~E는 기존 checkout을 사용한다. Archive A에 기존 검사 명령과 테스트 건수 집계가 보존된다.
  관련 workflow 2개의 `actionlint`, archive 테스트 27건과 Node 계약 58건이 통과했다.
- 최종 원 head의 전체·선택 checkout 계측에서 양쪽 Archive A가 3,797건 통과, 12건 스킵으로 일치했다.
  이전 x86_64 checkout 시간 측정은 별도 커밋의 관측값으로 구분했다. 제품·문서 렌더링 비교는 비해당이다.
  [원 PR의 계측 자료](https://github.com/postmelee/rhwp/tree/50f422c8c677b253069f259296ffbea4811cb13f/verification/archive-a-9934)

[실제 Git sparse 패턴 증적](../assets/integration_20261208_gtk_canvas_ci/ci/archive-a-sparse-git.txt) ·
[통합 후보의 workflow 계약 검사](../assets/integration_20261208_gtk_canvas_ci/ci/workflow-validation.json)

## Merge 후 contributor PR comment 계획

Archive A의 checkout 비용을 줄여 주셔서 감사합니다. 통합 후보에서 리뷰 PNG만 제외하고 HWP와 다른 경로의
PNG가 보존되는 것을 실제 Git으로 확인했습니다. 병합 SHA와 CI를 원 PR 및 해결 이슈 #9934에 연결합니다.
