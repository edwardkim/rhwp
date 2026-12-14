# 산업통상부 보도자료 배너: 음수 세로 오프셋 자리차지 그림의 과다 예약

## 증상

2026-12 산업통상부(MOTIE) 보도자료(korea.kr 공개 hwpx)는 첫 문단에 「2027 국민예산」 배너 그림을 둔다.
이 그림의 속성은 다음과 같다.

- 글자처럼 취급 아님
- 자리차지(TopAndBottom)
- 세로 기준 문단(vertRelTo=PARA)
- 위쪽 정렬
- 음수 세로 오프셋: 그림이 문단 위끝보다 위로 올라간다

rhwp는 이 그림의 **전체 높이**만큼 본문을 밀었고, 한컴은 **문단 위끝 아래로 내려온 몫만** 비워 둔다.

| 문서 | 배너 배치 | 한컴 | rhwp(수정 전) |
|------|-----------|------|---------------|
| 156793375 (198608525.hwpx) | 문단 0(TAC 표 호스트)과 공유. −5668+6074 → 위끝 아래로 406 HU 침범 | 표를 406 HU만 내림. 저장 vpos와 일치 | 6074 HU를 밀어 1쪽이 넘치고 pi=9가 2쪽으로 분할 |
| 156793345 (198608455.hwpx) | 빈 문단 0 단독. −7085+6877 → 하단 −208, 위끝 위에서 끝남 | 다음 문단 vpos=300, 밀림 없음 | 6877 HU를 더해 4쪽이 **5쪽**으로 늘어남 |

## 원인과 수정

두 경로가 그림 전체 높이를 진행량(advance)으로 사용한다.

