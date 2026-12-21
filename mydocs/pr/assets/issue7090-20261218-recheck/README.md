# 이슈 #7090 최신 devel 재검증

검증 기준 커밋 `d425b567b0326003fe6d78a168202b15476b395a`. HWPX의 기존 독립 데스크톱 한컴 2020 Print PDF와 같은 4쪽 raster를 비교했다. 실제로 검사한 각 쪽만 아래에 기록한다.

제보의 두 원본 SHA가 모두 일치하며 HWP·HWPX 4쪽의 세 표 사이에 7.5px 간격이 각각 두 곳 존재한다. HWP를 신규 인쇄한 결과는 한컴 2020 method 0이지만 `scripts_disabled` 전처리 표식으로 정본 등록 검사에서 거절됐다. 새 PDF는 진단용으로 보존하고 공식 기준은 기존 HWPX 2020 Print를 사용한다. 두 PDF 4쪽 raster가 바이트 단위로 완전히 일치했고 Native HWP·HWPX raw raster도 서로 동일했다. 아래 HWP 점수는 이 동일 raster를 사용한 교차 형식 진단값이며 HWPX 점수는 같은 원본의 공식 비교값이다.

| 사례 | 출력 | 쪽 | raw | 증적 |
| --- | --- | ---: | ---: | --- |
| hwp | native | 4 | 100.00% | [raw](hwp/native/raw-004.png) · [review](hwp/native/review-004.png) · [overlay](hwp/native/overlay-004.png) |
| hwp | wasm | 4 | 100.00% | [raw](hwp/wasm/raw-004.png) · [review](hwp/wasm/review-004.png) · [overlay](hwp/wasm/overlay-004.png) |
| hwpx | native | 4 | 100.00% | [raw](hwpx/native/raw-004.png) · [review](hwpx/native/review-004.png) · [overlay](hwpx/native/overlay-004.png) |
| hwpx | wasm | 4 | 100.00% | [raw](hwpx/wasm/raw-004.png) · [review](hwpx/wasm/review-004.png) · [overlay](hwpx/wasm/overlay-004.png) |

## 입력 및 기준
- hwp — `samples/issue3587/c-transport-cli-block-from-hwp.hwp`, HWPX 공식 4쪽과 동일한 진단 raster. [Native](hwp/native/validation.json) · [fresh WASM](hwp/wasm/validation.json).
- hwpx — `samples/issue3587/c-transport-wasm-block-from-hwp.hwpx`, `pdf/issue3587/c-transport-wasm-block-from-hwp-hwpx-2020.pdf`. [Native](hwpx/native/validation.json) · [fresh WASM](hwpx/wasm/validation.json).
