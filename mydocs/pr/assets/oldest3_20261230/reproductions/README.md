---
kind: investigation
status: historical
canonical: mydocs/manual/pr_review/visual_fixture_evidence.md
last_verified: 2026-12-30
---

# 독립 재현 문서와 인쇄 결과

제보 문서의 [전체 42쪽 대조](../pages.tsv)와 별도로, 연락처와 배포 범위 때문에 원본을 함께 올리기 어려운 세 사례를 새로 구성했다. 각 HWP·HWPX를 한글 2020 Hancom PDF로 인쇄하고 같은 인쇄본에 대해 96dpi Native와 새 WASM Canvas2D를 확인했다. 아래 값은 2px 이웃 raw 실루엣을 소수 둘째 자리까지 표시한 결과다. 기준판과 후보별 PNG를 다시 비교해 TSV와 대조했다.

## #11069

빈 문서의 첫 칸에 글줄 정보가 없는 문단과 두 표를 넣었다. 배경 표는 공간을 차지하지 않는다. 자리차지 표의 세로 오프셋은 3,000 HU다. 전체 10행 중 마지막 행이 잘릴 때 LastA와 LastB가 사라진다. 수정 후 두 표식이 한 번씩 나타나며 다음 바깥 행은 원래 높이에서 시작한다.

[문서](../../../../../samples/issue11069/nested-table.hwp) · [인쇄본](../../../../../pdf/issue11069/nested-table-2020.pdf) · [전쪽과 해시](11069/pages.tsv) · [빌드와 인쇄 조건](11069/proof-pairs.tsv) · [그림 해시](11069/images.tsv)

| 경로 | 쪽 | 기준판(%) | 후보(%) |
| --- | ---: | ---: | ---: |
| native | 1 | 100.00 | 100.00 |
| native | 2 | [38.37](11069/native/base/review_002.png) · [겹쳐 보기](11069/native/base/overlay_002.png) | [100.00](11069/native/final/review_002.png) · [겹쳐 보기](11069/native/final/overlay_002.png) |
| wasm | 1 | 100.00 | 100.00 |
| wasm | 2 | [38.61](11069/wasm/base/review_002.png) · [겹쳐 보기](11069/wasm/base/overlay_002.png) | [100.00](11069/wasm/final/review_002.png) · [겹쳐 보기](11069/wasm/final/overlay_002.png) |

## #11077

본문과 그림을 가져오지 않고 29행 표와 제목 표 두 개를 새로 만들었다. 첫 쪽에 있던 표의 마지막 행이 넘어가면 둘째 쪽 제목이 37.9px 내려간다. 수정 후 0~28행이 첫 쪽에 남고 두 제목의 위끝이 y=98.2px로 같다.

[문서](../../../../../samples/issue11077/last-row-inline-heading.hwpx) · [인쇄본](../../../../../pdf/issue11077/last-row-inline-heading-2020.pdf) · [전쪽과 해시](11077/pages.tsv) · [빌드와 인쇄 조건](11077/proof-pairs.tsv) · [그림 해시](11077/images.tsv)

| 경로 | 쪽 | 기준판(%) | 후보(%) |
| --- | ---: | ---: | ---: |
| native | 1 | [93.70](11077/native/base/review_001.png) · [겹쳐 보기](11077/native/base/overlay_001.png) | [100.00](11077/native/final/review_001.png) · [겹쳐 보기](11077/native/final/overlay_001.png) |
| native | 2 | [38.25](11077/native/base/review_002.png) · [겹쳐 보기](11077/native/base/overlay_002.png) | [100.00](11077/native/final/review_002.png) · [겹쳐 보기](11077/native/final/overlay_002.png) |
| wasm | 1 | [93.70](11077/wasm/base/review_001.png) · [겹쳐 보기](11077/wasm/base/overlay_001.png) | [100.00](11077/wasm/final/review_001.png) · [겹쳐 보기](11077/wasm/final/overlay_001.png) |
| wasm | 2 | [38.25](11077/wasm/base/review_002.png) · [겹쳐 보기](11077/wasm/base/overlay_002.png) | [100.00](11077/wasm/final/review_002.png) · [겹쳐 보기](11077/wasm/final/overlay_002.png) |

## #11078

빈 문서로 만든 두 개의 중첩 표를 한글 2020에서 저장하고 다시 인쇄했다. 바깥 표의 반복 제목을 유지하며 0부터 센 3행의 02, 7행의 06에서 인쇄 쪽과 저장 글줄의 원점이 함께 바뀐다. 1쪽의 오프셋은 유지하고 2·3쪽은 양쪽 표가 반복 제목 바로 아래에서 시작하는지와 표식 90개의 순서를 검사한다.

[문서](../../../../../samples/issue11078/continued-saved.hwpx) · [인쇄본](../../../../../pdf/issue11078/continued-saved-2020.pdf) · [전쪽과 해시](11078/pages.tsv) · [빌드와 인쇄 조건](11078/proof-pairs.tsv) · [그림 해시](11078/images.tsv)

| 경로 | 쪽 | 기준판(%) | 후보(%) |
| --- | ---: | ---: | ---: |
| native | 1 | [100.00](11078/native/base/review_001.png) · [겹쳐 보기](11078/native/base/overlay_001.png) | [100.00](11078/native/final/review_001.png) · [겹쳐 보기](11078/native/final/overlay_001.png) |
| native | 2 | [51.81](11078/native/base/review_002.png) · [겹쳐 보기](11078/native/base/overlay_002.png) | [99.01](11078/native/final/review_002.png) · [겹쳐 보기](11078/native/final/overlay_002.png) |
| native | 3 | [54.48](11078/native/base/review_003.png) · [겹쳐 보기](11078/native/base/overlay_003.png) | [100.00](11078/native/final/review_003.png) · [겹쳐 보기](11078/native/final/overlay_003.png) |
| wasm | 1 | [100.00](11078/wasm/base/review_001.png) · [겹쳐 보기](11078/wasm/base/overlay_001.png) | [100.00](11078/wasm/final/review_001.png) · [겹쳐 보기](11078/wasm/final/overlay_001.png) |
| wasm | 2 | [51.87](11078/wasm/base/review_002.png) · [겹쳐 보기](11078/wasm/base/overlay_002.png) | [99.01](11078/wasm/final/review_002.png) · [겹쳐 보기](11078/wasm/final/overlay_002.png) |
| wasm | 3 | [54.55](11078/wasm/base/review_003.png) · [겹쳐 보기](11078/wasm/base/overlay_003.png) | [100.00](11078/wasm/final/review_003.png) · [겹쳐 보기](11078/wasm/final/overlay_003.png) |

### 합성 문서의 저장 줄 확인

#11078의 첫 설계에서는 저장한 3행에 쪽 경계가 없었고, 7행의 원점은 네 번째 줄 다음에서 재시작했다. 한글의 인쇄 경계는 3행의 두 번째 줄 다음과 7행의 여섯 번째 줄 다음이었다. 첫 설계의 Native 최저 60.51%와 첫 쪽을 조정한 설계의 67.98%는 유효한 저장 위치를 확인하기 전의 진단값이다. 두 설계에서 줄 정보와 인쇄 위치가 충돌하는 차이는 별도로 남는다.

회귀에는 한글 2020이 실제 쪽 경계를 저장한 독립 재현본을 사용했다. 최초 인쇄본과 재저장 후 인쇄본의 쪽별 표선과 글자 좌표를 대조했다. 이 재현본의 점수로 [제보 원본의 12쪽 판정](../11078/40174/native/silhouette.tsv)을 대체하지 않았다.
