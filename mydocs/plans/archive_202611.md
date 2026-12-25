# 2026년 11월까지의 작업 문서 보관 계획

2026-12-25 · 기준 `upstream/devel`의 `ff5b9c38c8449916b8a9e60c723f536a2de2f7c0` · [이슈 #10806](https://github.com/edwardkim/rhwp/issues/10806) · 1차 브랜치 `task/10806-mydocs-archive`

[월별 보관 절차](../manual/codex/docs_and_git_workflow.md#monthly-archive-governance)에 따라
2026년 12월 1일 00시(한국 시간) 전에 생성된 직접 하위 Markdown을 같은 폴더의 `archives/`로 옮긴다.
매뉴얼, 기술 문서, 주제별 자료와 첨부 파일은 제자리에 둔다. 보관 위치는 이슈나 PR의 상태를 결정하지 않는다.

| 작업 폴더 | 정리 전 | 이동 | 12월 기록 유지 |
| --- | ---: | ---: | ---: |
| orders | 124 | 99 | 25 |
| plans | 347 | 277 | 70 |
| pr | 37 | 34 | 3 |
| report | 130 | 98 | 32 |
| working | 1,472 | 1,348 | 124 |
| 합계 | 2,110 | 1,856 | 254 |

## 날짜와 중복 판정

기준 커밋에서 아래 명령으로 각 경로의 첫 추가 커밋과 작성 시각을 구한다. 파일 수정 시각이나 파일명에 적힌 날짜는 사용하지 않는다.

```bash
base=ff5b9c38c8449916b8a9e60c723f536a2de2f7c0
git -c core.quotepath=false log --full-history --reverse --topo-order --no-renames \
  --diff-filter=A --format='@%H %at' --name-only "$base" -- \
  ':(glob)mydocs/orders/*.md' ':(glob)mydocs/plans/*.md' ':(glob)mydocs/pr/*.md' \
  ':(glob)mydocs/report/*.md' ':(glob)mydocs/working/*.md'
```

- 추가 이력이 없는 `working/task_m100_7280_stage57.md`는 전체 이력에서 해당 경로가 처음 존재한 병합 커밋 `6003fe35689ee9be02d2b05737430e648b07361e`을 사용한다.
- `report/task_m100_5447_report.md`는 8월 자료가 9월에 이동한 뒤 같은 경로를 다시 쓴 경우다. [8월 실험](../report/archives/task_m100_5447_report.md)은 유지하고, [12월 편집기 실측](../report/task_m100_5447_report.md)은 새 문서가 도입된 `6ec1a81de9`를 기준으로 남긴다.
- `git show "$base:$path" | sha256sum`으로 원본과 기존 보관본을 대조한다. 내용이 다른 PR 검토 기록 7개에는 작성일과 원본 SHA-256의 앞 7자리를 붙인다.

## 실행과 검증

1. 1차 PR에서 첫 네 폴더의 508개와 9월까지의 작업 기록 324개를 옮긴다. 여기에 외부 링크로 연결된 10월과 11월의 작업 기록 203개를 포함해 1,035개를 보관한다. v0.8.6 기여자 검사에서 읽는 릴리스 기록 경로도 함께 갱신한다.
2. 1차 병합 뒤 최신 `upstream/devel`에서 남은 10월과 11월 작업 기록 821개를 다시 확인한다. 2차 PR은 `mydocs/` 내부 이동과 링크 갱신, 최종 검증 기록을 담는다.
3. 각 단계의 변경 경로 수를 이름 변경 인식 여부에 따라 두 방식으로 세고 내부 링크의 대상과 오류 집합을 비교한다. 기여자 검사, 문서 링크·메타데이터 검사, 공백 검사 및 최종 잔여 조사 결과를 기록한다.

### 작업 기록을 나누는 기준

10월과 11월의 작업 기록 1,024개를 옮길 때 상대 링크가 바뀌는 문서 중 `mydocs/` 밖의 44개를 출발점으로 삼는다.
이 문서들이 직접 가리키는 기록 47개와 함께 옮겨야 하는 문서를 찾기 위해, 이동 대상에 대한 링크를 양방향으로 따라간다.
새로 연결되는 문서가 없을 때까지 반복해 1차에 포함할 작업 기록 203개를 정한다.
이렇게 하면 각 PR에서 이동과 참조 갱신이 함께 끝나고, 2차에는 외부 문서나 테스트 경로 변경이 남지 않는다.

두 PR 모두 GitHub의 변경 파일 조회 한도 3,000개보다 작아야 한다. 변경 파일을 추가와 삭제로 따로 센 수도 확인한다.
[CI 사전 판정](../../.github/workflows/ci.yml)과 [정책 검사](../../scripts/ci-impact-policy.cjs)의 규칙은 그대로 적용한다.
