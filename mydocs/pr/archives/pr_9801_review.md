# PR #9801 리뷰 — 글자처럼 취급한 표의 쪽 나눔

## 최종 판정

**승인 — #9699의 로컬 검증 완료.**

통합 PR의 최신 head Full CI와 병합 가능 상태를 확인한 뒤 병합한다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR | [#9801](https://github.com/edwardkim/rhwp/pull/9801), `hyunmyungJaneLee` |
| 이슈 | [#9699](https://github.com/edwardkim/rhwp/issues/9699) |
| 원 head | `ce19c4ab2298fc3a307c4c8432a39c1f73a5acfe` |
| 통합 적용 | 두 번째, 기능 커밋 `678931ab42c0` |
| 검토자 | `postmelee` |

## 검토 범위

저장 줄 없는 문단의 글자 취급 표의 수용 높이를 검토했다.

표를 배치할 때 쓰는 재조판 줄의 `height_for_fit`에는 이미 표의 바깥 여백이 들어 있다. 저장 LineSeg가 없는 문단의 수용 판정도 같은 높이를 받아, 쪽 끝에 들어갈 표에 같은 여백을 다시 더하지 않는다. 저장 줄로 위치를 정하는 분기와 실제 배치 규칙을 함께 확인했다.

후보 `bf6d89816e13`의 nested-fit·nested-over·nested-page-end는 모두 2쪽이다. Native 6쪽은 100.00%였고 fresh WASM은 nested-page-end 1쪽 99.99%, 나머지 5쪽 100.00%였다. 원 PR에서 이 1쪽의 제출값은 100.00%여서, 같은 Mac에서 원 head를 재측정했다.

중첩 표만 뺀 flat-page-end도 독립 한컴 2020 Print와 두 쪽이 일치했다. 최저 Native 100.00%, fresh WASM 99.99%다. 두 출력의 표와 HEAD·FOOT는 1쪽이고 END는 2쪽이다. 인쇄 작업에 `scripts_disabled`가 기록됐으며 원본의 `Scripts/DefaultJScript`는 압축 해제 후 헤더와 소스가 둘 다 길이 0인 기본 레코드다. 같은 바탕과 중첩 표 입력의 해당 레코드 해시도 일치했다.

원 head `ce19c4ab2298`를 같은 Mac의 locked 최적화 WASM으로 재측정했다. 같은 독립 PDF·입력·Print 설정에서 1쪽 99.99%, 2쪽 100.00%였다. 통합 전 후보와 두 PNG의 SHA-256 및 전체 TSV 바이트가 일치했다.

최신 기준 `02979c5c511d`에서도 nested-page-end가 2쪽으로 넘어갔다. 최신 후보 `bee19e8bc198`는 중첩 세 조건과 평면 대조군의 전쪽 Native PNG 및 페이지별 점수가 리베이스 전 후보와 같았다.


## 검증 근거

- 저장 줄이 있는 경로와 재조판 경로를 대조했다. 줄 상자에서 계산한 `height_for_fit`을 수용 단계가 그대로 소비하므로 글줄·표·바깥 여백의 측정과 배치 계약이 같다. 경계는 들어가는 표, 넘는 표, 다음 본문이 있는 쪽 끝과 중첩을 뺀 대조군에서 검사했다. [표 수용 코드](../../../src/renderer/typeset/controls/tac_fit.rs)
- 원 PR과 최종 후보를 쪽별로 대조했다. 원 PR의 다른 환경에서 100.00%였던 nested-page-end 첫 쪽은 동일 Mac의 원 head 및 최종 후보에서 모두 99.99%이고 두 쪽 PNG가 같다. 최종 통합 TSV 8개는 다시 측정한 파일과 바이트가 같다. [원 PR의 TSV](../assets/issue_9699/head/) · [최종 TSV와 인쇄 영수증](../assets/issue_9699/integration/) · [평면 대조군 독립 한컴 Print](../../../pdf/issue9699/cold-tac-flat-page-end-2020.pdf)

- [원 head의 GitHub CI](https://github.com/edwardkim/rhwp/actions/runs/47028415916)가 통과했다. 최신 devel `02979c5c511d`와 후보 `adbe65651447`의 정본 각 2,023쪽은 Native·fresh WASM에서 모두 PNG가 일치했다. #9875·#9879의 기능 보존 대상 172쪽도 양쪽 출력의 PNG가 일치했다.

- 후보의 집중 회귀 69건과 전체 Rust 회귀 14,570건, 포맷·테스트 등록, Native·WASM·전체 대상 Clippy 및 workspace 빌드가 통과했다. 전체 회귀의 제외는 45건이다. Native Skia 라이브러리 4,035건과 CI 통합 모듈 21개에서 실행한 209건도 통과했다.


## 통합 후 처리

통합 PR이 병합되면 원 PR을 통합 PR에 연결해 종료하고 [#9699](https://github.com/edwardkim/rhwp/issues/9699)의 완료 조건을 확인한다.

## 통합 PR의 원격 검증

통합 PR #9882의 코드 제출 head `7ae39d8fb4da`에서 Full CI와 원격 Native Skia, 코드 분석, Canvas 시각 검사를 마쳤다. 같은 head에서 Adapter·Proptest·인쇄 영수증도 검사를 통과했다. 가장 최근 기록 커밋의 필수 상태와 병합이 가능한지 확인한다. [#9882](https://github.com/edwardkim/rhwp/pull/9882) · [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/47454511442/job/145480215130) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/47454511359) · [Canvas Render Diff](https://github.com/edwardkim/rhwp/actions/runs/47454511326)
