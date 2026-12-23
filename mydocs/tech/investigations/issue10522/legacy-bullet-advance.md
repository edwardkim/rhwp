# #10522 규제 연구 보고서 108쪽의 글머리표 전진 조사

기준 `54b4cae3c425bf21795a6569cf1de271e383151f`의 Native·WASM 제품에서 원본 `samples/issue10520/1312000-201400067_restriction_overseas_study.hwp`와 독립 한컴 2020 Print `pdf/issue10520/1312000-201400067_restriction_overseas_study-2020.pdf`를 비교했다. 원본은 한글 2010 8.5.8.1393 저장본이다.

전체 `HGSMJ.otf` 글꼴 프로그램으로 낫표·한점 리더를 복원한 후에도 108쪽은 raw 96.52871%로 남는다. 문단 1110·1111·1112의 `•`는 기호 슬롯 5, 원본 `한양신명조`(alt_type 2), 글자 모양 101, 11pt·장평 100%·자간 0%·보통체이다. 독립 PDF는 실제 `Haansoft Batang`으로 출력했다.

| 경계 | 한컴 Print (96 DPI px) | 기준 SVG (px) |
| --- | ---: | ---: |
| 첫 글머리표 시작 | 134.24 | 134.27 |
| 첫 글머리표 다음 공백 시작 | 141.12 | 148.94 |
| 첫 한글 전 | 148.32 | 156.24 |

WASM font decision trace는 HFT 내장 표에서 글머리표의 전진 1100 HU(1em)를 선택한다. 원본 한글 슬롯은 `-윤명조130`(TTF 선언)이며 원본 FACE_NAME에 `한컴바탕` TrueType 대체가 명시돼 있다. 영문 슬롯은 `Times New Roman`이며 해당 글자 모양의 영문 슬롯에는 대체 선언이 없다. 실제 `HGSMJ.otf`·`SPSMJ.otf`의 cmap에 U+2022가 없고 `HBATANG.TTF`의 U+2022 전진은 474/1024em이다. 표시 glyph의 결측과 선언된 대체 프로그램을 원본 정보에서 분리해 확인한다.

저장소의 1,254개 `.hwp` 파일의 CFB DocInfo, 일반 BodyText 구역에서 해당 조건(보통체, 전각 장평, 자간 0, 한양신명조 HFT 기호 슬롯, 한글 슬롯의 명시적 한컴바탕 TTF 대체, 영문 슬롯 굴림 외)을 검사했다. 조건을 만족하는 실제 U+2022는 이 원본의 세 자리만 확인했다. 이전 확인된 다른 HFT 전각 글머리표의 폭을 바꾸지 않도록 원본 대체 선언과 구형 HWP5 호환 조건에 한정한다.

검증 목표는 3개 글머리표의 후속 글자 원점과 페이지 108의 Native/fresh WASM raw 98% 이상, 기존 전각 글머리표의 보존 및 다른 쪽의 하락 없음이다. #10522의 기타 표·각주·차트 원인은 별도 확인을 유지한다.

## 2026-12-23 08:50 전쪽 대조

동일한 원본과 2020 Print, 96 DPI, 소수 둘째 자리 raw 기준으로 Native와 새 WASM을 각각 227쪽 비교했다. Native 108쪽 96.54 → 99.66%, WASM 96.53 → 99.60%이다. 나머지 226쪽은 각 경로 기준과 점수가 같다. 후보의 글꼴 결정 로그에서 문단 1110·1111·1112의 전진이 모두 509HU로 확인되었다. [Native 기준](bullet-advance/base-native.tsv) · [Native 후보](bullet-advance/candidate-native.tsv) · [WASM 기준](bullet-advance/base-wasm.tsv) · [WASM 후보](bullet-advance/candidate-wasm.tsv) · [Native 확대](bullet-advance/native-p108.png) · [WASM 확대](bullet-advance/wasm-p108.png).

양쪽 모두 98% 미만인 10쪽(47·73·121·146·158·181·203·206·207·223)은 기존 결함으로 남아 있다. 특히 차트 세 쪽의 최저값은 Native 51.05%, WASM 51.75%이다. 이번 측정은 글머리표 전진의 영향 범위를 확인한 중간 결과이며 보고서 전체의 제출 판정은 보류한다. 글머리표 원형의 잉크 중심도 독립 PDF의 실제 CID 634(1024 UPEM, bbox 41·178·424·558)와 다르므로 후속 보정한다. 현재 배치에는 아직 PR을 제출하지 않았다.
