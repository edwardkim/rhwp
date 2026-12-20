# PR #10438 검토

[원 PR #10438](https://github.com/edwardkim/rhwp/pull/10438)의 제출 head는 `228fe43df769fb4adeffd76726468d64181c8af3`입니다. 원 PR의 커밋 5개를 순서대로 적용했습니다.

## 확인한 변경

노원마을미디어지원센터 가입신청서에서 한컴 2024 조판 모드에 들어가 첫 칸이 두 줄에서 한 줄로 줄면 첫 행과 인라인 표의 나머지 높이를 다시 결정합니다. 표 아래의 동의문과 서명란도 그 위치를 따라갑니다. 2022 → 2024 → 2022 → 2024 전환에서 각각의 줄 수와 배치를 유지합니다.

## 메인터너 보정

`height_measurer.rs`에서 앞선 #10431의 중첩 표 높이 캐시와 #10438의 독립 행 재측정 표시가 같은 선언부를 바꿨습니다. 앞선 캐시를 보존하고 재측정 상태는 셀 캐시와 분리했습니다. 두 원 head의 누적 병합 시뮬레이션과 적용한 파일 트리가 일치했습니다.

## 검증 결과

| 입력 세대 | Native | fresh WASM |
| --- | ---: | ---: |
| 2022 호환 · 한컴 2020 Print | 100.00% | 100.00% |
| 2024 호환 · 한컴 2024 Print | 99.98% | 99.99% |

편람 HWPX Native 383쪽의 최저는 99.97%이며 원 PR 제출표보다 낮은 쪽은 0쪽입니다.

조달청 서식 39쪽의 Mac 최저는 98.22%였습니다. 원 PR 제출표보다 18·19·25쪽이 각각 0.01·0.02·0.01%p 낮게 나왔습니다. 같은 Mac의 앞선 통합판과 후보는 39쪽 PNG가 같았습니다. 추가로 원 PR과 #10438 통합 직후의 후보를 같은 Ubuntu Native Skia와 휴먼명조 파일로 빌드·출력해 39쪽 PNG의 SHA-256이 모두 일치하는 것을 확인했습니다.

최종 #10439 적용 이후 조달청 39쪽을 같은 Mac 조건에서 재출력한 PNG가 이전 Mac 후보와 모두 일치했습니다.
[조달청 원 head 비교 및 최종 재검사](../assets/integration_20261217_10437_10439/validation.json) · [충돌 해소](../assets/integration_20261217_10437_10439/10438-conflict.md)

[원본·통합 커밋 대응표](../assets/integration_20261217_10437_10439/cherry-pick-map.json)

## 판정

**메인터너 보정 후 승인**

최종 후보 `f168c7cc5dcf1b4916be73eb0b607154f4134d32`에서 확인한 결과입니다. [공통 검증](../assets/integration_20261217_10437_10439/README.md)

## 페이지별 증적

- nowon-2022 1쪽 Native 100.00% · [raw PNG](../assets/integration_20261217_10437_10439/10438/native/nowon-2022/raw/rhwp_001.png) · [비교](../assets/integration_20261217_10437_10439/10438/native/nowon-2022/review_001.png) · [오버레이](../assets/integration_20261217_10437_10439/10438/native/nowon-2022/overlay_001.png) · [전쪽 TSV](../assets/integration_20261217_10437_10439/10438/native/nowon-2022/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_10437_10439/10438/native/nowon-2022/original.tsv)
- nowon-2024 1쪽 Native 99.98% · [raw PNG](../assets/integration_20261217_10437_10439/10438/native/nowon-2024/raw/rhwp_001.png) · [비교](../assets/integration_20261217_10437_10439/10438/native/nowon-2024/review_001.png) · [오버레이](../assets/integration_20261217_10437_10439/10438/native/nowon-2024/overlay_001.png) · [전쪽 TSV](../assets/integration_20261217_10437_10439/10438/native/nowon-2024/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_10437_10439/10438/native/nowon-2024/original.tsv)
- nowon-2022 1쪽 fresh WASM 100.00% · [raw PNG](../assets/integration_20261217_10437_10439/10438/wasm/nowon-2022/raw/rhwp_001.png) · [비교](../assets/integration_20261217_10437_10439/10438/wasm/nowon-2022/review_001.png) · [오버레이](../assets/integration_20261217_10437_10439/10438/wasm/nowon-2022/overlay_001.png) · [전쪽 TSV](../assets/integration_20261217_10437_10439/10438/wasm/nowon-2022/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_10437_10439/10438/wasm/nowon-2022/original.tsv)
- nowon-2024 1쪽 fresh WASM 99.99% · [raw PNG](../assets/integration_20261217_10437_10439/10438/wasm/nowon-2024/raw/rhwp_001.png) · [비교](../assets/integration_20261217_10437_10439/10438/wasm/nowon-2024/review_001.png) · [오버레이](../assets/integration_20261217_10437_10439/10438/wasm/nowon-2024/overlay_001.png) · [전쪽 TSV](../assets/integration_20261217_10437_10439/10438/wasm/nowon-2024/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_10437_10439/10438/wasm/nowon-2024/original.tsv)
- pps 18쪽 Native 99.99% · [raw PNG](../assets/integration_20261217_10437_10439/10438/native/pps/raw/rhwp_018.png) · [비교](../assets/integration_20261217_10437_10439/10438/native/pps/review_018.png) · [오버레이](../assets/integration_20261217_10437_10439/10438/native/pps/overlay_018.png) · [전쪽 TSV](../assets/integration_20261217_10437_10439/10438/native/pps/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_10437_10439/10438/native/pps/original.tsv)
- pps 19쪽 Native 99.98% · [raw PNG](../assets/integration_20261217_10437_10439/10438/native/pps/raw/rhwp_019.png) · [비교](../assets/integration_20261217_10437_10439/10438/native/pps/review_019.png) · [오버레이](../assets/integration_20261217_10437_10439/10438/native/pps/overlay_019.png) · [전쪽 TSV](../assets/integration_20261217_10437_10439/10438/native/pps/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_10437_10439/10438/native/pps/original.tsv)
- pps 25쪽 Native 99.98% · [raw PNG](../assets/integration_20261217_10437_10439/10438/native/pps/raw/rhwp_025.png) · [비교](../assets/integration_20261217_10437_10439/10438/native/pps/review_025.png) · [오버레이](../assets/integration_20261217_10437_10439/10438/native/pps/overlay_025.png) · [전쪽 TSV](../assets/integration_20261217_10437_10439/10438/native/pps/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_10437_10439/10438/native/pps/original.tsv)
- pps 39쪽 Native 98.22% · [raw PNG](../assets/integration_20261217_10437_10439/10438/native/pps/raw/rhwp_039.png) · [비교](../assets/integration_20261217_10437_10439/10438/native/pps/review_039.png) · [오버레이](../assets/integration_20261217_10437_10439/10438/native/pps/overlay_039.png) · [전쪽 TSV](../assets/integration_20261217_10437_10439/10438/native/pps/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_10437_10439/10438/native/pps/original.tsv)

## Merge 후 contributor PR comment 계획

병합된 통합 PR과 원 head, 판정과 확인 범위를 남깁니다. 각 주장에 대응하는 비교와 오버레이를 병합 SHA로 고정해 표시합니다. 지정 리뷰어의 Comment 리뷰와 리뷰 요청 해소를 확인한 뒤 원 PR을 종료합니다.
