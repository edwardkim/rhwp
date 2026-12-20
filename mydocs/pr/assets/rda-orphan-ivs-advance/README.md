# 국립축산과학원 보도자료 글머리: 홀로 놓인 이체자 선택자(U+E0100) 폭

## 증상

국립축산과학원 보도자료(korea.kr, newsId 156793376, 「반려견 디엔에이에 새겨진 노화 흔적」) 3쪽 s0:pi=35는 다음 순서로 시작하는 내어쓰기 글머리 문단이다.

- 바탕체 14pt run의 첫 글자: U+E0100(이체자 선택자, IVS)
- 그다음: 공백, 「두 …」

U+E0100 앞에 수정할 한자가 없다.

- 한컴(배포처 PDF): IVS를 대체 글꼴(Haansoft Batang)의 glyph 0(빈 네모)으로 찍고 1em(18.67px) 전진한다. 첫 줄 「두」는 x=104.16px로, 둘째 줄 내어쓰기 첫 글자 「포」(104.16px)와 세로로 맞는다.
- rhwp(수정 전): IVS를 반각(9.33px)으로 재어 첫 줄 전체가 8.2px 왼쪽으로 쏠린다(「두」 96.10px). 그래서 둘째 줄과 어긋난다.

## 폭만 수정했던 단계의 비교 (배포처 PDF | 수정 전 | 전진폭 수정 후)

아래 그림과 측정표는 최초 SVG 비교 결과다. 오른쪽에는 이후 추가한 빈 네모가 없다.

![p3-bullet](156793376-p3-bullet-pdf-before-after.png)

## 최초 SVG 측정 (3쪽 s0:pi=35, 96 dpi의 x 좌표, px)

| 글자 | 한컴 PDF | 수정 전 | 수정 후 |
|------|---------|--------|--------|
| 첫 줄 「두」 | 104.16 | 96.10 | 104.27 |
| 첫 줄 「포」 | 420.00 | 415.36 | 420.03 |
| 첫 줄 「,」(첫째) | 587.36 | 585.14 | 587.47 |
| 첫 줄 「,」(둘째) | 708.64 | 708.79 | 708.79 |
| 둘째 줄 「포」 | 104.16 | 104.27 | 104.27 |

한컴 PDF 내용 스트림: `/F7 117 Tf … 472 1041 Tm [<0000>]TJ`(F7 = Haansoft Batang, glyph 0). 다음 글자는 589에 있는 `/F4 <0003>`(공백)이다. 589 − 472 = 117 단위로 1em이다.

## 원인

`renderer/layout/text_measurement.rs::measure_scalar_advance()`는 메트릭이 없는 U+E0100을 전각 갈래 조건 어디에도 걸지 않는다. 그래서 `heuristicHalfwidth`(0.5em)로 떨어진다.

## 수정

1. **측정**: 앞 글자가 한자가 아닌(run 머리 포함) U+E0100–E01EF만 전각 갈래로 보낸다. 판정은 `is_orphan_ideographic_variation_selector()`가 맡는다.
2. **언어 run**: IVS를 `is_lang_neutral`에 넣어 앞 글자의 언어 슬롯을 따르게 한다. 종전 분류는 `一`(한자 슬롯 2) 뒤의 IVS를 한글 슬롯(0)으로 보냈다. 그래서 IVS가 새 언어 run의 머리가 되고, 측정 단계에서는 기저 한자가 있는데도 홀로 놓인 것으로 보였다.
3. **줄 나눔**: `hangul_jamo_cluster_end`가 한자 + IVS를 한 묶음으로 잰다. 줄 나눔은 글자(묶음)마다 따로 재므로, 이렇게 하지 않으면 IVS만 1em으로 재어 배치(0.5em)와 어긋난다.
4. 기저 한자와 선택자 사이에서 글자 모양이 바뀌면 조판용 run의 경계를 선택자 뒤로 옮긴다. 문서의 `CharShapeRef`와 원문은 그대로 둔다.

한자 뒤의 정상 IVS에 대해서는 종전 측정(0.5em)을 유지한다. 원본의 선택자 앞에 `一`을 넣은 사본은 한컴 정답지가 없는 대조군이다. 최초 폭 수정 전후의 이 사본의 3쪽 SVG는 언어 run이 하나 줄어 생긴 노드 번호 차이를 빼면 같다.

