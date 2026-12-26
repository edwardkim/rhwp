# PR #10838 리뷰 — 본문 선택 영역과 실제 줄 수

## 최종 판정

**승인 — #10824 해결 범위의 로컬 검증 완료.**

저장 줄보다 길게 그려지는 본문을 양방향으로 선택하면 그려진 줄 전체를 강조하고 복사 범위도 유지한다. 수식은 WASM으로 검사했으며 드래그 화면 확인은 본문과 표 안에 한정했다.

원 head `d8a0bcd7f77090e9f3b6a82771bd19bca2c4f6f9`, 통합 검증 코드 `ea5ea3ba2784ec74f8772f3d6a2db9b094fb9148`. 이 PR의 주장 범위에는 별도 보정이 필요하지 않았다.

병합 직전에 원 PR의 변경 여부와 통합 PR 최신 head CI 및 병합 가능 여부를 재확인한다.

## 접수 정보

리뷰 요청, mergeable과 CI는 문서 작성 당시의 조회 결과다. 병합 전 원 head와 통합 PR의 최신 CI, 병합 가능 여부 및 승인 범위를 다시 확인한다.

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자 | [#10838](https://github.com/edwardkim/rhwp/pull/10838) / anthem82 |
| 관련 이슈 | [#10824](https://github.com/edwardkim/rhwp/issues/10824) 해결 대상 |
| 원 PR base | devel `dd02c9d02b92115294c81d1a57dc735cced24d2e` |
| 원 head | `d8a0bcd7f77090e9f3b6a82771bd19bca2c4f6f9` |
| reviewer·접수 상태 | jangster77, OPEN, 일반 PR. 조회 시 `MERGEABLE` |
| 원 PR CI | [원 head 검사](https://github.com/edwardkim/rhwp/pull/10838/checks) 조회 시 SUCCESS 28, SKIPPED 9, NEUTRAL 1 |
| 리베이스 후 적용 순서 | `64db1b2f174d0e340c872d22507511d2d175cc67` |
| 해당 체리픽 변경량 | 2개 파일, 161줄 추가, 17줄 삭제 |
| 최초 비교 기준 | `87049403ba32bc0957f747955f3feed39730cb74` |
| 리베이스 기준 | `55b98d26fb3a56e394f838d21b570ae1662c2e66` |
| 통합 검증 후보 | `ea5ea3ba2784ec74f8772f3d6a2db9b094fb9148` |
| 리베이스 전후 후보 | `28faec09aa285e5d8cbb4d252617e9ee53d2d0ca` → `fbdb3bf7160614e0cb4cd3d185961544f78afe12` |
| 중간 검증 후보 | `a8be5585944ce254a7b8e193880d82a54ffce48f` |

`review/integration-20261226-selection-table`에서 #10838·#10870·#10871·#10873·#10875·#10876을 번호순으로 적용했다.
리베이스한 17개 커밋은 충돌 없이 적용됐고 통합 트리는 사전 시뮬레이션과 같았다.
초기 대조 수치는 각 표의 실행 시점에 해당한다. 통합 검증 후보의 결과는 [최종 검증](#최종-검증)에 구분한다.

## 변경과 검토 범위

저장 줄 하나가 여섯 줄로 그려진 HWPX를 드래그하면 선택 사각형이 첫 줄에만 생겼다.
원 PR은 `src/document_core/queries/cursor_nav.rs`에서 본문 문단이 걸친 쪽만 조회하고,
저장 줄 수와 실제 줄 수가 다를 때 `collect_rendered_line_starts`가 찾은 시작점으로 사각형을 나눈다.
이음오피스의 선행 수정과 [사용 허락](https://github.com/pblsketch/ieumoffice/issues/1065)은 원 PR에서 밝혔다.
이 항목의 별도 메인터너 코드 보정은 없다.

본문 선택 영역 조회와 `tests/cases/body_selection_rendered_lines.rs`만 바뀌었다.
같은 줄 수의 정상 문단은 기존 경계를 따르고, 선택 사각형을 만들기 위해 문단의 저장 정보나 쪽을 다시 쓰지 않는다.
선택 강조는 인쇄 PDF에 담기지 않는다. 화면에 그려진 줄, 선택 방향, 양 끝 경계와 복사 문자열을 직접 대조한다.

## 검증 입력과 결과

최초 기준과 중간 후보에서 같은 합성 HWPX를 열어 Node의 fresh WASM과 Chrome 159 Studio를 대조했다. 로컬 실행은 `selection/compare-r6.mjs`와 `selection/studio-r6.mjs` 순서였다.
입력은 검증용으로 생성한 합성 문서다. 원 PR의 회귀 검사는 본문 줄 경계와 선택 범위를 대조한다.

| 검사 | 최초 기준 | 중간 후보 |
| --- | ---: | ---: |
| Node WASM | 54/63 | 63/63 |
| Chrome Studio 정·역방향 드래그 | 22/28 | 28/28 |
| 6줄 문단에서 저장 줄 1개 / 2개일 때 칠한 줄 수 | 1 / 2 | 6 / 6 |
| 4쪽에 걸친 120줄 중 칠한 줄 수 | 8 | 120 |

장문은 41·27·27·25줄로 나뉘며 후보가 네 쪽의 선택을 모두 덮었다. 강제 줄바꿈과 표 안의 선택은 양방향으로 확인했고 수식은 Node 검사에 포함했다.
Native 4개 시험은 앞선 후보 `9a3d1e5ba3`에서 통과했다.

<details>
<summary>중간 후보의 선택 검사용 합성 입력 SHA-256</summary>

| 파일 | SHA-256 |
| --- | --- |
| `normal.hwpx` | `51d79a86532b532e6b96203930898fc704c5b4ace1e01d8377f17ea61bd96b7f` |
| `one.hwpx` | `90152552fc6d28508fedfbf05dd1503258159cd0d29070d39098c96056b24063` |
| `two.hwpx` | `544dcb03423b212e02374db1602b6cf1bc2ce0842156f8c954e7565706c1a320` |
| `none.hwpx` | `38441890d7fbc7e572b7d65f8061f6979f00a6997dd4d9cd51447735cd1ddcff` |
| `longFull.hwpx` | `b24c45d22de0afc6b3a5f6ccc65c15cceb75143cce51932898c600a4db714349` |
| `longOne.hwpx` | `2339c0e073f69ebfe82ca0488f2480b3d873cdf2a12ea73573a8d7db8bd4d6cd` |
| `para0-wrap.hwpx` | `2b61c91cf8db8b0f44bb4d237e3c471e545b5785795d9443bc673d35152e05be` |
| `one-cell.hwpx` | `7b565e02d2d5d85dfae8ba14b69e118d2a5132cf981a195fda5392d3182f612d` |
| `core-export-inline-equation.hwpx` | `74ea3842d51c8e1f3a52e6c5c55ebfec02af78629363361cc4659841d17fecfd` |

</details>

## 조판 원칙 준수 검토

적용 범위는 본문 선택 표시다. `cursor_nav.rs`가 렌더 트리에서 읽는 줄 경계와 Studio의 선택 사각형을 검토했다. 문서 조판과 인쇄 출력은 변경하지 않는다. 초기 수치는 중간 후보 `a8be558594`의 기록이며 최종 후보 확인은 [최종 검증](#최종-검증)에 구분한다.

| 검토 항목 | 검토 근거 | 판정 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 접수 표의 원 head와 통합 후보를 각각 검증했다. 최종 회귀와 원 PR CI는 별도로 기록했다. [근거](#최종-검증) | 충족 |
| 기존 이슈·해결 PR의 선행 분석 | [#9424](pr_9424_review.md)의 #9139 보정 `a37c9cce46`은 저장 줄을 생략한 문단과 본문 수식을 다뤘다. #10824는 실제 저장 줄이 1개 또는 2개 남은 6줄 문단에서 각각 1·2줄만 선택되는 경우다. | 충족 |
| 구현 근거와 일반성 | `collect_rendered_line_starts`는 문단이 있는 쪽에서 구역·문단·셀 경로를 대조한다. 머리말·꼬리말·바탕쪽·각주·캡션은 본문에서 제외한다. 특정 쪽이나 글자 수로 줄을 추측하지 않는다. | 충족 |
| 측정·배치 일관성 | 실제 `TextLine`의 시작점을 정렬하고 중복을 제거해 선택 범위와 교차시킨다. 일반 본문의 실제 줄 수와 저장 줄 수가 같으면 기존 경계를 사용한다. 캐럿과 같은 트리를 읽으며 조판 높이는 쓰지 않는다. | 충족 |
| 리베이스 반영 PR의 기능 보존 | 선행 #10881 기준과 후보에서 호환 PDF 6개 및 추출 텍스트가 바이트 단위로 같았다. 이 PR의 적용 결과는 아래 최종 검증에서 확인했다. [근거](#최종-검증) | 충족 |
| 최종 출력 소비 계약 | Node 63/63과 Chrome Studio 드래그 28/28을 확인했다. 1개·2개 저장 줄 모두 화면의 6줄이 선택됐다. [근거](#최종-검증) | 충족 |
| 분할·이어받기 계약 | 기존 쪽 소속을 조회할 뿐 문단·표를 자르거나 높이를 예약하지 않는다. 4쪽 선택은 이미 배치된 줄의 순회 검사다. | 비해당 |
| 줄 소속과 점유 높이 | 4쪽의 41·27·27·25줄 중 선택된 줄이 8개에서 120개로 늘었다. 단일 줄 안의 부분 선택과 저장 줄이 온전한 문단도 비교했다. 줄 높이·기준선·문단 간격은 변경하지 않는다. | 충족 |
| 사례와 증거의 독립성 | `body_selection_rendered_lines.rs`는 저장 줄을 줄인 합성 문서의 관계 검사다. 줄 수·끝점·복사 문자열과 Chrome 화면을 대조했다. 실제 한컴 인쇄본의 재현성을 주장하지 않는다. | 충족 |
| 기준값 변경 | 선택 표시용 합성 입력에 문서 쪽수·실루엣 하한이나 고정 좌표를 설정하지 않는다. | 비해당 |
| 회귀 추가·변경의 선행 조건 | 편집 화면에서만 보이는 선택 강조를 검사한다. 인쇄 페이지의 좌표·화면 해시·일치율을 기대값으로 쓰는 렌더링 회귀가 없다. | 비해당 |
| 90% 통과 후 확대 판독 | Print PDF에는 선택 강조가 없다. 실제 화면의 정방향·역방향 선택, 강제 줄바꿈과 셀 경계는 출력 소비 항목에서 확인한다. | 비해당 |
| 주장과 검증 범위 | 저장 줄보다 길게 그려지는 본문을 양방향으로 선택하면 그려진 줄 전체를 강조하고 복사 범위도 유지한다. 수식이 포함된 선택은 Node 경로에서 확인했다. [근거](#최종-검증) | 충족 |

## 최종 검증

### PR별 검증 결과

[선택 범위와 Studio 검증](../assets/integration_10838_10875_20261226/selection-evidence/README.md)에서 합성 HWPX 6개와 두 방향 드래그를 대조했다. 저장 줄 1개와 2개인 문단 모두 그려진 6줄을 따라 강조했다. 선택 방향, 오프셋과 복사 문자열도 비교했다. 수식 경계는 Node의 WASM 호출로 확인했다.

[한 줄 저장 화면](../assets/integration_10838_10875_20261226/selection-evidence/images/selection-candidate-one.png) · [두 줄 저장 화면](../assets/integration_10838_10875_20261226/selection-evidence/images/selection-candidate-two.png) · [입력 해시](../assets/integration_10838_10875_20261226/selection-inputs.tsv)

### 통합 회귀·측정 증거

검증 입력 커밋 확인 **충족**. 코드 측정 후 원본과 인쇄본을 보존한 커밋은 기준 입력과 새 입력을 함께 확인한 `a237449d70a333b4ff4d4980f99633392e2f6626`다. [원본·인쇄본 해시](../assets/integration_10838_10875_20261226/documents.tsv), [신규 Print](../assets/integration_10838_10875_20261226/print-references.tsv), [편집본](../assets/integration_10838_10875_20261226/form-evidence/sources.tsv), [선택 재현본](../assets/integration_10838_10875_20261226/selection-inputs.tsv)의 저장소 경로와 Git 파일을 대조했다. 작업 폴더에서 먼저 검증한 사본은 커밋의 파일과 바이트가 같다.

집중 회귀 120건, 전체 nextest 16,178건 통과. Native Skia의 CI 대상과 검사 목록 대조, Clippy, 문서 테스트, release 빌드·라이브러리 검사까지 마쳤다. [통합 검증과 실행 범위](../assets/integration_10838_10875_20261226/README.md) · [보호문서 24종 5,264행](../assets/integration_10838_10875_20261226/protected/summary.tsv) · [쪽별 대조](../assets/integration_10838_10875_20261226/pages.tsv) · [선행 PDF 내보내기](../assets/integration_10838_10875_20261226/pdf-preservation.tsv).

[검증 입력과 커밋 대조](../assets/integration_10838_10875_20261226/README.md#검증-입력)는 코드와 증적의 범위를 구분한다. 측정 코드는 `ea5ea3ba2784ec74f8772f3d6a2db9b094fb9148`이다. WASM은 Mac에서 새로 만든 로컬 빌드를 썼다. Studio는 Canvas2D와 CanvasKit으로 같은 문서를 열고 [실제 렌더러와 화면](../assets/integration_10838_10875_20261226/selection-evidence/README.md)을 확인했다.

## 통합 PR 반영

[통합 PR #10901](https://github.com/edwardkim/rhwp/pull/10901)의 코드 후보 `38e05151af86b30c5653cd55fa6ba5a431e57688`에서 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/51971103387/job/160695440186)와 [정책 검사](https://github.com/edwardkim/rhwp/actions/runs/51974200218)가 통과했다. [통합 검토](pr_10901_review.md)에 전체 결과를 기록했다. 이 문서 커밋 이후의 검사와 병합은 별도로 확인한다.

## Merge 후 contributor PR comment 계획

병합 후 원 PR에 한국어 존댓말로 기여에 감사드리고 통합 PR·병합 SHA·CI·검증 기록을 안내한다. 저장 줄이 부족한 본문의 선택과 복사, 정상 문단과 표 안에서의 동작을 구분한다. 선택은 인쇄물에서 확인할 수 없으므로 정·역방향 드래그와 복사 결과를 쪽별로 제시한다.

임시 검증 위치는 `output/pr-review/integration-10838-10873-20261226/`이다. 병합 후에는 아래의 저장소 증적을 사용한다.

[문단 선택 두 화면](../assets/integration_10838_10875_20261226/selection-evidence/README.md)에서 최초 기준의 6개 드래그 누락이 0개가 됐다. 화면은 병합 SHA로 고정한다.

검증 자료의 devel 반영을 확인한 뒤 `--body-file`로 게시하고 API와 화면에서 본문과 증적 링크를 확인한다.
