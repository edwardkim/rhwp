# 통합 검토 실행 기록 — #10752·#10753·#10755·#10756·#10757

## 적용 순서

1. 최신 upstream/devel `6e915519ba90b9b71b569db692c106176d2fd1ca`에서 원 PR 5건의 리뷰어 요청을 확인했다.
2. 원 커밋 22개를 PR 번호순으로 적용하고 병합 시뮬레이션의 트리와 각각 대조했다.
3. 마지막 제품 변경 `f7c39be4319f46ec2c76424fc01a798d20486415`에서 #10753의 기존 Rust 공개 필드명과 JSON 키를 유지했다.
4. 공식 한컴 2020·2024 Print, Visual Sweep 페이지별 비교, 기존 릴리스 저장본 및 편집·재저장 증적을 추가했다.

[시뮬레이션과 적용 SHA](../assets/issues-oldest-batch32-20261224/integration-heads.json) ·
[보정 분석](../../tech/investigations/pr10753/unknown-control-compatibility.md) ·
[입력 계약](../assets/issues-oldest-batch32-20261224/input-commit-manifest.json).

## 원격 처리 조건

- 기존 원 PR의 head, 통합 대상 devel, 검토한 제품 코드 및 합친 제출 head를 다시 대조한다.
- 통합 PR의 전체 코드 CI가 통과하면 같은 코드 트리로 개별 기록과 최신 devel의 오늘할일을 정렬한다.
- 후행 커밋의 CI와 통합 가능 상태를 확인하고 정확한 head를 조건으로 병합한다.
- 병합 SHA의 공식 증적을 원 PR과 이슈에 게시한다. 원 PR head와 종료 상태를 확인한다.
  #10691·#10692·#10693을 실제 근거와 함께 완료로 처리한다. 문서 저장소의 이슈는 각 저장소의 작성자가 처리한다.
- 병합한 devel 및 실행 시간 자료 게시를 확인하고 완료 브랜치와 작업 산출물을 정리한다.
  [병합 후속 지침](../../manual/pr_review/post_merge.md).
