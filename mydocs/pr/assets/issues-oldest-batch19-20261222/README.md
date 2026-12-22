# 19차 오래된 이슈 및 원 PR 통합 검증

통합 [PR #10658](https://github.com/edwardkim/rhwp/pull/10658), 기준 `11cf24faa93b3f8b7ef897f5e5157afb69c86f7d`, 코드 head `b0b0e7d7eb1296b9854f97fcfa83abc33bcfb5c0`. 개별 이슈의 증거와 명령·재현 범위는 각 분석 문서에 기록했다.

| 이슈 | 개선 범위와 증적 | 후속 처리 |
| --- | --- | --- |
| [#10454](https://github.com/edwardkim/rhwp/issues/10454) | [Windows 서명 및 실행 차단 안내](10454/analysis.md) | 종료 |
| [#9695](https://github.com/edwardkim/rhwp/issues/9695) | [한양신명조·휴먼명조 괄호 폭과 줄 나눔](9695/analysis.md) | 종료 |
| [#10122](https://github.com/edwardkim/rhwp/issues/10122) | [수식 빈 그룹 및 첨자 결합](10122/analysis.md) | 종료 |
| [#8018](https://github.com/edwardkim/rhwp/issues/8018) | [날짜·시간 필드 삽입과 재열기](8018/analysis.md) | 종료 |
| [#7881](https://github.com/edwardkim/rhwp/issues/7881) | [온새미로 한컴 2020 재저장 기준과 줄 정정](7881/analysis.md) | 종료 |
| [#10120](https://github.com/edwardkim/rhwp/issues/10120) | [글자 위치 기반 그림 삽입 CLI/MCP](10120/analysis.md) | 종료 |
| [#8832](https://github.com/edwardkim/rhwp/issues/8832) | [공개 음식물류 신고서 중첩 표와 개행](8832/analysis.md) | 참조 |
| [#8992](https://github.com/edwardkim/rhwp/issues/8992) | [HwpCtrl 주요 업무 스크립트 호환](8992/analysis.md) | 참조 |
| [#10657](https://github.com/edwardkim/rhwp/issues/10657) | [국어 시험지 예시 기호 U+F00DA](10657/analysis.md) | 종료 |
| [#8466](https://github.com/edwardkim/rhwp/issues/8466) | [중첩 표 이월 후 바깥 여백](8466/analysis.md) | 참조 |

원 PR [#10651](../../archives/pr_10651_review.md) 승인, [#10653](../../archives/pr_10653_review.md) 승인, [#10655](../../archives/pr_10655_review.md) 메인터너 보정 후 수용 가능. #10656 이후 원 PR은 다음 배치로 이월한다.

- [Native·fresh WASM 보호 문서 5,264쪽](protected-pages.tsv), [공식값 비교 검증](protected-validation.json). 하락·목표 쪽 누락 0쪽, 최저 98.81% / 98.82%.
- [전체 nextest와 실패 분류 보정](full-nextest-receipt.json), 제품 코드 동일 및 영향 검사 재실행 완료.
- 코드 head [CI 검증 결과](code-ci.json), 성공 34·생략 7·실패 0. [CI](https://github.com/edwardkim/rhwp/actions/runs/51053856671) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/51053856422) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51053856648) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/51053856575) · [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/51053856622) · [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/51053856534) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/51059075927).

참조 이슈 #8832·#8992·#8466은 확인된 개선 범위와 남은 제보를 개별 분석에서 설명한다. 병합 후 완전히 해결된 이슈에 증거를 게시하고 종료하며 원 PR 3건의 리뷰 요청을 정리한다.
