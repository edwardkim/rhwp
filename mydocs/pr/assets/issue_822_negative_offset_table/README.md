# 문서 이슈 #822 — 세로 오프셋이 음수인 표 다음 본문의 자리

96 DPI, `silhouette_raw_match_percent`(색상 경계 보정 전 2px 내용 실루엣 일치율). 수정 전은 devel `1144e12cca`이다.
입력은 140쪽 보고서의 65~66쪽 문단을 저장 줄 정보까지 그대로 잘라 낸 2쪽 HWPX다. 기준 PDF의 Creator는 `Hwp 2020 11.0.0.9172`이다.

| 쪽 | 수정 전 Native | Native | fresh WASM |
| --- | --- | --- | --- |
| 1 (원본 65쪽) | 99.79% | 99.79% | 100.00% |
| 2 (원본 66쪽) | 83.05% | 98.56% | 98.59% |

- `base`·`native`·`wasm` 폴더에 전쪽 TSV가 있다. `native/handbook_silhouette.tsv`는 편람 383쪽 결과다.
- `original-140p_silhouette.tsv`는 자르지 않은 원본의 수정 전후 Native 결과다. 66쪽만 82.70에서 98.58로 바뀌었다.
