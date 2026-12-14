# #10286 시각 검증 증거

측정: 2026-12-15, `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`, 판정값은 TSV 4열
`silhouette_raw_match_percent`(색상 경계 보정 전 2px raw).

- 원본: `samples/issue10286/civil_petition_standard_table.hwp`(「2022년 제1차 민원처리기준표 고시문」,
  HWP 5.1.0.1, 한컴오피스 2018 10.0.0.11529 저장, SHA-256 `763d222d…cf0b1042`).
- 기준 PDF: `pdf/issue10286/civil_petition_standard_table-2020.pdf`(Hwp 2020 11.0.0.9172,
  Hancom PDF 프린터 한 쪽씩, 24쪽, SHA-256 `d9428f71…0f0f5f72`).
- 코드 커밋 `43f19456ae`(devel `bb7d231c18` 위. 전쪽 측정·게이트는 rebase 전 `2606ae470d` 에서 했고, rebase 뒤 Native 전쪽 TSV 가 바이트 단위로 같다). Native 는 `--features native-skia` release-test
  실행 파일, fresh WASM 은 같은 커밋의 `scripts/wasm-pack-locked.sh --target web` package
  (`rhwp_bg.wasm` SHA-256 `f28b7a59…f488d995`).
- 글꼴: 검증 호스트(Linux)에는 한컴·MS 글꼴이 없다. `RHWP_FONT_PATH` 없이 저장소 `ttfs/` 공급과
  내장 메트릭만 썼다.

## 전쪽 결과(rhwp 24쪽 = 한컴 24쪽)

| 경로 | 최저 | 98% 미만 쪽 | TSV |
|---|---|---|---|
| 수정 전 Native(devel `fb0b80dd14`) | 46.88(11쪽) | 1·2·3·8·9·10·11·19·20·23·24 | `base/civil_petition_standard_table_silhouette.tsv` |
| 수정 후 Native | 99.33(15쪽) | 없음 | `native/civil_petition_standard_table_silhouette.tsv` |
| 수정 후 fresh WASM | 99.52(22쪽) | 없음 | `wasm/civil_petition_standard_table_silhouette.tsv` |

바뀐 쪽(Native 수정 전 → 후, fresh WASM 후):

| 쪽 | 전 | 후 | WASM | 원인과 수정 |
|---|---|---|---|---|
| 1 · 2 · 3 | 95.22 · 96.82 · 95.99 | 99.88 · 99.75 · 99.84 | 99.92 · 99.79 · 99.93 | 기호 슬롯 한양신명조 `‣`(U+2023) 전진. 한컴오피스 2018 저장본도 한컴바탕 프로그램 폭 |
| 8 | 96.22 | 99.79 | 99.89 | 문단 41 표 행 묶음 14–16: 저장 되감김에서 끝난 컷도 행 오프셋 컷을 다시 시도. 표가 본문을 199.6px 넘던 것 해소 |
| 9 · 10 · 11 | 61.10 · 69.59 · 46.88 | 99.60 · 99.66 · 99.52 | 99.79 · 99.83 · 99.94 | 8쪽 컷이 맞아 뒤 쪽 내용 소유가 한컴과 같아짐 |
| 19 · 20 | 97.07 · 97.18 | 99.50 · 99.56 | 99.67 · 99.68 | 문단 63 표: 잘려 넘어온 묶음으로 시작한 조각도 본문 아래끝 종료선에서 닫음(10~19px 짧던 것) |
| 23 · 24 | 62.34 · 55.40 | 99.81 · 99.82 | 99.86 · 99.54 | 문단 66 표 행 묶음 1–2: 끝 행의 남은 선언 상자(248.0px)를 23쪽 조각이 유지 |

## 직접 판독

`png/{native,wasm}_{review,overlay}_{001,008,009,019,023}.png`.

- 1쪽: `‣` 뒤 첫 글자 원점이 한컴과 같다(독립 Print 4.68pt, rhwp 6.24px).
- 8쪽: 「당초」·「변경」 칸이 모두 11줄에서 끊기고 표 아래끝이 본문 아래끝과 같다.
- 9쪽: 8쪽에서 넘어온 「제출합니다) 1부 …」로 시작한다.
- 19쪽: 표 조각 아래끝이 18쪽 조각과 같은 종료선이다.
- 23쪽: 첫 행의 빈 상자 높이와 뒤 행 「< 민원인제출서류 >」 시작 위치가 한컴과 같다.
- 남은 차이: 글리프 모양(휴먼명조·한컴바탕·HCR 계열 부재)과 23쪽 `「` 뒤 간격 약 반 칸.

## 다른 문서

샘플 2300건 render tree A/B(devel `fb0b80dd14` 대비)에서 바뀐 문서는 이 문서의
1·2·3·8·9·10·11·19·20·23·24쪽뿐이다. 농업직업교육 보고서(7.5 저장본) 274쪽의 전각 `‣` 는
그대로다(`hft_triangular_bullet_advance::existing_saved_report_keeps_its_full_width_triangle`).
