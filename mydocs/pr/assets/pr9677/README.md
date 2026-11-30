# PR #9677 한컴 인쇄 및 정본 보호 검증

- 기여자 원 커밋은 `29820219b77192bd66842b0e4a870e491acdc3c2`이다.
- 검증 기준 `devel`은 `ab6ed8784793ca1b741574fb865a3af4f568d73b`이다. 제품·테스트를 빌드한 후보는
  `4f75b48f7120befdfeb89db6ffdb5b2a5c8e8be6`이고, 원 PR 제출 head `0eaed32af22448578de72c6de5fe3767698943e7`에는
  검토 기록만 추가했다. [실제 출력기의 해시](builds.tsv)
- 원 표본 6쪽, 인라인 대조군 11쪽, 비인라인·큰 단일 셀 대조군 27쪽을 Native Skia와 fresh WASM Canvas로
  각각 비교했다. 한컴 Print 대비 88행 모두 raw 실루엣이 소수 둘째 자리에서 100.00%였다. [전체 쪽별 수치](targets.tsv)
- 원 표본 6개와 추가 사례 2개의 확대 비교·색상 overlay를 양쪽 backend에서 따로 보존했다. 해당 Native·WASM
  각 9쪽 모두 누락과 flagged 페이지가 0쪽이다. 기울인 도형의 얇은 윤곽선에 색상 차이가 남아 있다.
  [원본·한컴 Print의 SHA-256](inputs.tsv) · [상세 수치·PNG 해시](pages.tsv)
- 정본 보호 전체 4,046행을 측정했다. Native 181쪽·WASM 34쪽의 기존 하한 미달은 같은 조건의
  최신 devel과 표시 수치·PNG의 SHA-256이 일치한다. 이 215행만 이번 PR에서 한정 수용했다.
  [Native 전쪽](protected-native.tsv) · [WASM 전쪽](protected-wasm.tsv) · [기존 미달의 대조](protected-existing-differences.tsv)
- 전체 Rust 회귀 14,379건(기존 건너뜀 45건)과 Native Skia 4,231건, 포맷·Clippy 및 workspace 빌드가 통과했다.
  [로컬 검사 종료 코드](local-check-exits.tsv)

## 원 PR의 비교 이미지

| 표본 | Native 비교 | Native overlay | WASM 비교 | WASM overlay |
| --- | --- | --- | --- | --- |
| 한컴 그림자 HWP 1쪽 | [PNG](native/hancom_shadow-hwp/review_001.png) | [PNG](native/hancom_shadow-hwp/overlay_001.png) | [PNG](wasm/hancom_shadow-hwp/review_001.png) | [PNG](wasm/hancom_shadow-hwp/overlay_001.png) |
| 한컴 그림자 HWPX 1쪽 | [PNG](native/hancom_shadow-hwpx/review_001.png) | [PNG](native/hancom_shadow-hwpx/overlay_001.png) | [PNG](wasm/hancom_shadow-hwpx/review_001.png) | [PNG](wasm/hancom_shadow-hwpx/overlay_001.png) |
| 전단·크기 HWP 1쪽 | [PNG](native/shear_scale-hwp/review_001.png) | [PNG](native/shear_scale-hwp/overlay_001.png) | [PNG](wasm/shear_scale-hwp/review_001.png) | [PNG](wasm/shear_scale-hwp/overlay_001.png) |
| 전단·크기 HWPX 1쪽 | [PNG](native/shear_scale-hwpx/review_001.png) | [PNG](native/shear_scale-hwpx/overlay_001.png) | [PNG](wasm/shear_scale-hwpx/review_001.png) | [PNG](wasm/shear_scale-hwpx/overlay_001.png) |
| 기울인 외곽 HWP 1쪽 | [PNG](native/skewed-hwp/review_001.png) | [PNG](native/skewed-hwp/overlay_001.png) | [PNG](wasm/skewed-hwp/review_001.png) | [PNG](wasm/skewed-hwp/overlay_001.png) |
| 기울인 외곽 HWPX 1쪽 | [PNG](native/skewed-hwpx/review_001.png) | [PNG](native/skewed-hwpx/overlay_001.png) | [PNG](wasm/skewed-hwpx/review_001.png) | [PNG](wasm/skewed-hwpx/overlay_001.png) |

추가 대조에서 용지 기준 셀 도형의 위치와 큰 셀의 둘째 쪽 도형 순서를 직접 판독했다.
[Native 용지 기준 도형](native/paper-center/review_001.png) · [WASM 큰 셀 둘째 쪽](wasm/atomic-1-7-body/review_002.png)

## 비교 조건

한컴 2024의 독립 Print PDF를 96dpi PDFium으로 변환하고 같은 dpi에서 `print` 프로필의 Native Skia와
브라우저 Canvas 출력에 대조했다. `silhouette_raw_match_percent`는 색상 경계 보정 전 2px 실루엣 판정값이다.
`pixel_match_percent`는 RGB 채널 차이 임계값 32를 사용한 전 쪽의 일치율이다.
`visual_accuracy_proxy_percent`는 내용 픽셀 중심 자동 보조값이며 얇은 선의 위치나 농도 차이에도 민감하다.
[글꼴 파일명·공급 순서와 해시](sweep-fonts.tsv) · [Visual Sweep 가이드](../../../manual/verification/visual_sweep_guide.md)

상세 이미지를 다시 만들 때는 저장소 루트에서 각 대상에 아래 명령을 실행한다. WASM은 동일한
`--rhwp-bin`과 함께 `--wasm-pkg "$FRESH_WASM_PKG"`를 지정한다.

```bash
python3 scripts/visual_sweep.py --rasterizer png --dpi 96 --compat 2024 \
  --rhwp-bin "$RHWP_BIN" --font-path "$HANBATANG" \
  --file-target hancom_shadow-hwp tests/fixtures/shape_shadow/hancom_shadow.hwp \
  mydocs/pr/assets/pr9677/print/hancom_shadow-hwp-2024.pdf \
  --out output/verify-pr9677
```
