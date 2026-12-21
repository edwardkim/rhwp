# 이슈 #7826 검토 — 시험지 머리 표 겹침과 번호 줄 경계

## 신고 및 재현

[원 이슈 #7826](https://github.com/edwardkim/rhwp/issues/7826)

머리 표와 본문 질문이 겹치고 저장된 번호 문단의 문자 경계가 한컴 재저장본의 줄 경계와 달랐다.

## 보정

머리 표 앞 실제 수용 높이를 보존하고 번호·미주·수식의 가로 경계만 원본 높이와 함께 조정한다. 한컴 PDF에 포함된 글리프와 실제 폭·윤곽이 일치하는 Gulim.ttf를 비교 환경에 공급했다.

## 회귀 검사

`issue_7826_exam_header_flow`

## 최종 검증

**신고 재현 및 수정 검증 통과**. 통합 병합 후 종료 대상이다.

[한컴 재저장 줄 경계](../issue7826-hancom-resave-lines.json)와 [원본·독립 인쇄본 해시](../issue7826-oracle-identity.json). #7826의 실제 비교 글꼴 조건은 [환경](../exam-print-font-env.json)으로 기록했다.

| 원본 | 쪽수 | Native 최저 | fresh WASM 최저 | 증적 |
| --- | ---: | ---: | ---: | --- |
| 7826-gulim | 9 | 98.93% | 98.94% | [native TSV](../cases/7826-gulim/native/silhouette.tsv) · [review](../cases/7826-gulim/native/review-006.png) · [overlay](../cases/7826-gulim/native/overlay-006.png) / [wasm TSV](../cases/7826-gulim/wasm/silhouette.tsv) · [review](../cases/7826-gulim/wasm/review-006.png) · [overlay](../cases/7826-gulim/wasm/overlay-006.png) |

96dpi, 독립 데스크톱 한컴 2020 또는 2024 Hancom PDF 인쇄, raw 실루엣(2px 이웃) 두 자리 표시값. 인쇄본과 실제 원본의 SHA-256 및 공급 환경을 [Native](../claims-native.json)와 [WASM](../claims-wasm.json) 기록에서 확인할 수 있다.

공통 회귀: 최소 글꼴 release-test 15,605/15,605 통과, 실패 0, 43 skipped. [공통 공개 웹폰트 검증](../contributor-gate.json).
