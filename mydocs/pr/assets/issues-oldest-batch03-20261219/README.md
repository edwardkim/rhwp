# 오래된 열린 이슈 10건 검토 (세 번째 묶음)

기준 제품 `devel@b4dd686a08badf192d9e12061c4388451ebe3182`. 등록일 오름차순으로 다음 10건을 조사했다. 재현 파일·기대 결과가 확인된 범위를 먼저 독립 검증하고 보정했다.

| 이슈 | 판정과 확인 범위 |
| --- | --- |
| #7169 | GitHub 프로필의 병합 기여 집계 문의. rHWP 제품 수정 범위가 아니다. |
| #7206 | 실제 중첩 표의 종료 차감 중복과 그림 원점 차이 재현·보정. 12쪽 동일, 누락 글줄 복원. 아래 증적 참고. |
| #7219 | 공유한 HWPX에서 발생하는 손상 경고 문의. 기존 두 댓글은 0.8.6에서 재현하지 못했고 해당 공유 파일·환경이 없어 정확한 입력을 특정할 수 없다. |
| #7282 | 기존 2쪽 자리차지 표/그림의 겹침 회귀 0. 후속 공개 KGS 3쪽은 분리된 저장 줄/단 배치 문제가 여전히 재현된다. 일반 재조판까지 포함하는 후속 범위와 독립 Print 조건을 추가 검증한다. 이슈는 유지한다. |
| #7353 | 표 조판 구조 재설계 제안, 저장소 owner 담당. 해당 설계 범위를 임의 확정하지 않는다. |
| #7376 | 양수 세로 오프셋의 표가 제목과 겹친 과거 신고. 정확한 원본이 공개되지 않았고 같은 결함을 현행에서 확인할 수 없다. |
| #7440 | 글상자 글자 크기 신고. 원본·정확한 개체 속성이 없어 재현 기준을 확정할 수 없다. |
| #7441 | 머리말/꼬리말 페이지 배치, 담당자 있음. #7610의 부분 반영 이후 원본/해당 쪽 확인을 요구한 owner 의견이 남아 있으므로 후속 범위를 유지한다. |
| #7484 | 실제 편집 그림 밴드 손실 재현·보정. 공개 합성 원본 및 실제 편집 결과의 9쪽 모두 검증. |
| #7499 | 공개 합성 검증 5개 주장별 재실행. 현행에서 해당 증상 없음. [독립 검증](issue7499/README.md). |

## #7206

[원인과 원본의 저장 프레임 분석](issue7206-cause.md). 제품 보정에서 종료 여백을 한 번만 차감하고 같은 문단에 앵커된 그림과 오버레이 도형의 원점을 함께 사용한다. 대상은 `samples/issue3637/press_release_split_cell_nested_table.hwpx`이며 파일 매직은 HWP5이다.

원본 CFB의 열기 이벤트 없는 스크립트 저장소만 제거한 복제본을 [정식 HWP 입력](../../../../samples/issue7206/press_release_split_cell_nested_table_no_scripts.hwp)으로 보존했다. 나머지 [21개 스트림 SHA-256](issue7206/input-normalization.json)은 모두 원본과 동일하다. 한컴 2024 13.0.0.4225의 Hancom PDF Print, 전처리 없음, 12쪽을 [영수증](issue7206/print-receipt-2024.json)과 함께 등록했다. 원본과 복제본의 실제 출력은 base와 최종 후보, Native와 WASM 각각 12/12 PNG 바이트가 동일하다.

### 공식 한컴 2024 Print 전쪽 판정

| backend | devel 최저 | 후보 최저 | 2쪽 | 4쪽 | 8쪽 | 10쪽 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Native | 90.68% | 98.70% | 94.71 → 99.67 | 90.68 → 99.96 | 92.32 → 99.95 | 98.19 → 99.97 |
| fresh WASM | 90.98% | 98.70% | 94.74 → 99.68 | 90.98 → 99.96 | 92.39 → 99.95 | 98.19 → 99.97 |

