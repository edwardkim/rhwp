# PR #10873 리뷰 — 쪽을 넘긴 병합 행과 좁은 칸

## 최종 판정

**메인터너 보정 후 수용 가능 — #10869 해결 범위의 로컬 검증 완료.**

이어진 병합 칸이 처음 여는 행의 높이를 보존했다. 추가로 23쪽의 좁은 칸에서 음수 여백이 최소 폭을 넓혀 다섯 줄이 세 줄로 합쳐지던 문제를 고쳤다. 21쪽 제출 환경의 글꼴 선택 내역은 확인할 수 없어 같은 환경의 원 head와 후보를 별도로 대조했다.

원 head `405569158b267d6945023e444c5e48aee9432ed4`, 통합 검증 코드 `ea5ea3ba2784ec74f8772f3d6a2db9b094fb9148`. 메인터너 jangster77의 주요 보정은 `525025bf70`이다.

병합 직전에 원 PR의 변경 여부와 통합 PR 최신 head CI 및 병합 가능 여부를 재확인한다.

## 접수 정보

리뷰 요청, mergeable과 CI는 문서 작성 당시의 조회 결과다. 병합 전 원 head와 통합 PR의 최신 CI, 병합 가능 여부 및 승인 범위를 다시 확인한다.

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자 | [#10873](https://github.com/edwardkim/rhwp/pull/10873) / planet6897 |
| 관련 이슈 | [#10869](https://github.com/edwardkim/rhwp/issues/10869) 해결 대상 |
| 원 PR base | devel `c44858e66a26d77c84d76865fcc0a9bc37e9ba5a` |
| 원 head | `405569158b267d6945023e444c5e48aee9432ed4` |
| reviewer·접수 상태 | jangster77, OPEN, 일반 PR. 조회 시 `MERGEABLE` |
| 원 PR CI | [원 head 검사](https://github.com/edwardkim/rhwp/pull/10873/checks) 조회 시 SUCCESS 31, SKIPPED 8, NEUTRAL 1 |
| 리베이스 후 적용 순서 | `a7da2f0b0ccc04dedfafee305f1661849cd2edf0` |
| 해당 체리픽 변경량 | 9 files changed, 264 insertions(+), 1 deletion(-) |
| 최초 비교 기준 | `87049403ba32bc0957f747955f3feed39730cb74` |
| 리베이스 기준 | `55b98d26fb3a56e394f838d21b570ae1662c2e66` |
| 통합 검증 후보 | `ea5ea3ba2784ec74f8772f3d6a2db9b094fb9148` |
| 리베이스 전후 후보 | `28faec09aa285e5d8cbb4d252617e9ee53d2d0ca` → `fbdb3bf7160614e0cb4cd3d185961544f78afe12` |
| 중간 검증 후보 | `a8be5585944ce254a7b8e193880d82a54ffce48f` |

`review/integration-20261226-selection-table`에서 #10838·#10870·#10871·#10873·#10875·#10876을 번호순으로 적용했다.
리베이스한 17개 커밋은 충돌 없이 적용됐고 통합 트리는 사전 시뮬레이션과 같았다.
초기 대조 수치는 각 표의 실행 시점에 해당한다. 통합 검증 후보의 결과는 [최종 검증](#최종-검증)에 구분한다.

## 변경과 검토 범위

원 PR은 `src/renderer/layout/table_partial.rs`에서 6쪽의 27~29행을 덮는 병합 칸을 이어 그릴 때,
해당 조각에서 처음 여는 온전한 28·29행을 확정 높이보다 작게 줄이지 않는다.
#7336의 두 조각 걸침 칸은 마지막 조각을 저장 높이에서 앞 조각이 차지한 길이를 뺀 값에 맞춘다.
이미 잘린 행과 끝 블록이 같은 규칙에 휩쓸리지 않는지 함께 검토한다.

### 메인터너 보정과 이유

6쪽은 계산한 행 높이와 화면에 배치한 높이가 달랐다. 원 PR로 6쪽을 개선한 뒤에도 23쪽의 좁은 칸에서는
저장된 다섯 줄이 세 줄로 합쳐졌다. 안 여백을 제외한 뒤 1,440 HU의 최소 폭을 보장했는데 음수 오른쪽 여백이 이 폭을 다시 넓혔다.
메인터너가 `525025bf70`에서 모든 저장 줄이 최소 폭을 가리키는 경우 그 폭을 지키도록 보정했다.
`tests/cases/issue_10869_rowspan_block_opened_row_height.rs`에서 행의 배치와 ‘업무중첩도’ 5줄·‘업무정지’ 2줄을 대조한다.

## 검증 입력과 결과

- 원본 `samples/issue10869/design_service_capability_eval.hwpx` (저장소 수록), SHA-256 `2326ee9ec4aba6f9529fdf8e1dc842b1f7283182cecb9ad327805c40ecaf2b2b`
- 대조본 `pdf/issue10869/design_service_capability_eval-2020.pdf` (저장소 수록), SHA-256 `4c6f96136a4173d853821360ad9f5236927691b7eb6c114c866708a2fe4672b6`. 한컴 2020 Print 26쪽. Creator Hwp 2020 11.0.0.9172, Producer Hancom PDF 1.3.0.550.

[Native 제출 TSV](../assets/issue_10869/native/design_service_capability_eval_silhouette.tsv) · [fresh WASM 제출 TSV](../assets/issue_10869/wasm/design_service_capability_eval_silhouette.tsv)

기준은 최초 devel, 원 PR 재측정은 위 원 head, 중간 후보는 `a8be558594`다. 같은 입력·PDF·글꼴 공급 인자와 `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96` 조건을 사용했다. 원 제출값은 기여자 TSV에서 읽었다. 단위는 raw 실루엣 일치율(%)이다.

| 쪽 | 경로 | 원 제출 | 기준 | 원 PR 재측정 | 중간 후보 |
| ---: | --- | ---: | ---: | ---: | ---: |
| 6 | Native | 98.24 | 44.76 | 98.24 | 98.24 |
| 6 | fresh WASM | 98.24 | 45.02 | 98.25 | 98.25 |
| 21 | Native | 99.62 | 98.70 | 98.70 | 98.70 |
| 21 | fresh WASM | 99.63 | 98.67 | 98.67 | 98.67 |
| 23 | Native | 95.19 | 95.07 | 95.07 | 99.86 |
| 23 | fresh WASM | 95.17 | 95.08 | 95.08 | 99.87 |

동일 조건 원 PR 재측정 대비 하락은 두 경로 모두 0쪽이다. 기여자 제출값과 직접 대조하면 다음 차이가 남는다.

- Native 하락 20쪽(1·2·3·7·8·9·10·11·12·13·14·15·16·17·18·19·20·21·22·24쪽). 최대 하락 0.92%p.
- fresh WASM 하락 23쪽(1·2·3·4·5·7·8·9·10·11·12·13·14·15·16·17·18·19·20·21·22·24·25쪽). 최대 하락 0.96%p.

## 시각 증적과 남은 차이

두 경로에서 원 PR을 다시 빌드해 전쪽 PNG를 비교했다. 23쪽만 달라졌고 나머지 25쪽은 원 PR 재측정과 같다.
최저는 각각 6쪽 98.24%와 98.25%다. WASM 검사 경로가 겹쳐 분리해 다시 산출한 TSV와 첫 TSV의 SHA-256도 같았다.
제출값과 차이가 가장 큰 21쪽은 최초 기준과 원 PR 재측정에서도 각각 98.70%, 98.67%였다.
21쪽 위쪽의 210mm 치수선을 대조했다. HWPX와 PDF의 표시 이름은 HCI Poppy였지만 PDF에 내장된 글리프는 굴림과 일치했다. 원 head에서 HCI Poppy의 전진 폭은 유지하고 일반체 윤곽만 굴림으로 그린 실험은 Native 99.60%, WASM 99.59%였다. 제출값보다 0.02·0.04%p 낮고, 제출 당시의 해당 쪽 PNG와 글꼴 선택 기록은 없다. 이 수치는 글꼴 영향을 분리한 실험값이며 같은 공급 조건에서 원 head와 중간 후보의 21쪽 PNG는 같았다.

## 조판 원칙 준수 검토

6쪽에서 병합 칸을 이어 그리는 물리 높이와 23쪽에서 좁은 칸의 줄을 나누는 폭을 각각 검토했다. [통합 보정 분석](../assets/integration_10838_10875_20261226/analysis.md)과 [최종 검증](#최종-검증)에서 원 PR과 메인터너 보정의 효과를 분리한다.

| 검토 항목 | 검토 근거 | 판정 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 접수 표의 원 head와 통합 후보를 각각 검증했다. 최종 회귀와 원 PR CI는 별도로 기록했다. [근거](#최종-검증) | 충족 |
| 기존 이슈·해결 PR의 선행 분석 | [#7368](pr_7368_review.md)과 [#7382](pr_7382_review.md) 보정 후보 `cd85bdf434`의 #7336 두 조각 경계를 대조했다. #10869는 이어진 조각에서 아직 소비하지 않은 행이 줄어드는 사례다. 23쪽은 [#9709의 보정 `4165520a01`](pr_10746_review.md)과 달리 음수 오른쪽 여백이 최소 폭을 다시 늘린 경우다. | 충족 |
| 구현 근거와 일반성 | `table_partial.rs`의 `opened_whole_row`는 시작 블록 첫 행을 제외한다. 끝 블록과 겹치지 않고 행 컷이 없으며 그 행에서 시작한 칸의 시작 컷이 모두 0일 때만 온전한 행으로 본다. 이미 소비한 범위가 보이지 않으면 높이를 0으로 둔다. | 충족 |
| 측정·배치 일관성 | 이어받는 병합 칸에서 처음 여는 행에 선언 높이를 유지하고 열린 행의 실제 배치를 6쪽에서 확인했다. [근거](#최종-검증) | 충족 |
| 리베이스 반영 PR의 기능 보존 | 선행 #10881 기준과 후보에서 호환 PDF 6개 및 추출 텍스트가 바이트 단위로 같았다. 이 PR의 적용 결과는 아래 최종 검증에서 확인했다. [근거](#최종-검증) | 충족 |
| 최종 출력 소비 계약 | Native·fresh WASM의 26쪽과 실제 Studio 렌더러 두 종류의 6·23쪽을 확인했다. [근거](#최종-검증) | 충족 |
| 분할·이어받기 계약 | 행 27의 시작 컷이 있는 조각에서 28·29행 선언 높이는 각각 11,286·39,688HU다. 6쪽의 앞 조각 끝과 처음 여는 두 행, 마지막 합계행을 확인했다. 23쪽은 저장한 5줄을 유지한다. [근거](#최종-검증) | 충족 |
| 줄 소속과 점유 높이 | `stored_minimum_cell_row_width`를 `reflow_helpers.inc.rs`와 `paragraph_layout.rs`가 함께 사용한다. 1,440HU로 저장한 여러 줄, 음수 오른쪽 여백, 유효한 원본 줄을 확인한다. 실제 폭에 여유가 있거나 편집으로 무효인 줄에는 이 제한을 적용하지 않는다. | 충족 |
| 사례와 증거의 독립성 | HWPX 저장 칸 높이와 독립 한컴 2020 Print를 대조했다. 6쪽 Native는 기준 44.76%에서 원 head 98.24%, 23쪽은 원 head 95.07%에서 중간 후보 99.86%였다. 21쪽의 글꼴 대체 실험은 별도 진단이다. | 충족 |
| 기준값 변경 | `design_service_capability_eval.hwpx`는 한컴 2020 인쇄본과 26쪽 대 26쪽으로 신규 등록하는 항목이다. 기존 쪽수 허용치를 유지했다. 원본과 Print 출처 및 쪽수가 확인된 경우만 새로 등록했다. 보호문서 하한을 내리지 않았다. [근거](#최종-검증) | 충족 |
| 회귀 추가·변경의 선행 조건 | `issue_10869_rowspan_block_opened_row_height.rs`의 높이 기대값은 원본 칸 선언에서 왔다. 회귀가 다루는 재현 문서의 독립 인쇄본과 최종 후보를 전쪽 대조했다. 해당 문서 최저 98.00% 이상을 확인했다. [근거](#최종-검증) | 충족 |
| 90% 통과 후 확대 판독 | 21쪽 치수선에서 PDF의 HCI Poppy 표기와 굴림 글리프를 구분했다. 최종 검증에 연결한 원본·인쇄본 비교와 오버레이로 주요 차이의 위치 및 앞뒤 내용을 확인했다. [근거](#최종-검증) | 충족 |
| 주장과 검증 범위 | 이어진 병합 칸이 처음 여는 행의 높이를 보존했다. 추가로 23쪽의 좁은 칸에서 음수 여백이 최소 폭을 넓혀 다섯 줄이 세 줄로 합쳐지던 문제를 고쳤다. 측정 범위와 남은 차이는 최종 검증에 구분했다. [근거](#최종-검증) | 충족 |

## 최종 검증

### PR별 검증 결과

21쪽 치수선은 PDF에 HCI Poppy로 표시돼도 실제 글리프는 굴림과 일치했다. [같은 입력 26쪽의 두 공급 조건](../assets/integration_10838_10875_20261226/design/all.tsv)에서 자동 선택 시 Native 98.70%, WASM 98.67%였다. 굴림 윤곽과 원래 폭을 적용하면 99.60%, 99.59%였다. 각각 제출값보다 0.02%p, 0.04%p 낮다. 제출 환경의 선택 기록이 없어 잔여 차이의 원인은 확정하지 않았다. 두 실험 모두 같은 조건에서 원 head와 후보의 21쪽이 같았다. 전쪽 표는 자동 선택 결과로 유지했다.

| 출력 | 비교한 쪽 | 최저 | 상승 | 하락 |
| --- | --- | --- | --- | --- |
| native | 26 | 98.24% (design 6쪽) | 1 | 0 |
| wasm | 26 | 98.25% (design 6쪽) | 1 | 0 |

[제출표보다 낮은 43행](../assets/integration_10838_10875_20261226/submission-differences.tsv)을 원 PR과 동일한 조건에서 다시 비교했다. 이 가운데 43행은 [양쪽 RHWP PNG의 해시](../assets/integration_10838_10875_20261226/identical-inputs.tsv)까지 같았다. 새 후보가 같은 조건의 원 head보다 하락한 쪽은 없었다.

원 head 재측정 → 통합 후보 순이다. 단위는 %다.

| 문서와 쪽 | Native | fresh WASM |
| --- | --- | --- |
| design 6 | 98.24 → 98.24 [review](../assets/integration_10838_10875_20261226/claims/design/native/review_006.png) · [overlay](../assets/integration_10838_10875_20261226/claims/design/native/overlay_006.png) | 98.25 → 98.25 [review](../assets/integration_10838_10875_20261226/claims/design/wasm/review_006.png) · [overlay](../assets/integration_10838_10875_20261226/claims/design/wasm/overlay_006.png) |
| design 21 | 98.70 → 98.70 [review](../assets/integration_10838_10875_20261226/claims/design/native/review_021.png) · [overlay](../assets/integration_10838_10875_20261226/claims/design/native/overlay_021.png) | 98.67 → 98.67 [review](../assets/integration_10838_10875_20261226/claims/design/wasm/review_021.png) · [overlay](../assets/integration_10838_10875_20261226/claims/design/wasm/overlay_021.png) |
| design 23 | 95.07 → 99.86 [review](../assets/integration_10838_10875_20261226/claims/design/native/review_023.png) · [overlay](../assets/integration_10838_10875_20261226/claims/design/native/overlay_023.png) | 95.08 → 99.87 [review](../assets/integration_10838_10875_20261226/claims/design/wasm/review_023.png) · [overlay](../assets/integration_10838_10875_20261226/claims/design/wasm/overlay_023.png) |

### 통합 회귀·측정 증거

검증 입력 커밋 확인 **충족**. 코드 측정 후 원본과 인쇄본을 보존한 커밋은 기준 입력과 새 입력을 함께 확인한 `a237449d70a333b4ff4d4980f99633392e2f6626`다. [원본·인쇄본 해시](../assets/integration_10838_10875_20261226/documents.tsv), [신규 Print](../assets/integration_10838_10875_20261226/print-references.tsv), [편집본](../assets/integration_10838_10875_20261226/form-evidence/sources.tsv), [선택 재현본](../assets/integration_10838_10875_20261226/selection-inputs.tsv)의 저장소 경로와 Git 파일을 대조했다. 작업 폴더에서 먼저 검증한 사본은 커밋의 파일과 바이트가 같다.

집중 회귀 120건, 전체 nextest 16,178건 통과. Native Skia의 CI 대상과 검사 목록 대조, Clippy, 문서 테스트, release 빌드·라이브러리 검사까지 마쳤다. [통합 검증과 실행 범위](../assets/integration_10838_10875_20261226/README.md) · [보호문서 24종 5,264행](../assets/integration_10838_10875_20261226/protected/summary.tsv) · [쪽별 대조](../assets/integration_10838_10875_20261226/pages.tsv) · [선행 PDF 내보내기](../assets/integration_10838_10875_20261226/pdf-preservation.tsv).

[검증 입력과 커밋 대조](../assets/integration_10838_10875_20261226/README.md#검증-입력)는 코드와 증적의 범위를 구분한다. 측정 코드는 `ea5ea3ba2784ec74f8772f3d6a2db9b094fb9148`이다. WASM은 Mac에서 새로 만든 로컬 빌드를 썼다. Studio는 Canvas2D와 CanvasKit으로 같은 문서를 열고 [실제 렌더러와 화면](../assets/integration_10838_10875_20261226/selection-evidence/README.md)을 확인했다.

## 통합 PR 반영

[통합 PR #10901](https://github.com/edwardkim/rhwp/pull/10901)의 코드 후보 `38e05151af86b30c5653cd55fa6ba5a431e57688`에서 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/51971103387/job/160695440186)와 [정책 검사](https://github.com/edwardkim/rhwp/actions/runs/51974200218)가 통과했다. [통합 검토](pr_10901_review.md)에 전체 결과를 기록했다. 이 문서 커밋 이후의 검사와 병합은 별도로 확인한다.

## Merge 후 contributor PR comment 계획

병합 후 원 PR에 한국어 존댓말로 기여에 감사드리고 통합 PR·병합 SHA·CI·검증 기록을 안내한다. 평가표 6쪽 행 높이의 개선과 23쪽 저장 줄 폭을 더 보정한 이유를 설명한다. 21쪽의 글꼴 진단 실험은 따로 표시한다.

[Visual Sweep 판정 방법](https://github.com/edwardkim/rhwp/blob/devel/mydocs/manual/verification/visual_sweep_guide.md#github-merge-comment)과 함께 문서별 실제 쪽수, 후보 수, 출력 경로별 raw 지표와 직접 판독 결과를 적는다.
대표 review·overlay는 `mydocs/pr/assets/integration_10838_10875_20261226/` 아래의 해당 쪽 자료를 쓴다. `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10838_10875_20261226/<PNG 상대 경로>` 형식으로 병합 커밋에 고정하고 응답·이미지·해시를 확인한다.

임시 검증 위치는 `output/pr-review/integration-10838-10873-20261226/`이다. 병합 후에는 아래의 저장소 증적을 사용한다.

| 입력과 쪽 | 출력 | raw % | pixel match % | 잉크 일치율 % | 검출 항목 수 | 최종 그림 |
| --- | --- | --- | --- | --- | --- | --- |
| design 6 | native | 98.24 | 92.10826 | 40.1257 | 0 | [review](../assets/integration_10838_10875_20261226/claims/design/native/review_006.png) · [overlay](../assets/integration_10838_10875_20261226/claims/design/native/overlay_006.png) |
| design 21 | native | 98.70 | 98.40156 | 39.81658 | 0 | [review](../assets/integration_10838_10875_20261226/claims/design/native/review_021.png) · [overlay](../assets/integration_10838_10875_20261226/claims/design/native/overlay_021.png) |
| design 23 | native | 99.86 | 95.95922 | 35.09664 | 0 | [review](../assets/integration_10838_10875_20261226/claims/design/native/review_023.png) · [overlay](../assets/integration_10838_10875_20261226/claims/design/native/overlay_023.png) |
| design 6 | wasm | 98.25 | 91.90037 | 39.43766 | 0 | [review](../assets/integration_10838_10875_20261226/claims/design/wasm/review_006.png) · [overlay](../assets/integration_10838_10875_20261226/claims/design/wasm/overlay_006.png) |
| design 21 | wasm | 98.67 | 98.42603 | 41.91865 | 0 | [review](../assets/integration_10838_10875_20261226/claims/design/wasm/review_021.png) · [overlay](../assets/integration_10838_10875_20261226/claims/design/wasm/overlay_021.png) |
| design 23 | wasm | 99.87 | 96.06485 | 37.21772 | 0 | [review](../assets/integration_10838_10875_20261226/claims/design/wasm/review_023.png) · [overlay](../assets/integration_10838_10875_20261226/claims/design/wasm/overlay_023.png) |

전쪽 실행에서 얻은 점수와 그림이다. 잉크 일치율은 `visual_accuracy_proxy_percent`다. 검출 항목 수만 해당 쪽을 골라 수행한 상세 검사의 결과다. [전쪽과 상세 검사 구분](../assets/integration_10838_10875_20261226/panel-metrics.tsv)에 두 실행의 픽셀 및 raw 차이를 남겼다. [WASM 발췌 차이 분석](../assets/integration_10838_10875_20261226/wasm-selection-delta/README.md)에서는 작업자별 글꼴 공급에 따른 차이를 검산했다. raw는 2px 이웃 기준이므로 100%여도 색·획 차이는 있을 수 있다.

검증 자료의 devel 반영을 확인한 뒤 `--body-file`로 게시하고 API와 화면에서 본문과 증적 링크를 확인한다.
