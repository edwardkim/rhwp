# PR #11192 검토 — 수정: 한컴 PDF의 H2gtrE를 HY견고딕으로 가져오기

## 최종 판정

**승인 — 아래 검토 범위 검증 완료.**

원 PR의 CI는 성공했다. GitHub가 보고한 병합 상태는 `MERGEABLE`이다. [통합 검증](../assets/integration_11148_11193_20261230/README.md)의 코드 `c28c1d7b6e39602f3fee9d26159624b674c04126`를 기준으로 검토했다. 통합 PR의 원격 CI와 병합은 별도 절차다.

## 접수 정보

- [원 PR #11192](https://github.com/edwardkim/rhwp/pull/11192) · @seo-rii · `devel` · 검토자 jangster77
- 원본 `19c1d622f9c0320d15325aa70d1f2b893fd82f26` · 기준 `b0540a9e58e4acf35e74bce091184591ba80a75b`
- 적용 커밋 `1a8084be10e4`, `faba27152bf5` · 직접 인쇄 대조 빌드 `bfdf013f1f71a48d81718813d0cf9177e6183cec`
- 참조 [#8406](https://github.com/edwardkim/rhwp/issues/8406), 관련 PR [#10897](https://github.com/edwardkim/rhwp/pull/10897)

## 변경과 검토 범위

한컴 PDF의 H2gtrE를 가져올 때 글꼴과 굵기를 확인하고 편집한 결과가 HWP와 HWPX에 유지되는지 대조한다.

한컴 PDF의 글꼴 이름과 실제 굵기를 대조하고, 원본 모양 우선과 편집 우선 모드에서 귀하를 귀중으로 치환한 뒤 HWP와 HWPX를 두 번 저장하고 다시 연다.

## 검증 입력과 결과

검사 파일

- [pdf_text_stroke_printer_axes.rs](../../../tests/cases/pdf_text_stroke_printer_axes.rs)

[의견제출서 인쇄본](../../../pdf/issue2164/의견제출서%28양식%29-hwp-2020.pdf)을 원본 모양 우선으로 가져와 HWPX로 저장했다. 1쪽의 Native는 98.93%, fresh WASM은 98.95%다. 가져오기 두 모드와 HWP·HWPX 재저장 경로의 18개 상태를 별도로 확인했다.

## 시각 증적과 남은 차이

검증 대상은 한컴 PDF의 HY견고딕과 편집 후 글꼴 보존이다. 원본 모양 우선의 시각 검증과 편집 우선의 속성 검사를 구분했다.

## Merge 후 contributor PR comment 계획

검증한 동작과 남은 범위를 원 PR에 알리고 병합 커밋으로 검토 기록을 연결한다.


[가져오기 후 저장본의 판정표](../assets/integration_11148_11193_20261230/pdf-import/metrics.tsv)에 두 경로의 측정값을 기록했다. 제목과 발신자 획은 두껍고 소제목은 더 가늘게 남았다. 병합 후에는 1쪽의 Native와 WASM 그림을 모두 게시한다.

- native [비교](../assets/integration_11148_11193_20261230/pdf-import/native/review_001.png) · [겹침](../assets/integration_11148_11193_20261230/pdf-import/native/overlay_001.png)
- wasm [비교](../assets/integration_11148_11193_20261230/pdf-import/wasm/review_001.png) · [겹침](../assets/integration_11148_11193_20261230/pdf-import/wasm/overlay_001.png)
