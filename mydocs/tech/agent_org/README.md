---
kind: guide
status: active
canonical: mydocs/tech/agent_org/README.md
last_verified: 2026-12-25
---

# rhwp 에이전트 노동 운영체제 (Agent Workforce OS)

[배치기](../../../tools/agent_dispatch.py)는 [접수 이력서](intake_manifest.schema.json)의
희망 부서와 현재 직급을 읽고 [부서표](departments.json)에서 입문 안내서와 다음 승급 조건을 찾는다.
[부서 계약 검사](../../../scripts/tests/test_agent_org.py)가 부서 ID, 안내서, 명령과 직급의 정합성을 확인한다.

## 접수하는 법

저장소 루트에서 실행한다. Python 3로 부서 안내를 확인할 수 있고, 아래 표의 도움말 명령에는
설치된 `rhwp` CLI가 필요하다.

```bash
python3 tools/agent_dispatch.py --agent newbie
python3 tools/agent_dispatch.py --agent editor --department editing --aws-level AW-L1 --json
echo '{"agent":"reviewer","targetDepartment":"hr"}' | python3 tools/agent_dispatch.py
```

희망 부서를 생략하거나 `any`를 지정하면 접수처로 배치한다. 등록되지 않은 부서 ID와
찾을 수 없는 안내서는 오류로 처리한다. 희소 체크아웃에 필요한 경로는
`python3 tools/sparse_clone_hint.py --task agent-org --json`으로 확인할 수 있다.

## 부서 (departments)

| 부서 | ID | 트랙 | 안내서 | 첫 명령 |
|---|---|---|---|---|
| 접수처 | `reception` | L | [온보딩](../../manual/agent_onboarding.md) | `rhwp capabilities --help` |
| 편집부 | `editing` | E | [문서 편집](../../manual/agent_task_playbook.md) | `rhwp edit --help` |
| 판독부 | `reading` | A·D·F | [메타데이터와 문서 판독](../../manual/cli_commands.md) | `rhwp info --help` |
| 검증부 | `verification` | J | [작업 영수증](../standards/agent_work_standard.md) | `rhwp replay --help` |
| 보안부 | `security` | B | [숨김 텍스트와 주입 신호 검사](../../manual/agent_task_playbook.md) | `rhwp inspect --help` |
| 표준부 | `standards` | I·H | [작업 표준 준수](../standards/agent_work_standard.md) | `rhwp conformance --help` |
| 인사부 | `hr` | K | [작업 증빙과 승급 기준](../standards/agent_work_standard.md) | — |
| 운영부 | `operations` | C·G | [GitHub 운영](../../manual/github_operations.md) | — |

`agentAssignment` 1.0 응답의 `guide`는 저장소 루트 기준 경로다. 일반 부서는
`commands`에 도움말 명령을 담고, 서비스 부서인 인사부와 운영부는 빈 배열을 반환한다.
[Gym 운영 종료](https://github.com/edwardkim/rhwp/issues/10828) 이후 기존
`startTask`와 `profile` 키의 값은 모두 `null`이다.

## 직급과 승급 조건

[에이전트 작업 표준 AWS/1.0](../standards/agent_work_standard.md)의 다섯 단계에 따라
검증된 산출로 승급을 판단한다. 배치기는 이력서에 입력한 직급의 다음 조건을
`promotion`으로 안내한다. 수석은 다음 단계가 없어 값이 `null`이다.

| 직급 | AWS | 승급 조건 |
|---|---|---|
| 지원자 | — | 접수 이력서 제출 |
| 신입 | AW-L1 | `replay --capsule`로 입력·계획·산출의 해시를 기록한 영수증 1건 |
| 사원 | AW-L2 | `--parent`로 연결한 체인이 `lineage` 검사 통과 |
| 선임 | AW-L3 | `keygen`·`--sign-key`·`verify-signature`로 서명 귀속 확인 |
| 책임 | AW-L4 | `anchor add`·`checkpoint`로 앵커 등재 |
| 수석 | AW-L5 | `settle`·`audit`·`conformance L5`로 정산·감사 적합성 확인 |

부서 배치는 선택 사항이다. 배치기를 거치지 않고도 rhwp와 작업 증빙 명령을 사용할 수 있다.
