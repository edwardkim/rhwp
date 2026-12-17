# #6806 그림 배제 띠 Undo/Redo 실측

[입력 HWP](../../../../samples/3-09월_교육_통합_2023.hwp)와 같은 커밋 `bb3f40ad4fd`에서 등록한 [한컴 2024 Hancom PDF Print](../../../../pdf/3-09월_교육_통합_2023.pdf)를 비교했다. Creator Hwp 2024 13.0.0.3457, Producer Hancom PDF 1.3.0.550, 20쪽, 96 DPI, 실제 인쇄 제품 기준 `compat 2024`. 제품 소스 `da886aa2e1`, 대상 4쪽 s0p236c0.

## 원본과 재열기 Print 비교

| 입력 | Native raw | fresh WASM raw |
| --- | ---: | ---: |
| 기준 원본 | 99.47% | 99.48% |
| 후보 원본 | 99.47% | 99.48% |
| Undo 후 HWP 재저장 | 99.47% | 99.48% |
| Undo 후 HWPX 재저장 | 99.47% | 99.48% |

[비교 TSV](print-comparison.tsv) 및 [원본·출력 SHA와 비교 기록](measurements.json). 기준/후보 원본의 두 backend PNG는 각각 바이트도 동일하다. HWPX 재저장본의 소수점 아래 변환 차이는 같은 형식 대조군과 동일한 파일에서 발생한다.

| 구분 | Native | fresh WASM |
| --- | --- | --- |
| 기준 원본 | [review](print/base/native/original/review-004.png) · [overlay](print/base/native/original/overlay-004.png) | [review](print/base/wasm/original/review-004.png) · [overlay](print/base/wasm/original/overlay-004.png) |
| 후보 원본 | [review](print/candidate/native/original/review-004.png) · [overlay](print/candidate/native/original/overlay-004.png) | [review](print/candidate/wasm/original/review-004.png) · [overlay](print/candidate/wasm/original/overlay-004.png) |
| Undo HWP | [review](print/candidate/native/undo-hwp/review-004.png) · [overlay](print/candidate/native/undo-hwp/overlay-004.png) | [review](print/candidate/wasm/undo-hwp/review-004.png) · [overlay](print/candidate/wasm/undo-hwp/overlay-004.png) |
| Undo HWPX | [review](print/candidate/native/undo-hwpx/review-004.png) · [overlay](print/candidate/native/undo-hwpx/overlay-004.png) | [review](print/candidate/wasm/undo-hwpx/review-004.png) · [overlay](print/candidate/wasm/undo-hwpx/overlay-004.png) |

## Undo 복원 대조

같은 실제 브라우저에서 기준 및 후보 WASM 패키지의 직접 그림 변환 저널 API를 호출했다. 기준판의 HWPX 재저장 후 대조 PNG와 Undo PNG의 픽셀 차이는 156개이고 후보는 0개다. 이 비교 그림의 두 번째 패널은 같은 원본에 빈 속성 봉지를 적용한 뒤 같은 형식으로 내보낸 대조 PNG이며 Visual Sweep의 이미지 패널 도구를 이용했다.

- 기준 [undo raw](undo-pair/base/undo-004.png) · [control raw](undo-pair/base/control-004.png) · [review](undo-pair/base/review_004.png) · [overlay](undo-pair/base/overlay_004.png).
- 후보 [undo raw](undo-pair/candidate/undo-004.png) · [control raw](undo-pair/candidate/control-004.png) · [review](undo-pair/candidate/review_004.png) · [overlay](undo-pair/candidate/overlay_004.png).
- [직접 브라우저 픽셀 비교](direct-undo-pixels.json) · [실제 Studio Undo/Redo와 반복 재저장 해시](studio-results.json) · [7개 Studio 대조 픽셀 비교](studio-pixel-comparison.json) · [본문 그림 다섯 개 동시 변경](multi-picture-undo.json).

실제 Studio 7개 대조 모두 픽셀 차이가 0이다. HWP 및 HWPX 저장 파일은 빈 봉지 대조군과 Undo 이후 SHA-256까지 동일하며 HWPX 본문 문단 488개의 저장 줄 XML도 동일하다. 다중 그림 변경도 두 형식의 undo/redo 양방향 파일 해시가 동일하다. 신규 Native 관계형 회귀는 저장 줄과 원본 출처의 동일성을 검사한다.