- V1, `typeset/controls/shape_flow.rs`: [Issue #1156] 표 호스트 경로의 `prepare()` Picture 분기
- V2, `typeset/section/controls.rs`: Task #409 v2 Picture pushdown

`float_placement::topbottom_picture_overhang_above_para_px()`는 위쪽 정렬·문단 기준 자리차지 그림이 음수 오프셋으로 위끝 위로 올라간 몫을 구한다. 두 경로 모두 진행량에서 이 몫을 빼며, 0 미만은 0으로 만든다.
글상자 등 Shape 분기와 공용 헬퍼 `topbottom_pushdown_height`는 바꾸지 않았다. `pushed_anchor_shape_frame`이 Shape의 전체 높이를 전제하기 때문이다.

## 정답지

`pdf/motie-banner-negative-offset/*-publisher.pdf`는 발행처가 보도자료와 함께 배포한 PDF다.

- Creator: `Hwp 2020 11.0.0.8658`
- Producer: `Hancom PDF 1.3.0.547`
- 쪽수: 3쪽과 4쪽

이 PDF는 작업자가 직접 인쇄한 독립 정답지가 아니다. 한컴 2020이 만든 발행본이다.

## 1쪽 비교 (Hancom PDF | 수정 전 | 수정 후)

![156793375](156793375-p1-pdf-before-after.png)

![156793345](156793345-p1-pdf-before-after.png)

수정 후 156793375의 1쪽 문단 y가 저장 LINE_SEG vpos와 모두 일치한다.

- pi=3: 376.2
- pi=9: 892.4

PartialParagraph는 없다. 156793345는 4쪽이며 pi=2가 153.6(저장 vpos + 여백 3.8)에 놓인다.

## 코퍼스 스윕

`tools/fidelity_compare/fidelity_compare.py` direct-pair 모드로 korea.kr 보도자료 117쌍(hwp/hwpx + 발행 PDF)을 수정 전과 후에 각각 실행했다. 달라진 문서는 아래 3건뿐이며 모두 개선이다.

| pair | 쪽수 (PDF→rhwp) 전 | 후 | text delta 전 | 후 |
|------|------|------|------|------|
| 156793345_hwpx_198608454 | 4→5 | 4→4 | −632/+141 | −0/+0 |
| 156793375_hwpx_198608524 | 3→3 | 3→3 | −72/+72 | −0/+0 |
| 156793408_hwpx_198608722 | 3→6 | 3→5 | −1980/+156 | −1681/+601 |

156793408의 PDF는 2-up 가로 인쇄(841×595, 3장 = 논리 5~6쪽)라 쪽수와 text delta를 직접 비교할 수 없다. 배너 밀림이 사라지면서 rhwp 쪽수가 6쪽에서 5쪽으로 줄었고, 이는 3장 2-up과 모순되지 않는다. 배너가 있는 다른 문서(156793439, 156793440, 156793441)는 결과가 같다.

## 회귀 테스트

`tests/cases/motie_banner_negative_offset_flow.rs`

- `intruding_negative_offset_banner_reserves_only_its_part_below_anchor`
- `negative_offset_banner_above_empty_host_does_not_push_following_flow`

## 한계

- 위 117쌍의 비교는 초기 SVG 출력에서 실시했다. 아래 전 쪽 대조는 두 원본에 한정한다.
- 아래쪽·가운데 정렬 그림과 쪽/단 기준 그림은 이번 변경 범위가 아니다.

## 독립 인쇄본 전 쪽 대조

정책브리핑 원본을 Windows 한컴 2020 11.0.0.9172와 Hancom PDF 1.3.0.550으로 한 면에 한 쪽씩 인쇄했다. 발행처 PDF로 확인한 초기 SVG 결과와 별도로, 이 인쇄본과 Native Skia 및 새 WASM Canvas2D 출력을 96 DPI에서 대조했다. 아래 수치는 색상 경계 보정 전 2px 실루엣 일치율이다.

### 156793345

[HWPX](../../../../samples/motie-banner-negative-offset/156793345-banner-above-empty-host.hwpx) · [한컴 Print PDF](../../../../pdf/motie-banner-negative-offset/156793345-banner-above-empty-host-2020.pdf) · [인쇄 영수증](print-receipts/c703a30e1e09ddce8a9d25819000ce4b0ad509a7708edab44d9049d79ae318c3.json)

| 버전 | 출력 | 쪽수 | 최저 일치율 | 98% 미만 | 전 쪽 측정 |
| --- | --- | --- | --- | --- | --- |
| devel | native | 4쪽 | 9.77% (p4) | 1, 2, 3, 4 | [TSV](base/native/345_silhouette.tsv) |
| devel | wasm | 4쪽 | 9.77% (p4) | 1, 2, 3, 4 | [TSV](base/wasm/345_silhouette.tsv) |
| 수정 후 | native | 4쪽 | 99.91% (p4) | 없음 | [TSV](head/native/345_silhouette.tsv) |
| 수정 후 | wasm | 4쪽 | 99.91% (p4) | 없음 | [TSV](head/wasm/345_silhouette.tsv) |

수정 전에는 PDF 4쪽에 대해 rhwp가 5쪽을 출력했다. 기준 TSV는 1~4쪽의 대조 결과다. 다섯 번째 쪽은 대조할 PDF 쪽이 없다.

1쪽 [native review](345-p001-native-review.png) · [native overlay](345-p001-native-overlay.png) · [wasm review](345-p001-wasm-review.png) · [wasm overlay](345-p001-wasm-overlay.png)


### 156793375

[HWPX](../../../../samples/motie-banner-negative-offset/156793375-banner-intrudes-anchor.hwpx) · [한컴 Print PDF](../../../../pdf/motie-banner-negative-offset/156793375-banner-intrudes-anchor-2020.pdf) · [인쇄 영수증](print-receipts/cf8678ef4767dbaaa7465da9a03ff5594c084f322a2150f8d1cd6b622967a668.json)

| 버전 | 출력 | 쪽수 | 최저 일치율 | 98% 미만 | 전 쪽 측정 |
| --- | --- | --- | --- | --- | --- |
| devel | native | 3쪽 | 26.88% (p2) | 1, 2, 3 | [TSV](base/native/375_silhouette.tsv) |
| devel | wasm | 3쪽 | 26.90% (p2) | 1, 2, 3 | [TSV](base/wasm/375_silhouette.tsv) |
| 수정 후 | native | 3쪽 | 99.74% (p1) | 없음 | [TSV](head/native/375_silhouette.tsv) |
| 수정 후 | wasm | 3쪽 | 99.73% (p1) | 없음 | [TSV](head/wasm/375_silhouette.tsv) |

1쪽 [native review](375-p001-native-review.png) · [native overlay](375-p001-native-overlay.png) · [wasm review](375-p001-wasm-review.png) · [wasm overlay](375-p001-wasm-overlay.png)
