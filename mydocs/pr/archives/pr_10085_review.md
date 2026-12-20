# PR #10085 검토 — 문서 전용 트레일링의 Skill router 검사 재사용

## 최종 판정

**승인 및 병합 완료**

[원 PR #10085](https://github.com/edwardkim/rhwp/pull/10085)의 검증 head는 `bc40baceb1b77d6343b102b9a18e1fdde34ba175`이고,
`devel` 병합 커밋은 [`9b7f5f7401`](https://github.com/edwardkim/rhwp/commit/9b7f5f74015f1fbf2e0b17caeda7aa5747f7eeb4)입니다.

## 구현과 검증

- 같은 PR의 문서 전용 계보와 이전 코드 head의 실제 Skill router 검사 성공을 확인합니다.
  검증에 성공하면 SHA·run ID·attempt를 기록하고 새 head의 checkout과 Python 검사를 생략합니다.
- Draft의 검사 job은 생략됩니다. Ready 전환에서 검사 여부를 판단하고 수동 실행과 스킬 변경은
  전체 검사를 수행합니다. 불완전하거나 불일치한 증거도 전체 검사로 이어집니다.
- `actionlint`, CI 정책·수집 계약 Node 180건, 관련 Python 156건, 스킬 카탈로그 27종 동기화 검사를
  통과했습니다.
- [#10082의 GitHub 실행 자료](https://github.com/edwardkim/rhwp/actions/runs/48036424256)를 읽기 전용
  API로 재현했습니다. 문서 트레일링은 코드 head의 run 48036424256을 재사용했고,
  코드 변경은 전체 검사로 판정됐습니다.
- 원 PR의 [Skill router gate](https://github.com/edwardkim/rhwp/actions/runs/48047655865)에서 checkout과 Python 검사가 실제로 실행돼 통과했습니다.
  제품·조판·저장 경로 변경은 비해당입니다.

## 해당 head의 GitHub Actions

- [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/48047655891) 통과
- [CI](https://github.com/edwardkim/rhwp/actions/runs/48047655913) 통과
- [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/48047655977) 통과
- [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/48047655881) 통과
- [Skill router gate](https://github.com/edwardkim/rhwp/actions/runs/48047655865) 통과

## 운영 기록

후속 기록은 옵션 2로 분리했습니다. 병합 증적을 게시하고 이슈와 원 PR의 종료 상태를 확인한 뒤
브랜치를 정리하며, 실행 시간 데이터 갱신은 병행해서 추적합니다.
[후속 처리 순서](../../manual/pr_review/post_merge.md#7-필수-실행-순서)
