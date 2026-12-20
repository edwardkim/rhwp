# 이슈 #7536 검토 — 그림 칸 분할 뒤 빈 문단 높이

## 신고 및 재현

[원 이슈 #7536](https://github.com/edwardkim/rhwp/issues/7536)

세로 분할로 생긴 새 빈 칸 첫 줄에 그림의 28,421 HU 높이와 24,158 HU 기준선이 복사되었다.

## 보정

새 빈 문단이 개체가 소유한 저장 줄 메트릭을 상속하지 않도록 모델 생성 및 편집 경로를 보정한다. 원본 그림과 칸 서식은 유지한다.

## 회귀 검사

`issue_7536_blank_split_cell_line`

## 최종 검증

**신고 재현 및 수정 검증 통과**. 통합 병합 후 종료 대상이다.

실제 세로 칸 분할 직후 및 두 재열기의 빈 칸 캐럿 높이는 13.3px이며 한컴 2024 편집 인쇄 6쪽 전쪽 양쪽 출력 100.00%.

| 원본 | 쪽수 | Native 최저 | fresh WASM 최저 | 증적 |
| --- | ---: | ---: | ---: | --- |
| 7536 | 6 | 100.00% | 100.00% | [native TSV](../cases/7536/native/silhouette.tsv) · [review](../cases/7536/native/review-001.png) · [overlay](../cases/7536/native/overlay-001.png) / [wasm TSV](../cases/7536/wasm/silhouette.tsv) · [review](../cases/7536/wasm/review-001.png) · [overlay](../cases/7536/wasm/overlay-001.png) |
| 7536-edited | 6 | 100.00% | 100.00% | [native TSV](../cases/7536-edited/native/silhouette.tsv) · [review](../cases/7536-edited/native/review-002.png) · [overlay](../cases/7536-edited/native/overlay-002.png) / [wasm TSV](../cases/7536-edited/wasm/silhouette.tsv) · [review](../cases/7536-edited/wasm/review-002.png) · [overlay](../cases/7536-edited/wasm/overlay-002.png) |

96dpi, 독립 데스크톱 한컴 2020 또는 2024 Hancom PDF 인쇄, raw 실루엣(2px 이웃) 두 자리 표시값. 인쇄본과 실제 원본의 SHA-256 및 공급 환경을 [Native](../claims-native.json)와 [WASM](../claims-wasm.json) 기록에서 확인할 수 있다.

공통 회귀: 최소 글꼴 release-test 15,605/15,605 통과, 실패 0, 43 skipped. [공통 공개 웹폰트 검증](../contributor-gate.json).
