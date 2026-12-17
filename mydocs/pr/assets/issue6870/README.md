# #6870 공동 부동 표와 후속 본문의 물리 쪽 복원

[제보에 첨부된 공개 익명화 HWPX](../../../../samples/issue6870/repro_floating_table.hwpx)를 [독립 한컴 2020 Hancom PDF Print](../../../../pdf/issue6870/repro_floating_table-2020.pdf)와 비교했다. Creator Hwp 2020 11.0.0.9172, Producer Hancom PDF 1.3.0.550, 3쪽, 96 DPI, compat 2022. [인쇄 영수증](print-receipt.json). 원본, 기준 PDF와 Visual Sweep 공식 raw 판정은 그대로 유지했다.

## 조판 원인 및 보정

- 같은 문단의 앞 자리차지 표와 뒤 SQUARE 표가 저장 제어 축을 공유한다. 뒤 표도 앞 자리차지 스택의 높이를 받던 오류를 수정하고, 같은 문단 기준 초기 원점을 측정·분할·paint가 공유하도록 했다.
- 마지막 표의 실제 종료 조각에 뒤 글줄 두 개를 귀속시켰다. 앞쪽 중복 paint 및 마지막 host 누락을 제거했다.
- 텍스트와 체크 양식의 실제 인라인 폭을 한 프레임에서 측정한다. 익명화 원본의 저장 양식 줄이 실제 내용과 달랐던 반례에서 실제 줄 분할을 적용했고 물리 행 상자와 내용 컷을 구분했다.
- [원인 및 단계별 분석](cause.md) · [원본 인쇄 경계](print-row-boundaries.json) · [anomaly 비교](layout-anomaly-comparison.json). 기존 4쪽의 overlap 4건 및 text-overlap 4건이 해소됐다. 첫 작은 표의 오른쪽 3.79px 초과 경고는 원본의 같은 표 상자이며 후보 p1 100.00%로 확인됐다. 새로운 이상 신호는 0건이다.

## 공식 Raw 전쪽 비교

| 쪽 | devel Native | 후보 Native | devel WASM | 후보 fresh WASM |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 16.88% | 100.00% | 16.98% | 100.00% |
| 2 | 50.49% | 99.94% | 50.67% | 99.94% |
| 3 | 39.89% | 99.97% | 40.36% | 99.97% |

기준판은 Native/WASM 4쪽으로 실제 한컴 인쇄 3쪽과 불일치하므로 전체 비교는 실패했다. 표의 수치는 존재하는 공통 1~3쪽만 진단했다. 후보 양쪽 모두 3쪽이다. [쪽수 검사](page-count-comparison.json). 한컴 2020에서 원본을 HWP로 재저장해 실제 Print로 다시 확인한 Native의 세 쪽 PNG와 PDF raster는 원래 대조와 각각 바이트까지 동일했다. [Native 재저장 비교](resave-native-validation.json). fresh WASM HWP 재저장 100.00% / 99.95% / 99.98%도 통과했다. [HWP 보조 TSV](resaved-wasm.tsv) · [재저장 해시](resave-wasm-validation.json).

| 증적 | 기준판 Native | 후보 Native | 기준판 WASM | 후보 WASM |
| --- | --- | --- | --- | --- |
| 1쪽 | [review](base-native/review-001.png) · [overlay](base-native/overlay-001.png) | [review](native/review-001.png) · [overlay](native/overlay-001.png) | [review](base-wasm/review-001.png) · [overlay](base-wasm/overlay-001.png) | [review](wasm/review-001.png) · [overlay](wasm/overlay-001.png) |
| 2쪽 | [review](base-native/review-002.png) · [overlay](base-native/overlay-002.png) | [review](native/review-002.png) · [overlay](native/overlay-002.png) | [review](base-wasm/review-002.png) · [overlay](base-wasm/overlay-002.png) | [review](wasm/review-002.png) · [overlay](wasm/overlay-002.png) |
| 3쪽 | [review](base-native/review-003.png) · [overlay](base-native/overlay-003.png) | [review](native/review-003.png) · [overlay](native/overlay-003.png) | [review](base-wasm/review-003.png) · [overlay](base-wasm/overlay-003.png) | [review](wasm/review-003.png) · [overlay](wasm/overlay-003.png) |
| TSV | [기준](base-native/silhouette.tsv) | [후보](native/silhouette.tsv) | [기준](base-wasm/silhouette.tsv) | [후보](wasm/silhouette.tsv) |

기준 devel `b92932c176d99ec3f2d7e8f441d19b2c7fca0354`에 충돌 없이 리베이스했다. 리베이스 전후 제품 및 fixture 트리는 동일하며 원본/PDF와 채점기는 동일하다. 실제 사용한 코드 커밋은 `24dbe0e0b7`, 리베이스된 제품 커밋은 `f67a4761c4`이다.

## 보호·공통 회귀

[Native/fresh WASM 보호문서 5,264쪽](protected/comparison.json) 모두 정본과 동일하다. 공식 TSV와 후보 TSV의 SHA-256도 일치하므로 정본 갱신은 필요하지 않다. [공개 웹폰트 기여자 공통 8/8 결과](contributor-gate/comparison.json). 최소 글꼴 전체 15,449 PASS/0 FAIL, Native Skia 4,257 PASS/0 FAIL. [최종 검증 기록](validation.json).
