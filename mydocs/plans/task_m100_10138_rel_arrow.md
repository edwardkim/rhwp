# #10138 원 수식 글꼴이 없을 때 관계 화살표 조각을 공개 윤곽으로 그린다 — 수행 계획서

- 이슈: [#10138](https://github.com/edwardkim/rhwp/issues/10138) ②. ①(`%`)은 PR #10215로 devel에 병합됐다(`aa5cfd86f9`).
- 기준: `upstream/devel` `73ccd52b82`.

## 1. 입력과 독립 기준

| 구분 | 내용 |
|---|---|
| 재현 입력 | `mydocs/pr/assets/issue7445/remaining-regressions-20261019/catalog-full-scope/equation-command-catalog-generated-saved-2024.hwp`(한컴 저장본, 66쪽). 59쪽의 `229: rel_arrow`(`f` 위·`g` 아래 오른쪽 화살표)와 `230: buildrel_arrow`(`def` 위 오른쪽 화살표) |
| 기준 ① | 같은 폴더의 한컴 2024 Print `equation-command-catalog-generated-saved-2024.pdf` |
| 기준 ② | 원 수식 글꼴을 공급한 현재 출력. 공급 조건은 수정 전후 PNG가 바이트 단위로 같아야 한다 |
| 기준 ③ | HYhwpEQ 화살표 조각의 잉크 상자(UPM 1024, 메트릭만): 왼쪽 머리 U+E058 x 98–512 · y 75.4–441.6, 몸통 U+E059 x 0–511 · y 239–279, 오른쪽 머리 U+E05A x 0–414 · y 75.2–441.2. 모두 전진 512 |

devel `73ccd52b82` Native 59쪽: 원 수식 글꼴 없음 95.27%(화살표 자리에 같은 PUA 코드를 쓰는 시스템 글꼴의 글자), 공급 99.83%.

## 2. 원인

- `layout/relation_geometry.rs`가 HYhwpEQ 문서의 `REL`·`BUILDREL` 화살표를 원 face 조각 세 개(`FontGlyph`, 몸통은 가로 배율)로 만든다(#8046, PR #9575).
- #10215의 `font_glyph_source_fallback`은 의미 문자가 있는 PUA만 대체한다. 화살표 조각은 의미 문자 하나로 바꿀 수 없어 대체되지 않고, 원 face가 없으면 Native는 다른 face의 글리프를, 인쇄 SVG·Canvas2D는 PUA 코드를 그대로 그린다.

## 3. 접근

| 접근 | 판단 |
|---|---|
| 원 face가 조각을 갖지 않을 때만, 그 조각을 HYhwpEQ 잉크 상자에 맞춘 공개 윤곽으로 그린다. 화살촉은 `accent_outline.rs`가 이미 쓰는 공개 Latin Modern Math 1.959 `arrowboth.lft`·`arrowboth.rt`를 공유 모듈로 옮겨 함께 쓴다 | **채택.** 판정은 #10215와 같은 공유 helper, 윤곽은 장식 화살표와 같은 출처다. 원 face가 있으면 #8046의 조각 배치가 그대로라 공급 조건 출력이 바뀌지 않는다 |
| 관계 화살표를 항상 공개 윤곽으로 그린다(장식 화살표처럼) | 원 face가 있을 때 #8046에서 맞춘 한컴 글리프(59쪽 99.83%)를 버린다. 제외 |
| 의미 문자 `→`·`←`·`↔`로 바꾼다 | 몸통을 늘인 조각 합성과 위·아래 글자 폭에 맞춘 길이를 표현할 수 없다. 제외 |
| `FontGlyph`에 대체 윤곽 필드를 더한다 | 생산자 18곳과 CanvasKit JSON을 바꿔야 한다. 윤곽은 조각 코드·글자 크기·기준선만으로 정해지므로 공유 helper가 계산한다. 제외 |

## 4. 수정

| 변경 | 위치 |
|---|---|
| 공개 화살촉 윤곽과 배치 함수를 `accent_outline.rs`에서 공유 모듈로 옮긴다(동작 같음) | `renderer/equation/arrow_head_outline.rs`(새), `accent_outline.rs` |
| 조각 코드·글자 크기·기준선에서 조각별 윤곽을 만든다. 몸통은 잉크 상자 사각형(가로 배율 전 좌표), 머리는 공개 화살촉을 잉크 상자에 맞추고 몸통 두께의 연결부를 겹친다 | `renderer/equation/relation_arrow_outline.rs`(새) |
| `font_glyph_source_fallback`을 의미 문자와 윤곽 두 가지 대체를 돌려주는 판정으로 넓힌다 | `renderer/equation/hancom_glyphs.rs` |
| 세 backend의 `FontGlyph` 분기가 윤곽 대체를 기존 윤곽 경로로 그린다. 윤곽은 획 두께가 0보다 클 때만 선을 긋는다(Canvas는 `lineWidth=0`을 무시하고 Skia는 0을 1px 선으로 그린다. 기존 윤곽 생산자는 모두 0보다 커 출력이 같다) | `svg_render.rs`, `canvas_render.rs`, `skia/equation_conv.rs`, `skia/equation_glyph.rs` |
| #10215의 경계 검사에서 화살표 조각 사례를 대체 대상으로 옮기고, 의미 문자도 윤곽도 없는 PUA를 새 경계 사례로 둔다 | `tests/cases/issue_10138_font_glyph_source_fallback.rs` |

비범위: 화면 프로필 SVG·기본 `export-svg`, CanvasKit, Native CLI 인쇄 SVG·기본 `export-pdf`가 원 face를 등록하지 않는 경계(#10215와 같음), `BUILDREL`의 `def`가 정체가 아니라 기울임으로 나오는 별개 차이.

## 5. 검증

- 회귀 검사(`tests/cases/`, 수정 전 FAIL / 수정 후 PASS):
  - 인쇄 SVG: 59쪽에서 커버리지가 없으면 화살표 조각이 PUA 글자 대신 `<path>`로 나오고, 경로의 잉크 범위가 HYhwpEQ 잉크 상자(기준 ③)와 같다. 등록하면 조각이 원 코드 그대로, 화면 프로필 불변.
  - Native: 59쪽의 실제 화살표를 8배로 그려 원 face가 조각을 갖지 않으면 잉크가 기준 ③의 범위(머리 끝·높이, 몸통 띠)에 놓이고 몸통이 끊기지 않는다. 같은 코드를 다른 뜻으로 쓰는 face의 글리프를 그리지 않는다. 원 face가 조각을 가지면 기존 경로 그대로다.
  - 경계: 의미 문자도 윤곽도 없는 PUA는 기존 경로 그대로.
- 브라우저 검사(Canvas2D, fresh WASM): 59쪽에서 원 face 없음이면 화살표 조각의 PUA `fillText`가 없다.
- Visual Sweep: 카탈로그 66쪽(한컴 2024 Print, `--compat 2024`)과 #10215의 입력 열세 개를 Native·fresh WASM × 원 수식 글꼴 없음·공급으로 기준(devel)과 비교. 판정: 59쪽 없음 조건 상승, 그 밖의 쪽·조건은 PNG 동일(장식 화살표가 있는 `issue7593` 포함), 쪽수 일치.
- CONTRIBUTING의 Rust 게이트: lint 묶음, 전체 nextest, Native Skia, 편람 gate.
