# PR #9921 검토 — 신뢰 브랜치에서 수동 Rust 캐시 생성

## 최종 판정

**승인**

[원 PR #9921](https://github.com/edwardkim/rhwp/pull/9921) · postmelee · 원 head `6a658ddf40b3803470f413ce7c80717382afd095`.
체리픽 중복이나 충돌 없이 `a3b3a6db84`에 적용했다. 기준은 `4b1fd7c080)이다.

## 주장과 검증

- `seed_rust_cache`는 기본값이 꺼져 있다. 캐시 저장은 `main` 또는 `devel`에서 명시적으로 수동 실행하고
  `release_grade`가 꺼진 경우에만 열린다. PR의 캐시는 읽기 전용이다.
- 동일한 archive 캐시 키는 A~E가 복원하고 B가 한 번 저장한다. Lint와 Native Skia는 별개 키를 각각 저장한다.
- 통합 후보의 관련 YAML 두 파일에 `actionlint`를 실행했다. archive workflow 테스트 27건과 Node CI 정책 계약
  58건이 통과했다. 제품 출력과 문서 포맷을 바꾸지 않으므로 한컴 Print 비교는 비해당이다.
- 기여자가 동일 tree를 대조한 성공 쌍에는 archive A~E 테스트 이름·결과 14,406건과 Native Skia 268건의 일치가
  기록됐다. 전체 러너 사용량 차이는 11분 45초였다. 이번 통합 검토에서는 실제 캐시 seeding을 호출하거나
  원본 저장소의 러너 시간을 추정하지 않았다. [차가운 캐시 실행](https://github.com/postmelee/rhwp/actions/runs/47539198545) ·
  [복원 실행](https://github.com/postmelee/rhwp/actions/runs/47549151876)

[통합 후보의 workflow 계약 검사](../assets/integration_20261208_gtk_canvas_ci/ci/workflow-validation.json)

## Merge 후 contributor PR comment 계획

수동 회귀 실행에서만 신뢰 브랜치의 캐시를 채울 수 있게 해 주셔서 감사합니다. 통합 후보에서 PR의 읽기 전용
경계와 archive B·Lint·Native Skia 저장 조건을 확인했습니다. 병합 커밋과 CI를 원 PR 및 해결 이슈 #9912에 연결합니다.
