# 목표 문서 시각 비교

최종 병합 트리의 Native·fresh WASM 직접 PNG와 독립 한컴 Print를 96 DPI에서 대조했다. 전체 픽셀 일치율과 내용 영역 자동 일치율은 검토를 돕는 지표다. Raw 실루엣은 2px 이웃의 내용 위치를 비교한다. 작은 글자, 색상과 선 굵기를 직접 확대해 확인했다. [쪽별 분석](visual-summary.json).

| 대상 | 경로 | 쪽 | 분석 후보 | Raw 실루엣 | 전체 픽셀 | 내용 영역 | 대표 증적 |
| --- | --- | ---: | ---: | ---: | ---: | ---: | --- |
| svg-cover | native | 1 | 0/3 | 100.00% | 98.90421% | 92.58776% | [비교](native/svg-cover/review_001.png) · [overlay](native/svg-cover/overlay_001.png) |
| svg-cover | wasm | 1 | 0/3 | 100.00% | 98.91353% | 92.65228% | [비교](wasm/svg-cover/review_001.png) · [overlay](wasm/svg-cover/overlay_001.png) |
| rowbreak | native | 1 | 1/18 | 99.93% | 97.81786% | 82.10538% | [비교](native/rowbreak/review_001.png) · [overlay](native/rowbreak/overlay_001.png) |
| rowbreak | native | 8 | 1/18 | 98.75% | 90.46806% | 16.11727% | [비교](native/rowbreak/review_008.png) · [overlay](native/rowbreak/overlay_008.png) |
| rowbreak | native | 9 | 1/18 | 99.98% | 97.70707% | 22.60155% | [비교](native/rowbreak/review_009.png) · [overlay](native/rowbreak/overlay_009.png) |
| rowbreak | native | 16 | 1/18 | 98.81% | 92.67636% | 31.39649% | [비교](native/rowbreak/review_016.png) · [overlay](native/rowbreak/overlay_016.png) |
| rowbreak | wasm | 1 | 1/18 | 99.87% | 97.84895% | 82.37707% | [비교](wasm/rowbreak/review_001.png) · [overlay](wasm/rowbreak/overlay_001.png) |
| rowbreak | wasm | 8 | 1/18 | 98.54% | 91.44441% | 19.12760% | [비교](wasm/rowbreak/review_008.png) · [overlay](wasm/rowbreak/overlay_008.png) |
| rowbreak | wasm | 9 | 1/18 | 99.87% | 97.77576% | 23.01865% | [비교](wasm/rowbreak/review_009.png) · [overlay](wasm/rowbreak/overlay_009.png) |
| rowbreak | wasm | 16 | 1/18 | 98.80% | 93.11907% | 35.22481% | [비교](wasm/rowbreak/review_016.png) · [overlay](wasm/rowbreak/overlay_016.png) |
| ktx | native | 1 | 0/1 | 99.14% | 95.10073% | 89.02804% | [비교](native/ktx/review_001.png) · [overlay](native/ktx/overlay_001.png) |
| ktx | wasm | 1 | 0/1 | 99.14% | 95.55220% | 90.02550% | [비교](wasm/ktx/review_001.png) · [overlay](wasm/ktx/overlay_001.png) |
| yongin | native | 1 | 0/8 | 99.60% | 90.92009% | 55.93963% | [비교](native/yongin/review_001.png) · [overlay](native/yongin/overlay_001.png) |
| yongin | native | 4 | 0/8 | 97.79% | 94.51243% | 36.48977% | [비교](native/yongin/review_004.png) · [overlay](native/yongin/overlay_004.png) |
| yongin | wasm | 1 | 0/8 | 99.59% | 90.85802% | 55.70259% | [비교](wasm/yongin/review_001.png) · [overlay](wasm/yongin/overlay_001.png) |
| yongin | wasm | 4 | 0/8 | 97.59% | 95.21624% | 42.75986% | [비교](wasm/yongin/review_004.png) · [overlay](wasm/yongin/overlay_004.png) |
| yongin-resaved | native | 1 | 0/8 | 99.60% | 90.92009% | 55.93963% | [비교](native/yongin-resaved/review_001.png) · [overlay](native/yongin-resaved/overlay_001.png) |
| yongin-resaved | native | 4 | 0/8 | 97.79% | 94.51243% | 36.48977% | [비교](native/yongin-resaved/review_004.png) · [overlay](native/yongin-resaved/overlay_004.png) |
| yongin-resaved | wasm | 1 | 0/8 | 99.59% | 90.85802% | 55.70259% | [비교](wasm/yongin-resaved/review_001.png) · [overlay](wasm/yongin-resaved/overlay_001.png) |
| yongin-resaved | wasm | 4 | 0/8 | 97.59% | 95.21624% | 42.75986% | [비교](wasm/yongin-resaved/review_004.png) · [overlay](wasm/yongin-resaved/overlay_004.png) |

rowbreak 2쪽에서는 PUA `U+F09F` 글머리표 일부가 자동 표시 후보가 됐다. Native와 WASM에서 원 모양 글머리표와 표·문단 소속을 직접 확인했다. 일부 글머리표의 크기와 윤곽이 한컴 PDF와 다르고, 기준과 후보의 같은 쪽 PNG는 각 경로에서 같다. [Native 주석](native/rowbreak/annotated_002.png) · [WASM 주석](wasm/rowbreak/annotated_002.png).
