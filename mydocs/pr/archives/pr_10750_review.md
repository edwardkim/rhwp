# PR #10750 검토 — 표 칸 삭제 후 줄 시작 및 점유 높이

## 판정

**메인터너 보정 후 승인.** 정확한 후보 코드의 로컬 검증을 완료했다. [통합 PR #10758](pr_10758_review.md)의 [코드 CI](../assets/issues-oldest-batch31-20261224/code-ci.json)가 통과했다. [전체 로컬 검증](../assets/issues-oldest-batch31-20261224/local-validation.json).

## 원 PR과 보정

- [#10750](https://github.com/edwardkim/rhwp/pull/10750), ArcSolver, 원 head `06f7059c90b258a946fe02976791936125299a0e`, 적용 `17acf98472ffa9fa0209c8ad6f2e86c5ff7256c3`, [#10745](https://github.com/edwardkim/rhwp/issues/10745).
- 저장 줄 시작을 삭제하거나 첫 낱말이 짧아질 때 앞줄의 이용 가능한 폭을 다시 채운다. HWPX 저장 줄 복구는 마지막 줄 내부 편집으로 제한한다. 보존할 상위 저장 줄과 표 캡션 호출도 코드와 관계형 회귀로 확인한다.
- 원 PR 적용본은 삭제된 HWPX 줄 시작을 고쳤지만 지정 최소 높이와 별개인 6줄 외곽 높이가 남아 표 가운데 정렬 글자의 y 위치가 10.67px 이동했다. 인쇄 원본의 외곽 높이를 유지했던 한컴 대조군도 실제 내용에 맞게 줄였다. 보정은 내용 높이에서 유래한 단일 행 HWPX 표만 줄이고 명시적 칸 높이와 보호·다중 행 범위를 보존한다. [원인 및 경계](../../tech/investigations/pr10750/hwpx-cell-delete-height.md).
- [실제 HWP/HWPX와 한컴 2024 Print](../assets/issue10745-cell-delete/README.md), 원래 프레임으로 인쇄한 PDF와 새로 채운 비교본이 양쪽 단위에서 픽셀까지 같다. 보정 전후 실제 삭제 및 저장 결과를 같은 비교 기준으로 검사한다.

## 조판 검토

적용 대상. 문서를 처음 읽을 때의 조판 경로와 별도로 편집 뒤 `LineSeg` 및 표 외곽 높이 계약을 바꾼다. 실제 삭제·저장 및 독립 Print의 전쪽 TSV와 대표 PNG를 연결한다.

| 검토 항목 | 판정 | 근거 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 충족 | 기준 `951ee60c8b7d9568075feb1ae3c006147c0e1f11`, 실행 코드 `2d92de47126d1263cc7417ae812a1540054af406`. 최소 글꼴 nextest 15,969건과 Native Skia 277건을 확인했다. [전체 로컬 검증](../assets/issues-oldest-batch31-20261224/local-validation.json). |
| 기존 이슈·해결 PR의 선행 분석 | 충족 | #10745의 HWPX 저장 줄 시작과 HWP/HWPX 실편집을 대조했다. devel에서 줄 시작이 `0,11,34,57,79,101`, 독립 대조는 `0,23,46,69,91`이다. [원인 분석](../../tech/investigations/pr10750/hwpx-cell-delete-height.md). |
| 구현 근거와 일반성 | 충족 | 칸의 선언 최소 높이를 보존하며 편집 전 내용이 결정한 외곽 높이만 실제 흐름이 줄었을 때 갱신한다. 같은 정렬의 HWP/HWPX, 두 줄바꿈 단위 및 명시 높이 대조를 사용했다. |
| 측정·배치 일관성 | 충족 | 표 높이 측정에 표 배치의 내용 높이 계산기를 쓴다. 삭제 전 9,282 HU, 삭제와 재열기 후 7,682 HU다. 같은 첫 줄 y=137.92px가 재열기까지 유지된다. |
| 리베이스 반영 PR의 기능 보존 | 비해당 | 위 기준으로 세 원 PR을 순서대로 적용했다. |
| 최종 출력 소비 계약 | 충족 | Native Skia Print와 fresh WASM Canvas2D에서 실제 편집·저장본을 각각 독립 한컴 PDF와 비교했다. 양쪽 전쪽 raw 100.00%. |
| 분할·이어받기 계약 | 비해당 | 단일 행 내용 높이와 표 칸 내부 줄 시작 변경이다. 이 보정은 캡션과 다중 행 표에 진입하지 않는다. |
| 줄 소속과 점유 높이 | 충족 | 삭제 때문에 앞으로 당겨진 줄부터 채운다. 외곽 높이와 가운데 정렬 모두 독립 인쇄본으로 확인한다. |
| 사례와 증거의 독립성 | 충족 | 편집할 합성 문서 4종과 한컴 인쇄 입력이 별개다. 원 프레임을 보존해 인쇄한 PDF와 정상 입력 PDF의 픽셀 해시가 단위별로 같다. |
| 기준값 변경 | 비해당 | 기존 정본과 허용치 변경 없음. |
| 회귀 추가·변경의 선행 조건 | 충족 | 독립 한컴 인쇄 기준 양쪽 전쪽 raw 100.00%, 집중 회귀 6건 통과. |
| 90% 통과 후 확대 판독 | 충족 | 표 하단과 왼쪽 셀 다섯 줄의 수직 이동이 사라진 것을 독립 한컴 PDF와 대조했다. |
| 주장과 검증 범위 | 충족 | 실제 편집 API, 저장과 재열기, HWP 및 HWPX, 줄바꿈 단위 0과 1, 명시 셀 최소 높이의 회귀에 해당한다. |

검증 입력 커밋 확인 **충족**. [실제 원본과 Print 입력](../assets/issue10745-cell-delete/README.md) 및 [실행 입력 해시](../assets/issues-oldest-batch31-20261224/input-commit-manifest.json)에 기록한다.


| 편집 입력 | Native 전쪽 | fresh WASM 전쪽 |
| --- | --- | --- |
| 문자 단위 HWP | [100.00%](../assets/issues-oldest-batch31-20261224/10745/native/u0-hwp/silhouette.tsv) · [Overlay](../assets/issues-oldest-batch31-20261224/10745/native/u0-hwp/overlay.png) · [Review](../assets/issues-oldest-batch31-20261224/10745/native/u0-hwp/review.png) | [100.00%](../assets/issues-oldest-batch31-20261224/10745/wasm/u0-hwp/silhouette.tsv) · [Overlay](../assets/issues-oldest-batch31-20261224/10745/wasm/u0-hwp/overlay.png) · [Review](../assets/issues-oldest-batch31-20261224/10745/wasm/u0-hwp/review.png) |
| 문자 단위 HWPX | [100.00%](../assets/issues-oldest-batch31-20261224/10745/native/u0-hwpx/silhouette.tsv) · [Overlay](../assets/issues-oldest-batch31-20261224/10745/native/u0-hwpx/overlay.png) · [Review](../assets/issues-oldest-batch31-20261224/10745/native/u0-hwpx/review.png) | [100.00%](../assets/issues-oldest-batch31-20261224/10745/wasm/u0-hwpx/silhouette.tsv) · [Overlay](../assets/issues-oldest-batch31-20261224/10745/wasm/u0-hwpx/overlay.png) · [Review](../assets/issues-oldest-batch31-20261224/10745/wasm/u0-hwpx/review.png) |
| 낱말 단위 HWP | [100.00%](../assets/issues-oldest-batch31-20261224/10745/native/u1-hwp/silhouette.tsv) · [Overlay](../assets/issues-oldest-batch31-20261224/10745/native/u1-hwp/overlay.png) · [Review](../assets/issues-oldest-batch31-20261224/10745/native/u1-hwp/review.png) | [100.00%](../assets/issues-oldest-batch31-20261224/10745/wasm/u1-hwp/silhouette.tsv) · [Overlay](../assets/issues-oldest-batch31-20261224/10745/wasm/u1-hwp/overlay.png) · [Review](../assets/issues-oldest-batch31-20261224/10745/wasm/u1-hwp/review.png) |
| 낱말 단위 HWPX | [100.00%](../assets/issues-oldest-batch31-20261224/10745/native/u1-hwpx/silhouette.tsv) · [Overlay](../assets/issues-oldest-batch31-20261224/10745/native/u1-hwpx/overlay.png) · [Review](../assets/issues-oldest-batch31-20261224/10745/native/u1-hwpx/review.png) | [100.00%](../assets/issues-oldest-batch31-20261224/10745/wasm/u1-hwpx/silhouette.tsv) · [Overlay](../assets/issues-oldest-batch31-20261224/10745/wasm/u1-hwpx/overlay.png) · [Review](../assets/issues-oldest-batch31-20261224/10745/wasm/u1-hwpx/review.png) |

[devel 낱말 단위 HWPX 65.02%](../assets/issues-oldest-batch31-20261224/10745/before/devel-u1-hwpx/silhouette.tsv) · [높이 보정 전 문자 단위 HWPX 41.37%](../assets/issues-oldest-batch31-20261224/10745/before/before-height-u0-hwpx/overlay.png). 두 값은 각각 같은 단위의 최종 결과와 대조한다.
