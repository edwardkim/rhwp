# 문서 #676 신명 태그래픽·한양그래픽 HFT 폭

`road-dust-feasibility-task-order.hwp`는 문서 이슈 #676의 원본(6쪽)이다.

`hft-*-probe.hwpx`는 일곱 언어 슬롯을 모두 한 HFT 글꼴로 둔 합성 입력이다. 문단마다 `가<글자>가` 를
적어, 독립 한컴 Print PDF 의 Type3 `/Widths`·ToUnicode 로 그 글꼴 프로그램이 직접 그리는 글자의
전진폭을 읽는다. 저장 줄 정보는 없다. 굵게 탐침은 글자 모양에 `<hh:bold/>` 만 더했다.
생성은 `samples/issue8697/README.md` 의 명령에서 글꼴 이름만 바꾼 것이다.

## 독립 Print

한컴오피스 2020(11.0.0.9172) Print → Hancom PDF. 2026-12-29 KST.

| 입력 | SHA-256 | Print PDF | SHA-256 |
|---|---|---|---|
| hft-sinmyeong-taegraphic-probe.hwpx | `c6cf5a46f79092a94ce307da35f601e3c6648d17b640acf1eda1482db5518745` | ../../pdf/docs676/hft-sinmyeong-taegraphic-probe-2020.pdf | `8d5a7ec94a21be80d466a408cf9eb7e3f6b88e3f09e0a4202de9505f2cde1b5f` |
| hft-sinmyeong-taegraphic-bold-probe.hwpx | `0da37db9c23454905cdcbb83292bf6fb70da2b28c61127c2249a24a59a9eff63` | ../../pdf/docs676/hft-sinmyeong-taegraphic-bold-probe-2020.pdf | `3a78ebc7076bbce1d1774f27acaa79b2a15eadf42e700e5b4f208371a2cf3ad0` |
| hft-hanyang-graphic-probe.hwpx | `ab2d126d149b4c701c4bc8c453177e9d5976f0431cb6414729068327094a9ead` | ../../pdf/docs676/hft-hanyang-graphic-probe-2020.pdf | `56fc256349c74054c9fa4266caa46296352f6b6417f09d2a8c5e2a184ce2fb4f` |
| hft-hanyang-graphic-bold-probe.hwpx | `edc450f6a28bd152ade9893bbca841614833bd6c53d31d38423180bb66ed33eb` | ../../pdf/docs676/hft-hanyang-graphic-bold-probe-2020.pdf | `ac912b81ab9a2ae82f108771ea625ef3bef242d933e4b74e7580e570fe74e1b9` |

HFT 프로그램에 없어 다른 글꼴로 대체된 글자(`○`·`□`·`※` 등)는
`src/renderer/font_metric_legacy_faces.rs` 의 폭 표 근거가 아니다.
