# 이슈 #7793 검토 — 빈 누름틀 안내문 겹침

## 신고 및 재현

[원 이슈 #7793](https://github.com/edwardkim/rhwp/issues/7793)

화면의 빈 필드 안내문 위치에서 원 본문 run이 끊기지 않아 뒤 글자와 겹쳤다. 칸 안 접힌 안내문도 행 높이를 늘리지 않았다.

## 보정

필드 경계에서 run을 나누고 본문 및 칸의 편집 안내문 전진·줄 높이를 반영한다. 인쇄 프로필에서는 동일한 원문 글자와 괘선·클립 기하를 유지한다.

## 회귀 검사

`issue_7793_empty_guide_flow`

## 최종 검증

**신고 재현 및 수정 검증 통과**. 통합 병합 후 종료 대상이다.

[실제 브라우저 안내문 검증](../studio-guide/7793-assertions.txt) 및 [재열기 화면](../studio-guide/cell.png). 인쇄 3개 모두 양쪽 100.00%.

| 원본 | 쪽수 | Native 최저 | fresh WASM 최저 | 증적 |
| --- | ---: | ---: | ---: | --- |
| 7793-body | 1 | 100.00% | 100.00% | [native TSV](../cases/7793-body/native/silhouette.tsv) · [review](../cases/7793-body/native/review-001.png) · [overlay](../cases/7793-body/native/overlay-001.png) / [wasm TSV](../cases/7793-body/wasm/silhouette.tsv) · [review](../cases/7793-body/wasm/review-001.png) · [overlay](../cases/7793-body/wasm/overlay-001.png) |
| 7793-center | 1 | 100.00% | 100.00% | [native TSV](../cases/7793-center/native/silhouette.tsv) · [review](../cases/7793-center/native/review-001.png) · [overlay](../cases/7793-center/native/overlay-001.png) / [wasm TSV](../cases/7793-center/wasm/silhouette.tsv) · [review](../cases/7793-center/wasm/review-001.png) · [overlay](../cases/7793-center/wasm/overlay-001.png) |
| 7793-cell | 1 | 100.00% | 100.00% | [native TSV](../cases/7793-cell/native/silhouette.tsv) · [review](../cases/7793-cell/native/review-001.png) · [overlay](../cases/7793-cell/native/overlay-001.png) / [wasm TSV](../cases/7793-cell/wasm/silhouette.tsv) · [review](../cases/7793-cell/wasm/review-001.png) · [overlay](../cases/7793-cell/wasm/overlay-001.png) |

96dpi, 독립 데스크톱 한컴 2020 또는 2024 Hancom PDF 인쇄, raw 실루엣(2px 이웃) 두 자리 표시값. 인쇄본과 실제 원본의 SHA-256 및 공급 환경을 [Native](../claims-native.json)와 [WASM](../claims-wasm.json) 기록에서 확인할 수 있다.

공통 회귀: 최소 글꼴 release-test 15,605/15,605 통과, 실패 0, 43 skipped. [공통 공개 웹폰트 검증](../contributor-gate.json).
