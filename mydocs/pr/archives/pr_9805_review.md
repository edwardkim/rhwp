# PR #9805 리뷰 — 쪽 끝 사진 행의 글과 그림 소유

## 최종 판정

**메인터너 보정 후 수용 가능 — #9702 해결 범위의 로컬 검증 완료.**

통합 PR의 최신 head Full CI와 병합 가능 상태를 확인한 뒤 병합한다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR | [#9805](https://github.com/edwardkim/rhwp/pull/9805), `hyunmyungJaneLee` |
| 이슈 | [#9702](https://github.com/edwardkim/rhwp/issues/9702) |
| 원 head | `860481b3c6a7d149224f747f467faf0ffcc7bbdb` |
| 통합 적용 | 세 번째, 기능 커밋 `916e762d9d66`·`cf2fb62332fc` |
| 보정 | 조판 `04d95d0c3b5b`, 관계형·쪽수 회귀 `27a214b26591` |
| 검토자 | `postmelee` |

## 검토 범위

사진과 글의 쪽 소속, 행 예약 높이와 다음 내용을 검토했다.

원 PR의 수용 높이 수정 뒤에도 1쪽에 들어가는 R9 글이 2쪽으로 갔다. 한컴에서 R9의 왼쪽 글은 1쪽, 오른쪽 사진은 2쪽에 있다. 첫 조각에서 텍스트 칸이 끝나고 사진 칸 전체가 다음 쪽에 속할 때 `CellUnit` 컷을 사용해 현재 쪽의 남은 공간을 예약한다. 배치는 같은 컷을 소비하고 다음 쪽의 사진과 빈 앵커가 차지하는 높이를 한 번만 센다. 첫 쪽 R9 글, 둘째 쪽 R9 사진과 R10·R11·END가 각 위치에 한 번씩 남는 것을 확인했다.

수정 전 `dbabf7f88a31`은 동일 독립 Print에서 1쪽 90.85%, 2쪽 39.30%였고 R9 소유 관계 검사도 실패했다. 보정 후보에서는 HWP·HWPX 각각 두 쪽의 Native·fresh WASM이 모두 100.00%다. R9 이어받기 행은 102.7px이며 다음 사진 행과 상대 높이가 같다. 같은 WASM을 읽는 Studio에서 실제 파일 열기와 소유 관계·내용 순서를 확인했다.

원 fork의 직접 보정 dry-run이 HTTP 403을 반환했다. 원 작성자의 기능 커밋을 통합에 보존하고, 레이아웃 보정과 회귀 검사·TSV는 후속 커밋에 포함했다.

최신 기준 `02979c5c511d`에서도 HWP 두 번째 쪽은 39.30%였다. 후보 `bee19e8bc198`의 HWP·HWPX Native 4쪽은 100.00%이고 리베이스 전과 PNG가 일치했다. 원 제출과 같은 compat 2022에서도 Native 네 쪽이 100.00%였다.

### 기존 #9008 캡션 행 보존

원 작성자의 걸침 칸 캡션 분기를 `adbe65651447`에서 그대로 복구했다. 사진·글이 한 행에 있는 #9702의 `CellUnit` 분할과, 다음 사진 행이 통째로 둘째 쪽으로 넘어간 #9008의 캡션 마감은 별도의 입력으로 확인했다. 현재 코드에서 빌드한 Native는 #9008의 캡션 행 높이 26.5px와 한컴 Print의 26.53px가 일치했다. 첫 쪽 Native 실루엣은 devel 93.33%에서 후보 93.55%로 올랐고, 둘째 쪽은 98.18%와 PNG가 모두 같다. 첫 쪽의 한컴 결재 띠와 두 빌드 사이에는 동일한 기존 차이가 남아 있다. [#9008](https://github.com/edwardkim/rhwp/issues/9008)

같은 Native 후보의 HWP·HWPX 실제 렌더 트리에서 각각 첫 쪽 R9 글과 둘째 쪽 R9 사진이 할당된 칸 안에 있고, 둘째 쪽 사진 칸은 바로 뒤 R10과 높이가 같은 102.7px였다.


## 검증 근거

- 쪽 분할에서 선택된 `CellUnit` 끝 컷이 사진 칸을 다음 쪽으로 보내고 현재 조각의 높이를 예약한다. 실제 배치가 같은 컷을 사용하며 사진·빈 앵커는 둘째 쪽에서 공간을 한 번 점유한다. 걸침 칸이 있는 기존 캡션 마감은 마지막 조각의 예약 높이와 끝 행 높이에 같은 조정을 적용한다. [행 스캔](../../../src/renderer/typeset/table/scan/runner/row_step.rs) · [조각 배치](../../../src/renderer/typeset/table/continuation/fragment/emit.rs)
- 분리될 수 있는 글, 통째로 이월되는 사진과 빈 앵커, 이어받은 표와 뒤 본문을 실제 렌더 트리와 Studio에서 둘 다 확인했다. HWP/HWPX 모두 compat 2022·2024의 4쪽이 각 경로에서 100.00%다. 최종 통합 TSV 4개는 새 측정본과 바이트가 같다. [원 PR의 TSV](../assets/issue_9702/head/) · [최종 TSV](../assets/issue_9702/integration/) · [독립 한컴 Print](../../../pdf/issue9702/topbottom-photo-rows-2024.pdf)

- [원 head의 GitHub CI](https://github.com/edwardkim/rhwp/actions/runs/47073911620)가 통과했다. 최신 devel `02979c5c511d`와 후보 `adbe65651447`의 정본 각 2,023쪽은 Native·fresh WASM에서 모두 PNG가 일치했다. #9875·#9879의 기능 보존 대상 172쪽도 양쪽 출력의 PNG가 일치했다.

- 후보의 집중 회귀 69건과 전체 Rust 회귀 14,570건, 포맷·테스트 등록, Native·WASM·전체 대상 Clippy 및 workspace 빌드가 통과했다. 전체 회귀의 제외는 45건이다. Native Skia 라이브러리 4,035건과 CI 통합 모듈 21개에서 실행한 209건도 통과했다.


## 통합 후 처리

통합 PR이 병합되면 원 PR을 통합 PR에 연결해 종료하고 [#9702](https://github.com/edwardkim/rhwp/issues/9702)의 완료 조건을 확인한다.

## 통합 PR의 원격 검증

통합 PR #9882의 코드 제출 head `7ae39d8fb4da`에서 Full CI와 원격 Native Skia, 코드 분석, Canvas 시각 검사를 마쳤다. 같은 head에서 Adapter·Proptest·인쇄 영수증도 검사를 통과했다. 가장 최근 기록 커밋의 필수 상태와 병합이 가능한지 확인한다. [#9882](https://github.com/edwardkim/rhwp/pull/9882) · [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/47454511442/job/145480215130) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/47454511359) · [Canvas Render Diff](https://github.com/edwardkim/rhwp/actions/runs/47454511326)
