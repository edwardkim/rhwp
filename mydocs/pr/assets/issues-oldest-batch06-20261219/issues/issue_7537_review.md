# 이슈 #7537 검토 — 표 뒤 줄간격 중복

## 신고 및 재현

[원 이슈 #7537](https://github.com/edwardkim/rhwp/issues/7537)

완전한 글자처럼 취급 표 뒤 저장 줄간격이 이미 소비되었는데 후속 흐름에서 다시 가산되었다.

## 보정

표의 실제 끝과 다음 저장 줄 원점이 일치하는 경우 이미 소비된 줄간격을 유지해 3쪽 소제목이 제자리에 들어가도록 했다.

## 회귀 검사

`issue_7537_consumed_table_spacing`

## 최종 검증

**신고 재현 및 수정 검증 통과**. 통합 병합 후 종료 대상이다.

원본 6쪽 중 3쪽 하단 소제목과 저장 표 사이 간격을 실제 출력에서 확인했다.

| 원본 | 쪽수 | Native 최저 | fresh WASM 최저 | 증적 |
| --- | ---: | ---: | ---: | --- |
| 7537 | 6 | 100.00% | 100.00% | [native TSV](../cases/7537/native/silhouette.tsv) · [review](../cases/7537/native/review-001.png) · [overlay](../cases/7537/native/overlay-001.png) / [wasm TSV](../cases/7537/wasm/silhouette.tsv) · [review](../cases/7537/wasm/review-001.png) · [overlay](../cases/7537/wasm/overlay-001.png) |

96dpi, 독립 데스크톱 한컴 2020 또는 2024 Hancom PDF 인쇄, raw 실루엣(2px 이웃) 두 자리 표시값. 인쇄본과 실제 원본의 SHA-256 및 공급 환경을 [Native](../claims-native.json)와 [WASM](../claims-wasm.json) 기록에서 확인할 수 있다.

공통 회귀: 최소 글꼴 release-test 15,605/15,605 통과, 실패 0, 43 skipped. [공통 공개 웹폰트 검증](../contributor-gate.json).
