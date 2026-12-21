# #7153 원문에서 그리기까지

2026-12-21 · [계획](../plans/task_m100_7153_impl.md) · [측정표와 확대 비교](../report/assets/issue7153/README.md)

## 이웃 기호의 구별

[제보](https://github.com/edwardkim/rhwp/issues/7153)는 확인된 작은 원·네모와 머리 기호 선택의 정밀도를 요구한다. #7090의 유사 문자 치환과 #10370·#10440의 큰 원 처리를 대조했다. 같은 글자 모양에서 U+F09E와 U+F0A0에 같은 전진이 적용되지만 인쇄된 윤곽은 각각 원과 네모다. 둘을 가운뎃점으로 바꾸면 이 차이를 복구할 수 없다.

1. 원문은 HWP/HWPX 본문과 글머리표 정의에 둔다. HWP 3 조합형·완성형 기호 좌표는 기존 해독 단계를 거친다. UTF-16 원문을 바이트 인코딩으로 재해석하지 않는다.
2. `src/renderer/layout/paragraph_layout.rs`는 체크 상태에 따라 선택한 문자에서 `implicit_symbol::advance_em`을 조회한다. 이미지 머리의 예약 칸은 기존 규칙을 따른다. 본문은 `layout/text_measurement.rs`에서 `font_metrics_overlays.rs`를 거쳐 같은 전진을 조회한다. 가로는 글자 크기와 장평, 세로는 기준선과 글자 크기를 적용한다.
3. `composer/stored_tac_display.inc.rs`에서 옛한글을 여러 자모로 풀거나 소프트 하이픈을 제거하면 표시 인덱스가 달라진다. 이 경우 기호의 원문 키를 표시 위치에 유지한다. `TextRunNode::metric_or_display_text`를 소비하는 출력 경로가 기호의 모양을 조회할 수 있다.
4. SVG·Native Skia·Canvas2D는 `implicit_symbol.rs`에서 원문으로 결정한 윤곽을 사용한다. 가로쓰기 CanvasKit에는 `src/paint/json.rs`에서 기호가 있는 위치에만 `symbolInk`를 보낸다. `compatibilityGlyphView`에서 세 자모를 한 글리프로 소비할 때도 그 뒤 기호의 표시 인덱스를 전달해 원래 전진 위치와 일치시킨다. 입출력 파일에 이 그리기 정보를 저장하지 않는다.

## 대조와 재현

- [공개 입력](../../samples/issue7153/symbol-styles.hwpx)과 [한컴 PDF](../../pdf/issue7153/symbol-styles-2020.pdf)를 비교했다. Studio의 새 두 검사는 기준 커밋에서 모두 실패했고 수정본에서 통과했다. Rust의 네 검사는 최소 글꼴 환경에서 `regression_suite_017`에 자동 등록해 실행했다.
- [독립 편집본](../../samples/issue7153/symbol-styles-edited.hwpx)은 첫 번째 A 앞에 Z 한 글자만 넣었다. [한컴 PDF](../../pdf/issue7153/symbol-styles-edited-2020.pdf)와 브라우저 편집 후 저장한 두 형식의 첫 번째·두 번째 저장본을 모두 한컴에서 출력해 대조했다. [픽셀·실루엣 결과](../report/assets/issue7153/roundtrip.tsv).
- 기준 소스 `2e6d839302`과 제품 변경 `ea0a57c0c5`를 각각 빌드했다. 웹은 `wasm-pack`의 web 대상과 wasm-opt를 사용했다. 출력 파일의 SHA-256은 아래와 같다.

| 빌드 | Native Skia CLI | 웹 WASM |
|---|---|---|
| 기준 | `3525d3f4c2c43ed12a585ed4d5819244d88c3dd4058804e5487e787b4ca6e794` | `49144c4e80ca2111cab4dde5f6b0b0a0b71eabcecdf39fa2692151ee2716151c` |
| 수정 | `bfed0c5ada0ea3fabb1dffadf5895e5018549c5c279e94eb7b15e9795dd4eae4` | `0bd66d037d8275fce79afa2aa84deb4c1f8ddbb2dd693e4753993c8c026d3ac2` |
