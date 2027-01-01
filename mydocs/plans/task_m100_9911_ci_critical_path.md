# #9911 PR 전체 검사 대기 시간 단축 실험

`task/9911-ci-critical-path`에서 [운영 절차](../manual/github_operations.md)의 O3 검증을 적용한다.
[PR #11332](https://github.com/edwardkim/rhwp/pull/11332)는 프런트엔드가 빨라졌지만
Rust CodeQL과 Archive D·E가 늦어져 전체 검사가 29분 56초 걸렸다.
현재 기준과 제품 소스가 같은 [#11333의 전체 실행](https://github.com/edwardkim/rhwp/actions/runs/53157981525)은
정책 게시까지 35분 16초가 걸렸다. 작업 구성이 다른 AppKit은 따로 집계한다.

## 변경 범위

1. [#11331의 대기 정책](task_m100_9911_render_wasm_wait.md)과
   [#11332의 표준 WASM 빌드](task_m100_9911_release_archive.md)를 함께 적용한다.
   동일 PR의 입력과 해시를 검증하고, 공유가 불가능하면 기존 독립 빌드를 수행한다.
2. PR의 Rust CodeQL 분석 작업에서 리뷰 자료인 `mydocs/pr/assets/` 아래 PNG만 체크아웃에서 제외한다.
   네 언어와 규칙, 추출 대상 소스, 분석 및 업로드와 PR 이외의 전체 체크아웃을 유지한다.
3. Archive B의 CLI 동시 빌드를 C·D·E의 `release-test`에도 적용한다.
   대상 배정과 nextest 목록·실행, CLI 확인, 건수 대조와 실패 전파를 유지한다.
   통합·Native 빌드의 경과 시간과 CPU 시간을 로그에서 구분한다.

## 확인과 채택

- workflow와 셸 계약 검사를 실행한다. 대상 파일과 제외 파일을 실제 Git으로 대조한다.
  기존 이벤트와 필수 검사, 권한과 신뢰 경계, 표준 러너, 캐시 저장 및 증적 보존 조건을 유지한다.
- PR의 CI·CodeQL·Render Diff 중 첫 실행 생성부터 같은 head의 CI Impact Policy 성공까지 측정한다.
  대기와 누적 러너 시간, 체크아웃·분석·빌드·테스트를 분리한다. 테스트 목록·건너뜀, 브라우저 산출물,
  화면·PDF 결과, CodeQL 쿼리와 경고를 비교한다. 대상 배정과 러너 차이는 따로 기록한다.
- 전체 대기 약 3분 이상 단축을 일차 목표로 삼는다. 한 번의 실행으로 장기 분포를 판정하지 않는다.
  검증이 달라지거나 비용 대비 효과가 불분명하면 기존 구성을 유지한다. 반영 후 문제가 확인되면
  통합 PR의 병합 커밋을 첫 부모 기준으로 되돌려 기존 경로를 복원한다.
