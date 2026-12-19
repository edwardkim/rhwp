# 이슈 #8084 검토 — 구역 첫 문단의 삽입 글자 소실

## 신고 및 재현

[원 이슈 #8084](https://github.com/edwardkim/rhwp/issues/8084)

두 연속 TAC 표의 제어 슬롯이 한 물리 줄로 축약돼 첫 문단 앞에 삽입한 문자열이 문서 모델과 저장본에는 있지만 화면과 인쇄에서 사라졌다.

## 보정

개별 개체의 슬롯 순서와 폭·높이를 보존하고 앞 글줄을 먼저 방출할 수 있도록 했다. 독립 한컴 2020에서 편집본은 7쪽이다.

## 회귀 검사

`issue_8084_first_paragraph_inline_tables`

## 최종 검증

**신고 재현 및 수정 검증 통과**. 통합 병합 후 종료 대상이다.

삽입 문자열 PROBEMK의 실제 첫 줄을 복원하며, Native/fresh WASM 7쪽 출력이 한컴 2020 독립 인쇄와 모두 공식 표시값 100.00%다.

| 원본 | 쪽수 | Native 최저 | fresh WASM 최저 | 증적 |
| --- | ---: | ---: | ---: | --- |
| 8084-edited | 7 | 100.00% | 100.00% | [native TSV](../cases/8084-edited/native/silhouette.tsv) · [review](../cases/8084-edited/native/review-005.png) · [overlay](../cases/8084-edited/native/overlay-005.png) / [wasm TSV](../cases/8084-edited/wasm/silhouette.tsv) · [review](../cases/8084-edited/wasm/review-005.png) · [overlay](../cases/8084-edited/wasm/overlay-005.png) |

96dpi, 독립 데스크톱 한컴 2020 또는 2024 Hancom PDF 인쇄, raw 실루엣(2px 이웃) 두 자리 표시값. 인쇄본과 실제 원본의 SHA-256 및 공급 환경을 [Native](../claims-native.json)와 [WASM](../claims-wasm.json) 기록에서 확인할 수 있다.

공통 회귀: 최소 글꼴 release-test 15,605/15,605 통과, 실패 0, 43 skipped. [공통 공개 웹폰트 검증](../contributor-gate.json).
