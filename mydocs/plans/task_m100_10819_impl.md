# 보고서 하위 폴더 월별 보관 계획

2026년 12월 25일 · [이슈 #10819](https://github.com/edwardkim/rhwp/issues/10819) · 담당자 `edwardkim` · 작업 브랜치 `task/10819-archive-report-dirs`

[11월 문서 정리](archive_202611.md)에서는 직접 하위 Markdown만 이동했다. 이번에는
`mydocs/report/`에 남은 작업별 폴더를 정리하고 [월별 절차](../manual/codex/docs_and_git_workflow.md#monthly-archive-governance)를 보완한다.

## 범위와 재현 방법

- 작업 기준은 `upstream/devel`의 `1426961dae8170a432b3dfe3b4db5450a903c392`이다.
  2026년 12월 1일 0시(한국 시간) 직전의 첫 부모 이력은 `623fdeafe9986864a235f12deed7b4c52d908314`이다.
- 두 시점에 `git ls-tree -d <커밋>:mydocs/report`로 같은 이름과 트리 ID를 가진 폴더를 찾는다.
  공용 `assets/`와 `archives/`는 제외한다. 350개 중 340개(파일 1,431개)를
  `mydocs/report/archives/<기존 폴더명>/`으로 옮긴다. 12월 신규 폴더 8개는 그대로 둔다.
- 다음 명령의 첫 추가 기록에서 각 파일의 도입 커밋과 작성 시각을 확인한다.
  원본 해시는 `git show "$base:$path" | sha256sum`으로 재현한다. 목적지가 이미 있으면 덮어쓰지 않는다.

```bash
base=1426961dae8170a432b3dfe3b4db5450a903c392
git -c core.quotepath=false log --full-history --reverse --topo-order --no-renames \
  --diff-filter=A --format='@%H %at' --name-only "$base" -- mydocs/report
```

## 검증과 제출

1. 이동 전에 저장소 Markdown의 상대 링크를 해석한다. 이동 후에도 같은 대상을 가리키는지, 새 오류가 생겼는지 대조한다.
2. 수식 문서를 읽는 회귀 테스트와 그림을 읽는 예제 생성기의 경로를 갱신한다.
   동일한 입력으로 생성물을 대조하고 Rust 집중 검사와 필수 lint를 수행한다. 조판 규칙과 기대값은 유지한다.
3. 문서 링크와 메타데이터의 기준선, 파일 수와 내용, 충돌 및 당월 유지 목록, 변경 경로 수를 확인한다.
   추가·삭제를 분리해도 3,000개 미만이 되도록 한다. 초과하면 순차 PR로 나눈다.
4. 최신 기준 브랜치와 열린 본인 PR을 확인하고 병합을 시뮬레이션한 뒤 `devel`에 제출한다.