[Native base 전쪽 TSV](issue7206/official-2024/base/native/silhouette.tsv) · [Native 후보 전쪽 TSV](issue7206/official-2024/r4/native/silhouette.tsv) · [WASM base 전쪽 TSV](issue7206/official-2024/base/wasm/silhouette.tsv) · [WASM 후보 전쪽 TSV](issue7206/official-2024/r4/wasm/silhouette.tsv). [원본/정규화본 결과 일치 Native](issue7206/official-2024/r4/native/source-identity.json) · [WASM](issue7206/official-2024/r4/wasm/source-identity.json).

10쪽 누락된 “에서 보증공급이 보다 정교해질 것으로 기대”의 원래 쪽 소유를 유지한다. [수정 전 Native raw](issue7206/official-2024/base/native/raw-010.png) · [수정 후 raw](issue7206/official-2024/r4/native/raw-010.png) · [PDF](issue7206/official-2024/r4/native/pdf-010.png) · [review](issue7206/official-2024/r4/native/review-010.png) · [overlay](issue7206/official-2024/r4/native/overlay-010.png). [fresh WASM raw](issue7206/official-2024/r4/wasm/raw-010.png) · [review](issue7206/official-2024/r4/wasm/review-010.png) · [overlay](issue7206/official-2024/r4/wasm/overlay-010.png).

2쪽 공통 앵커 그림 위치 [Native review](issue7206/official-2024/r4/native/review-002.png) · [overlay](issue7206/official-2024/r4/native/overlay-002.png) · [WASM review](issue7206/official-2024/r4/wasm/review-002.png) · [overlay](issue7206/official-2024/r4/wasm/overlay-002.png). 4·5·6·8쪽의 원본·PDF·review·overlay도 각 backend 디렉터리에 보존했다.

과거 한컴 2022 Hancom PDF 출력(`pdf/issue3637/press_release_split_cell_nested_table-hwpx-2020.pdf`)은 참고 이력으로 유지한다. 이 과거 자료에서 Native 최저 90.69 → 98.64%, fresh WASM 90.80 → 98.65%였으며 페이지 수는 12쪽이다. [Native base TSV](issue7206/base-native/silhouette.tsv) · [Native 후보 TSV](issue7206/native/silhouette.tsv) · [WASM base TSV](issue7206/base-wasm/silhouette.tsv) · [WASM 후보 TSV](issue7206/wasm/silhouette.tsv). 위 공식 2024 판정과 별도로 보존한 비교다.

## #7484

[재현 및 원인 분석](issue7484-cause.md). 원 이슈의 공개 합성 HWPX(9쪽)와 한 글자 삽입 형태를 독립 한컴 2024 Hancom PDF Print(전처리 없음)로 확인했다. 일반 입력과 빠른 로컬 편집이 같은 그림 회피 계획을 소비하도록 고치고, 자리차지 그림의 점유 및 왼쪽/오른쪽 외곽 회피 경계를 복원했다. 일반 입력 및 로컬 편집의 모든 9개 사례에서 두 차례 저장·재열기로 동일한 페이지 수와 본문을 확인했다.

- Native 수정 전 편집 1쪽 45.47% → 수정 후 100.00%. [수정 전 raw](issue7484/base-native-edited/raw-001.png) · [review](issue7484/base-native-edited/review-001.png) · [overlay](issue7484/base-native-edited/overlay-001.png).
- Native 원본/실제 CLI 편집·재저장 각각 9쪽 전쪽 100.00%. [원본 TSV](issue7484/native-original/silhouette.tsv) · [편집 TSV](issue7484/native-edited/silhouette.tsv).
- fresh WASM 원본/일반 입력/로컬 편집 후 각 9쪽 전쪽 100.00%. [원본 TSV](issue7484/wasm-original/silhouette.tsv) · [일반 입력 TSV](issue7484/wasm-insert/silhouette.tsv) · [로컬 편집 TSV](issue7484/wasm-local/silhouette.tsv). [실제 인메모리·두 번 저장 재열기의 각 9쪽 물리 줄과 글 내용 비교](issue7484/actual-wasm-edit-geometry.json).
- 자리차지 1쪽 [Native raw](issue7484/native-edited/raw-001.png) · [PDF](issue7484/native-edited/pdf-001.png) · [review](issue7484/native-edited/review-001.png) · [overlay](issue7484/native-edited/overlay-001.png) · [WASM raw](issue7484/wasm-local/raw-001.png) · [review](issue7484/wasm-local/review-001.png) · [overlay](issue7484/wasm-local/overlay-001.png).
- 어울림 3쪽, 왼쪽·오른쪽만 4·5쪽의 Native 및 WASM 실제 편집 결과는 각각의 전체 TSV와 동일 PNG 증적 디렉터리에 보존했다.
- 독립 Print 영수증 [원본](issue7484/print-receipts/original.json) 및 [편집본](issue7484/print-receipts/edited.json). 별도의 실제 강사카드에는 개인정보가 포함돼 있어 문서·내용을 공개 증적으로 등록하지 않았다. 과거 BehindText 중첩은 현재 재현되지 않았다.