## 빈 네모의 윤곽

독립 한컴 2020 Print 3쪽 F7(xref 82)과 배포처 PDF의 F7(xref 50)에서 Haansoft Batang의 `.notdef` 글리프가 같다. 두 파일의 `FontFile2`에서 확인한 UPEM은 1024, 전진은 1024, 바깥 사각형은 (154, 9)–(870, 725), 안쪽은 (204, 59)–(820, 675)이다. 인쇄 명령 `2 Tr 2.34 w`와 `117 Tf`는 굵게 획이 0.02em임을 보여 준다. 2020 출력의 96 dpi 환산 x 좌표는 선택자 75.48px, 공백 94.19px, 첫 줄 「두」와 둘째 줄 머리 「포」가 모두 104.10px이다.

측정과 같은 판정을 사용해 홀로 놓인 선택자에만 `implicit_symbol::ink`의 네모 틀을 적용한다. SVG, Native Skia, Canvas2D가 같은 윤곽을 받아 글자 크기와 장평에 맞춰 그린다. 굵게 획은 바깥 반폭을 0.01em 늘리고 안쪽 반폭을 0.01em 줄여 한 번만 반영한다. SVG의 투명한 원문 요소에는 U+E0100이 남는다. 이 처리는 원문과 표시 글자가 일대일로 대응하는 기호 경로에 적용한다.

## 5쪽 제목 표 다음 줄의 그림

5쪽 「붙임 2」 제목 표와 논문 표지 그림은 같은 빈 문단(s0:pi=45)에서 각각 한 줄을 차지한다. 원본 첫 줄의 세로 위치는 문단 위 간격과 같은 500 HU다. 줄 높이 2817 HU는 표 높이 2535 HU와 위아래 바깥 여백 각 141 HU의 합이다. 줄 간격 632 HU를 더하면 그림 줄의 저장 위치 3949 HU가 된다.

