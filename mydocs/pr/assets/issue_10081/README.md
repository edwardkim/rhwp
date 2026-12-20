# #10081 한양신명조(HFT) 작은따옴표의 대체 글리프 잉크 검증 근거

## 원인과 수정

원본 `한양신명조`(HFT)의 작은따옴표 ‘ ’ 는 0.23em 칸이다. 표시 대체 글꼴이 전각 글리프를
공급하면 잉크가 칸 밖, 곧 다음 글자 위에 떨어졌다. `glyph_fit::hft_quote_ink_offset`을
한양신명조 작은따옴표로 넓혀, 한컴 2024 Print가 그린 프로그램의 왼쪽 베어링
(여는 108/1024, 닫는 97/1024)에 잉크를 놓고 다음 글자의 원점은 유지한다.
큰따옴표·굵게·기울임·TTF 선언은 대상이 아니다. 전진폭과 줄 구성은 바꾸지 않는다.

## 측정

- 2026-12-09, Linux(한컴 글꼴 없음, 저장소 웹폰트 공급), 96 DPI, `--compat 2024`,
  `scripts/visual_sweep.py --silhouette-only`, `silhouette_raw_match_percent`.
- 측정 소스: 이 PR의 수정 커밋을 #10127 수정 `98d407edc5`(base `6907a7264d`) 위에 둔 `83f17e1e11`. 제출 head는 #10127이 반영된 devel `ce624eefab`로 rebase했고, rebase 뒤에는 전쪽을 다시 재지 않았다.
- 입력 SHA-256: mode4 HWP `aa7a5eeec939…`, mode4 PDF `b9b9d88aa103…`.
- mode4는 `mydocs/pr/assets/issue_10127/mode4-hwp2024-print-environment.json`을
  `--font-environment`로 선언했다.

| 문서 | 경로 | 쪽수 | 최저 | 98% 미만 | 415쪽 |
| --- | --- | --- | --- | --- | --- |
| mode4 431쪽 | Native | 431/431 | 347쪽 98.05 | 0 | 99.80 |
| mode4 431쪽 | fresh WASM | 431/431 | 347쪽 98.11 | 0 | 99.82 |
| 행정업무운영 편람 HWPX | Native(`--handbook-gate`) | 383/383 | 99.97 | 0 | — |

전쪽 값은 #10127 제출 TSV와 쪽별로 같다(전진폭을 바꾸지 않는 수정).

## 수정 전후 재현

이 호스트의 기본 대체(`한양신명조` → Noto Sans KR)는 반각 따옴표를 공급해 증상이 드러나지
않는다. 전각 따옴표를 공급하는 `Noto Serif CJK SC`(‘ 의 lsb 767/1000)를
`mode4-fullwidth-quote-repro-environment.json`으로 선언해 415쪽을 수정 전후로 찍었다.
`png/mode4_p415_quote_before_after.png`는 위에서부터 한컴 PDF, 수정 전 Native, 수정 후
Native, 수정 전 fresh WASM, 수정 후 fresh WASM의 같은 영역 3배 확대다.

| 415쪽(재현 환경) | 수정 전 | 수정 후 | 직접 판독 |
| --- | --- | --- | --- |
| Native | 92.59 | 92.59 | 수정 전은 ‘슈퍼·‘듀얼·닫는 따옴표가 다음 글자 위에 겹친다. 수정 후는 PDF와 같은 자리 |
| fresh WASM | 92.56 | 92.57 | 같음 |

재현 환경은 본문 글꼴을 일부러 바꾼 것이어서 점수는 판정 근거가 아니다.

## 회귀 검사

`renderer::tests::canvas_glyph_fit_never_stretches_and_keeps_symbol_ink`가 여닫는 작은따옴표의
잉크 위치, 큰따옴표·굵게·TTF 선언의 비적용을 검사한다. 수정 전 `glyph_fit.rs`에서는 잉크 위치 assertion으로 실패한다(기울임 비적용은 코드 조건이며 검사에는 없다). 최소 글꼴 환경 전체
nextest 14,851건과 Native Skia 라이브러리·통합 모듈 21개가 통과했다.
