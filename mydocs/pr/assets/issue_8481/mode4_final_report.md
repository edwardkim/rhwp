# #8481 mode4 최종보고서 431쪽 시각 검증 근거

- 입력: `samples/issue8481/1051000-201000050_mode4_final_report.hwp`
  (SHA-256 `aa7a5eeec9398e262d4233c83fc3bcadc474936c6a125822b01722f2b9687abd`)
- 기준 PDF: `pdf/issue8481/1051000-201000050_mode4_final_report-2024.pdf`
  (SHA-256 `b9b9d88aa103f7333c4727d7c2c78eaffee7bd777dfa4fac7f9cee709da12a03`, 431쪽,
  Hwp 2024 13.0.0.4225 / Hancom PDF 1.3.0.550 Print)
- 코드 head: `0204e2b2ee312a056e24f328769846a094ee9eb1` (base `upstream/devel` `65f4039b15`).
  이 head 는 `c05863f38f`(base `eada9623a7`)의 작업을 최신 devel 로 리베이스한 것이다.
- 측정: 2026-12-08 10:32–10:40 KST, `scripts/visual_sweep.py --silhouette-only --compat 2024`,
  96dpi, `silhouette_raw_match_percent`(색상 경계 보정 전 2px 내용 실루엣 일치율).
  Native 는 `native-skia` release 바이너리, fresh WASM 은 같은 head 의
  `scripts/wasm-pack-locked.sh --target web` 산출물을 Chrome Print Canvas 로 실행했다.
  산출물 SHA-256: Native `2930db46a6d80dc0495612ca611aeaf935b25968581d6e75254ed2c514f036eb`,
  `rhwp_bg.wasm` `a903a09fc92a7c1fa78886d35ceca82906b13edd1336e3cd311a0b4cc6d9f543`.
  글꼴은 저장소 웹폰트 환경(`native-webfont-025a18d42459ed05128142f0`)이다.

## 전쪽 결과

| 경로 | 쪽수 | 최저 | 98% 미만 쪽 | TSV |
|---|---|---|---|---|
| Native | 431 | 96.56 (320쪽) | 320 | [native](native/1051000-201000050_mode4_final_report_silhouette.tsv) |
| fresh WASM | 431 | 96.66 (320쪽) | 320 | [wasm](wasm/1051000-201000050_mode4_final_report_silhouette.tsv) |

쪽수는 한컴 Print 와 같은 431쪽이다. 90% 미만 쪽은 없다.

### 리베이스 전후 대조

같은 글꼴 환경에서 리베이스 전 head `adbce65428`, devel `65f4039b15`, 리베이스 후 head 를
431쪽 모두 다시 실행했다.

| 경로 | 리베이스 전 대비 같음 / 오름 / 내림 | devel 대비 오름 / 내림 |
|---|---|---|
| Native | 414 / 15 / 2 | 60 / 0 |
| fresh WASM | 416 / 15 / 0 | 60 / 0 |

Native 에서 내린 312쪽(99.84 → 99.83)과 415쪽(99.82 → 99.81)은 작은따옴표 부근 글자 렌더링 차이다.
415쪽은 devel 도 99.81 이다. 확대 판독에서 배치와 줄바꿈은 같았다.
리베이스 전 증적(`native-webfont-b9b19189bc086d21c5703809`)과 값이 다른 것은 글꼴 환경이
달라서다. 같은 환경에서는 리베이스 전 head 도 같은 값을 낸다.

## 98% 미만 쪽: 글꼴 차이

320쪽 PDF 는 HCI Poppy(전체 임베드)·H2gtrM·휴먼명조 부분 글꼴을 쓴다(`pdffonts -f 320 -l 320`,
이름은 CP949 로 해독). pypdf 로 글자별 BaseFont 를 보면 `(letter`, `authorization)`, `④`, `□`, `①` 등
115자를 HCI Poppy 로 그린다. 문서는 이 글자를 Palatino Linotype 128자·한양신명조 8자로 지정한다
(`dump_layer_json_page` 320쪽 `fontFamily`).

현재 웹폰트 환경은 휴먼명조(HMKMM.TTF)와 HY중고딕(H2GTRM.TTF)을 실제 프로그램으로 공급한다.
그래서 리베이스 전 환경에서 98% 미만이던 1·2·3·158·160·403쪽은 98% 이상이 됐다.
HCI Poppy·한양신명조는 Windows 글꼴 레지스트리와 저장소 글꼴 공급 매니페스트 어디에도 없어
공급할 수 없다.

PDF(빨강)·rhwp(파랑)·공통(검정) 겹침으로 320쪽 Native·WASM 을 직접 대조했다.
표 괘선·글상자 테두리·문단 시작·줄 기준선은 겹치며, 차이는 글자 모양과 너비뿐이다.
320쪽의 점선·실선 글상자는 rhwp 에서도 같은 자리에 그려진다(겹침의 빨강은 가는 선이 이진화 문턱
아래로 흐려진 것).

## 대표 쪽

| 쪽 | 내용 | Native | WASM |
|---|---|---|---|
| 333 | 나뉜 표 첫 조각의 바깥 위 여백 | 99.97 | 99.93 |
| 356 | 〈부록 5〉 제목 줄을 흐름에 둔 뒤 표·안내 줄·연락처 표 | 99.96 | 99.95 |
| 394 | 예산 컷 끝 행 상자 | 100.00 | 99.89 |
| 404 | 넘치는 저장 블록 머리 조각 | 99.98 | 99.97 |

![356 Native review](review/1051000-201000050_mode4_final_report_native_review_356.png)
![356 Native overlay](review/1051000-201000050_mode4_final_report_native_overlay_356.png)
