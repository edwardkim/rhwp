# 원 PR 4건 및 오래된 이슈 14차 통합 검증

- 통합 브랜치 `review/integration-20261221-batch14`, 기준 `2e6d839302f6eb1502a0c7c8dacbc25c6276256e`.
- 제품 검증 대상 `4dc364405a38aa9b0a6451b8b617493c5e807e0e`. 이후 커밋은 회귀 기대 표현·검증 문서·증적을 갱신한다.
- [체리픽 원 커밋과 적용 커밋](cherry-pick-map.tsv), [원 PR 쪽별 비교](source-claim-comparison.json).

## 원 PR

| 원 PR | 개별 리뷰 | 검토 범위 |
| --- | --- | --- |
| #10610 | [리뷰](../../archives/pr_10610_review.md) | 굵은 한글 줄 나눔, 주석·표 경계 |
| #10611 | [리뷰](../../archives/pr_10611_review.md) | 표 문단의 새 쪽 배치, 출력 및 IR 정규화 |
| #10617 | [리뷰](../../archives/pr_10617_review.md) | 저장 인라인 표 소유 줄, 공식 2024 Print 재출력 |
| #10619 | [리뷰](../../archives/pr_10619_review.md) | 반복 제목 행 전체 이월 |

원 PR에서 확인된 낮은 수치는 동일 Mac에서 원 head와 후보에 동일한 글꼴·PDF·출력 조건을 적용해 다시 비교했다. #10610 Native·WASM, #10611 WASM, #10617 Native·WASM, #10619 WASM의 재측정 PNG가 후보와 페이지별로 바이트까지 동일하다. #10611 Native는 작성자 raw 전쪽과 일치하고 #10619 Native는 작성자 raw 전쪽보다 높다. #10619 WASM에는 [세 실제 글꼴 프로그램](pr10619/aggregate-font-supply.json)을 공급했다. 공식 대조는 데스크톱 한컴 2020/2024 Hancom PDF Print를 사용하며, #10617 작성자의 2022 인쇄본은 원 주장 재현용 진단 비교이다. #10154는 제작한 독립 합성 PDF를 가져오기 원본으로 사용했다.

## 이슈별 분석 및 실제 검증

| 대상 | 분석 |
| --- | --- |
| #10130 | [독립 표 포인터 이동 및 한 번의 Undo](10130/analysis.md) |
| #10147 | [현대 수식 혼합 명령](10147/analysis.md) |
| #10148 | [현대 인라인 세로선 및 선언 프레임](10148/analysis.md) |
| #10153 | [논리 전진과 줄 점유](10153/analysis.md) |
| #10154 | [PDF 스트립 및 Type3 문자별 잉크](10154/analysis.md) |
| #10161 | [실제 내용의 전역 쪽 조회](10161/analysis.md) |
| #10192 | [표·그림 캡션 필드](10192/analysis.md) |
| #10243 | [화면 SVG 원 face 부재](10243/analysis.md) |
| #10380 | [외톨이줄 방지·저장·재열기](10380/analysis.md) |
| #10383 | [OLE SUM·SQRT 중첩 TAB](10383/analysis.md) |
| #10620 | [표지 편집 지연 및 실제 유휴 자동 저장](10620/analysis.md) |

## 직접 Visual Sweep

각 경로 22개 비교·45쪽, 표시값 98% 미만 0쪽. 96 DPI, 색상 경계 보정 전 raw 실루엣. 공식/독립 기준 21개 44쪽과 #10617의 2022 진단 1쪽을 합산했다.

