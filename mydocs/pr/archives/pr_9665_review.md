# PR #9665 검토 · Dependabot 의존성과 GitHub Actions 갱신 18건

## 최종 판정

**승인**

작성자 `jangster77`이 [통합 PR #9665](https://github.com/edwardkim/rhwp/pull/9665)의 제출 커밋 `3576ce53ce0b3573d6031cf3465f8ceff4dbf7a7`를 확인했다. 기준은 `0a9750ae810a9c552e20759e5cbb774016ad4b33`다. 정확한 제출 커밋의 Full CI와 작성자 검토를 거쳐 [devel 병합 `6450ac0b27`](https://github.com/edwardkim/rhwp/commit/6450ac0b271b2cfef1e292f8a332a72de2dbe9a7)을 확인했다. [GitHub 작성자 검토](https://github.com/edwardkim/rhwp/pull/9665#issuecomment-7271551440)

## 통합 범위

- Rust 의존성 8건, npm 의존성 7건, Actions 고정 SHA 갱신 3건을 원본 작성자와 `git cherry-pick -x` 기록을 보존해 적용했다. #9644의 Studio manifest 충돌에서 `@types/chrome` 0.3.8과 `puppeteer-core` 25.19.0을 함께 반영하는 것으로 해결했다. npm 세 프로젝트의 잠금 설치와 각 목표 버전을 다시 확인했다.
- Actions 변경은 CodeQL `init`·`analyze` 4.39.5와 Nextest archive 두 워크플로의 `taiki-e/install-action` 2.90.11 고정 SHA 갱신에 한정된다. 각 SHA를 업스트림 릴리스 태그와 대조했고 변경 워크플로에서 Actionlint와 계약 검사를 실행했다.
- 원본 PR 18건에 `jangster77`을 리뷰어로 지정하고 2026년 11월 30일 15:03 KST에 GitHub API에서 원본 SHA와 함께 확인했다. 봇 원본의 개별 리뷰와 정본 보호 문서 전쪽 검사는 작업지시자 지시에 따라 생략했다. 통합 변경은 의존성과 액션 버전을 갱신하며 조판 구현과 검증 fixture의 변경 파일은 없었다.

[원본 18건의 적용 순서와 전체 SHA](pr_9665_review_impl.md)를 남겼다.

## 로컬 검증

- Rust 잠금 메타데이터, 포맷, Native·WASM·workspace all-target Clippy, 전체 워크스페이스 빌드가 통과했다. 사용자 설치 글꼴을 차단하고 허용된 저장소 테스트용 글꼴을 공급한 macOS에서 전체 `release-test` Nextest 14,320건이 통과했다. 프로필 제외 45건은 별도 집계했다.
- Native Skia 0.158.0 라이브러리 4,035건과 CI 통합 모듈 21개 194건이 통과했다. macOS Metal 빌드, `release-test` Native FFI 서식·삽입·표 크기 조절·실행 취소·다시 실행·HWP/HWPX 재열기 계약이 통과했다.
- macOS 호스트에서 새 `wasm-pack` 결과를 `wasm-opt` 130으로 최적화했다. TypeScript, Studio 프로덕션 빌드와 단위 검사 2,841건, iframe 전송 검사가 통과했다. Chrome 158에서 확장 스모크·다운로드를 확인했다. Firefox 161은 대상 HWP로 자동 뷰어 탭 하나를 열고 두 번 저장한 파일에 편집 내용이 포함됨을 확인했다.
- Anthropic SDK 설정과 인증 모의 검사 20건이 통과했다. 전체 AI 패널 E2E는 최신 devel과 통합 후보에서 각각 93건 통과·1건 실패였다. 두 빌드 모두 인증·스트리밍은 통과했고, 기존 `TC15`의 문단 위 간격은 기대값 13.3px에 대해 동일한 26.7px를 반환했다. 비교는 동일한 Chrome과 각각의 새 WASM 및 잠금 설치로 수행했다.
- Actionlint, Python 워크플로 계약 60건, Node CI 정책 53건 및 최신 devel 병합 시뮬레이션을 통과했다.

## 제출 커밋의 GitHub Actions

| 검사 | 결과 |
| --- | --- |
| [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46367868424/job/141689264516) | 성공 |
| [Native Skia tests](https://github.com/edwardkim/rhwp/actions/runs/46367868424/job/141677870900) | 성공 |
| [Frontend package gates](https://github.com/edwardkim/rhwp/actions/runs/46367868424/job/141677870911) | 성공 |
| [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/46367868323) | 성공 |
| [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/46367868437) | 성공 |
| [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/46367868412) | 성공 |
| [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/46367868354) | 성공 |
| [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/46367868313) | 성공 |
| [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46367868423) | 성공 |

CI 워크플로 변경의 [옵션 2 후속 기록](../../manual/pr_review/post_merge.md#711-ci-변경-pr은-옵션-2로-후속-기록)으로 이 문서와 오늘 작업 기록을 반영한다.
