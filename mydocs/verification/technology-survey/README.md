# 기술수요조사 공고문 검증 기록

[문서 이슈 #1185](https://github.com/planet6897/rhwp-issue-docs/issues/1185) · 2026년 12월 21일

[원본 공고문](../../../samples/technology-survey/62982.hwp)과 [독립 한컴 2024 인쇄본](../../../pdf/technology-survey/62982-2024.pdf)을 대조했다.

- 브랜치 `task/1185-technology-survey`
- 기준 `19bfdc969df9eca535a9d80b37a1fadb9cb13c18`
- 수정 `a819072ff30a0caf78ee844de66cc45529c5d0d3`
- 원본 HWP SHA-256 `6a4d1b014b5bf05735ed7aa256420eff6e0cf400cf3f749183e8e738bedd8c27`
- 한컴 2024 인쇄 PDF SHA-256 `b072d193ac1509d2035ec5d06b0adc5acda4e85150486e688bb18db9ad774843`
- 최적화한 WASM SHA-256 `5cebe61ff5149b7428600f4fb4f0a37dea2d28010f7fcb4419ac025b2aeb9603`

## 수정 근거

한글 2010 계열 8.5.6.1156이 저장한 HWP에서 굵은 한글의 기존 전진을 재생하면 바뀐 8개 문단 모두 저장 LineSeg의 모든 시작 위치가 일치했다. 1쪽 문단 22의 시작 위치는 [0, 46]이고 독립 한컴 2024 인쇄본은 ‘장비 개발’을 한 줄로 묶었다. 2쪽 반도체 장비 설명은 [0, 32, 66]에서 [0, 35]로 바뀌어 인쇄본과 같이 두 줄이다.

`style_resolver.rs`에서 구형 HWP5의 해당 휴먼명조·휴먼고딕 슬롯을 선별한다. `composer/stored_word_tail.rs`의 시험 프레임만 이전 굵기 전진을 사용한다. 모든 시작 위치가 일치하고 현재 글꼴로 줄 소속이 실제 바뀌어야 공통 조판 결과를 채택한다. `render_normalization/stored_word_tail.rs`의 본문과 셀 경로에서 그 결과와 다음 문단의 원점을 함께 갱신한다. 1쪽 문단 23의 상단은 850.0 px에서 822.3 px로 이동했다.

## 실측

한컴 2024 호환, Print, 96 DPI. 전쪽 Native 및 Chrome Canvas 실루엣 원점수(%)와 Node에서 확인한 동일한 텍스트 줄의 수를 기록했다.

| 쪽 | Native 수정 전 | Native 수정 후 | WASM 수정 후 | Native와 WASM의 내용·세로 위치가 일치한 줄 |
|---|---|---|---|---|
| 1 | 72.74 | 99.95 | 99.92 | 33 |
| 2 | 87.64 | 99.70 | 99.68 | 60 |
| 3 | 99.91 | 99.91 | 99.80 | 41 |
| 4 | 99.95 | 99.95 | 99.89 | 48 |

- [수정 전 TSV](before.tsv) · [수정 후 TSV](native.tsv) · [Chrome TSV](wasm.tsv) · [편람 전쪽](handbook.tsv)
- 4쪽의 공백을 제외한 본문 글자 순서를 대조했다. 3·4쪽 PNG는 바이트가 동일했다. 1쪽과 2쪽 줄 나눔과 표 및 뒤 문단을 직접 판독했다. 일부 원형 글머리표의 크기 차이는 남아 있다.
- 2022 호환 4쪽, 굵게 속성을 뺀 진단용 복사본 4쪽, 2020 저장본 15쪽, 변경 추적 0x08 대조군 1쪽의 PNG와 렌더 트리는 수정 전후 동일하다.
- 행정업무운영 편람 HWPX Native 383쪽의 최저 일치율은 99.97%였다. 정본 대비 하락이 없었다.

## 저장 줄과 인쇄 위치 대조

HWP의 문단별 저장 줄 시작 위치는 원본 작성 시점의 조판 결과다. 한컴 2024에서 굵은 글자의 폭을 다시 계산하면 저장 경계가 달라질 수 있다. 기존 HFT 굵기 전진 계산에 사용하던 글자 크기의 5%를 옛 한글 음절에만 적용해 저장 경계를 대조했다. 이는 이 문서의 저장값과 인쇄본을 바탕으로 확인한 동작이다. 비교용 글자 폭은 그리기에 전달하지 않는다.

검사 대상은 한컴 2020 이전에 저장된 HWP5의 굵은 휴먼명조·휴먼고딕 한글 슬롯이다. 영문과 공백의 폭을 유지하고 기울임, 내장 글꼴, 대체된 글꼴, 물리 프레임을 넘는 저장 줄은 제외한다. 독립 인쇄본에서 1쪽 수요창출형 항목 뒤의 주석이 바로 다음 줄에 오고 다음 소제목 앞에는 빈 줄이 남는다. 2쪽 반도체 설명은 ‘조립/패키징’에서 줄이 바뀌고 다음 행은 ‘디스플레이 패’에서 줄이 바뀐다. [회귀 검사](../../../tests/cases/technology_survey_legacy_bold.rs)는 이 관계와 기본 모드로 복귀할 때의 줄 소속을 확인한다.

| 쪽 | 출력 | 렌더링 | 인쇄본 대조 | 겹쳐 보기 |
|---|---|---|---|---|
| 1 | Native Skia | [PNG](native-page-001.png) | [비교](native-review-001.png) | [겹쳐 보기](native-overlay-001.png) |
| 1 | fresh WASM Canvas | [PNG](wasm-page-001.png) | [비교](wasm-review-001.png) | [겹쳐 보기](wasm-overlay-001.png) |
| 2 | Native Skia | [PNG](native-page-002.png) | [비교](native-review-002.png) | [겹쳐 보기](native-overlay-002.png) |
| 2 | fresh WASM Canvas | [PNG](wasm-page-002.png) | [비교](wasm-review-002.png) | [겹쳐 보기](wasm-overlay-002.png) |
