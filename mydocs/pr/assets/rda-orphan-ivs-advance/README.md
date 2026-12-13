# 국립축산과학원 보도자료 글머리: 홀로 놓인 이체자 선택자(U+E0100) 폭

## 증상

국립축산과학원 보도자료(korea.kr, newsId 156793376, 「반려견 디엔에이에 새겨진 노화 흔적」) 3쪽 s0:pi=35는 다음 순서로 시작하는 내어쓰기 글머리 문단이다.

- 바탕체 14pt run의 첫 글자: U+E0100(이체자 선택자, IVS)
- 그다음: 공백, 「두 …」

U+E0100 앞에 수정할 한자가 없다.

- 한컴(배포처 PDF): IVS를 대체 글꼴(Haansoft Batang)의 glyph 0(빈 네모)으로 찍고 1em(18.67px) 전진한다. 첫 줄 「두」는 x=104.16px로, 둘째 줄 내어쓰기 첫 글자 「포」(104.16px)와 세로로 맞는다.
- rhwp(수정 전): IVS를 반각(9.33px)으로 재어 첫 줄 전체가 8.2px 왼쪽으로 쏠린다(「두」 96.10px). 그래서 둘째 줄과 어긋난다.

## 비교 (Hancom PDF | 수정 전 | 수정 후, 3쪽 s0:pi=35 첫 두 줄)

![p3-bullet](156793376-p3-bullet-pdf-before-after.png)

## 측정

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

한자 뒤의 정상 IVS는 한컴 근거가 없으므로 종전 측정(0.5em)을 유지한다. 원본의 선택자 앞에 `一`을 넣은 사본으로 확인했다. 수정 전과 후의 3쪽 SVG는 render-node id 번호 한 칸 차이(언어 run이 하나 줄어서)를 빼면 같다.

## 남은 차이

한컴은 홀로 놓인 IVS 자리에 빈 네모(glyph 0)를 그린다. rhwp는 위치만 맞추고 이 글리프는 그리지 않는다(브라우저가 IVS 단독 글자를 그리지 않음).

## 정답지

- 입력: `samples/rda-orphan-ivs-advance/156793376-orphan-ivs-bullet.hwpx` (SHA-256 `e8f8ead3e3bbeec3235122d08f5969e48c475f6e77c03d3814f679dcf51e3e5f`, 5쪽)
- 정답지: `pdf/rda-orphan-ivs-advance/156793376-orphan-ivs-bullet.pdf`
  - 배포처가 보도자료와 함께 올린 한컴 출력이다(Creator `Hwp 2024 13.0.0.4225`, Producer `Hancom PDF 1.3.0.550`, 5쪽).
  - 작업자가 직접 인쇄한 독립 정답지가 아니다.

## 영향 범위

- 기존 `samples/`에는 U+E0100–E01EF를 담은 문서가 없다(모든 섹션 XML 검색).
- korea.kr 보도자료 117쌍(hwp/hwpx + 배포처 PDF)을 수정 전과 후로 각각 SVG로 내보내 비교했다. 글자 배치가 달라진 쪽은 156793376 3쪽 하나다. 다른 문서 2건은 SVG 머리의 `@font-face` 목록만 다르다. 이 차이는 이 수정과 무관한 다른 브랜치 빌드에서도 똑같이 나타나므로 빌드 프로필 차이다.

## 회귀 테스트

`tests/cases/orphan_ivs_fullwidth_advance.rs`

- `orphan_ivs_advances_one_em_so_first_line_meets_hanging_indent`
  - 3쪽 첫 줄 「두」의 x가 둘째 줄 첫 글자 「포」의 x와 같다(±0.5px).
  - IVS에서 「두」까지의 간격이 1.25em 이상이다(IVS 1em + 공백).
- `ivs_after_hanja_keeps_its_previous_advance`(음성 대조)
  - 시험 시점에 선택자 앞에 `一`을 넣은 사본에서 IVS→「두」 간격이 종전처럼 1em(IVS 0.5em + 공백)이다.
  - 언어 run 수정 없이 측정만 바꾸면 이 시험이 실패한다(28.0px).
