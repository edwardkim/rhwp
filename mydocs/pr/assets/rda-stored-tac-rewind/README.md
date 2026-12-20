# 농촌진흥청 보도자료 「붙임」 제목 표: 되감긴 저장 vpos의 글자처럼 취급 표가 쪽 바닥에 남음

## 증상

국립원예특작과학원 보도자료(korea.kr, 2026-12-11 게시, newsId 156793348, 3쪽)에서 2쪽 끝 담당 부서 표 다음 문단 s0:pi=49는 「붙임 | 현장 방문 계획」 제목 표다(1×3, 글자처럼 취급).

- 한컴(배포처 PDF): 2쪽은 담당 부서 표와 로고에서 끝나고, 3쪽이 「붙임 현장 방문 계획」으로 시작한다. 「붙임」 글자 위끝은 102.1px로, 본문 위끝 83.1px + vpos 1000 HU(13.3px)에 행 가운데 정렬을 더한 위치다.
- rhwp(수정 전): 제목 표를 2쪽 바닥(y≈1000px)에 그리고, 3쪽은 pi=50부터 시작한다.

## 비교 (위: 2쪽, 아래: 3쪽 / Hancom PDF | 수정 전 | 수정 후)

![p2-p3](156793348-p2-p3-pdf-before-after.png)

## 측정

| 항목 | 값 |
|------|----|
| 본문 높이 | 70866 HU = 944.9px |
| pi=49 앞 흐름 | pi=48 vpos 65482 + lh 1400 + ls 840 = 67722 HU (903.0px) |
| pi=49 문단 위 간격 | 2000 HU (26.7px) |
| pi=49 저장 줄 | vpos 1000(65482에서 되감김), lh 2282 = 표 높이 |
| 한컴식 합 | 903.0 + 26.7 + 30.4 = 960.1px > 944.9 → 다음 쪽 |
| 수정 전 rhwp | 903.0 + 30.4 = 933.4px ≤ 944.9 → 2쪽에 수용 |

pi=50의 저장 vpos 4502 = 1000 + 2282 + 720 + 500(위 간격)도 pi=49가 3쪽 머리에 놓인다는 것과 맞는다.

## 원인

글자처럼 취급 표는 stored-TAC 빠른 경로 `typeset/controls/stored_tac.rs::prepare()`의 단일 저장 줄 분기로 들어간다. `same_frame` 인증의 #7642 영점 절(`page.stored_zero_column_origin && base 없음/0 && source_line_seg_vertical_pos 없음`)은 텍스트 사다리와 측정 높이 사이의 작은 순방향 표류를 흡수하려는 것이다. 그런데 이 절이 저장 원점이 흐름보다 889px 뒤로 되감긴 경우까지 "같은 단 축"으로 인증했다. 그 결과 원점이 `max(902.96, 13.33)`이 되어 문단 위 간격 없이 들어맞는다고 판정했고, 일반 TAC 경로가 이미 가진 규칙에 도달하지 못했다. 일반 경로의 규칙은 두 가지다.

