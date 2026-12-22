# PR #10651 리뷰 — 삽입한 표의 쪽 제한과 후속 표 배치

## 최종 판정

**머지 보류 — 검증 진행 중.** 독립 Print의 변경 대상은 모두 98% 이상이다. 통합 후보의 나머지 변동을 반영한 최종 전쪽 검증과 공통 회귀를 완료한 뒤 판정을 갱신한다.

## 접수 정보

- [원 PR #10651](https://github.com/edwardkim/rhwp/pull/10651), ArcSolver, `devel` 대상. 원 head `1a71355e1847be5108d98dbe5638b83bd23db3a3`.
- 통합 base `11cf24faa93b3f8b7ef897f5e5157afb69c86f7d`, 리뷰어 `jangster77`. 원 PR의 Build & Test, Canvas visual diff 등은 성공했다. 통합 head의 CI가 별도로 필요하다.
- 해결 이슈 [#10647](https://github.com/edwardkim/rhwp/issues/10647).

## 변경 및 검토

편집 경로의 표 제한 속성을 저장기가 실제 기록하는 공통 속성과 맞춘다. 앞 쪽에서 이월한 표가 단을 채울 때 뒤따르는 다른 표의 쪽 귀속도 보존한다. HWP/HWPX 저장과 재열기에 필요한 속성 일치와 두 번째 표의 페이지 소유 관계를 검토했다.

## 검증 자료

원 PR에 독립 PDF가 없던 세 합성 문서와 편집 전후 표를 MCP 한컴 2024에서 인쇄해 `pdf/issue10647/`에 저장했다. 초기 통합 검증 결과의 최저 raw 실루엣은 다음과 같다.

| 입력 | Native | fresh WASM |
| --- | ---: | ---: |
| carried-100-110, 2쪽 | 100.00% | 100.00% |
| carried-180-111, 3쪽 | 100.00% | 100.00% |
| carried-280-110, 3쪽 | 100.00% | 100.00% |
| 실제 삽입 문서, 2쪽 | 99.06% | 99.06% |

원 PR의 표본 대조값 99.07%와의 0.01%p 차이는 이 Mac에서 동일 환경 기준판과 후보의 해당 페이지 PNG가 바이트 단위로 일치하는 조건에서 재현된다. 최종 검증에서는 실제 제품 회귀 여부와 공식 환경 차이 판정 규칙을 재확인한다. [초기 전쪽 비교 및 직접 판독](../assets/issues-oldest-batch19-20261222/10651/initial-claim-comparison.json) · [한컴 Print 작업](../assets/issues-oldest-batch19-20261222/10651/print-receipt.json).

## 최종 후보의 시각 재검증

코드 `7760c34c69`의 Native 및 새 WASM에서 초기 검증 5개 대조군의 12쪽씩 전부 재출력했다. 페이지별 표시값 하락 0쪽, 최저 99.06%. 실제 삽입본과 scaffold 기준 1쪽은 각각 Native 99.06443%, WASM 99.06298%로 초기 후보와 동일했다. 원 PR의 99.07%와의 차이는 같은 Mac의 devel에서도 동일한 점수와 PNG로 확인한 환경 차이다. [전쪽 비교](../assets/issues-oldest-batch19-20261222/10651/final-page-comparison.tsv) · [페이지별 출력 해시](../assets/issues-oldest-batch19-20261222/10651/final-comparison-receipt.json).

조판 원칙은 편집 시 저장기 공통 속성과 실제 쪽의 사용 영역을 판단 근거로 삼는 범위에서 충족한다. 표본 삽입 후 다시 열 때 당직일지, 아이돌 굿즈, 입법 요약의 추가 쪽 문제는 원 PR 본문에도 남은 범위로 명시되어 있으므로 전체 표 삽입 유형이 해결됐다고 확대하지 않는다.

## Merge 후 contributor PR comment 계획

최종 병합 SHA, 코드·후속 CI와 독립 Print 증적의 고정 링크를 원 PR과 #10647에 게시하고 검증 범위의 완료 여부를 확인한다.

통합 SHA로 고정한 실제 독립 Print 비교 이미지와 대응 전쪽 표를 고정 링크로 게시한다. 이월 표의 2·3쪽, 실제 삽입본과 scaffold의 1쪽을 연결한다. 원 head의 표본에서 공개한 세 문서의 재열기 제한은 원 PR의 잔여 항목으로 명시한다.
