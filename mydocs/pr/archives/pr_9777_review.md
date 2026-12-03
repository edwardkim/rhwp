# PR #9777 검토 — 원뿔형 그라데이션의 Native·SVG 차이 재현 입력 추가

## 최종 판정

**승인.** 원뿔형 채움 6종의 재현 입력과 설명을 검토했다. 같은 한컴 2020 Print에서 기존 차이가 재현됐고 양쪽 출력 모두 기준·후보 픽셀 차이는 0개였다. [6쪽 증적](../assets/seo-rii-20261204/claims/9777/README.md)

검증한 제품 head는 `bcfd6ee2ecdb6d1c190712cf248a6c9a0c2ff323`다. 병합 전에는 통합 PR 최신 head의 필수 CI와 mergeability를 확인한다.

## 접수 정보

seo-rii님의 기여를 `review/integration-20261204-seo-rii`에서 검토했다. [원 PR](https://github.com/edwardkim/rhwp/pull/9777)

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자·base | #9777 · `seo-rii` · `devel` |
| 접수 당시 | 변경 2파일 · 병합 상태 `clean` · reviewer `jangster77` |
| 검증 기준 devel | `efa9c6fceb376de4a98d290fb27e308db02f24f7` |
| 원 PR head | `4eec0078437a8d52b7e3d980b9b4df46dac615dc` |
| 제품 검증 head | `bcfd6ee2ecdb6d1c190712cf248a6c9a0c2ff323` |

| 원 커밋 | 통합에 적용한 커밋 |
| --- | --- |
| `4eec0078437a8d52b7e3d980b9b4df46dac615dc` | `f418b8c561731482fda589906576541226d5d87e` |

## 검토 범위

원뿔형 그라데이션 6종의 재현용 HWPX와 설명을 추가한다. 한컴 2020 Hancom PDF 인쇄본을 같은 입력에서 얻어 기준과 후보의 Native 및 fresh WASM 차이를 확인한다.

## 검증 결과

한컴오피스 2020 11.0.0.9172의 Hancom PDF 인쇄본 6쪽을 확보했다. 기준과 후보의 Native, fresh WASM 이미지는 12쪽 모두 픽셀 차이가 0개다. Native 27.23~45.52%, WASM 27.24~45.52%는 원뿔형 채움의 기존 재현값이다. 이번 기여는 재현 입력과 설명을 추가했다. [한컴 인쇄 PDF](../../../pdf/issue536/conical-center-contract-2020.pdf) · [Print 출처와 SHA-256](../assets/seo-rii-20261204/claims/9777/print-reference.json) · [전쪽 대조 TSV](../assets/seo-rii-20261204/claims/9777/paired-pages.tsv)

| 실제 출력 | RHWP raw | 한컴 Print | review | overlay |
| --- | --- | --- | --- | --- |
| Native 1쪽 | [raw](../assets/seo-rii-20261204/claims/9777/native/raw-001.png) | [한컴](../assets/seo-rii-20261204/claims/9777/native/pdf-001.png) | ![1쪽 review](../assets/seo-rii-20261204/claims/9777/native/review-001.png) | ![1쪽 overlay](../assets/seo-rii-20261204/claims/9777/native/overlay-001.png) |
| fresh WASM 1쪽 | [raw](../assets/seo-rii-20261204/claims/9777/wasm/raw-001.png) | [한컴](../assets/seo-rii-20261204/claims/9777/wasm/pdf-001.png) | ![1쪽 review](../assets/seo-rii-20261204/claims/9777/wasm/review-001.png) | ![1쪽 overlay](../assets/seo-rii-20261204/claims/9777/wasm/overlay-001.png) |

## Merge 후 contributor PR comment 계획

통합 PR과 병합 커밋을 확인한 뒤 원 기여의 반영 범위와 감사 인사를 적는다. 6쪽 재현 HWPX와 한컴 2020 Hancom PDF 인쇄본을 연결한다. Native와 fresh WASM의 기존 불일치를 그대로 관측했고 기준·후보 픽셀 차이가 0개였음을 적는다. 실제 병합 SHA의 1쪽 review·overlay 두 쌍과 [전체 6쪽 자료](../assets/seo-rii-20261204/claims/9777/README.md)를 함께 제시한다.

[Visual Sweep의 GitHub merge comment 절차](../../manual/verification/visual_sweep_guide.md#github-merge-comment)에 따라 6쪽 전체의 raw 실루엣은 Native 27.23~45.52%, fresh WASM 27.24~45.52%다. 기존 차이를 재현한 6쪽 모두에서 기준과 후보의 픽셀 변경은 0개다. 이 비교는 실루엣 전용 실행이다.

대표 이미지 경로는 다음과 같다.

- `mydocs/pr/assets/seo-rii-20261204/claims/9777/native/{raw,pdf,review,overlay}-001.png`
- `mydocs/pr/assets/seo-rii-20261204/claims/9777/wasm/{raw,pdf,review,overlay}-001.png`

병합 SHA가 확정되면 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/<asset-path>`로 고정한다. `--body-file`로 게시한 뒤 API로 본문과 이미지 경로를 확인한다.
