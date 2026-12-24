# PR #10777 통합 검토 — 누름틀 글자 모양과 인라인 표 옆 줄 나누기

## 최종 판정

**승인.** 원 PR 2건과 기여 지침 보완을 검토했다. [#10760](pr_10760_review.md)과 [#10763](pr_10763_review.md)의 원 head를 같은 환경에서 재측정했고 후보와 PNG 및 TSV가 일치했다.
병합 전에는 문서 후행 커밋의 필수 검사와 원 PR head를 확인한다.

## 검증

코드 head `2a4ff06a31aa97ec3a3dc65295be7a974f3d680b`에서 검사 성공 32개, 생략 8개, 중립 1개를 확인했다. [CI](https://github.com/edwardkim/rhwp/actions/runs/51607316595) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/51607315729) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51607315924) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/51607315953) · [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/51607316131) · [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/51607315933).

- [적용 순서](pr_10777_review_impl.md) · [검사 결과](../assets/issues-oldest-batch33-20261224/local-validation.json) · [시각 증거](../assets/issues-oldest-batch33-20261224/source-comparison.json).
- 새 회귀 8건 포함 전체 nextest 16,003건, Skia 통합 모듈 21개 220건, 신규 샘플 보안 검사 6건이 통과했다. 보호문서 5,264쪽의 기준판과 후보 TSV가 동일했다.
- #10760에서 날짜 값의 서식과 끝 표지를 보존했다. #10763에서 글이 표 옆의 남은 폭에 맞게 줄을 바꿨다. 표가 있는 줄의 양쪽 맞춤은 한컴과 차이가 남는다.
- 기여자 지침은 `dbacf1ba07`에서 병합 뒤 원 PR 리뷰를 읽고 메인터너 보정을 다음 검증에 반영하도록 보완했다.

## 병합 뒤 확인

해결 이슈 #10754에 병합 SHA와 재현 결과를 게시하고 종료한다. 원 PR에는 검토 결과와 그림을 게시한 뒤 리뷰 요청 및 종료 상태를 확인한다. 외부 저장소의 문서 #1287은 참조한다.
