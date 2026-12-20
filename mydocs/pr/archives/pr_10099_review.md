# PR #10099 검토

최종 판정 **승인**

- [원 PR #10099](https://github.com/edwardkim/rhwp/pull/10099)는 `taiki-e/install-action`을 v2.90.13에서 v2.90.14로 올린다. 메인테이너 `edwardkim`의 리뷰어 지정은 2026-12-09 01:05:00 KST에 확인했다.
- 원 커밋은 `656e34b58ce3b554ddfa01c8f8083a23c989dc88`, 검토 기준 `devel`은 `4b1fd7c080c90345c9d8de64bc00a434eb50f53c`다. 로컬 병합 시뮬레이션의 트리 `256c13c3f05c75c592611b488585eeeb6daa3568`는 두 커밋을 부모로 둔 GitHub 병합 후보 `a6345d367ef5adc6bed33015378749b86a9369be`의 트리와 같다.
- `build-nextest-archives.yml`과 `run-nextest-archives.yml`에서 액션 고정 SHA와 버전 주석을 각각 한 줄 바꾼다. 두 단계의 `tool` 입력은 `nextest`다. v2.90.14 태그는 새 고정값 `b5eb9569a29786d1a546d194cfecdb4cb75a3814`를 가리킨다. 업스트림 비교에서 `action.yml`, `main.sh`, `manifests/cargo-nextest.json`의 Git blob SHA가 두 버전에서 각각 같다. [업스트림 변경](https://github.com/taiki-e/install-action/compare/v2.90.13...v2.90.14)

## 검증

- 최신 `devel`의 병합 후보에서 아카이브·workflow 계약 81건, CI 영향 정책·Controller 계약 111건, 변경한 두 YAML의 `actionlint`와 `git diff --check`를 통과했다.
- 원 head CI의 1차 실행에서 기본 기능 아카이브 A–E 빌드 및 실행 작업 10건이 모두 성공했다. Native Skia는 APT 설치 시간 초과가 발생했고, 같은 원 head의 두 번째 실행에서 설치·Native Skia·`Build & Test`가 성공했다. [아카이브 실행과 1차 결과](https://github.com/edwardkim/rhwp/actions/runs/48083115506/attempts/1) · [2차 CI 결과](https://github.com/edwardkim/rhwp/actions/runs/48083115506/attempts/2)
- 같은 head의 정책 감사가 GitHub API의 단계 정보 갱신 후 성공했다. CodeQL, Adapter inter-diff 및 Proptest도 통과했다. [최종 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/48100066277/attempts/2)

## 최신 기준 재검증과 병합

- 병합 직전 `devel` `f9949ee9e0ca709ff0865fe134bbd28f0485552c`의 아카이브 체크아웃·캐시 변경을 포함해 재검증했다. 병합 트리 `7fc3435521dabba6b46779b050bc53e2a4ae08c4`에서 두 YAML의 차이는 nextest 설치 액션 고정값뿐이었다. 계약 검사 194건과 `actionlint`, `git diff --check`를 통과했다. 선행 기준의 체크아웃·캐시 변경도 [#10104의 CI](https://github.com/edwardkim/rhwp/actions/runs/48114213722)에서 검증됐다.
- [승인 리뷰](https://github.com/edwardkim/rhwp/pull/10099#pullrequestreview-6250944384)를 게시한 뒤 원 커밋을 [`7f9776ce82856df39748f2e56ac28d640b18e48d`](https://github.com/edwardkim/rhwp/commit/7f9776ce82856df39748f2e56ac28d640b18e48d)로 일반 병합했다. 실제 병합 트리는 로컬 검증 트리와 같다. 연결된 종료 이슈는 없다.
- workflow 변경의 검토 기록은 옵션 2의 문서 전용 후속 PR에 반영한다. 병합 직후 [nextest 실행 시간 갱신](https://github.com/edwardkim/rhwp/actions/runs/48180559610)이 시작됐다.

## Merge 후 contributor PR comment 계획

원 PR에 병합 SHA와 아카이브 A–E, Native Skia, `Build & Test`, 정책 감사 및 최신 기준의 로컬 계약 검사 결과를 게시한다.
