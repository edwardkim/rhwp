# PR #10871 리뷰 — 다른 문단 편집 후 표의 위치

## 최종 판정

**메인터너 보정 후 수용 가능 — 표가 있는 문서의 편집·저장의 로컬 검증 완료.**

다른 문단을 편집할 때 앞 표의 저장 위치를 보존한다. 표 앞에 줄을 넣고 HWPX로 저장할 때 빈 줄 간격을 두 번 더하던 경로도 고쳤다. 형식 전환의 좌표 비교에는 편집 내용이 같은 HWP 인쇄본을 사용했다.

원 head `318e3eaaa319847ece4974965b6426cf9502c148`, 통합 검증 코드 `ea5ea3ba2784ec74f8772f3d6a2db9b094fb9148`. 메인터너 jangster77의 주요 보정은 `525025bf70`, `ea5ea3ba27`이다.

병합 직전에 원 PR의 변경 여부와 통합 PR 최신 head CI 및 병합 가능 여부를 재확인한다.

## 접수 정보

리뷰 요청, mergeable과 CI는 문서 작성 당시의 조회 결과다. 병합 전 원 head와 통합 PR의 최신 CI, 병합 가능 여부 및 승인 범위를 다시 확인한다.

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자 | [#10871](https://github.com/edwardkim/rhwp/pull/10871) / jwgo |
| 관련 이슈 | 별도 이슈 없음. [#9817](https://github.com/edwardkim/rhwp/issues/9817)은 관련 변경 참조 |
| 원 PR base | devel `23039c5b2673d7497ff39391a42128abc3108c78` |
| 원 head | `318e3eaaa319847ece4974965b6426cf9502c148` |
| reviewer·접수 상태 | jangster77, OPEN, 일반 PR. 조회 시 `MERGEABLE` |
| 원 PR CI | [원 head 검사](https://github.com/edwardkim/rhwp/pull/10871/checks) 조회 시 SUCCESS 31, SKIPPED 8, NEUTRAL 1 |
| 리베이스 후 적용 순서 | `648dd80e6ee3cf17bba68dca9e3342999cccd74c` |
| 해당 체리픽 변경량 | 25개 파일, 634줄 추가, 10줄 삭제 |
| 최초 비교 기준 | `87049403ba32bc0957f747955f3feed39730cb74` |
| 리베이스 기준 | `55b98d26fb3a56e394f838d21b570ae1662c2e66` |
| 통합 검증 후보 | `ea5ea3ba2784ec74f8772f3d6a2db9b094fb9148` |
| 리베이스 전후 후보 | `28faec09aa285e5d8cbb4d252617e9ee53d2d0ca` → `fbdb3bf7160614e0cb4cd3d185961544f78afe12` |
| 중간 검증 후보 | `a8be5585944ce254a7b8e193880d82a54ffce48f` |

`review/integration-20261226-selection-table`에서 #10838·#10870·#10871·#10873·#10875·#10876을 번호순으로 적용했다.
리베이스한 17개 커밋은 충돌 없이 적용됐고 통합 트리는 사전 시뮬레이션과 같았다.
초기 대조 수치는 각 표의 실행 시점에 해당한다. 통합 검증 후보의 결과는 [최종 검증](#최종-검증)에 구분한다.

## 변경과 검토 범위

신청서의 넷째 문단에 글자 하나를 입력하자 그 앞의 표 두 개가 12.8px 내려가고 2쪽이 3쪽으로 늘었다.
입력한 글자를 지워도 표 여섯 개가 원래 위치를 벗어났다. 원 PR은 편집했다는 이유만으로 모든 표의 저장 프레임을 버리던
`query_original_control_table_frame`을 수정했다. 표와 해당 문단·다음 문단의 저장 줄이 유효할 때만 원래 위치를 쓴다.
본문의 실제 흐름이 1px 넘게 달라지면 다시 배치한다.

### 메인터너 보정과 이유

편집 뒤 표의 위치는 저장 후 다시 연 결과와 같아야 한다. 편집으로 실제 높이가 달라진 뒤쪽 표까지 고정하면 안 된다.
원 PR을 다시 빌드해 여섯 경우의 쪽수와 표 위치가 편집 직후와 재열기 후 일치하는 것을 확인했다.
메인터너는 한컴 인쇄본과 별도로 대조해 발견한 표 뒤 공백의 줄바꿈, 표를 피할 때 문단 앞 간격의 중복,
내용 없이 왼쪽 선만 있는 마지막 칸 때문에 앞 열까지 줄어드는 문제를 `525025bf70`에서 보정했다.
`tests/cases/table_frame_after_edit.rs`는 앞 표의 보존과 흐름이 바뀌는 경우를 구분한다.

## 검증 입력과 결과

- 원본 `samples/issue9817/18287769_food_truck_form.hwp` (저장소 수록), SHA-256 `842f60f2eb1a1710507e2fcaf4b4b9d8dea7a91e7f66935502beef5a470bb472`
- 대조본 `pdf/issue9817/18287769_food_truck_form-2020.pdf` (저장소 수록), SHA-256 `998339f6a3c56608d16ef72c67a9db0ffadb93cea01868cb15a69fd6a48fddc3`. 신청서 2쪽. Creator Hwp 2020 11.0.0.9172, Producer Hancom PDF 1.3.0.550.
- 원본 `samples/hwpx/hancom-hwp/hwpx-01.hwp` (저장소 수록), SHA-256 `767eaff699e8063cade49eda7f9384bc99d085e9083a717d7ae43d9dd95c7cc9`
- 대조본 `pdf/integration_10838_10875_20261226/hwpx-01-2024.pdf` (지정 MCP 한글 2024 Print), SHA-256 `d126e588c88839ffb05780d43071603541f1f5e34070da2ae196cf7f1f78c056`. 보도자료 9쪽. Creator Hwp 2024 13.0.0.4225, Producer Hancom PDF 1.3.0.550.

원 PR이 제시한 보도자료 `pdf/hwpx/hancom-hwp/hwpx-01-hwp-2020.pdf`의 Creator가 `Hwp 2022 0.0.0.0`이므로
보도자료 원본은 양쪽 모두 지정 MCP의 한컴 2024 Print로 다시 대조했다.
`scripts/visual_sweep.py`의 96 DPI, compat 2022, raw 실루엣 일치율 기준이다.

| 원본에 입력 후 삭제 | 원 PR 제출 1쪽 Native / WASM | 원 PR 재측정 1쪽 | 초기 통합본 `9a3d1e5ba3` 1쪽 |
| --- | --- | --- | --- |
| 신청서 | 98.88 / 98.89 | 98.86 / 98.84 | 100.00 / 99.99 |
| 보도자료 | 99.93 / 99.93 (구 PDF) | 100.00 / 100.00 | 100.00 / 100.00 |

제출 자료는 [Native](../assets/table-frame-after-edit/head/native/)와 [fresh WASM](../assets/table-frame-after-edit/head/wasm/)에 있다.
보도자료의 서로 다른 인쇄본 사이 점수로 개선 폭을 판단하지 않는다.

## 편집 직후와 재열기

편집본 6종은 `samples/integration_10838_10875_20261226/`, 비교 인쇄본은 `pdf/integration_10838_10875_20261226/`에 대응한다. [지정 MCP 인쇄 목록](../assets/integration_10838_10875_20261226/print-references.tsv)에 편집본별 입력과 PDF의 해시, 인쇄 버전과 쪽수를 기록했다.

중간 후보 `a8be558594`에서 저장한 편집본 여섯 개는 각각 지정 MCP가 받은 HWP와 SHA-256이 같았다.
한 글자·긴 문장 입력은 저장 바이트가 바뀌어 두 번째 인쇄본을 사용했다. 편집본은 전부 한컴 2020
11.0.0.9172의 `hancom2020_pdf_driver_one_up` 인쇄본과 비교했다. 보도자료 원본의 2024 대조와는 별도 검사다.
두 시점의 쪽별 점수가 같은 21쪽을 두 경로에서 비교했다. 아래는 84행의 경로별 최저값이다.

| 편집 | 쪽수 | Native | fresh WASM |
| --- | ---: | ---: | ---: |
| 한 글자 입력 (`form-type`) | 2 | 99.61% | 99.64% |
| 긴 문장 입력 (`form-long`) | 3 | 99.56% | 99.62% |
| 문단 분할 (`form-split`) | 2 | 100.00% | 99.99% |
| 표 앞 빈 문단 (`form-before`) | 3 | 100.00% | 99.99% |
| 신청서 입력 후 삭제 (`form-undo`) | 2 | 100.00% | 99.99% |
| 보도자료 입력 후 삭제 (`press-undo`) | 9 | 99.20% | 99.23% |

신청서 5종의 PNG는 편집 직후와 재열기 후 동일했다. 보도자료 1쪽은 획 가장자리의 RGB가 달랐으나
표 위치가 같았고 두 경로 모두 100.00%였다. 후속 후보 `63dae849ad`에서 여섯 편집본의 바이트와
편집 직후·재열기 간 쪽수 및 표 위치 일치를 다시 확인했다. 위 점수는 `a8be558594`에서 측정했다.

<details>
<summary>편집본과 한컴 2020 Print 대조본의 SHA-256</summary>

| 편집본 | 저장 HWP | 한컴 PDF |
| --- | --- | --- |
| `form-type` | `10e4a18daf2d368a2b9dbdf6b211d499b072151fc6d941d0982ebd3e2a4caec4` | `c0019790eb0d701f59a01a41857119655ed16af8ede8c6c26e16b40f0544c7b8` |
| `form-long` | `d5b765794347553c8d2ba5368943a9aeb3277aaad671ae7a433e7815bbd87608` | `60ce8e53688188291b490a75f67341e0a22939466ab11635e513376944280f17` |
| `form-split` | `a8784804998bf1a858a9c1e68b2e8bf829f8daec6cb50e4b70e322cda7d567ba` | `6720bb0e826aecb38a6a7ccd4cf418a3ef4ea6da59284b0887479b12f7766875` |
| `form-before` | `2d0f92ab5f3cbb2a49fb5734c95779759ab618b81e94922eaa1067c8e66e2089` | `803e77ee9dcab3c8bc25a4895582a69d8236ce95a7a59a6004711ebc3c6c344d` |
| `form-undo` | `f3d185934c021c85f5a3f5e1f36ab37ce4d806140591400052153cd6bb374c7a` | `c9ed24a6d3956f459ebbe63fcdd005bed66788d4d9c0ca7478b1c7e3eafdfa46` |
| `press-undo` | `a57ae0a8c217d5eaa414980f2981aff9356b7cbf73800a6ebbcb2e0e77d044ae` | `7d16da13497a99d47b4db95e12b7e40f5cece6aabd241aaf620b35a3839324e5` |

</details>

### HWP에서 HWPX로 저장할 때의 추가 보정

`form-before`를 HWP로 다시 열면 신청서 첫 쪽의 둘째 표 선은 y=232.61px에 놓였다. 독립 한컴 2020 인쇄본의 이중선은 96dpi에서 231.59px와 233.03px다. 같은 편집본을 `169dca8fc7`에서 HWPX로 저장해 열면 y=239.28px가 됐고, 뒤의 표도 500HU(약 6.67px)씩 밀렸다. HWP끼리만 저장·재열기하면 드러나지 않는 차이다.

첫 표의 높이에 이미 포함된 줄의 앞 간격을 HWPX에서 중복 적용했다. `ea5ea3ba27`에서 HWP5 변환 표식이 있는 HWPX에 같은 간격 규칙을 적용했다. 원래 HWPX로 작성한 문서와 분할된 표 조각, 쪽 경계는 별도 조건으로 유지했다. 회귀 검사는 형식을 바꾼 뒤 두 번째부터 여섯 번째까지의 표 위치를 비교한다.

## 조판 원칙 준수 검토

표의 저장 위치를 다시 쓰는 조건과, 실제로 흐름이 변한 편집에서 위치를 다시 계산하는 조건을 나눠 검토했다. [통합 보정 분석](../assets/integration_10838_10875_20261226/analysis.md)과 [최종 검증](#최종-검증)에서 편집 직후, HWP 재열기, HWPX 형식 전환을 각각 확인한다.

| 검토 항목 | 검토 근거 | 판정 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 접수 표의 원 head와 통합 후보를 각각 검증했다. 최종 회귀와 원 PR CI는 별도로 기록했다. [근거](#최종-검증) | 충족 |
| 기존 이슈·해결 PR의 선행 분석 | #9817의 [#10482](pr_10482_review.md) 반영 `edcc8fe44b`과 [#10583](pr_10583_review.md) 제품 `2d5c0a40f4`은 빈 앵커 표의 원점을 다뤘다. 최초 기준에서 다른 문단에 한 글자를 넣자 앞 표 두 개가 12.8px 내려가 2쪽에서 3쪽이 됐다. | 충족 |
| 구현 근거와 일반성 | `query_original_control_table_frame`은 단일 단과 유효한 저장 조판을 전제로 한다. 편집 시 표·호스트·후속 문단의 줄 출처를 다시 확인하며, 표 안 글을 다시 나눴거나 현재 흐름과 저장 위치가 달라지면 재사용을 거절한다. | 충족 |
| 측정·배치 일관성 | `typeset/table/block/entry.rs`의 프레임 조회와 `whole_fit.rs`의 수용 검사를 대조했다. 빈 줄의 앞 간격은 `typeset/paragraph/flow.rs`와 `layout.rs`에서 같은 소비량을 조회한다. 저장 좌표에 맞추며 이미 줄인 양은 배치에서 다시 빼지 않는다. | 충족 |
| 리베이스 반영 PR의 기능 보존 | 선행 #10881 기준과 후보에서 호환 PDF 6개 및 추출 텍스트가 바이트 단위로 같았다. 이 PR의 적용 결과는 아래 최종 검증에서 확인했다. [근거](#최종-검증) | 충족 |
| 최종 출력 소비 계약 | 편집한 6개 HWP를 각 인쇄본과 대조했다. 저장 전후, 형식 전환 및 실제 Studio 두 렌더러도 따로 확인했다. [근거](#최종-검증) | 충족 |
| 분할·이어받기 계약 | 한 글자 입력·본문 분할은 2쪽, 긴 입력·표 앞 빈 줄 추가는 3쪽이다. 한 글자 입력·본문 분할은 2쪽, 긴 입력·표 앞 빈 문단 추가는 3쪽이다. 편집 후 재열기에서도 쪽수와 표 위치를 확인했다. [근거](#최종-검증) | 충족 |
| 줄 소속과 점유 높이 | 빈 문단의 앞 간격을 한 번만 반영했다. 두 번째 표 윗변은 HWPX로 변환한 뒤에도 인쇄본 이중선 안의 232.61px다. [근거](#최종-검증) | 충족 |
| 사례와 증거의 독립성 | 실제 신청서와 보도자료의 편집 저장본을 지정 MCP 한컴 2020으로 인쇄했다. 첫 문단 분할 HWP는 기준판·원 PR·`169dca8fc7` 모두 `2d0f92ab5f3c…`다. 해당 PDF는 HWPX 전환본에 대한 상대 위치 확인에만 사용한다. | 충족 |
| 기준값 변경 | 신규 편집본의 한컴 정답 쪽수는 `form-type` 2, `form-long` 3, `form-split` 2, `form-before` 3, `form-undo` 2, `press-undo` 9쪽이다. 기존 쪽수 허용치를 유지했다. 원본과 Print 출처 및 쪽수가 확인된 경우만 새로 등록했다. 보호문서 하한을 내리지 않았다. [근거](#최종-검증) | 충족 |
| 회귀 추가·변경의 선행 조건 | 회귀가 다루는 재현 문서의 독립 인쇄본과 최종 후보를 전쪽 대조했다. 해당 문서 최저 98.00% 이상을 확인했다. [근거](#최종-검증) | 충족 |
| 90% 통과 후 확대 판독 | 신청서 1쪽 둘째 표의 MCP 이중선은 96dpi에서 y=231.59·233.03px다. 최종 검증에 연결한 원본·인쇄본 비교와 오버레이로 주요 차이의 위치 및 앞뒤 내용을 확인했다. [근거](#최종-검증) | 충족 |
| 주장과 검증 범위 | 다른 문단을 편집할 때 앞 표의 저장 위치를 보존한다. 표 앞에 줄을 넣고 HWPX로 저장할 때 빈 줄 간격을 두 번 더하던 경로도 고쳤다. 측정 범위와 남은 차이는 최종 검증에 구분했다. [근거](#최종-검증) | 충족 |

## 최종 검증

### PR별 검증 결과

[신청서와 보도자료 대조](../assets/integration_10838_10875_20261226/form-evidence/README.md)에서 원 PR의 열기·입력 취소 44행을 대조했다. [편집 직후와 다시 열기](../assets/integration_10838_10875_20261226/form-evidence/edit-comparison.tsv)는 편집본 6개 21쪽을 출력 경로별로 보았다. 각 편집과 동일한 HWP를 지정 MCP로 인쇄했다. [두 번 연속 저장](../assets/integration_10838_10875_20261226/form-evidence/save-chains.tsv)에서는 같은 형식 40건과 다른 형식 40건을 확인했다.

HWP에 빈 문단을 추가한 뒤 HWPX로 변환해 다시 열면 두 번째 표의 위쪽이 239.28px에서 232.61px로 돌아온다. 한컴 인쇄본 이중선 범위 231.59~233.03px 안이다. [별도 형식 전환 대조](../assets/integration_10838_10875_20261226/format-conversion/cross-format.tsv)에서 신청서 1쪽은 Native 60.53 → 100.00%, fresh WASM 60.63 → 99.99%였다. 2·3쪽은 두 경로 모두 100.00%다. 이 비교에는 변환 전과 내용이 같은 편집 HWP의 인쇄본을 썼다.

[Native 보정 전](../assets/integration_10838_10875_20261226/format-conversion/native-r12-review.png) · [보정 후](../assets/integration_10838_10875_20261226/format-conversion/native-r13-review.png) · [WASM 보정 전](../assets/integration_10838_10875_20261226/format-conversion/wasm-r12-review.png) · [보정 후](../assets/integration_10838_10875_20261226/format-conversion/wasm-r13-review.png)

### 통합 회귀·측정 증거

검증 입력 커밋 확인 **충족**. 코드 측정 후 원본과 인쇄본을 보존한 커밋은 기준 입력과 새 입력을 함께 확인한 `a237449d70a333b4ff4d4980f99633392e2f6626`다. [원본·인쇄본 해시](../assets/integration_10838_10875_20261226/documents.tsv), [신규 Print](../assets/integration_10838_10875_20261226/print-references.tsv), [편집본](../assets/integration_10838_10875_20261226/form-evidence/sources.tsv), [선택 재현본](../assets/integration_10838_10875_20261226/selection-inputs.tsv)의 저장소 경로와 Git 파일을 대조했다. 작업 폴더에서 먼저 검증한 사본은 커밋의 파일과 바이트가 같다.

집중 회귀 120건, 전체 nextest 16,178건 통과. Native Skia의 CI 대상과 검사 목록 대조, Clippy, 문서 테스트, release 빌드·라이브러리 검사까지 마쳤다. [통합 검증과 실행 범위](../assets/integration_10838_10875_20261226/README.md) · [보호문서 24종 5,264행](../assets/integration_10838_10875_20261226/protected/summary.tsv) · [쪽별 대조](../assets/integration_10838_10875_20261226/pages.tsv) · [선행 PDF 내보내기](../assets/integration_10838_10875_20261226/pdf-preservation.tsv).

[검증 입력과 커밋 대조](../assets/integration_10838_10875_20261226/README.md#검증-입력)는 코드와 증적의 범위를 구분한다. 측정 코드는 `ea5ea3ba2784ec74f8772f3d6a2db9b094fb9148`이다. WASM은 Mac에서 새로 만든 로컬 빌드를 썼다. Studio는 Canvas2D와 CanvasKit으로 같은 문서를 열고 [실제 렌더러와 화면](../assets/integration_10838_10875_20261226/selection-evidence/README.md)을 확인했다.

## 통합 PR 반영

[통합 PR #10901](https://github.com/edwardkim/rhwp/pull/10901)의 코드 후보 `38e05151af86b30c5653cd55fa6ba5a431e57688`에서 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/51971103387/job/160695440186)와 [정책 검사](https://github.com/edwardkim/rhwp/actions/runs/51974200218)가 통과했다. [통합 검토](pr_10901_review.md)에 전체 결과를 기록했다. 이 문서 커밋 이후의 검사와 병합은 별도로 확인한다.

## Merge 후 contributor PR comment 계획

병합 후 원 PR에 한국어 존댓말로 기여에 감사드리고 통합 PR·병합 SHA·CI·검증 기록을 안내한다. 다른 문단의 편집으로 앞 표가 움직이던 문제와 추가 보정 범위를 구분한다. 신청서·보도자료 편집본 여섯 개에서 편집 직후와 저장 후의 쪽수·표 위치, HWPX로 바꾼 경우를 설명한다.

[Visual Sweep 판정 방법](https://github.com/edwardkim/rhwp/blob/devel/mydocs/manual/verification/visual_sweep_guide.md#github-merge-comment)과 함께 문서별 실제 쪽수, 후보 수, 출력 경로별 raw 지표와 직접 판독 결과를 적는다.
대표 review·overlay는 `mydocs/pr/assets/integration_10838_10875_20261226/` 아래의 해당 쪽 자료를 쓴다. `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10838_10875_20261226/<PNG 상대 경로>` 형식으로 병합 커밋에 고정하고 응답·이미지·해시를 확인한다.

임시 검증 위치는 `output/pr-review/integration-10838-10873-20261226/`이다. 병합 후에는 아래의 저장소 증적을 사용한다.

| 입력과 쪽 | 출력 | raw % | pixel match % | 잉크 일치율 % | 검출 항목 수 | 최종 그림 |
| --- | --- | --- | --- | --- | --- | --- |
| form-undo 1 | native | 100.00 | 95.94306 | 65.86674 | 0 | [review](../assets/integration_10838_10875_20261226/form-evidence/images/form-undo-candidate-native-001-review.png) · [overlay](../assets/integration_10838_10875_20261226/form-evidence/images/form-undo-candidate-native-001-overlay.png) |
| press-undo 1 | native | 100.00 | 93.34941 | 59.49602 | 0 | [review](../assets/integration_10838_10875_20261226/form-evidence/images/press-undo-candidate-native-001-review.png) · [overlay](../assets/integration_10838_10875_20261226/form-evidence/images/press-undo-candidate-native-001-overlay.png) |
| form-open 1 | native | 100.00 | 95.94306 | 65.86674 | 0 | [review](../assets/integration_10838_10875_20261226/form-evidence/images/form-open-candidate-native-001-review.png) · [overlay](../assets/integration_10838_10875_20261226/form-evidence/images/form-open-candidate-native-001-overlay.png) |
| press-open 1 | native | 100.00 | 93.66202 | 61.14414 | 0 | [review](../assets/integration_10838_10875_20261226/form-evidence/images/press-open-candidate-native-001-review.png) · [overlay](../assets/integration_10838_10875_20261226/form-evidence/images/press-open-candidate-native-001-overlay.png) |
| form-undo 1 | wasm | 99.99 | 96.19607 | 68.07988 | 0 | [review](../assets/integration_10838_10875_20261226/form-evidence/images/form-undo-candidate-wasm-001-review.png) · [overlay](../assets/integration_10838_10875_20261226/form-evidence/images/form-undo-candidate-wasm-001-overlay.png) |
| press-undo 1 | wasm | 100.00 | 93.40273 | 60.18251 | 0 | [review](../assets/integration_10838_10875_20261226/form-evidence/images/press-undo-candidate-wasm-001-review.png) · [overlay](../assets/integration_10838_10875_20261226/form-evidence/images/press-undo-candidate-wasm-001-overlay.png) |
| form-open 1 | wasm | 99.99 | 96.19607 | 68.07988 | 0 | [review](../assets/integration_10838_10875_20261226/form-evidence/images/form-open-candidate-wasm-001-review.png) · [overlay](../assets/integration_10838_10875_20261226/form-evidence/images/form-open-candidate-wasm-001-overlay.png) |
| press-open 1 | wasm | 100.00 | 93.7965 | 62.27053 | 0 | [review](../assets/integration_10838_10875_20261226/form-evidence/images/press-open-candidate-wasm-001-review.png) · [overlay](../assets/integration_10838_10875_20261226/form-evidence/images/press-open-candidate-wasm-001-overlay.png) |

전쪽 실행에서 얻은 점수와 그림이다. 잉크 일치율은 `visual_accuracy_proxy_percent`다. 검출 항목 수만 해당 쪽을 골라 수행한 상세 검사의 결과다. [전쪽과 상세 검사 구분](../assets/integration_10838_10875_20261226/panel-metrics.tsv)에 두 실행의 픽셀 및 raw 차이를 남겼다. [WASM 발췌 차이 분석](../assets/integration_10838_10875_20261226/wasm-selection-delta/README.md)에서는 작업자별 글꼴 공급에 따른 차이를 검산했다. raw는 2px 이웃 기준이므로 100%여도 색·획 차이는 있을 수 있다.

검증 자료의 devel 반영을 확인한 뒤 `--body-file`로 게시하고 API와 화면에서 본문과 증적 링크를 확인한다.
