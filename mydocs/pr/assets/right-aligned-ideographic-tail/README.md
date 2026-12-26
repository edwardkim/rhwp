# 표 칸 안 오른쪽 정렬: 말미 전각 공백만큼 값이 왼쪽으로 밀림

## 증상

고용노동부 보도자료(「2022년 상반기 직종별사업체노동력조사 결과」, 32쪽)의 통계표에서 오른쪽 정렬 칸의
빈 값 `-　`(하이픈 + U+3000)과 `0　`이 전각 한 칸만큼 왼쪽에 놓였다.

![칸 확대](dash-cells-pdf-native-wasm.png)

위는 18쪽, 아래는 28쪽이다. 왼쪽부터 한컴 PDF, 수정 전 Native, 수정 후 Native, 수정 전 WASM, 수정 후 WASM이다.

## 원인과 수정

가운데 정렬의 끝 줄은 말미 U+3000을 뺀 가시 글줄 폭으로 맞추지만, 오른쪽 정렬은 그 폭을 줄에 남겨 두었다.
`VisibleTextLineMeasure`의 같은 측정을 표 칸 안 오른쪽 정렬 끝 줄에도 쓴다. 전각 공백을 실제로 걷어낸 줄만
새 폭을 쓰고, 밑줄·취소선이 그려지는 공백, 글상자, 개체가 있는 줄, 끝 줄이 아닌 줄은 종전 계산을 유지한다.

## 입력과 기준 PDF

- 입력: `samples/issue9213/labor-survey-2022h1-caption-ladder.hwpx`
  (SHA-256 `d1d618c0a38d0efdb3348d21ec81fc400780a8c801ccbbc367c8ea08b495482d`)
- 기준: `pdf/issue9213/labor-survey-2022h1-caption-ladder-2024.pdf`
  (`Hancom PDF 1.3.0.550`, 32쪽, SHA-256 `cd9086f7c205e39a52d427b5559ac04fd3331650d6f0436c807eeb8a3a88bf78`)

## 전쪽 대조

96 DPI, 호환 세대 2022, 인쇄 프로필, 공개 웹폰트 공급. 수치는 색상 경계 보정 전 2px 실루엣 일치율이다.

| 버전 | 출력 | 쪽수 | 최저 일치율 | 98% 미만 | 전쪽 측정 |
| --- | --- | --- | --- | --- | --- |
| 수정 전(`804b38638b`) | Native Skia | 32 | 97.34% (1쪽) | 1쪽 | [TSV](base/native/labor-survey-2022h1-caption-ladder_silhouette.tsv) |
| 수정 전(`804b38638b`) | fresh WASM Canvas2D | 32 | 97.21% (1쪽) | 1쪽 | [TSV](base/wasm/labor-survey-2022h1-caption-ladder_silhouette.tsv) |
| 수정 후 | Native Skia | 32 | 97.34% (1쪽) | 1쪽 | [TSV](head/native/labor-survey-2022h1-caption-ladder_silhouette.tsv) |
| 수정 후 | fresh WASM Canvas2D | 32 | 97.21% (1쪽) | 1쪽 | [TSV](head/wasm/labor-survey-2022h1-caption-ladder_silhouette.tsv) |

수정 전후로 값이 달라진 쪽은 7, 18, 23, 28쪽이고 모두 올랐다. 나머지 28쪽은 같다.

| 쪽 | 수정 전 Native | 수정 후 Native | 수정 전 WASM | 수정 후 WASM |
| --- | --- | --- | --- | --- |
| 1 | 97.34 | 97.34 | 97.21 | 97.21 |
| 7 | 99.93 | 99.99 | 99.93 | 100.00 |
| 18 | 99.70 | 99.98 | 99.68 | 99.96 |
| 23 | 99.94 | 99.99 | 99.94 | 100.00 |
| 28 | 99.74 | 99.90 | 99.73 | 99.89 |

### 98% 미만인 1쪽

수정 전후 값이 같다. 기준 PDF의 큰 제목은 `H2hdrM`(HY헤드라인M)이고, 재배포할 수 있는 같은 글꼴이 없어
공개 웹폰트의 고딕으로 그렸다. 표 괘선, 줄, 그림, 글자 수와 위치는 같고 글자 모양만 다르다.

![1쪽 제목](labor-p001-title-font.png)

위부터 한컴 PDF, 수정 후 Native, 수정 후 WASM이다.

## 행정업무운영 편람 383쪽

`--handbook-gate`는 `passed`이고 정본보다 낮은 쪽이 없다. 383쪽의 최저값은 99.97(130쪽, 정본과 같음)이다.
[공급 규칙 수정 전 TSV](handbook-383-native-before.tsv), [수정 후 TSV](handbook-383-native.tsv).

수정 전에는 258쪽이 정본 100.00보다 낮은 99.99였다. 제목 "업무인계･인수서"의 `･`(U+FF65)는 KoPub돋움체 Light에
없는 글자다. 이 글자가 기호로 분류된 뒤에도(#10536) 공개 글꼴 공급은 `Noto Sans KR ExtraLight`를 한글에만 앞세워,
점이 `HANBatang`의 작은 글리프로 그려졌다. 기호에서도 같은 대체를 앞세운다.
오른쪽 정렬 수정만으로는 383쪽의 출력 PNG가 바뀌지 않는다.

공급 규칙은 `･`만이 아니라 이 글꼴에 없는 기호 모두에 적용된다. 일치율 표시값이 바뀐 쪽은 258쪽뿐이지만
출력 PNG는 49쪽이 바뀐다.

![바뀐 기호](handbook-symbols-pdf-before-after.png)

왼쪽부터 한컴 PDF, 수정 전 Native, 수정 후 Native다. 위부터 258쪽 제목, 231쪽, 171쪽 낫표, 171쪽 네모 글머리표, 82쪽 겹동그라미다.

- 한컴 PDF에 가까워진 것: 가운뎃점 `･`, 낫표 `「」`
- 멀어진 것: 네모 글머리표 `▪`가 작아지고(99, 171, 172, 227쪽) `◉`의 속 점이 커진다(82쪽)
- 바뀐 49쪽의 RGB 차이 합은 33쪽에서 줄고 16쪽에서 늘었다.

## 회귀 시험

`tests/cases/right_aligned_cell_ideographic_tail.rs`: 18쪽과 28쪽의 `-　` 줄에서 하이픈 왼쪽부터 줄 오른쪽까지의
거리가 글자 크기보다 작은지 본다. 수정 전에는 18쪽에서 20.69px(글자 크기 14.67px)로 실패한다.

[기여자 커밋의 Native 검사](https://github.com/edwardkim/rhwp/blob/f984d1bcfd6ee05a4066870471f83a4ff359d047/tests/cases/issue_9397_native_serif_webfont.rs)에서 KoPub돋움체 Light의 한글과 기호에서 `Noto Sans KR ExtraLight`가
먼저 오고, 다른 언어와 Medium은 그대로인지 본다. 수정 전에는 기호에서 실패한다.
