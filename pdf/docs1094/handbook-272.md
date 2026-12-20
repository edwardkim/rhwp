# 편람 272쪽의 기호 대체와 줄 경계

[문서 이슈 #1094](https://github.com/planet6897/rhwp-issue-docs/issues/1094)의 [관세율표 검증](34105-wrap.md)에서 남은 편람 보호 기준 하락을 조사했다. 기준 커밋 `c502cd8ed5`와 직전 렌더러 `e943492b23`에서 272쪽 Native PNG의 SHA-256이 모두 `714100279cfa72c8d2d88ac3d4a2b55e26edb143f0b3915c7a7e40e1ecb4d438`이었다. 수정 전후 비교에는 같은 입력과 글꼴 설정을 썼다.

## 원본과 한컴 인쇄본

- [2025 행정업무운영 편람 HWPX](../../samples/2025%20행정업무운영%20편람%28최종%29.hwpx)의 SHA-256은 `c6dd7e847a99f219681afc5a29c80a9665c04df9cda4d820a3350d739664fdf6`이다.
- [한컴 2024 Print PDF](../2025%20행정업무운영%20편람%28최종%29-hwpx-kopub-2024.pdf)의 SHA-256은 `299cb2d994bba8b63f78b681bd74580286e298f25689b4ff4f40c66c54bfa85e`다.

원본에서 0부터 센 9번 구역 214번 문단의 `hp:lineseg`에는 시작 위치가 0, 45, 83으로 저장돼 있다. 같은 편람 HWP의 저장 줄도 일치한다. PDF에서 첫 줄은 ‘직접’, 둘째 줄은 ‘창구’로 끝나고 셋째 줄은 ‘마련’이다. 원문에서 KoPub바탕체 Light의 문자표에 없는 글자는 첫 줄의 ‘〇’(U+3007) 하나다. 글꼴 ID 13의 기호 슬롯 5에만 Noto Serif와 HCRBatang을 지정해도 수정 전 둘째 줄은 ‘창구 마’로 끝났다. 슬롯 0·1·3·4·6을 각각 따로 지정했을 때는 저장 줄이 유지됐다.

## 적용 범위

편람 [#8389](https://github.com/edwardkim/rhwp/pull/8389)와 #8480의 [#10405](https://github.com/edwardkim/rhwp/pull/10405)에서 시작해 [#10440](https://github.com/edwardkim/rhwp/pull/10440)의 통합 결과를 대조했다. #8480의 원 변경 `c2268e27`과 `86c923d5`는 `45452314c4`와 `27b0cecc1d`로 반영됐다. 대체한 글꼴이 넓어져 글자가 다음 줄로 밀리거나 좁아져 앞줄로 당겨지는 경우는 모두 보존해야 한다.

종전에는 문단의 어느 한 줄에 대체 글자가 있으면 문단 전체의 새 줄 경계를 채택했다. 첫 줄의 끝이 그대로인데도 그 뒤 두 줄 사이의 시작 위치가 83에서 84로 바뀌었다. 저장 줄과 새 줄이 같은 원문 위치에서 다시 시작하면 앞줄의 글자 이동은 거기서 끝난다. 이 공통 경계 사이에 실제 대체가 있고 줄 경계도 이동한 구간만 함께 갱신한다. 그 외 구간은 저장한 줄과 공백 메트릭을 유지한다. 물리 줄 수가 달라지거나 명시적으로 쪽·단이 바뀌는 경우에는 이 경로를 쓰지 않는다.

| 단계 | `src/renderer/` 아래의 처리 위치 |
|---|---|
| 저장 줄과 새 줄 비교 | `composer/stored_word_tail.rs`의 `project_current_source_program_rows_with_storage`에서 각 구간에 `has_scoped_natural_lines`를 적용한다. |
| 공통 결과 반영 | `render_normalization/stored_word_tail.rs`의 `normalize_flow_with_storage`가 선택한 줄과 공백 메트릭을 `replace_line_segs_with_space_metrics`로 함께 반영한다. |
| 측정과 배치 | `height_measurer.rs`의 `measure_paragraph_with_storage`가 정규화한 문단을 측정한다. `typeset/paragraph/format.rs`의 `format_paragraph_for_flow_with_storage`와 `layout/paragraph_layout.rs`의 `layout_partial_paragraph_with_spacing_before`에서 저장 줄 재구성 여부를 확인했다. 이 문단에서는 저장 줄이 유효해 ‘마련’이 마지막 줄에 남는다. |

## 시각 검증

2026년 12월 20일 KST에 2024 호환 모드, 96 DPI, 색상 경계 보정 전 2px 실루엣 일치율을 측정했다. 직전 렌더러와 수정한 `45fea3ca23669f802c55a5edf6efe91156651fbb`에서 각각 독립 PDF 383쪽과 대조했다. Native는 `--handbook-gate`의 KoPub 여섯 글꼴과 한바탕 공급 경로를 사용했다. fresh WASM은 같은 글꼴 경로에서 Chrome의 기본 선택과 [문서별 대체 글꼴을 추가한 설정](handbook-fallback.json)을 구분했다. 기본 환경에는 Native의 `documentGlyphFallbacks` 지정이 없어 수정 전에도 272쪽의 줄이 맞았다.

| 경로 | 수정 전 272쪽 | 수정 후 272쪽 | 수정 후 383쪽 최저 | 전쪽 TSV |
|---|---:|---:|---|---|
| Native Skia | 97.74% | 100.00% | 130쪽 99.97% | [전](handbook-before-native.tsv) · [후](handbook-after-native.tsv) |
| fresh WASM 기본 | 99.97% | 99.97% | 130쪽 99.96% | [전](handbook-before-wasm.tsv) · [후](handbook-after-wasm.tsv) |
| fresh WASM 문서별 대체 지정 | 97.61% | 100.00% | 43쪽 99.95% | [전](handbook-before-fallback.tsv) · [후](handbook-after-fallback.tsv) |

`--handbook-gate`는 `passed`이며 보호 기준보다 하락한 쪽이 없다. 비교한 정본 `mydocs/pr/assets/visual-protected-baseline/final.tsv`의 SHA-256은 `b3cfdc48ed85807be92a44301be516611c144e0dcfbcbbdb38a4a92e62de20b3`이다. 같은 설정끼리 렌더 트리와 PNG를 비교했다. Native와 문서별 대체를 지정한 WASM은 272쪽만 달라졌고, 기본 WASM은 383쪽 모두 같았다.

[272쪽 원본과 수정 전후 출력, 겹침 그림](handbook-272.png)에서 첫 줄의 기호와 둘째 줄의 띄어쓰기 간격, 셋째 줄의 ‘마련’을 두 배로 확대해 확인했다. 문자 획의 가장자리와 기본 WASM의 기호 크기에는 차이가 남지만 세 줄의 내용과 끝 위치는 일치한다.

| 수정 후 빌드 | SHA-256 |
|---|---|
| Native Skia | `e573db527bf408372e13f22635ef7a6c18cbd21b43ce31003cc93f71fdf901da` |
| release 및 wasm-opt 후 rhwp_bg.wasm | `850763e82c1377ae524f4b316166c85d11565406a4213981f82e479752a88633` |

## 회귀와 대조군

[관계형 검사](../../tests/cases/issue_8153_glyph_fallback_line_boundary.rs)는 272쪽 렌더 트리에서 해당 구역과 문단의 내용 순서, 전체 문자열, 세 줄의 경계와 기호 대체 지정 여부를 확인한다. 최소 글꼴 환경에서 대체를 생략한 대조군은 수정 전후 모두 통과했다. 기호만 대체하면 `f06bbc0804`에서 ‘창구 마’와 ‘련’으로 갈라져 실패했고 `45fea3ca23`에서는 통과했다. 새 검사는 `regression_suite_007`에 자동 배정됐다.

같은 환경에서 기존 검사 55건도 통과했다. 여기에는 #8480의 6건과 #8105의 번호 문단 3건, #8153의 기호 대체 및 인쇄 글자 위치 검사가 포함된다. Native Skia를 켠 라이브러리에 각 검사 파일을 직접 연결해 실행했다. 전체 회귀와 PR 제출 전 검증은 별도로 남아 있다.

관세율표 918쪽은 [Native](34105-wrap-native.tsv) 최저 99.10%, [fresh WASM](34105-wrap-wasm.tsv) 최저 99.11%다. 두 경로 모두 직전 빌드와 전쪽 TSV·PNG·렌더 트리가 바이트 단위로 같다. 73498.hwp 56쪽도 [Native](73498-native.tsv) 최저 99.12%, [fresh WASM](73498-wasm.tsv) 최저 99.15%로 동일했다. 82846.hwpx 20쪽의 [Native](82846-native.tsv) 최저는 98.80%다.

82846.hwpx의 fresh WASM은 Chrome 작업자 수를 바꿔 두 빌드를 교차 확인했다. [작업자 1개](82846-wasm-single.tsv)에서 13·15쪽은 각각 99.98%, 99.35%였고 [작업자 2개](82846-wasm.tsv)에서는 각각 99.99%, 99.40%였다. 두 조건 모두 최저는 4쪽 98.80%다. 작업자 수가 같으면 수정 전후 20쪽의 TSV·PNG·렌더 트리가 모두 같았다.
