# #10170 · #10185 · #10188 시각 검증 증거

측정: 2026-12-11, `scripts/visual_sweep.py --silhouette-only --dpi 96`, 판정값은 TSV 4열
`silhouette_raw_match_percent`. 기준 PDF 는 모두 한컴 2020(11.0.0.9172) Print 출력.

- 코드 head `bc3030d3cb`. 전체 게이트는 직전 base 위의 `3c2aa200a7`(fmt 반영 `1c84d2357f`)에서
  실행했고, 그 뒤 rebase 로 들어온 devel 커밋은 `src/`·`tests/`·`Cargo` 를 바꾸지 않아 Rust
  소스·테스트·입력이 바이트 단위로 같다. 글꼴 예외 gate 는 `bc3030d3cb` 에서 다시 실행했다.
- 글꼴: Native `RHWP_FONT_PATH=<kopub 디렉터리>:<~/Library/Fonts 한컴 TTF 87개>`,
  fresh WASM 은 같은 두 경로를 `--font-path` 로 공급.

## 회귀 입력

| 입력 | 쪽수(rhwp=한컴) | Native 최저 | fresh WASM 최저 |
|---|---|---|---|
| `samples/issue10185/split_picture_continuation.hwp` | 2 = 2 | 99.99 | 99.99 |
| `samples/issue10170/behind_text_logo_host.hwp` | 1 = 1 | 97.80 | 97.85 |

- `split_picture_continuation.hwp`: 공공 연구보고서(72쪽) 38~39쪽 발췌, 끝 표 범례 행 삭제 뒤
  한컴 2020 재저장. 범례 행은 다음 쪽으로 나뉘는 별도 기존 결함이 있어 쪽수를 맞추려고 지웠다.
- `behind_text_logo_host.hwp`: 공공 입찰 공고문(7쪽) 1쪽 발췌를 한컴 2020 으로 재저장한 뒤,
  한컴 2020 HWPX 저장본에서 표 안 QR 그림 run 의 글자 모양(그 run 하나만 사용) 밑줄 종류만
  NONE 으로 바꿔 다시 HWP 로 저장했다. 한컴은 글자처럼 취급한 그림 아래에 그 밑줄을 그리지만
  rhwp 는 그리지 않는 별도 결함이다(이 PR 범위 밖). 수정 전 devel `a2b3f55d36` Native 80.95.
- 로고 입력의 남은 차이는 연락처 상자 글머리 `•`(한양신명조) 폭이다. 로컬 대체 글꼴
  HY신명조(H2MJSM)에는 U+2022 글리프가 없다. 글꼴 예외 증거
  [`logo_font_exception.json`](logo_font_exception.json) 으로 일반 PNG gate 가 Native·WASM 모두
  `passed`.

## 원본 문서(전쪽)

| 문서 | 쪽수 | 바뀐 쪽 devel → 후보(Native) | 비고 |
|---|---|---|---|
| HACCP 시설 컨설팅 연구보고서 | 72 = 72 | 21: 98.16 → 99.39 · 39: 96.18 → 97.50 | 90% 미만 쪽은 devel 과 같은 기존 결함 |
| 식육부산물 위생실태조사 | 36 = 36 | 11: 81.82 → 100.00 | 최저 90.00(5쪽, devel 동일) |

HACCP 39쪽의 남은 차이는 다음 표의 범례 그림이다. 한컴은 이 행을 39쪽에 빈 칸으로 두고
그림을 40쪽에 그리지만 rhwp 는 39쪽에 그린다(40쪽 devel·후보 모두 18.25).

## 파일

- `native/`, `wasm/`: 위 네 문서의 전쪽 TSV 원본
- `png/`: 대표 review·overlay (회귀 입력 2쪽, 로고 1쪽, HACCP 39쪽 — Native·WASM)