독립 한컴 2020 Print와 배포처의 한컴 2024 PDF 모두 그림 위끝은 96 dpi로 환산하면 146.88px이다. 기존 배치는 표에서 문단 위 간격을 소비했지만(#7203) 그림은 그 간격이 빠진 문단 원점에 저장 줄 사이의 차이만 더해 140.45px에 그렸다(#8441). 첫 저장 줄 전체를 표 하나가 차지하고 캡션이 없으면 같은 쪽에 배치한 표의 위끝에서 바깥 위 여백을 빼 첫 줄 원점을 구한다. 이 원점과 저장 줄의 차이로 계산한 그림 위끝은 147.12px이다.

#8441의 156715172 4쪽은 첫 줄 세로 위치가 0 HU이다. 같은 계산에서 표 아래와 그림 사이 간격은 바깥 아래 여백 283 HU와 줄 간격 900 HU의 합인 15.77px로 유지된다. #8458의 156759019 2쪽 로고는 공백 글줄 안에 그려져 이 경로를 거치지 않는다.

## 정답지

- 입력: `samples/rda-orphan-ivs-advance/156793376-orphan-ivs-bullet.hwpx` (SHA-256 `e8f8ead3e3bbeec3235122d08f5969e48c475f6e77c03d3814f679dcf51e3e5f`, 5쪽)
- 독립 인쇄본은 `pdf/rda-orphan-ivs-advance/156793376-orphan-ivs-bullet-2020.pdf` (Creator `Hwp 2020 11.0.0.9172`, Producer `Hancom PDF 1.3.0.550`, 5쪽, SHA-256 `4694d785a313445d958c8e33dc68f85ad8b86365418d8cf8800416af36d3ff90`)
- 최초 비교 자료는 `pdf/rda-orphan-ivs-advance/156793376-orphan-ivs-bullet.pdf`
  - 배포처가 보도자료와 함께 올린 한컴 출력이다(Creator `Hwp 2024 13.0.0.4225`, Producer `Hancom PDF 1.3.0.550`, 5쪽).
  - 작업자가 직접 인쇄한 독립 정답지가 아니다.

## 최초 폭 수정의 영향 범위

- 기존 `samples/`에는 U+E0100–E01EF를 담은 문서가 없다(모든 섹션 XML 검색).
- korea.kr 보도자료 117쌍(hwp/hwpx + 배포처 PDF)을 수정 전과 후로 각각 SVG로 내보내 비교했다. 글자 배치가 달라진 쪽은 156793376 3쪽 하나다. 다른 문서 2건은 SVG 머리의 `@font-face` 목록만 다르다. 이 차이는 이 수정과 무관한 다른 브랜치 빌드에서도 똑같이 나타나므로 빌드 프로필 차이다.

## 회귀 테스트

`tests/cases/orphan_ivs_fullwidth_advance.rs`

- `orphan_ivs_advances_one_em_so_first_line_meets_hanging_indent`
  - 3쪽 첫 줄 「두」의 x가 둘째 줄 첫 글자 「포」의 x와 같다(±0.5px).
  - IVS에서 「두」까지의 간격이 1.25em 이상이다(IVS 1em + 공백).
  - 원문 검색용 IVS 요소에 인접한 네모의 중심, 바깥·안쪽 길이와 굵게 획 중복 여부를 독립 인쇄본과 대조한다.
- `ivs_after_hanja_keeps_its_previous_advance`(음성 대조)
  - 시험 시점에 선택자 앞에 `一`을 넣은 사본에서 IVS→「두」 간격이 종전처럼 1em(IVS 0.5em + 공백)이다.
  - 언어 run 수정 없이 측정만 바꾸면 이 시험이 실패한다(28.0px).
- `ivs_after_hanja_across_char_shape_boundary_keeps_its_previous_advance`(음성 대조)
  - 기저 한자는 보통, 선택자는 진하게로 글자 모양이 달라도 같은 간격을 유지한다. 두 대조군 모두 선택자 자리에 네모가 생기지 않는지 확인한다.
- `following_picture_keeps_the_opening_table_line_before_space`
  - 원본 5쪽 제목 표와 그림을 각각 한 번씩 배치한다. 표 아래와 그림 사이 간격(773 HU), 본문 위끝에서 그림까지의 거리(3949 HU), 본문 아래끝 안에 든 그림을 함께 확인한다.

## 독립 인쇄본 전 쪽 대조

정책브리핑 원본을 Windows 한컴 2020 11.0.0.9172와 Hancom PDF 1.3.0.550으로 한 면에 한 쪽씩 인쇄했다. 발행처 PDF로 확인한 초기 SVG 결과와 별도로, 이 인쇄본과 Native Skia 및 새 WASM Canvas2D 출력을 96 DPI에서 대조했다. 아래 수치는 색상 경계 보정 전 2px 실루엣 일치율이다.

### 156793376

[HWPX](../../../../samples/rda-orphan-ivs-advance/156793376-orphan-ivs-bullet.hwpx) · [한컴 Print PDF](../../../../pdf/rda-orphan-ivs-advance/156793376-orphan-ivs-bullet-2020.pdf) · [인쇄 영수증](print-receipts/9a798811e29eb93e6657d98b0556a0425ee406075fc6b2686d9c475417695d20.json)

| 버전 | 출력 | 쪽수 | 최저 일치율 | 98% 미만 | 전 쪽 측정 |
| --- | --- | --- | --- | --- | --- |
| devel | native | 5쪽 | 76.37% (p5) | 5 | [TSV](base/native/376_silhouette.tsv) |
| devel | wasm | 5쪽 | 76.37% (p5) | 5 | [TSV](base/wasm/376_silhouette.tsv) |
| 수정 후 | native | 5쪽 | 99.37% (p3) | 없음 | [TSV](head/native/376_silhouette.tsv) |
| 수정 후 | wasm | 5쪽 | 99.39% (p3) | 없음 | [TSV](head/wasm/376_silhouette.tsv) |

3쪽 [native review](376-p003-native-review.png) · [native overlay](376-p003-native-overlay.png) · [wasm review](376-p003-wasm-review.png) · [wasm overlay](376-p003-wasm-overlay.png)

5쪽 [native review](376-p005-native-review.png) · [native overlay](376-p005-native-overlay.png) · [wasm review](376-p005-wasm-review.png) · [wasm overlay](376-p005-wasm-overlay.png)
