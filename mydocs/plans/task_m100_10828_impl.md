# Gym 운영 종료와 독립 도구 분리 계획

2026년 12월 25일 · Issue: [#10828](https://github.com/edwardkim/rhwp/issues/10828) · 담당자 `edwardkim` · 브랜치 `task/10828-retire-gym`

## 결정과 경계

과제 출제·채점·리더보드·튜토리얼 및 Gym 전용 CI의 유지보수를 종료한다. CLI 성능 비교는 독립 도구로
남긴다. 기존 MCP 주소는 오프라인으로 종료 사실과 과거 자료의 위치만 안내한다. 설치본·과거 릴리스·Git 이력,
사용자 제출물과 다른 도구의 회귀 자료는 보존한다.

- 작업 기준은 `upstream/devel`의 `dd02c9d02b92115294c81d1a57dc735cced24d2e`다.
  승격 대조에 사용한 `main`은 `915ddb6e8aebd2ff147a14e280b38646f4939141`이다.
  16시 26분(한국 시간)에 열린 PR 6건의 변경 경로에서 Gym 구현·워크플로·배정 도구와의 직접 중복을 찾지 못했다.
- [#6916](https://github.com/edwardkim/rhwp/issues/6916)과 [PR #6930](https://github.com/edwardkim/rhwp/pull/6930)
  (병합 `2e35f99838b492436ab407fc2af1124286fb490e`)은 Gym 없이 제품을 빌드하는 경로를 마련했다.
  [당시 실측](../report/archives/task_m100_6916_report.md)과 [CLI 경계 조사](../report/archives/task_m100_7001_report.md)에 따라
  `explore`, `scaffold`, `replay`, `audit` 등 과제가 사용하던 제품 명령을 유지한다.
- [#10231 측정](../report/task_m100_10231_report.md)에서 사용한 성능 비교기는
  [PR #10285](https://github.com/edwardkim/rhwp/pull/10285)의 [12월 보정](https://github.com/edwardkim/rhwp/commit/72e49044b72362057e3ad4b6c8c1badbc1d1ccb1)을 보존한다.
  [#6684](https://github.com/edwardkim/rhwp/issues/6684)는 튜토리얼의 품질 개선 요청이다. 이 작업의 병합 전에는 열어 둔다.

## 사전 대조

| 대상 | 확인한 사실 | 구현 시 지킬 조건 |
|---|---|---|
| Git 추적 파일 | `gym/`에 2,138개, 내용 합계 4,029,327바이트 | 이동·제거한 파일의 목록과 잔여 참조를 대조한다. |
| 로컬 제출물 | 기본 작업 공간의 `gym/submissions/`에 무시된 파일 4,473개가 있다. 무시 규칙은 `gym/.gitignore`에서 온다. | 추적 파일만 전용 작업 트리에서 정리한다. 제출물과 로컬 키 등을 읽거나 이동·삭제하지 않는다. |
| 독립 성능 비교 | `test_gym_competitive_bench*.py` 3개, 162건 통과 | 모듈과 검사 경로를 옮겨 기존 기능과 결과 형식을 보존한다. |
| 에이전트 CI | 기준 18건 통과. 동일 입력에서 `gym/`만 제외하면 하위 사례 포함 10건 실패 | 표준 문서 참조 1건, 부서 자산 1건, 부서별 배정 6건, 프레임 2건을 실제 대체 경로로 재검증한다. |
| Actions | `main`과 `devel` 모두 필수 상태 검사는 `Build & Test`다. [12월 6일 수동 실행](https://github.com/edwardkim/rhwp/actions/runs/47632524162)은 계약 검사만 실행했고 [12월 20일 PR 실행](https://github.com/edwardkim/rhwp/actions/runs/50639909760)도 있었다. | 전용 워크플로의 실행을 종료하고 일반 필수 검사를 보존한다. |

에이전트 대조는 `tools/adoption_spine.py`, `tools/agent_dispatch.py`, `tools/frame_guard.py`와
세 테스트가 읽는 파일을 두 임시 경로에 동일하게 준비하고 한쪽에서만 `gym/`을 제외했다.
기준 작업 트리에서도 같은 18건을 실행했다. 아래 명령은 각각의 입력 루트에서 실행한다.

```bash
python3 -m unittest scripts.tests.test_adoption_spine scripts.tests.test_agent_org scripts.tests.test_agent_frame
```

## 구현 순서

1. **사용자 자료와 독립 도구를 먼저 보호한다.** 기존 Gym의 로컬 전용 규칙을 루트 `.gitignore`의
   `/gym/` 아래로 한정해 보존한다. 제출물·키·초대 파일·임시 보고서에 대한 `git check-ignore -v`와
   일반 소스 파일이 숨겨지지 않는 대조 검사를 추가한다. `gym/tools/competitive_bench.py`를
   `tools/competitive_bench.py`로 옮기고 저장소 루트 계산, 세 테스트의 모듈 경로, 사용 예와 보고서
   재생성 명령을 갱신한다. 기존 JSON 종류·버전·과거 결과 읽기와 release 빌드 선택은 유지한다.
   일반 CI에서 이동 후의 검사 3개를 한 번씩 실행하는지 확인한다.
2. **Gym 밖의 소비 경로를 먼저 전환한다.** 에이전트 표준의 양쪽 목록, 프레임과 부서표, 배정기,
   희소 체크아웃 안내에서 Gym 등록을 해제한다. 일반 6개 부서는 실제 입문 자료·명령에, 서비스 2개는
   작업 증빙·운영 가이드에 연결한다. 기존 부서 ID와 승급 기준을 보존한다. 배정 응답에서 폐기한 과제와
   프로필을 제공할 수 없으면 기존 키에 `null`을 반환하고 사용 가능한 안내를 표시한다. 없는 경로,
   무효 부서, 검사 없는 등록을 거부하는 대조군을 유지한다.
3. **MCP와 문서 안내를 전환한다.** `rhwp://docs/gym`의 URI·이름·제목·MIME과 목록 및 읽기 응답 구조를
   보존한다. 제품이 포함하는 `mydocs/manual/gym_optional_tool.md`의 본문과 리소스 설명은 종료 안내로 바꾼다.
   이전 안내는 위 기준 커밋에 고정한다. 실행 중 파일 탐색이나 다운로드를 추가하지 않는다.
   `llms.txt`, 문서 지도, 운영·배포 매뉴얼과 현행 명령 예를 정리한다. 과거 보고서는 당시의 판정을
   유지하고 끊어질 링크만 커밋에 고정한다. 과거 명칭과 범위 제외 문구를 일괄 치환하지 않는다.
4. **전용 구현과 CI를 함께 정리한다.** 이동한 비교기를 제외한 추적 Gym 파일, 전용 Python 검사와 합성 증적,
   전용 속성 및 `.github/workflows/gym-release-gate.yml`을 제거한다. CI 분류기와 workflow 계약을 함께
   바꾼다. #4586의 변환 확장자 거부 검사, #3587 양식·샘플·독립 PDF, 차트 편집 E2E 등 제품 회귀는 보존한다.
   전용 채점 검사가 제품 동작까지 확인하면 먼저 독립 회귀로 옮긴다. 경로 변경은 삭제·추가를 분리해 집계한다.

## 승격 검증과 복구

[승격 사전 검사](../manual/github_operations.md#76-workflow-promotion-preflight)에서 전용 YAML만 삭제한
가상 후보를 대상으로 실행 목록을 비우고 대조했다. 변경 목록이 11개에서 12개로 늘었고 삭제한 YAML은
`deleted`와 `executable`로 분류돼 `missing-run`이 추가됐다. 정책 키까지 지우면 `missing-workflow-policy`도
추가된다. 삭제는 `permissions`에 영향을 주므로 예외로 넘기지 않는다.

- 최초 승격에서 해당 경로의 삭제와 삭제 전 SHA-256
  `21e1bacfce2d8f68967c912757c217e9db9eb579d61df30c105d43fb7c3eb2af`를 대조한다.
  `scripts/workflow_promotion_policy.json`의 기존 공용 CI 증적 연결 방식을 사용한다. 경로 재등장,
  다른 파일의 삭제, 다른 이전 해시에는 이 연결을 적용하지 않는다. 첫 승격 뒤 양쪽 브랜치에 파일이
  없으면 전환용 정책을 제거할 수 있도록 기준을 기록한다.
- 기존 `scripts/run-workflow-contracts.py`의 자동 수집 경로에서 전용 워크플로와 실행 참조가 사라졌는지
  검사한다. 같은 후보 SHA로 실행한 수동 CI의 `CI preflight`, `Lint (fmt, clippy, WASM check)`,
  `Build & Test` 성공을 요구한다. 삭제 항목 하나를 분리한 모의 대조에서는 세 작업의 성공을 수용하고,
  실행 누락·Lint 누락·다른 SHA·다른 해시·다른 이벤트·다른 실행자 6개를 모두 거부했다.
  실제 원격 승격은 실행하지 않았다.
- 같은 시점의 실제 기준과 모의 후보 모두 `actions/cache/restore@v6`, `actions/cache/save@v6`에 대해
  고정되지 않은 참조를 보고했다. 이 기존 승격 문제는 별도로 추적하고 이번 변경으로 검사를 완화하지 않는다.
- 워크플로와 실행 정책 변경은 O3 절차로 검토한다. 저장소 설정, 권한, 비밀값, 수동 실행, 게시 채널은
  변경하지 않는다. 문제가 생기면 전환 커밋과 제거 커밋을 역순으로 되돌린 후보에서 동일 검사를 거친다.
  로컬 제출물·키는 복구 대상에 넣지 않는다.

## 제출 전 완료 조건

- Gym 없는 작업 트리와 사용자 제출물이 존재하는 조건을 각각 확인한다. 8개 부서의 실제 배정,
  표준·프레임 검사, 독립 비교기 단위 검사와 공개 입력 1건의 release 실행 및 JSON 재렌더링을 확인한다.
- MCP 초기화·목록·읽기·미등록 주소 오류를 빈 작업 디렉터리에서 확인한다. 포함 문서와 crates.io 패키지 목록,
  두 advisory의 희소 체크아웃, 패키지 소스 빌드도 대조한다. [로컬 검증 4.3](../manual/pr_review/local_validation.md#43-변경-범위별-기본-검증)에 따라
  Rust lint 묶음과 격리 글꼴 환경의 집중 및 전체 `release-test`를 실행한다.
- Python·Node 워크플로 계약, YAML·actionlint, CI 변경 분류, 승격 inventory와 모의 증거 검증을 실행한다.
  삭제된 테스트를 대체한 검사 목록과 실제 실행 건수를 대조한다. 문서 링크·메타데이터 및
  `git diff --check`에서 새 오류가 없어야 한다. 최신 기준과 열린 PR의 변경 경로를 재확인한다.
- 다음 단계는 로컬 구현 승인이다. 실제 push·PR·병합은 최종 변경과 검증 결과를 보고한 뒤 별도로 진행한다.
  승인 후에는 [CI 변경의 별도 기록 절차](../manual/pr_review/post_merge.md#711-ci-변경-pr은-옵션-2로-후속-기록)를 따른다.
  병합과 실행 시간 자료 게시 결과를 확인한 뒤 #10828 완료와 #6684의 추진 중단 사유를 각각 기록한다.
