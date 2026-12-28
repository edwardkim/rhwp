---
kind: investigation
status: historical
canonical: mydocs/manual/pr_review/visual_fixture_evidence.md
last_verified: 2026-12-30
---

# 조판 회귀를 발견한 문서의 추가 대조

[빌드](../builds.tsv) 기준판은 `8929f26835`, 보정 전은 `9251422cf4`, 보정 후는 `e792a51024`다. 기본 비교는 96dpi 인쇄 모드에서 raw 실루엣의 2px 이웃 점수를 소수 둘째 자리까지 읽었다. 이 문서들은 이번 변경의 추가 대조군이다. 공식 보호문서나 정본 하한을 변경하지 않았다.

## 저장 원점과 표 경계

| 대상 | 보정 전 | 보정 후 |
|---|---|---|
| #848 7쪽 글상자 | 한 줄 항목은 353.1px, 두 줄 항목은 341.5px | 둘 다 353.1px에서 시작 |
| 병해충 매뉴얼 원본 3쪽과 발췌본 2쪽 | 8개 줄 끝 중 첫 줄에서 ‘절’이 다음 줄로 이동 | 8개 모두 인쇄본과 일치 |
| #7140 44쪽 내부 표와 외부 표 | 아래 괘선 1072.4px와 1075.9px | 두 선 모두 1067.9px |
| #9618 제목 표의 속성만 바꾼 반례 | 일정표가 3쪽에만 보임 | 마지막 행이 4쪽으로 넘어감 |

[좌표와 줄 끝](positions-after.tsv)에서 #848과 #7140 등 기존 문서는 기준판과 대조했다. #11069와 #11078은 이슈를 고친 보정 전 후보와 대조해 개선 유지 여부를 확인했다. [각 표의 행과 경계](positions-tables-after.tsv)도 함께 확인할 수 있다. #9618은 변경하지 않은 원본과 [인라인 속성만 바꾼 테스트](../../../../../tests/cases/issue_9618_empty_anchor_stack_tac_successor.rs)를 구분했다.

## #9618 4쪽의 글꼴 대조

[기존 메인터너 기록](../../issue_9574/maintainer/source-comparison.tsv)에서 작성자의 4쪽은 99.57%, 당시 메인터너 환경에서 같은 PR과 통합본은 Native 98.12%, WASM 98.36%였다. 이번 기준판의 자동 공급 결과는 Native 98.17%, WASM 98.12%다.

[같은 PDF](../../../../../pdf/issue9618/schedule_table_before_tac_anchor-2020.pdf)에서 영문 약어 UNESCAP과 WMO에는 Gulim이, 국제기구 설명과 그림 제목에는 Haansoft Batang이 쓰였다. [원본](../../../../../samples/issue9618/schedule_table_before_tac_anchor.hwpx)의 HCI Poppy와 KoPub돋움체 Light 요청에 이 두 글꼴을 각각 공급해 두 빌드에 동일한 검사를 추가했다. 제품의 기본 글꼴 선택은 바꾸지 않았다.

- [인쇄본 글꼴 설정](9618-print-fonts.json)과 [공급 순서 및 해시](9618-supply.tsv)를 사용했다. WASM은 파일 11개를 공급했다. Native는 웹 대체를 포함해 파일 13개를 사용했다. [Native 최종 설정](9618-native-effective.json)은 자동 공급한 두 글꼴 이름도 포함한다.
- [추가 실측](9618-print-pages.tsv)에서 기준판과 후보는 각 경로의 1~3쪽이 모두 100.00%, 4쪽은 99.79%였다. 두 빌드의 같은 경로에서 전쪽 PNG 해시가 같다. 자동 공급 측정과 인쇄 당시의 글꼴을 맞춘 결과를 따로 기록했다.

## 대조 문서 전쪽 결과

[문서별 집계](summary.tsv)와 [전체 252건](pages.tsv)은 같은 기준판과 보정 후 후보를 대조한 결과다. Native 126쪽, WASM 126쪽 모두 98.00% 이상이다. 중첩 표 39쪽에서 두 경로가 각각 1.75%p 올랐다. 나머지 250건은 같은 경로에서 두 빌드의 PNG 파일 해시가 같다.

| 문서 | 쪽 수 | Native 최저(%) | WASM 최저(%) |
| --- | ---: | ---: | ---: |
| [#848 코호트 보고서](../../../../../samples/docs848/hiv-cohort-review-report.hwp) | 74 | 98.84 → 98.84 | 98.86 → 98.86 |
| [#7140 중첩 표](../../../../../samples/task1718/table_giant_cell_overfill.hwp) | 48 | 98.25 → 99.54 | 98.25 → 99.55 |
| [#9618 일정표](../../../../../samples/issue9618/schedule_table_before_tac_anchor.hwpx) | 4 | 98.17 → 98.17 | 98.12 → 98.12 |

[중첩 표 인쇄본](../../../../../pdf/integration_10879_10902_20261227/table_giant_cell_overfill-2024.pdf)은 한글 2024를 사용했다. 39쪽 아래 괘선이 맞아 98.25%에서 100.00%가 됐다. 보정 후 가장 낮은 쪽은 16쪽이다.

| 39쪽 | 기준판 | 후보 |
| --- | --- | --- |
| native | [오버레이](giant/base/native/overlay_039.png) [비교](giant/base/native/review_039.png) | [오버레이](giant/final/native/overlay_039.png) [비교](giant/final/native/review_039.png) |
| wasm | [오버레이](giant/base/wasm/overlay_039.png) [비교](giant/base/wasm/review_039.png) | [오버레이](giant/final/wasm/overlay_039.png) [비교](giant/final/wasm/review_039.png) |

[기존 제출 기록과 차이가 있는 9건](historical-review.tsv)은 이번 기준판과 후보의 픽셀이 일치했다. 일정표 4쪽의 두 결과는 위에서 글꼴을 대조했다. 나머지 7건은 코호트 보고서의 Native 1·48·66쪽과 WASM 1·18·48·50쪽이다. [이전 통합 때 같은 환경에서 다시 측정한 원 PR](../../integration_11117_11128_20261229/claims.tsv)과 이번 기준판 및 후보의 점수는 148건 모두 일치했다.

코호트 보고서는 [한글 2020 인쇄본](../../../../../pdf/docs848/hiv-cohort-review-report-2020.pdf)과 [글꼴 환경](../../issue_848_cell_columns/font-environment.json)을 사용했다. WASM 자동 공급은 같은 글꼴의 여러 버전으로 용량 한도에 걸려 [기존 검토의 공급 순서와 해시](848-wasm-fonts.tsv)를 기준판과 후보에 동일하게 적용했다.
