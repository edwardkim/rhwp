# PR #9800 리뷰 — 구역 첫 어울림 표의 세로 오프셋

## 최종 판정

**승인 — #9763의 로컬 검증 완료.**

통합 PR의 최신 head Full CI와 병합 가능 상태를 확인한 뒤 병합한다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR | [#9800](https://github.com/edwardkim/rhwp/pull/9800), `hyunmyungJaneLee` |
| 이슈 | [#9763](https://github.com/edwardkim/rhwp/issues/9763) |
| 원 head | `1e882b7b09038edbbf20a42d94455e6872a116f3` |
| 통합 적용 | 첫 번째, 기능 커밋 `bd60cadaad80` |
| 검토자 | `postmelee` |

## 검토 범위

구역 경계가 있는 첫 어울림 표의 높이와 후속 본문을 검토했다.

구역·단 정의를 표시 개체 판정에서 제외해, 저장 줄이 없는 구역 첫 문단의 어울림 표가 저장 세로 오프셋과 바깥 여백을 반영한다. 여유 띠가 있는 대조군에서는 후속 문단이 표 오른쪽 띠에 놓였다. 실제 render tree와 독립 Print에서 `EN`과 `D`가 같은 자리로 줄바꿈됐다.

후보 `bf6d89816e13`의 오프셋 0·1,799·2,174 HU 입력은 모두 1쪽이며, 96 DPI raw Native 99.99%, fresh WASM 100.00%가 각각 측정됐다. 별도로 받은 한컴 2020 Print의 1,450 HU 띠 대조군도 1쪽이고 Native 99.99%, fresh WASM 100.00%였다. 표 외곽과 후속 글의 위치를 세 출력을 확대해 판독했다.

해당 오프셋 3건과 띠 대조군의 관계 검사 및 실제 Studio 열기 검사를 실행했다. 같은 작성자의 저장 줄 없는 표 변경 [#9801](https://github.com/edwardkim/rhwp/pull/9801), [#9805](https://github.com/edwardkim/rhwp/pull/9805)와 기능·증적 커밋을 원 작성자로 보존했다.

최신 기준 `02979c5c511d`에서 1,799·2,174 HU 문제를 다시 확인했다. 독립 인쇄와 비교한 4개 Native 입력은 `bee19e8bc198`에서 리베이스 전 후보와 PNG 및 페이지별 점수가 모두 같았다.


## 검증 근거

- 저장값과 범위를 대조했다. 구역·단 정의는 표시되는 개체가 아니며 저장 세로 오프셋은 표 기준 좌표의 일부다. 저장 줄이 있는 입력에 적용되는 별도 배치 분기와 저장 줄이 없는 첫 문단의 조건을 코드에서 확인했다. [렌더러 코드](../../../src/renderer/mod.rs)
- 저장 오프셋 0·1,799·2,174 HU는 각각 1쪽이다. 1,450 HU 대조군에서 표 외곽과 후속 글의 동일한 띠 배치를 확인했다. 원 작성자의 TSV와 최종 후보의 전쪽 결과를 비교했고 8개 통합 TSV는 새 측정본과 바이트가 같다. [원 PR의 TSV](../assets/issue_9763/head/) · [최종 TSV와 인쇄 영수증](../assets/issue_9763/integration/) · [1,450 HU 독립 한컴 Print](../../../pdf/issue9763/square-band-1450-2020.pdf)

- [원 head의 GitHub CI](https://github.com/edwardkim/rhwp/actions/runs/47027160074)가 통과했다. 최신 devel `02979c5c511d`와 후보 `adbe65651447`의 정본 각 2,023쪽은 Native·fresh WASM에서 모두 PNG가 일치했다. #9875·#9879의 기능 보존 대상 172쪽도 양쪽 출력의 PNG가 일치했다.

- 후보의 집중 회귀 69건과 전체 Rust 회귀 14,570건, 포맷·테스트 등록, Native·WASM·전체 대상 Clippy 및 workspace 빌드가 통과했다. 전체 회귀의 제외는 45건이다. Native Skia 라이브러리 4,035건과 CI 통합 모듈 21개에서 실행한 209건도 통과했다.


## 통합 후 처리

통합 PR이 병합되면 원 PR을 통합 PR에 연결해 종료하고 [#9763](https://github.com/edwardkim/rhwp/issues/9763)의 완료 조건을 확인한다.

## 통합 PR의 원격 검증

통합 PR #9882의 코드 제출 head `7ae39d8fb4da`에서 Full CI와 원격 Native Skia, 코드 분석, Canvas 시각 검사를 마쳤다. 같은 head에서 Adapter·Proptest·인쇄 영수증도 검사를 통과했다. 가장 최근 기록 커밋의 필수 상태와 병합이 가능한지 확인한다. [#9882](https://github.com/edwardkim/rhwp/pull/9882) · [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/47454511442/job/145480215130) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/47454511359) · [Canvas Render Diff](https://github.com/edwardkim/rhwp/actions/runs/47454511326)
