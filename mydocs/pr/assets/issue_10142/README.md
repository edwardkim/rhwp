# #10142 저장 줄 없는 TAC 표 앵커 문단 줄 이중 계상 검증

- 적층: #10151(PR #10152, `‧` 전진) 위. base `upstream/devel` 1bba20e990
- 기준 PDF: MCP `hwp2024Convert` engine 2020, `Hwp 2020 11.0.0.9172` Hancom PDF Print
- 측정: `scripts/visual_sweep.py --silhouette-only`, 96 DPI, `silhouette_raw_match_percent`
  (색상 경계 보정 전 2px 내용 실루엣), Native release-test·fresh WASM
- 글꼴: `RHWP_FONT_PATH` = KoPub 디렉터리 + 사용자 글꼴 디렉터리(한컴 TTF), WASM 은 같은 두 경로를 `--font-path` 로 공급

## 입력

| 문서 | 원본 SHA-256 | 기준 PDF | PDF SHA-256 | 쪽수 |
|---|---|---|---|---|
| `samples/issue10142/donghae_collection_deferral_notice.hwp` (동해시 별지 제41호서식) | 0890b12d… | `pdf/issue10142/donghae_collection_deferral_notice-hancom2020.pdf` | 11d2b1dd… | 1/1 |
| `samples/issue10142/anyang_consent.hwp` (안양시 별지 제3호서식, docs#474) | acf1f37e… | `pdf/issue10142/anyang_consent-hancom2020.pdf` | 63e6de35… | 1/1 |

두 원본은 공개 조례 서식이며 수정하지 않았다.

## 결과 (raw)

| 문서 | devel 1bba20e990 | Native | fresh WASM |
|---|---|---|---|
| 동해시 1쪽 | 67.82 | 99.65 | 99.66 |
| 안양 1쪽 | 2쪽 (한컴 1쪽) | 93.86 | 94.19 |

안양 동의서는 줄바꿈·표 괘선·점선 상자 경계가 PDF 와 같고, 차이는 한컴 HFT(신명 중고딕·신명 태고딕·한양중고딕,
PDF Type3) 고딕 글자 모양뿐이다. 증거: `anyang_font_exception.json`, `anyang_p1_overlay.png`.
일반 PNG 모드 gate 는 Native·WASM 모두 `passed`(쪽수 1=1).

## 회귀 검사

`tests/cases/issue_10142_tac_anchor_line_double_count.rs` — 수정 전(#10151 head fc6123cb97, 강제 재빌드)
`donghae_anchor_table_row_matches_hancom_print` FAIL(「붙임」 기준선 830.43, PDF 821.66),
`anyang_consent_keeps_one_page` FAIL(2쪽). 수정 후 3건 PASS.

## 본문 넘침 원장

동해시 서식 바깥 TAC 표 선언 높이 73372HU(978px) > 본문 933.6px. 한컴 PDF 도 마지막 행을 본문 바닥 아래(1075px)에
인쇄한다. over_bottom 62.61 → 46.61px(1건 유지)로 `tests/fixtures/body_overflow_baseline.tsv` 에 근거와 함께 등록.

## A/B

2,575건 Native release 비교(head = 두 수정): 변경 2건(동해시·안양), 실패 25건은 수정 전후 동일.