| 문서 | 쪽수 | Native 최저 | fresh WASM 최저 |
| --- | ---: | ---: | ---: |
| technology-survey | 4 | [99.68%](pr10610/final/native/technology-survey/silhouette.tsv) | [99.69%](pr10610/final/wasm/technology-survey/silhouette.tsv) |
| flag-act-author-option | 3 | [98.08%](pr10611/final/native/flag-act-author-option/silhouette.tsv) | [98.10%](pr10611/final/wasm/flag-act-author-option/silhouette.tsv) |
| consent-2024 | 1 | [98.56%](pr10617/final/native/consent-2024/silhouette.tsv) | [98.56%](pr10617/final/wasm/consent-2024/silhouette.tsv) |
| consent-source | 1 | [99.94%](pr10617/final/native/consent-source/silhouette.tsv) | [99.94%](pr10617/final/wasm/consent-source/silhouette.tsv) |
| aggregate-capacity | 4 | [98.36%](pr10619/final/native/aggregate-capacity/silhouette.tsv) | [98.33%](pr10619/final/wasm/aggregate-capacity/silhouette.tsv) |
| eq-peers | 1 | [99.91%](10147/final/native/eq-peers/silhouette.tsv) | [99.99%](10147/final/wasm/eq-peers/silhouette.tsv) |
| eq-peers-2024 | 1 | [99.63%](10147/final/native/eq-peers-2024/silhouette.tsv) | [99.63%](10147/final/wasm/eq-peers-2024/silhouette.tsv) |
| eq-root | 1 | [99.94%](10147/final/native/eq-root/silhouette.tsv) | [99.97%](10147/final/wasm/eq-root/silhouette.tsv) |
| eq-pipe | 1 | [100.00%](10148/final/native/eq-pipe/silhouette.tsv) | [100.00%](10148/final/wasm/eq-pipe/silhouette.tsv) |
| eq-pipe-resaved | 1 | [100.00%](10148/final/native/eq-pipe-resaved/silhouette.tsv) | [100.00%](10148/final/wasm/eq-pipe-resaved/silhouette.tsv) |
| eq-metrics | 1 | [99.65%](10153/final/native/eq-metrics/silhouette.tsv) | [99.59%](10153/final/wasm/eq-metrics/silhouette.tsv) |
| eq-spacing | 5 | [100.00%](10153/final/native/eq-spacing/silhouette.tsv) | [100.00%](10153/final/wasm/eq-spacing/silhouette.tsv) |
| eq-spacing-resaved | 5 | [100.00%](10153/final/native/eq-spacing-resaved/silhouette.tsv) | [100.00%](10153/final/wasm/eq-spacing-resaved/silhouette.tsv) |
| eq-theta | 1 | [100.00%](10153/final/native/eq-theta/silhouette.tsv) | [100.00%](10153/final/wasm/eq-theta/silhouette.tsv) |
| svg-fallback | 1 | [99.67%](10243/final/native/svg-fallback/silhouette.tsv) | [99.45%](10243/final/wasm/svg-fallback/silhouette.tsv) |
| widow-reopen | 3 | [100.00%](10380/final/native/widow-reopen/silhouette.tsv) | [100.00%](10380/final/wasm/widow-reopen/silhouette.tsv) |
| widow-edit | 2 | [100.00%](10380/final/native/widow-edit/silhouette.tsv) | [100.00%](10380/final/wasm/widow-edit/silhouette.tsv) |
| widow-offset | 2 | [100.00%](10380/final/native/widow-offset/silhouette.tsv) | [100.00%](10380/final/wasm/widow-offset/silhouette.tsv) |
| widow-off | 2 | [100.00%](10380/final/native/widow-off/silhouette.tsv) | [100.00%](10380/final/wasm/widow-off/silhouette.tsv) |
| legacy-ole-sum | 2 | [99.87%](10383/final/native/legacy-ole-sum/silhouette.tsv) | [99.85%](10383/final/wasm/legacy-ole-sum/silhouette.tsv) |
| legacy-ole-sqrt | 2 | [99.60%](10383/final/native/legacy-ole-sqrt/silhouette.tsv) | [99.60%](10383/final/wasm/legacy-ole-sqrt/silhouette.tsv) |
| pdf-import-candidate | 1 | [99.95%](10154/final/native/pdf-import-candidate/silhouette.tsv) | [99.94%](10154/final/wasm/pdf-import-candidate/silhouette.tsv) |

[Native 입력·PDF 해시 및 점수](final-native-validation.json) · [WASM 입력·PDF 해시 및 점수](final-wasm-validation.json). 각 TSV와 같은 디렉터리에 원 주장 경계와 최저점의 대표 review/overlay PNG를 보존했다.

## 실제 편집 검사

- [#10130 실제 브라우저](10130/final-browser-validation.json): 드래그 도중 문서 불변, 드롭 후 표 이동, 한 번의 Undo로 복원.
- [#10620 실제 브라우저](10620/final-browser-validation.json): 75개 실제 로컬 글꼴 조건에서 강제 재등록 대비 굵게 776→167ms, Undo 794→112ms, Redo 784→128ms. 77쪽 및 편집 단계별 PNG·HWP·글꼴 요청 해시 동일. 28개 동작 중 자동 저장 0회, 마지막 동작 후 10.042초에 1회 저장.
- #10192 이름별 조회·설정, HWP/HWPX 저장·재열기 통과. 한컴 COM 직접 리스트 번호 검사는 문서 열기에서 응답을 받지 못했다.

## 전체 검사

[보호문서 전쪽 검증](protected-validation.json) Native·fresh WASM 각각 24종 2,632쪽, 총 5,264쪽. 공식 표시값 하락·상승 0쪽, 기존 보호 표 유지. [Native](protected/native-results.json) · [WASM](protected/wasm-results.json).

최소 글꼴 환경(CoreText 노출 504 faces, 일반 세션 1,635 faces) 전체 nextest 15,772건 실행. 최초 15,767건 통과, 기존 수식 기대 표현 5건 실패. #10243과 #10148의 독립 인쇄 근거에 따라 보강한 3개 suite 전체 1,269건 재실행, 전부 통과(416+853). 기존 제외 43건(재실행 중 해당 suite 제외 2건). 제품 코드는 동일하다. Native Skia 라이브러리 4,037건 통과, 11건 기존 제외. Studio 3,004건 통과, 2건 기존 제외, TypeScript 통과. Rust suite manifest, unit test 분류 검사 및 fmt 통과.

CI와 같은 Native Skia 통합 21개 모듈 220건, release build, release lib 3,980건, Clippy, doc test 8건 모두 통과했다. [전체 검증 기록](validation.json) 및 [Native Skia 개별 모듈](native-skia-validation.json).
