# #8481 mode4 최종보고서 431쪽 시각 검증 근거

- 입력: `samples/issue8481/1051000-201000050_mode4_final_report.hwp`
  (SHA-256 `aa7a5eeec9398e262d4233c83fc3bcadc474936c6a125822b01722f2b9687abd`)
- 기준 PDF: `pdf/issue8481/1051000-201000050_mode4_final_report-2024.pdf`
  (SHA-256 `b9b9d88aa103f7333c4727d7c2c78eaffee7bd777dfa4fac7f9cee709da12a03`, 431쪽,
  Hwp 2024 13.0.0.4225 / Hancom PDF 1.3.0.550 Print)
- 코드 head: `c05863f38f8acbe61e0b647e39971dcd70b7f2df` (base `upstream/devel` `eada9623a7`)
- 측정: 2026-12-07 23:08–23:21 KST, `scripts/visual_sweep.py --silhouette-only --compat 2024`,
  96dpi, `silhouette_raw_match_percent`(색상 경계 보정 전 2px 내용 실루엣 일치율).
  Native 는 `native-skia` release-test 바이너리, fresh WASM 은 같은 head 의
  `scripts/wasm-pack-locked.sh --target web` 산출물을 Chrome Print Canvas 로 실행했다.
  산출물 SHA-256: Native `0560f48dcce54ce0ca139b8b0435df5a688c9e0139b4e9bd28a3f8948cd22959`,
  `rhwp_bg.wasm` `e502f09e61960cec52f8abd6bfbb8b7eaa5b55fb553296a5895303125988c065`.
  글꼴은 저장소 웹폰트 환경(`native-webfont-b9b19189bc086d21c5703809`)이다.

## 전쪽 결과

| 경로 | 쪽수 | 최저 | 98% 미만 쪽 | TSV |
|---|---|---|---|---|
| Native | 431 | 96.73 (320쪽) | 1, 2, 3, 158, 160, 320, 403 | [native](native/1051000-201000050_mode4_final_report_silhouette.tsv) |
| fresh WASM | 431 | 96.70 (320쪽) | 158, 320 | [wasm](wasm/1051000-201000050_mode4_final_report_silhouette.tsv) |

쪽수는 한컴 Print 와 같은 431쪽이다. 90% 미만 쪽은 없다.

## 98% 미만 쪽: 글꼴 차이

PDF 는 한컴 글꼴(휴먼명조·한양신명조·HCI·H2gtrM·맑은 고딕과 이름 없는 임베디드 부분 글꼴
T4·T7·T9 등)을 임베드한다(`pdffonts -f N -l N`, 이름은 CP949 로 해독). rhwp 는 이 글꼴을
배포할 수 없어 웹폰트 대체(휴먼명조·한양신명조 → NotoSansKR-Regular, HCI 계열 →
Noto Sans/Serif KR, 맑은 고딕 → Pretendard-Regular)로 그린다. 이 장비와 저장소 글꼴 공급
매니페스트 어디에도 해당 한컴 글꼴이 없다(`fc-list` 결과 없음).

PDF(빨강)·rhwp(파랑)·공통(검정) 겹침으로 1·2·3·158·160·320·403쪽 Native 와 158·320쪽 WASM 을
직접 대조했다. 표 괘선·글상자 테두리·문단 시작·줄 기준선은 겹치며, 차이는 글자 모양과 너비뿐이다.
320쪽의 점선·실선 글상자는 rhwp 에서도 같은 자리에 그려진다(겹침의 빨강은 가는 선이 이진화 문턱
아래로 흐려진 것).

## 대표 쪽

| 쪽 | 내용 | Native | WASM |
|---|---|---|---|
| 333 | 나뉜 표 첫 조각의 바깥 위 여백 | 99.77 | 99.95 |
| 356 | 〈부록 5〉 제목 줄을 흐름에 둔 뒤 표·안내 줄·연락처 표 | 99.79 | 99.92 |
| 394 | 예산 컷 끝 행 상자 | 98.87 | 99.97 |
| 404 | 넘치는 저장 블록 머리 조각 | 99.33 | 99.96 |

![356 Native review](review/1051000-201000050_mode4_final_report_native_review_356.png)
![356 Native overlay](review/1051000-201000050_mode4_final_report_native_overlay_356.png)
