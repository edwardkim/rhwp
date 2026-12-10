# #10151 기호 슬롯 한양신명조 HFT `‧` 인쇄 공급자 전진 검증

- 검증 source: `b0c0f09f4f80a1c5951582fc7a0a9d8b204d1c64` (base `upstream/devel` 1bba20e990)
- 기준 PDF: MCP `hwp2024Convert` engine 2020, `Hwp 2020 11.0.0.9172` Hancom PDF Print
- 측정: `scripts/visual_sweep.py --silhouette-only`, 96 DPI, `silhouette_raw_match_percent`
  (색상 경계 보정 전 2px 내용 실루엣, 이진화는 도구 기본값), Native release-test·fresh WASM
- 글꼴: `RHWP_FONT_PATH`=KoPub 디렉터리 + 사용자 글꼴 디렉터리(한컴 TTF), WASM 은 같은 두 경로를 `--font-path` 로 공급

## 입력

| 문서 | 원본 SHA-256 | 기준 PDF | PDF SHA-256 | 쪽수 |
|---|---|---|---|---|
| `samples/issue6145/worklife_balance_index_156607916.hwpx` | 7778e537…2d17 | `pdf/issue10151/worklife_balance_index_156607916-hancom2020.pdf` | e8657b75…c714 | 6/6 |
| `samples/2022년 국립국어원 업무계획.hwp` | ab59c95d…50e9 | `pdf/issue10151/2022년 국립국어원 업무계획-hancom2020.pdf` | 1702d0dd…8ef7 | 35/35 |

## 근거: 한컴 2020 의 `‧` 공급자

기호 슬롯 한양신명조(HFT)의 U+2027 은 Hwp 11.0.0.9172 인쇄에서 Haansoft Batang 으로 그려지고
HBATANG hmtx 178/1024em 만 전진한다(굵기와 무관). PDF 글자 원점으로 잰 worklife 5쪽 15pt
`국‧공` 전진은 3.35px(= 20px × 178/1024, 장치 격자 반올림)이다. 옛 0.5em 값은 Creator
`Hwp 2020 0.34.0.0`·`0.0.0.0` 출력에서 나왔고 공식 2020 profile 이 아니다.

## 전쪽 결과 (raw)

| 문서 | Native 최저 | fresh WASM 최저 | 98% 미만 |
|---|---|---|---|
| worklife | 97.30 (3쪽) | 97.33 (3쪽) | 3쪽 — 글꼴 예외 |
| 국립국어원 | 99.16 (24쪽) | 99.37 (5쪽) | 없음 |

worklife 3쪽은 수정 전 devel 도 97.30% 로 이번 변경과 무관하다. 제목이 한컴 번들 글꼴
`한컴 윤고딕 240`(PDF: HaanYGodic24) 인데 검증 환경에 없어 대체 글꼴로 그린다.
overlay 에서 표 괘선·문단 시작·줄 위치는 일치하고 획 모양만 다르다.
증거: `worklife_font_exception.json`, `worklife_p3_overlay.png`. 일반 PNG 모드 gate 는 Native·WASM 모두 `passed`.

## 수정 전후 (Native raw, 바뀐 쪽)

| 문서·쪽 | devel | 수정 |
|---|---|---|
| worklife 5 | 98.94 | 99.98 |
| 국립국어원 13 | 96.14 | 99.77 |
| 국립국어원 5 | 97.63 | 99.30 |
| 1613000 항공교통관제 CBTA 11 | 86.68 | 99.31 |
| 30213 혼합단지 제도개선 1 | 92.38 | 99.94 |
| 83818 감정평가 규칙 2 | 95.84 | 99.95 |

마지막 세 문서는 같은 원본을 engine 2020 으로 다시 출력해 대조했다(저장소 안의 옛 PDF 는
Hwp 2022·0.0.0.0 출력이라 `‧` 을 다르게 그린다).

## A/B

2,575건 Native release 비교에서 130건이 바뀌었고 모두 `‧` 이 있는 줄이다. 실패 25건은 수정 전후 같다.
