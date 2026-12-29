# PR #11140 검토 — HWPX에 삽입한 표의 HWP 재열기와 뒤 본문 위치

## 최종 판정

**메인터너 보정 후 수용 가능 — #11107 해결 범위의 로컬 검증 완료.**

삽입 표의 뒤 본문이 잘못 밀리거나 당겨지는 네 가지 저장·재열기 조건을 추가로 고쳤다. 원 PR 검토 판정과 통합 PR의 원격 CI는 별도로 확인한다.

## 접수 정보

| 항목 | 확인한 내용 |
| --- | --- |
| 원 PR·작성자 | [#11140](https://github.com/edwardkim/rhwp/pull/11140) · turbobit · 대상 devel |
| 원 변경 | `3142bedbc2d46e4653bd7e8f8f1ac3520d78ca6f` → `84a544ed15dec87426d45410cc17fc759cbea085`, 5커밋 22파일, +345/−1 |
| 접수 상태 | 일반 PR, MERGEABLE. 리뷰어 미지정에서 jangster77 지정. [원 PR CI](https://github.com/edwardkim/rhwp/actions/runs/52502484105)에서 Lint 성공. |
| 통합 적용 | 기준 `7acbe9e8bfa7bffbaae3a022d18a38016ab0e3b1`, `a35ad1c473` → `bf826afb7a` → `7bdd4b9e4b` → `4f28a6c348` → `622569c3d7d76bdee05e52e2b90ed4a7656ec675` |
| 메인터너 보정 | jangster77, `841a1e853c401e7479fcc254acfa3922c13b4711` |
| 관련 이슈 | [#11107](https://github.com/edwardkim/rhwp/issues/11107) 종료 대상. [#11139](https://github.com/edwardkim/rhwp/issues/11139)·[#11108](https://github.com/edwardkim/rhwp/issues/11108)·[#10963](https://github.com/edwardkim/rhwp/issues/10963) 참조 |

## 변경과 메인터너 보정 사유

HWPX에 표를 추가하고 HWP로 저장하면 새 표에도 HWP 원본 제어 정보가 생긴다.
기존 로더는 그 정보가 있으면 저장 줄에 표 높이가 이미 반영됐다고 보았다.
원 PR은 실제 저장 줄의 위치로 표의 점유 높이를 더할지 판단해 뒤 본문이 위로 올라가는 문제를 개선했다.
표만 다음 쪽으로 가거나 뒤 글이 표 위의 빈 공간을 채운 경우도 구별한다.

기여자 측 43종 검사에서는 한컴 2024와 쪽수가 일치한 문서가 34종에서 42종으로 늘었다.
다섯 문서는 한컴 대비 일부 위치가 악화됐다고 보고됐다.
[메인터너 재현과 이전 변경 조사](../../tech/investigations/integration_11130_11146_20261229/11140.md)에서는
HWP와 HWPX 양쪽을 직접 저장한 뒤, 편집 화면과 다시 연 본문 글줄의 위끝을 비교했다.
두 저장 형식에서 같은 위치로 열려도 편집 화면과 다를 수 있었다.

- 걸침 셀만 있는 행 때문에 선언 높이가 실제 행 높이보다 큰 경우, 뒤 글의 저장 위치까지 확인해 과도한 전진을 막았다.
  예를 들어 9999 HU 선언은 유지하고 실제 높이와의 5953 HU 차이가 뒤 본문에 더해지지 않도록 했다.
- 기존 표의 영역을 가로지르는 두 번째 표가 새 쪽으로 이동할 때 앞 쪽에 남은 본문까지 밀리지 않게 했다.
- 표를 추가한 뒤 이어지는 본문에 낡은 단일 줄 상자가 남으면 글자 높이와 기준선 조건을 검사해 다시 조판한다.
  원본 글자 모양, 줄 테두리와 여러 줄의 쪽 경계는 유지한다.

## 검증 입력과 결과

[양성 대조 원본](../../../samples/docs1269/2620875.hwpx)에
`createTable(0, 0, 0, 2, 2)`, `createTable(0, 2, 0, 2, 2)`를 순서대로 적용했다.
기준판에서 기존 큰 표는 HWP 재열기 1쪽, HWPX 재열기 2쪽에 있었다.
체리픽 직후와 보정 뒤 모두 HWP·HWP 반복 저장·HWPX 세 경로에서 표가 2쪽에 있었다.

[편집 HWP](../../../samples/reopened-table-heights/reopened-table-heights.hwp)와
[인쇄본](../../../pdf/reopened-table-heights/reopened-table-heights-2024.pdf)을 대조했다.
`pdfinfo`에서 Hwp 2024 13.0.0.4225, Hancom PDF 1.3.0.550, 2쪽을 확인했다.
96 DPI, `--compat 2024` Visual Sweep의 동일 조건 기준판은 두 경로 모두 1쪽이어서 2쪽 점수는 산출할 수 없다.
체리픽 직후 `7f5733bd4d`는 Native와 fresh WASM 모두 2쪽이며 1쪽 100.00%, 2쪽 99.93%다.
[원 PR Native](../assets/reopened-table-heights/reopened-table-heights-native-silhouette.tsv)는 100.00%·99.85%,
[원 PR WASM](../assets/reopened-table-heights/reopened-table-heights-wasm-silhouette.tsv)은 100.00%·99.84%다.

### 저장 후 위치 대조

아래 네 문서의 첫 두 위치에도 같은 2×2 표를 넣었다.
숫자는 96 DPI에서 본문 글줄의 위끝(px)이다. 체리픽 직후와 보정 후의 각 열은
HWP 재열기, 한 번 더 HWP로 저장해 재열기, HWPX 재열기 세 경우의 값이 모두 같다.

| 대조 문서 | 편집 직후 | 체리픽 직후 재열기 | 보정 후 재열기 |
| --- | ---: | ---: | ---: |
| [걸침 셀 전용 행](../../../samples/issue10425/s29-emptyrow-two.hwpx) | 319.9 | 399.3 | 319.9 |
| [앞 표의 영역을 가로지르는 표](../../../samples/issue10691/float-table-crosses-band-zero-offset.hwpx) | 732.7 | 739.5 | 732.7 |
| [저장 문단 뒤 간격](../../../samples/task2093/saved_single_line_spacing_after.hwpx) | 255.3 | 247.8 | 255.3 |
| [문단 중간 세로 위치 되감김](../../../samples/issue3751/vpos_reset_midparagraph_fit.hwpx) | 241.9 | 252.6 | 241.9 |

보정 후 측정은 해당 [회귀](../../../tests/cases/issue_11107_inserted_table_reopen.rs)와 같은 경계에서 수행했다.
중간 보정본에서 사용한 fresh WASM의 SHA-256은 `3af19a4fd643658e5df9bd1d318b6bd4f78e69379ff516d85973070a184312e6`이다.
본문 위끝과 큰 표의 쪽 위치 총 15건을 확인했다.

최종 fresh WASM `535e74b51817385b1814c395e3f18076101961e877d090e41bc30fa494b5bc99`으로 위 네 문서와 큰 표의 세 재열기 방식 총 15건에서 같은 위치를 [다시 확인했다](../assets/integration_11130_11146_20261229/edit-and-color.json).

## 통합 검증

기준판 `7acbe9e8bf`와 통합 후보 `f03abe846985e78789bd5e01d53982329dcc611f`를 비교했다. [검사별 결과](../assets/integration_11130_11146_20261229/README.md)에서 실제 실행한 경로와 범위를 확인할 수 있다.

[쪽별 결과](../assets/integration_11130_11146_20261229/claims.tsv) · [원본과 한컴 인쇄본, 글꼴 공급 해시](../assets/integration_11130_11146_20261229/inputs.json) · [검토 그림 목록](../assets/integration_11130_11146_20261229/panels.tsv) · [보호문서 대조](../assets/integration_11130_11146_20261229/protected.tsv)

| 경로 | 쪽수 | 최저 일치율 | 확인 쪽 | 통합 기준 | 통합 후보 | 그림 |
| --- | ---: | --- | ---: | ---: | ---: | --- |
| [Native Skia](../assets/integration_11130_11146_20261229/images/native/reopened-table-heights/silhouette.tsv) | 2 | 2쪽 99.93% | 2 | 쪽 없음 | 99.93% | [나란히](../assets/integration_11130_11146_20261229/images/native/reopened-table-heights/review_002.png) · [겹쳐서](../assets/integration_11130_11146_20261229/images/native/reopened-table-heights/overlay_002.png) |
| [fresh WASM Canvas2D](../assets/integration_11130_11146_20261229/images/wasm/reopened-table-heights/silhouette.tsv) | 2 | 2쪽 99.93% | 2 | 쪽 없음 | 99.93% | [나란히](../assets/integration_11130_11146_20261229/images/wasm/reopened-table-heights/review_002.png) · [겹쳐서](../assets/integration_11130_11146_20261229/images/wasm/reopened-table-heights/overlay_002.png) |

## 공통 조판 원칙

| 검토 항목 | 판정 | 근거 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 충족 | 일반 PR. 위 head와 접수 이력 및 [통합 검증 기록](../assets/integration_11130_11146_20261229/README.md)을 대조했다. |
| 기존 이슈·해결 PR의 선행 분석 | 충족 | [선행 변경과 반례](../../tech/investigations/integration_11130_11146_20261229/11140.md) |
| 구현 근거와 일반성 | 충족 | 기존 표 위치와 줄 정보를 함께 읽는다. 선언한 높이만으로 다음 문단을 밀지 않는다. |
| 측정·배치 일관성 | 충족 | 편집 화면, HWP 두 번 재저장, HWPX 재열기의 본문 위끝과 표 소속 쪽을 비교했다. |
| 리베이스 반영 PR의 기능 보존 | 비해당 | 이 변경은 해당 경로를 수정하지 않는다. |
| 최종 출력 소비 계약 | 충족 | [실행 경로](../assets/integration_11130_11146_20261229/studio.json)와 아래 출력별 검증을 분리했다. |
| 분할·이어받기 계약 | 충족 | 본문만 앞쪽에 남을 때와 표를 포함해 다음 쪽으로 넘어갈 때를 각각 검사했다. |
| 줄 소속과 점유 높이 | 충족 | 편집 화면, HWP 두 번 재저장, HWPX 재열기의 본문 위끝과 표 소속 쪽을 비교했다. |
| 사례와 증거의 독립성 | 충족 | [입력 해시](../assets/integration_11130_11146_20261229/inputs.json)와 한컴 인쇄본을 사용했다. |
| 기준값 변경 | 비해당 | 공식 하한과 허용치를 유지했다. |
| 회귀 추가·변경의 선행 조건 | 충족 | 위 기준판의 실패와 대조한 검사 묶음은 `issue_11107_inserted_table_reopen`다. |
| 90% 통과 후 확대 판독 | 충족 | 앞쪽에 남는 본문과 2쪽으로 이동한 큰 표의 위치를 확인했다. |
| 주장과 검증 범위 | 충족 | 삽입 표의 뒤 본문이 잘못 밀리거나 당겨지는 네 가지 저장·재열기 조건을 추가로 고쳤다. |

## 남은 범위와 병합 후 처리

[보조원 표](../../../samples/docs1273/3121597.hwpx)는 기준판의 편집 화면부터 2·3쪽에 나뉜다.
보정 후에도 편집과 다시 연 표가 같은 경계에서 갈라진다. 이 문서의 한컴과의 차이는 별도 #11108 범위다.
이번 확인을 #11139의 모든 형식 간 차이나 #10963 전체의 해결로 확대하지 않는다.
병합 뒤 원 PR과 #11107에 표 높이가 복원된 두 쪽의 비교 그림, 저장 후 위치 대조표와 남은 범위를 연결한다.

## Merge 후 contributor PR comment 계획

[Visual Sweep 게시 기준](../../manual/verification/visual_sweep_guide.md#github-merge-comment)에 따라 reopened-table-heights 1쪽, reopened-table-heights 2쪽을 대상으로 Native·fresh WASM의 [쪽별 값](../assets/integration_11130_11146_20261229/claims.tsv)과 [원본 검토 그림 및 수치](../assets/integration_11130_11146_20261229/panel-metrics.tsv)를 제시한다. 이 문서의 원 PR 성과와 보정 여부를 먼저 설명한다. 통합 PR, 병합 SHA, CI와 함께 실루엣·픽셀 일치율·시각 정확도 근사값, 98% 미만 쪽수와 육안 판정을 적는다.

병합 SHA로 고정한 review와 overlay의 바이트와 표시를 확인한다. 지정 리뷰어가 원 PR에 Comment 리뷰로 게시하고 API와 화면에서 본문과 이미지를 다시 확인한다.

## 통합 PR 검사

[통합 PR #11159](https://github.com/edwardkim/rhwp/pull/11159)의 [코드와 검토 기록](https://github.com/edwardkim/rhwp/commit/bbcba8899502151888f206b2edb948b90fc955b5)에서 성공 35건, 건너뜀 7건, 중립 0건을 확인했다. [CI 실행 범위 판정](https://github.com/edwardkim/rhwp/actions/runs/52574326233)도 성공했다. [전체 검토 기록](pr_11159_review.md)에 개별 실행과 병합 후 처리 범위를 기록했다.
