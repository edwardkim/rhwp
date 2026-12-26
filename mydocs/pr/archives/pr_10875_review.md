# PR #10875 리뷰 — 글상자 안의 표와 인라인 그림

## 최종 판정

**승인 — 문서 #1172와 표 뒤 본문의 로컬 검증 완료.**

글상자 안의 인라인 사진 8장과 표 뒤의 본문이 각각 칸 정렬과 실제 점유 높이를 따른다. 두 문서 모두 별도 코드 보정 없이 통과했다. 6쪽의 작은 기호에 원 제출값과 차이가 남는다. 같은 조건으로 재출력한 두 PNG는 경로별로 동일하다.

원 head `ae983765f8b660ffd86d95bb456323b89df3cc07`, 통합 검증 코드 `ea5ea3ba2784ec74f8772f3d6a2db9b094fb9148`. 이 PR의 주장 범위에는 별도 보정이 필요하지 않았다.

병합 직전에 원 PR의 변경 여부와 통합 PR 최신 head CI 및 병합 가능 여부를 재확인한다.

## 접수 정보

리뷰 요청, mergeable과 CI는 문서 작성 당시의 조회 결과다. 병합 전 원 head와 통합 PR의 최신 CI, 병합 가능 여부 및 승인 범위를 다시 확인한다.

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자 | [#10875](https://github.com/edwardkim/rhwp/pull/10875) / planet6897 |
| 관련 이슈 | [문서 이슈 #1172](https://github.com/planet6897/rhwp-issue-docs/issues/1172) 참조 |
| 원 PR base | devel `87049403ba32bc0957f747955f3feed39730cb74` |
| 원 head | `ae983765f8b660ffd86d95bb456323b89df3cc07` |
| reviewer·접수 상태 | jangster77, OPEN, 일반 PR. 조회 시 `MERGEABLE` |
| 원 PR CI | [원 head 검사](https://github.com/edwardkim/rhwp/pull/10875/checks) 조회 시 SUCCESS 31, SKIPPED 8, NEUTRAL 1 |
| 리베이스 후 적용 순서 | `5128c480a4b22fcc5163a0feafd1fcb8a986ed7a` → `015d2e9da024172916bc66428cf53923454ecb17` → `3694d8ae78d0f1a37755bf165b65460d425d6a99` |
| 해당 체리픽 변경량 | 22개 파일, 679줄 추가, 59줄 삭제 |
| 최초 비교 기준 | `87049403ba32bc0957f747955f3feed39730cb74` |
| 리베이스 기준 | `55b98d26fb3a56e394f838d21b570ae1662c2e66` |
| 통합 검증 후보 | `ea5ea3ba2784ec74f8772f3d6a2db9b094fb9148` |
| 리베이스 전후 후보 | `28faec09aa285e5d8cbb4d252617e9ee53d2d0ca` → `fbdb3bf7160614e0cb4cd3d185961544f78afe12` |
| 중간 검증 후보 | `a8be5585944ce254a7b8e193880d82a54ffce48f` |

`review/integration-20261226-selection-table`에서 #10838·#10870·#10871·#10873·#10875·#10876을 번호순으로 적용했다.
리베이스한 17개 커밋은 충돌 없이 적용됐고 통합 트리는 사전 시뮬레이션과 같았다.
초기 대조 수치는 각 표의 실행 시점에 해당한다. 통합 검증 후보의 결과는 [최종 검증](#최종-검증)에 구분한다.

## 변경과 검토 범위

원 PR은 글상자 안에 들어간 표 셀의 인라인 그림 8장이 왼쪽 위에 몰리는 문제와,
칸의 첫 문단에 있는 자리차지 표 위에 같은 문단의 글이 그려지는 문제를 다룬다.
글자처럼 취급하지 않는 그림은 기존 위치를 유지한다. 이 항목의 별도 메인터너 코드 보정은 없다.

- 10쪽에서 앞 문단이 없으면 칸 내용의 맨 위가 기준이다. 표와 바깥 여백의 합은 141 + 8,720 + 141 = 9,002 HU다. 글줄 1,320 HU를 더하면 다음 문단이 시작하는 10,322 HU가 된다. 따라서 ‘○ : 이상 없음’이 ‘기호’ 위에 겹치지 않고 표 아래에 와야 한다.
- 14쪽에서 가로는 인라인 개체 묶음의 문단 정렬, 세로는 칸 정렬과 저장 줄 위치를 따른다. `tests/cases/docs1172_textbox_table_inline_pictures.rs`는 가운데 정렬, 위쪽 정렬 대조군과 10쪽의 표·본문·다음 문단 순서를 검사한다.

## 검증 입력과 결과

- 원본 `samples/docs1172/156436026.hwp` (저장소 수록), SHA-256 `e64c871950f80cfeb5167ce6e3c44b9be34073dab25d2deddee865c27cc5ab5e`
- 대조본 `pdf/docs1172/156436026-2020.pdf` (저장소 수록), SHA-256 `85d8bdf178488294898478c543ad4c5190f6b216b9fa0ea4c64e2a572d8b5e2e`. 도어록 보도자료 15쪽. Creator Hwp 2018 11.0.0.1623, Producer Hancom PDF 1.3.0.404. 원 PR의 한컴 2020 Print 기록은 [제품별 빌드 대조](../../manual/verification/hangul_version_oracle.md)의 11.0.0.1623과 일치한다.
- 원본 `samples/issue8329/meal-table-anonymous.hwpx` (저장소 수록), SHA-256 `eaba5ca4e84f755c4cbb98f7dd61589a96651c359d58e556e59db4c9c74f4552`
- 대조본 `pdf/issue8329/meal-table-anonymous-2020.pdf` (저장소 수록), SHA-256 `87095e4d165c2f1c5d7df871835134b348feb7ee4c82dcb623ecbf419e84ebd9`. 급식표 2쪽. Creator Hwp 2020 11.0.0.9172, Producer Hancom PDF 1.3.0.550.

[Native 제출 TSV](../assets/docs1172/156436026_native-silhouette.tsv) · [fresh WASM 제출 TSV](../assets/docs1172/156436026_wasm-silhouette.tsv)

기준은 최초 devel, 원 PR 재측정은 위 원 head, 중간 후보는 `a8be558594`다. 같은 입력·PDF·글꼴 공급 인자와 `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96` 조건을 사용했다. 원 제출값은 기여자 TSV에서 읽었다. 단위는 raw 실루엣 일치율(%)이다.

| 쪽 | 경로 | 원 제출 | 기준 | 원 PR 재측정 | 중간 후보 |
| ---: | --- | ---: | ---: | ---: | ---: |
| 6 | Native | 98.49 | 98.47 | 98.47 | 98.47 |
| 6 | fresh WASM | 98.51 | 98.50 | 98.50 | 98.50 |
| 10 | Native | 100.00 | 99.56 | 100.00 | 100.00 |
| 10 | fresh WASM | 100.00 | 99.54 | 100.00 | 100.00 |
| 14 | Native | 100.00 | 74.23 | 100.00 | 100.00 |
| 14 | fresh WASM | 100.00 | 74.33 | 100.00 | 100.00 |

동일 조건 원 PR 재측정 대비 하락은 두 경로 모두 0쪽이다. 기여자 제출값과 직접 대조하면 다음 차이가 남는다.

- Native 하락 1쪽(6쪽). 최대 하락 0.02%p.
- fresh WASM 하락 1쪽(6쪽). 최대 하락 0.01%p.

## 시각 증적과 남은 차이

원 PR 재측정과 중간 후보의 도어록 15쪽 raw 점수는 경로별로 모두 일치했다.
6쪽은 최초 기준도 같은 점수였다. 원 head와 중간 후보 `169dca8fc7`의 6쪽 PNG와 렌더 트리는 각 경로에서 일치했다. 제출 이미지와 비교하면 Native의 2px 밖 불일치는 5픽셀 늘고 실루엣 합집합은 1,067픽셀 줄었다. WASM은 불일치 수가 같고 합집합이 595픽셀 줄었다. 제출 당시의 실제 글꼴·브라우저 정보가 없어 잉크량 차이의 원인을 특정할 수 없다.

인쇄본과 비교한 6쪽 위치 오차는 본문 47·48문단의 기호 `ʻ`·`ʼ`(U+02BB·U+02BC) 뒤에 모였다. 휴먼명조에 두 기호가 없어 반각으로 계산한 전진 폭은 8.5·8.7px이고, 한컴바탕을 쓴 인쇄본은 약 3.04~3.20px였다. 한컴바탕을 추가 지정해도 같은 위치에 그려졌다. 최초 기준과 원 head에서 PNG·렌더 트리가 바뀐 쪽은 10·14쪽이다.

13~15쪽에서 달라진 픽셀은 #10870의 양각 제목에 집중됐고, 14쪽 사진 여덟 장은 같은 위치였다.
급식표는 양쪽 경로에서 원 PR 재측정과 중간 후보 모두 1쪽 99.99%, 2쪽 100.00%였다.
급식표 2쪽의 빈 그림은 점수만으로 가운데 정렬을 확인할 수 없다. 원 PR의 ‘다른 문서에 미치는 영향’에 적힌 아이콘 문서 `samples/docs1298/3177360.hwpx`(SHA-256 `8db16fe1c3d8b4e483291cc60f02d4eb1175da3dc3745b28cb6984a889f4c79c`)의 2쪽은 인쇄 일치를 주장한 대상이 아니다. 원 PR은 인쇄 서버가 응답하지 않았다고 밝혔으며, 가운데·오른쪽 정렬로 두 아이콘이 각각 6.17px·12.33px 이동한 구조적 영향만 보고했다. 이 문서는 저장 정렬과 남는 폭의 관계로 대조한다.
이전 통합 단계에서 도어록 15쪽·급식표 2쪽·아이콘 문서 66쪽의 렌더 트리를 비교한 83쪽의 해시 일치는 그 단계의 기록이다.
원 PR이 제출한 [편람 Native 383쪽](../assets/docs1172/handbook_native-silhouette.tsv)과 통합본 보호 검증도 구분한다.

중간 후보 14쪽의 한컴 인쇄본·Native·fresh WASM을 같은 배율로 판독했다. 두 줄에 네 장씩 놓인 사진의 좌우 중심과 세로 위치가 각 모델명에 대응하고 사진이 표의 가로선이나 캡션을 침범하지 않는다. 두 경로가 각각 100.00%여서 [완료 쪽의 좌표 검사 조건](../../manual/pr_review/local_validation.md)에 따라 기존 `PRINTED` ±2px 검사와 셀 여백 관계 검사를 함께 유지한다.

원 PR의 Windows 전체 회귀에서는 `issue_7765_current_source_frames` 2건과 `issue_7881_current_body_frame` 1건이 실패했다. 작성자는 변경 전에도 같은 결과라고 보고했다. 제출 자료에는 실패 함수별 기댓값·실제값과 Windows 실행 로그가 없다. 통합 후보에서 두 모듈을 macOS의 격리된 환경으로 실행한 12건은 모두 통과했다. 원 작성자의 Windows 실패 원인은 해당 로그 없이는 확정할 수 없다.

## 조판 원칙 준수 검토

도어록 보도자료 10쪽의 표와 같은 문단의 글줄, 14쪽 글상자 안 표에 놓인 그림 여덟 장에 적용한다. 6쪽 본문과 13–15쪽 양각 제목은 실제 변경 범위를 구분하기 위한 대조군이다. 최종 근거는 [최종 검증](#최종-검증)에서 확인한다.

| 검토 항목 | 검토 근거 | 판정 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 접수 표의 원 head와 통합 후보를 각각 검증했다. 최종 회귀와 원 PR CI는 별도로 기록했다. [근거](#최종-검증) | 충족 |
| 기존 이슈·해결 PR의 선행 분석 | [#8689](pr_8689_review.md)의 #8677 보정 후보 `3575d814f4`는 유일한 문단에 든 표를 칸 위끝에서 쟀다. 문서 #1172는 첫 문단에 글이 있고 뒤 문단도 있다. 기준판에서 10쪽 글줄은 표와 겹쳤고 14쪽 사진이 칸 위쪽으로 몰렸다. | 충족 |
| 구현 근거와 일반성 | `stored_visible_table_before_host_frame`은 편집된 칸을 제외하고 표 바깥 상자와 후속 저장 줄의 관계를 확인한다. `embedded_cell_inline_object_x`는 같은 줄의 인라인 개체만 합산한다. 글자처럼 취급하지 않는 그림의 위치 규칙은 유지한다. | 충족 |
| 측정·배치 일관성 | `table_cell_content.rs`는 조판된 개체 목록에서 같은 줄의 전체 폭과 앞 개체 폭을 나눠 계산한다. 표의 좌우 바깥 여백을 포함한 묶음 폭으로 가로 정렬하고, 세로 원점은 칸 정렬과 해당 개체가 속한 저장 줄에서 구한다. | 충족 |
| 리베이스 반영 PR의 기능 보존 | 선행 #10881 기준과 후보에서 호환 PDF 6개 및 추출 텍스트가 바이트 단위로 같았다. 이 PR의 적용 결과는 아래 최종 검증에서 확인했다. [근거](#최종-검증) | 충족 |
| 최종 출력 소비 계약 | Native·fresh WASM에서 도어록 사진 8개와 표 뒤 문단의 위치를 확인했다. [근거](#최종-검증) | 충족 |
| 분할·이어받기 계약 | 변경 지점은 이미 배치된 글상자·칸 안의 개체 위치와 첫 문단 원점이다. 표의 쪽 분할, 셀 단위 컷, 다음 조각의 예약 높이를 결정하는 분기는 변경하지 않는다. | 비해당 |
| 줄 소속과 점유 높이 | 10쪽의 칸 위끝을 기준으로 바깥 위 여백 141 + 표 8,720 + 아래 여백 141 = 9,002HU다. 글줄 1,320HU를 더한 10,322HU가 다음 문단의 저장 위치다. ‘기호’ 표 바닥 825.2px, ‘○ : 이상 없음’ 827.1–841.8px, ‘주1)’ 844.7px 순서도 확인했다. | 충족 |
| 사례와 증거의 독립성 | 14쪽 한컴 2020 인쇄 좌표와 실제 그림 위치 차이는 최대 0.7px였다. 칸을 위 정렬로 바꾼 사본은 세로만 달라지고 가로는 유지되는지 보는 대조군이다. 원본 15쪽과 급식표 2쪽의 인쇄 대조와 구분한다. | 충족 |
| 기준값 변경 | 도어록 보도자료는 검증한 PDF 15쪽과 실제 15쪽을 새로 등록하는 항목이다. 기존 쪽수 허용치를 유지했다. 원본과 Print 출처 및 쪽수가 확인된 경우만 새로 등록했다. 보호문서 하한을 내리지 않았다. [근거](#최종-검증) | 충족 |
| 회귀 추가·변경의 선행 조건 | `docs1172_textbox_table_inline_pictures.rs`의 14쪽 고정 좌표는 96dpi Print에서 왔다. 회귀가 다루는 재현 문서의 독립 인쇄본과 최종 후보를 전쪽 대조했다. 해당 문서 최저 98.00% 이상을 확인했다. [근거](#최종-검증) | 충족 |
| 90% 통과 후 확대 판독 | 10쪽의 세로 순서와 14쪽 두 줄 네 장씩의 중심·캡션 경계를 확인했다. 최종 검증에 연결한 원본·인쇄본 비교와 오버레이로 주요 차이의 위치 및 앞뒤 내용을 확인했다. [근거](#최종-검증) | 충족 |
| 주장과 검증 범위 | 글상자 안의 인라인 사진 8장과 표 뒤의 본문이 각각 칸 정렬과 실제 점유 높이를 따른다. 두 문서 모두 별도 코드 보정 없이 통과했다. 측정 범위와 남은 차이는 최종 검증에 구분했다. [근거](#최종-검증) | 충족 |

## 최종 검증

### PR별 검증 결과

10쪽의 ‘○ : 이상 없음’은 표 아래에 배치된다. 14쪽의 사진은 8개 모두 해당 칸 안에 들어간다. 6쪽 기호 주위는 원 제출과 0.01~0.02%p 차이가 있지만 같은 조건으로 원 head와 후보를 그린 PNG는 경로별로 서로 같았다. 편람은 [보호문서 전쪽 대조](../assets/integration_10838_10875_20261226/protected/summary.tsv)에 포함했다.

| 출력 | 비교한 쪽 | 최저 | 상승 | 하락 |
| --- | --- | --- | --- | --- |
| native | 17 | 98.47% (lock 6쪽) | 0 | 0 |
| wasm | 17 | 98.50% (lock 6쪽) | 0 | 0 |

[제출표보다 낮은 2행](../assets/integration_10838_10875_20261226/submission-differences.tsv)을 원 PR과 동일한 조건에서 다시 비교했다. 이 가운데 2행은 [양쪽 RHWP PNG의 해시](../assets/integration_10838_10875_20261226/identical-inputs.tsv)까지 같았다. 새 후보가 같은 조건의 원 head보다 하락한 쪽은 없었다.

원 head 재측정 → 통합 후보 순이다. 단위는 %다.

| 문서와 쪽 | Native | fresh WASM |
| --- | --- | --- |
| lock 6 | 98.47 → 98.47 [review](../assets/integration_10838_10875_20261226/claims/lock/native/review_006.png) · [overlay](../assets/integration_10838_10875_20261226/claims/lock/native/overlay_006.png) | 98.50 → 98.50 [review](../assets/integration_10838_10875_20261226/claims/lock/wasm/review_006.png) · [overlay](../assets/integration_10838_10875_20261226/claims/lock/wasm/overlay_006.png) |
| lock 10 | 100.00 → 100.00 [review](../assets/integration_10838_10875_20261226/claims/lock/native/review_010.png) · [overlay](../assets/integration_10838_10875_20261226/claims/lock/native/overlay_010.png) | 100.00 → 100.00 [review](../assets/integration_10838_10875_20261226/claims/lock/wasm/review_010.png) · [overlay](../assets/integration_10838_10875_20261226/claims/lock/wasm/overlay_010.png) |
| lock 14 | 100.00 → 100.00 [review](../assets/integration_10838_10875_20261226/claims/lock/native/review_014.png) · [overlay](../assets/integration_10838_10875_20261226/claims/lock/native/overlay_014.png) | 100.00 → 100.00 [review](../assets/integration_10838_10875_20261226/claims/lock/wasm/review_014.png) · [overlay](../assets/integration_10838_10875_20261226/claims/lock/wasm/overlay_014.png) |
| meal 1 | 99.99 → 99.99 [review](../assets/integration_10838_10875_20261226/claims/meal/native/review_001.png) · [overlay](../assets/integration_10838_10875_20261226/claims/meal/native/overlay_001.png) | 99.99 → 99.99 [review](../assets/integration_10838_10875_20261226/claims/meal/wasm/review_001.png) · [overlay](../assets/integration_10838_10875_20261226/claims/meal/wasm/overlay_001.png) |

### 통합 회귀·측정 증거

검증 입력 커밋 확인 **충족**. 코드 측정 후 원본과 인쇄본을 보존한 커밋은 기준 입력과 새 입력을 함께 확인한 `a237449d70a333b4ff4d4980f99633392e2f6626`다. [원본·인쇄본 해시](../assets/integration_10838_10875_20261226/documents.tsv), [신규 Print](../assets/integration_10838_10875_20261226/print-references.tsv), [편집본](../assets/integration_10838_10875_20261226/form-evidence/sources.tsv), [선택 재현본](../assets/integration_10838_10875_20261226/selection-inputs.tsv)의 저장소 경로와 Git 파일을 대조했다. 작업 폴더에서 먼저 검증한 사본은 커밋의 파일과 바이트가 같다.

집중 회귀 120건, 전체 nextest 16,178건 통과. Native Skia의 CI 대상과 검사 목록 대조, Clippy, 문서 테스트, release 빌드·라이브러리 검사까지 마쳤다. [통합 검증과 실행 범위](../assets/integration_10838_10875_20261226/README.md) · [보호문서 24종 5,264행](../assets/integration_10838_10875_20261226/protected/summary.tsv) · [쪽별 대조](../assets/integration_10838_10875_20261226/pages.tsv) · [선행 PDF 내보내기](../assets/integration_10838_10875_20261226/pdf-preservation.tsv).

[검증 입력과 커밋 대조](../assets/integration_10838_10875_20261226/README.md#검증-입력)는 코드와 증적의 범위를 구분한다. 측정 코드는 `ea5ea3ba2784ec74f8772f3d6a2db9b094fb9148`이다. WASM은 Mac에서 새로 만든 로컬 빌드를 썼다. Studio는 Canvas2D와 CanvasKit으로 같은 문서를 열고 [실제 렌더러와 화면](../assets/integration_10838_10875_20261226/selection-evidence/README.md)을 확인했다.

## 통합 PR 반영

[통합 PR #10901](https://github.com/edwardkim/rhwp/pull/10901)의 코드 후보 `38e05151af86b30c5653cd55fa6ba5a431e57688`에서 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/51971103387/job/160695440186)와 [정책 검사](https://github.com/edwardkim/rhwp/actions/runs/51974200218)가 통과했다. [통합 검토](pr_10901_review.md)에 전체 결과를 기록했다. 이 문서 커밋 이후의 검사와 병합은 별도로 확인한다.

## Merge 후 contributor PR comment 계획

병합 후 원 PR에 한국어 존댓말로 기여에 감사드리고 통합 PR·병합 SHA·CI·검증 기록을 안내한다. 도어록 문서 10쪽의 글줄 배치와 14쪽의 사진 정렬, 6쪽의 제출값 차이 및 양각 제목과의 관계를 설명한다.

[Visual Sweep 판정 방법](https://github.com/edwardkim/rhwp/blob/devel/mydocs/manual/verification/visual_sweep_guide.md#github-merge-comment)과 함께 문서별 실제 쪽수, 후보 수, 출력 경로별 raw 지표와 직접 판독 결과를 적는다.
대표 review·overlay는 `mydocs/pr/assets/integration_10838_10875_20261226/` 아래의 해당 쪽 자료를 쓴다. `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10838_10875_20261226/<PNG 상대 경로>` 형식으로 병합 커밋에 고정하고 응답·이미지·해시를 확인한다.

임시 검증 위치는 `output/pr-review/integration-10838-10873-20261226/`이다. 병합 후에는 아래의 저장소 증적을 사용한다.

| 입력과 쪽 | 출력 | raw % | pixel match % | 잉크 일치율 % | 검출 항목 수 | 최종 그림 |
| --- | --- | --- | --- | --- | --- | --- |
| lock 6 | native | 98.47 | 92.01374 | 37.65871 | 0 | [review](../assets/integration_10838_10875_20261226/claims/lock/native/review_006.png) · [overlay](../assets/integration_10838_10875_20261226/claims/lock/native/overlay_006.png) |
| lock 10 | native | 100.00 | 91.82539 | 41.38833 | 0 | [review](../assets/integration_10838_10875_20261226/claims/lock/native/review_010.png) · [overlay](../assets/integration_10838_10875_20261226/claims/lock/native/overlay_010.png) |
| lock 14 | native | 100.00 | 97.97209 | 91.95128 | 0 | [review](../assets/integration_10838_10875_20261226/claims/lock/native/review_014.png) · [overlay](../assets/integration_10838_10875_20261226/claims/lock/native/overlay_014.png) |
| lock 6 | wasm | 98.50 | 92.26451 | 40.52251 | 0 | [review](../assets/integration_10838_10875_20261226/claims/lock/wasm/review_006.png) · [overlay](../assets/integration_10838_10875_20261226/claims/lock/wasm/overlay_006.png) |
| lock 10 | wasm | 100.00 | 91.80608 | 42.33543 | 0 | [review](../assets/integration_10838_10875_20261226/claims/lock/wasm/review_010.png) · [overlay](../assets/integration_10838_10875_20261226/claims/lock/wasm/overlay_010.png) |
| lock 14 | wasm | 100.00 | 97.9978 | 92.08816 | 0 | [review](../assets/integration_10838_10875_20261226/claims/lock/wasm/review_014.png) · [overlay](../assets/integration_10838_10875_20261226/claims/lock/wasm/overlay_014.png) |

전쪽 실행에서 얻은 점수와 그림이다. 잉크 일치율은 `visual_accuracy_proxy_percent`다. 검출 항목 수만 해당 쪽을 골라 수행한 상세 검사의 결과다. [전쪽과 상세 검사 구분](../assets/integration_10838_10875_20261226/panel-metrics.tsv)에 두 실행의 픽셀 및 raw 차이를 남겼다. [WASM 발췌 차이 분석](../assets/integration_10838_10875_20261226/wasm-selection-delta/README.md)에서는 작업자별 글꼴 공급에 따른 차이를 검산했다. raw는 2px 이웃 기준이므로 100%여도 색·획 차이는 있을 수 있다.

검증 자료의 devel 반영을 확인한 뒤 `--body-file`로 게시하고 API와 화면에서 본문과 증적 링크를 확인한다.