- `tac_fit`: 위 간격을 포함해 맞춤 판정
- `stored_vpos_rewind_break`(#3837): 단일 단, 쪽 90% 이상 사용, 저장 vpos 되감김

## 수정

바로 앞 문단의 마지막 유효한 저장 줄에서 이 문단의 저장 vpos가 되감겼으면(`stored_vpos_rewinds`, #3837과 같은 술어) #7642 영점 절로 `same_frame`을 인증하지 않는다. 그러면 `prepare()`가 `None`을 돌려주고, 일반 TAC 경로가 위 간격을 세어 다음 쪽으로 넘긴다. 다음 쪽에서는 `prepare_computed`의 `saved_column_top` 분기가 저장 vpos 1000(13.3px)에 놓는다.

앞 문단의 텍스트가 바뀌어 저장 줄 구성이 무효가 되었거나 셀 서식 변경에 따른 위치 갱신이 남아 있다면 이전 좌표를 쓰지 않는다. 같은 단의 실제 흐름과 원점이 일치하는 경우 등 독립적인 근거도 그대로 인정한다.

## 정답지

`pdf/rda-stored-tac-rewind/156793348-attachment-title-rewind.pdf`는 배포처가 보도자료와 함께 올린 한컴 출력이다(Creator `Hwp 2024 13.0.0.4225`, Producer `Hancom PDF 1.3.0.550`, 3쪽). 작업자가 직접 인쇄한 독립 정답지가 아니다.

## 영향 범위

샘플 2284개를 `RHWP_DIAG_FLOW`로 훑으면, same_frame=true이면서 inherited=None이고 저장 원점이 흐름보다 크게 뒤진 stored-TAC 사건이 60건 있다. 이 중 앞 문단 마지막 vpos가 5000을 넘고 되감기는 경우는 모두 이미 첫 호출의 맞춤 판정에서 탈락해 다음 쪽 첫 항목이 된다. 그 자리에서는 `stored_zero_column_origin`이 거짓이라 새 조건이 작동하지 않는다.
쪽 중간에서 수용되는 사건(issue2217/issue1994 pi=35, issue8470 pi=5 등)은 `stored_vpos_rewinds` 기준의 되감김이 아니다.

korea.kr 보도자료 117쌍(hwp/hwpx + 배포처 PDF)을 `tools/fidelity_compare` direct-pair 모드로 수정 전과 후에 각각 실행했다. 달라진 문서는 이 문서 하나다. text delta는 −20/+8(2쪽 +8, 3쪽 −20)에서 −12/+0으로 줄었다. 남은 3쪽 −12는 한컴 PDF의 가짜 진하게(fake bold)로 제목 글자가 텍스트 층에 겹쳐 기록된 정답지 쪽 현상이다.

## 회귀 테스트

`tests/cases/rda_attachment_title_stored_tac_rewind.rs`

- 쪽수 3
- 2쪽에 pi=49 표 없음
- 3쪽 pi=49 표 위끝 = 본문 위끝 + 1000 HU(±1px)

기존 단위 검사 `stored_vpos_rewind_ignores_synthetic_line_segments`에서 합성 줄을 제외한 실제 되감김과 텍스트·서식 편집으로 무효가 된 앞 문단을 대조한다.

## 독립 인쇄본 전 쪽 대조

정책브리핑 원본을 Windows 한컴 2020 11.0.0.9172와 Hancom PDF 1.3.0.550으로 한 면에 한 쪽씩 인쇄했다. 발행처 PDF로 확인한 초기 SVG 결과와 별도로, 이 인쇄본과 Native Skia 및 새 WASM Canvas2D 출력을 96 DPI에서 대조했다. 아래 수치는 색상 경계 보정 전 2px 실루엣 일치율이다.

### 156793348

[HWPX](../../../../samples/rda-stored-tac-rewind/156793348-attachment-title-rewind.hwpx) · [한컴 Print PDF](../../../../pdf/rda-stored-tac-rewind/156793348-attachment-title-rewind-2020.pdf) · [인쇄 영수증](print-receipts/2607715578f79d09bee85c7446c60e51b3279e8afd461704fddf6ca4bf44735e.json)

| 버전 | 출력 | 쪽수 | 최저 일치율 | 98% 미만 | 전 쪽 측정 |
| --- | --- | --- | --- | --- | --- |
| devel | native | 3쪽 | 26.23% (p3) | 2, 3 | [TSV](base/native/348_silhouette.tsv) |
| devel | wasm | 3쪽 | 26.01% (p3) | 2, 3 | [TSV](base/wasm/348_silhouette.tsv) |
| 수정 후 | native | 3쪽 | 99.86% (p3) | 없음 | [TSV](head/native/348_silhouette.tsv) |
| 수정 후 | wasm | 3쪽 | 99.86% (p3) | 없음 | [TSV](head/wasm/348_silhouette.tsv) |

2쪽 [native review](348-p002-native-review.png) · [native overlay](348-p002-native-overlay.png) · [wasm review](348-p002-wasm-review.png) · [wasm overlay](348-p002-wasm-overlay.png)

3쪽 [native review](348-p003-native-review.png) · [native overlay](348-p003-native-overlay.png) · [wasm review](348-p003-wasm-review.png) · [wasm overlay](348-p003-wasm-overlay.png)
