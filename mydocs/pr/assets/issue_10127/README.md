# #10127 기호 슬롯 한양신명조(HFT) 글머리표의 인쇄 공급자 검증 근거

## 원인

`41c7c02025`의 글머리표(U+2022) 결측 판정은 원본 `한양신명조`(HFT)가 아니라 호스트가 고른
표시 대체 글꼴의 cmap을 보았다. Native는 표시 대체 글꼴이 `•`를 가지면 원본 1em 칸을,
없으면 한컴바탕 전진(474/1024em)을 썼고, fresh WASM은 cmap 정보가 없어 언제나 한컴바탕
전진을 썼다. 같은 글자 모양(영문 `HCI Poppy`, 기호 `한양신명조`)인데 호스트와 출력 경로에
따라 조판이 갈렸다.

두 기준 PDF는 같은 글자 모양을 서로 다른 인쇄 환경에서 찍었다.

| 기준 PDF | `•`를 그린 글꼴 객체 | 전진 |
| --- | --- | --- |
| `pdf/middle-text-insertion/2024work-middle-edited-2024.pdf` 25쪽 | `Haansoft Batang` | 10pt에서 원점 197.64pt → 다음 글자 204.72pt (474/1024em + 공백) |
| `pdf/issue8481/1051000-201000050_mode4_final_report-2024.pdf` 329쪽 | `HCI Poppy` 객체(굴림 프로그램, U+2022 폭 384/1024) | 12pt에서 원점 95.88pt → 공백 106.68pt → 첫 한글 112.08pt (원본 칸 1em) |
| 같은 PDF 358쪽(영문 슬롯도 한양신명조) | `HCI Poppy` 객체 | 11pt에서 원점 268.92pt → 첫 한글 279.96pt (1em) |

## 수정

- 결측 판정에서 표시 대체 글꼴의 cmap 조건을 제거했다. 인쇄 환경을 선언하지 않으면 Native와
  fresh WASM 모두 한컴바탕 전진을 쓴다(#10094 데스크톱 계약).
- 같은 글자 모양의 영문 슬롯을 굴림이 공급하면(문서 선언 또는 글꼴 환경) 원본 1em 칸을 유지한다.
  `TextStyle::latin_slot_gulim_supply`가 이 상태를 측정에 전달한다.

## mode4 기준 PDF의 인쇄 환경

`mode4-hwp2024-print-environment.json`은 기준 PDF의 내장 글꼴 프로그램에서 확인한 인쇄 서버의
대체와, 한컴 글꼴이 없는 검증 호스트의 표시 대체를 함께 선언한다.

| 선언 | 구분 | 근거 |
| --- | --- | --- |
| 영문 슬롯 `한양신명조`·`HCI Poppy` → `Gulim` | 인쇄 환경 | PDF의 `HCI Poppy` 객체는 굴림 프로그램이다(upm 1024, 숫자 588, U+2022 384) |
| `-윤고딕120/130/140` → `Haansoft Batang` | 인쇄 환경 | 158쪽 PDF 내장 프로그램의 폭이 한컴바탕과 같다(숫자 597, 쉼표·마침표 298, 하이픈 853, 괄호·공백 512 /1024). 10pt·장평 98%·자간 -6%에서 숫자 전진 5.34pt |
| `맑은 고딕` → `NotoSansKR-Regular` | 검증 호스트의 표시 대체 | 기본 대체 Pretendard는 글자 면이 작아 Native 2·3쪽이 98% 아래였다. 조판 원점은 PDF와 같다 |
| `휴먼명조` → `NotoSerifKRExtraLight-Regular` | 검증 호스트의 표시 대체 | Native 웹폰트 준비가 고른 고딕(Noto Sans KR)을 fresh WASM과 같은 명조 계열로 맞춘다 |

347쪽의 굵은 `태 가는 헤드라인T` 제목은 원본 프로그램이 공급될 때만 굵기 전진(1.05069em)을
적용하는 기존 계약(#8946·#8481)이다. 이 호스트에는 원본 프로그램이 없어 제목 줄이 좁게
남으며 두 경로 모두 98%를 넘는다(Native 98.05, fresh WASM 98.11).

## 측정

- 2026-12-09, Linux(한컴 글꼴 없음, 저장소 웹폰트 공급), 96 DPI, `--compat 2024`,
  `scripts/visual_sweep.py --silhouette-only`, `silhouette_raw_match_percent`.
- 기준 소스: `upstream/devel` `6907a7264d`. 후보: 이 PR의 소스.
- 입력 SHA-256: mode4 HWP `aa7a5eeec939…`, mode4 PDF `b9b9d88aa103…`,
  2024work HWPX `1a71d4c95f83…`, 2024work PDF `db5431820176…`.

| 문서 | 경로 | 기준(devel) | 후보 | 98% 미만 |
| --- | --- | --- | --- | --- |
| mode4 431쪽 | Native | 최저 3쪽 97.01, 미달 6쪽(1·2·3·158·160·403) | 최저 347쪽 98.05 | 0 |
| mode4 431쪽 | fresh WASM | 최저 329쪽 88.81, 미달 9쪽(149·158·329·330·337·338·339·358·396) | 최저 347쪽 98.11 | 0 |
| 2024work 26쪽 | Native | 25쪽 94.34 | 최저 7쪽 98.02 | 0 |
| 2024work 26쪽 | fresh WASM | 25쪽 99.01 | 최저 19쪽 98.05 | 0 |

mode4의 기준 값은 환경을 선언하지 않은 devel 그대로의 측정이고, 후보 값은 위 인쇄 환경을
선언한 측정이다. 기준 devel에 굴림 영문 공급만 선언하면 329쪽은 Native 98.52 / fresh WASM
88.68로, WASM 글머리표 회귀는 환경 선언만으로 해소되지 않는다. 2024work는 양쪽 모두 환경
선언 없이 측정했다.

| 쪽 | 기준 Native / WASM | 후보 Native / WASM |
| --- | --- | --- |
| mode4 329 | 98.53 / 88.81 | 99.11 / 99.13 |
| mode4 339 | 99.11 / 90.54 | 99.40 / 99.41 |
| mode4 358 | 99.33 / 97.07 | 99.72 / 99.74 |
| mode4 158 | 97.47 / 97.62 | 99.86 / 99.87 |
| 2024work 25 | 94.34 / 99.01 | 98.96 / 99.01 |

## 파일

- 전쪽 TSV: `native/mode4_silhouette.tsv`, `wasm/mode4_silhouette.tsv`,
  `native/2024work_silhouette.tsv`, `wasm/2024work_silhouette.tsv`
- 기준 TSV(환경 미선언 devel): `native/mode4_base_silhouette.tsv`, `wasm/mode4_base_silhouette.tsv`
- 대표 PNG: `png/mode4_p329_{native,wasm}_{review,overlay}.png`,
  `png/2024work_p25_{native,wasm}_{review,overlay}.png`

## 직접 판독

- mode4 329쪽: 글머리표 뒤 첫 글자의 원점이 Native·fresh WASM 모두 PDF와 겹친다. 글머리표
  윤곽은 공급 글꼴 차이로 크기가 조금 다르다.
- 2024work 25쪽: 글머리표 뒤 본문이 PDF와 같은 위치에서 시작한다.
- mode4 158쪽: `(입국 61520- 10758, 2001.9.24)`의 숫자·하이픈 전진과 `【원어민 영어보조교사】`의
  괄호 원점이 PDF와 같다.