최종 보정판에서 이전 증적과 raw 및 PDF PNG가 완전히 일치한 71쪽은 [바이트 일치 검증](claim-png-reuse-identity.json)에 따라 동일 이미지·TSV를 재사용했다. 최신 실행 manifest를 함께 기록했다.

## #7282 후속 범위

[원 이슈의 공개 합성 KGS 원본](https://github.com/HvsOdream/hwp-pad/raw/main/tests/fixtures/kgs-paper-template-dummy.hwp), 116224바이트로 재현했다. base와 본 보정 후보의 3쪽 모두 동일한 집계(overflow 25, off-canvas 17, text-overlap 9). 앞서 병합한 기존 `wide_paper_table_two_columns.hwp` 2쪽에서는 두 후보 모두 이상 신호 0이다.

KGS 첫 문단 Page/Page 전폭 어울림 표는 높이 28824 HU, 세로 위치 273 HU이다. 저장된 첫 본문 줄은 정확히 29097 HU로 시작하지만 이후 왼쪽 단의 값이 90029 HU까지 증가해 본문 높이 59897 HU를 넘어선다. 현재 유형의 쪽/단 소유를 무조건 오래된 저장 경계대로 유지할 수 없음을 확인했다. 한컴 2020 MCP의 진단용 독립 PDF는 3쪽, `scripts_disabled` 전처리 상태이며 Native 전쪽 raw 61.25/62.11/54.96%다. 모든 저장 줄을 제거한 진단 사본에서도 별도 일반 재조판 겹침이 발생했다. 이 문제를 #7206/#7484 개선과 함께 해결했다고 판정하지 않으며, 저장 경계·일반 단 배치의 후속 재현 범위를 계속 추적한다.

KGS의 열기 이벤트 없는 스크립트 저장소만 제거한 복제본에서 나머지 8개 스트림을 바이트 단위로 확인했다. 한컴 2020 Print에서 전처리 없이 재생성하고, 원본과 복제본의 Native raw 3쪽 및 두 한컴 PDF의 raster 3쪽 모두 바이트 일치를 확인했다. 따라서 실제 배치 결함 재현은 유지되며 독립 기준을 확보한 상태로 후속 저장 경계 분석에 연결한다.

## 최종 검증

- macOS 최소 글꼴 격리에서 전체 release-test nextest **15,527 PASS / 0 FAIL / 43 skip**, 집중 5/5 통과.
- Native Skia 라이브러리 합계 4,037 PASS, CI 통합 모듈 21종 220 PASS. 생성 suite 배정이 오래되어 0건을 수집했던 #2083 모듈은 source inventory 2,889개 동일성을 확인한 뒤 현행 `--prepare`로 다시 배정하고 실제 1건 통과를 확인했다.
- Native·WASM32 Clippy, workspace build·all-targets Clippy, fmt·diff check 및 suite manifest 검증 통과. 현재 제품의 로컬 fresh WASM은 `scripts/wasm-pack-locked.sh --target web --out-dir pkg --no-opt`으로 생성했다.
- 정본 보호 Native·WASM 48조건 5,264쪽 전쪽 값 동일, 하락 0쪽·상승 0쪽, 누락·실행 오류 0건. [보호 TSV 및 검증 기록](protected/validation.json).
- 공개 글꼴 공통 문서 4종 × 2 backend 모두 통과. [공개 공통 검사](protected/contributor-gate/contributor-gate.json).
- [최종 빌드 및 회귀 합계](validation.json). 원본·PDF·renderer 소스가 같은 범위의 증적을 실제 PNG SHA-256 일치로 확인하고 재사용했다.
