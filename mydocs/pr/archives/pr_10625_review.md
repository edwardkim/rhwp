# PR #10625 리뷰 — 날짜 누름틀이 있는 표 셀 단 전환

## 최종 판정

**승인.** 공식 한컴 인쇄 전쪽 시각 검증, 보호문서 및 최종 일반 회귀·Native Skia 사전 검사를 완료했다. 통합 PR #10633 코드 head의 GitHub CI 성공 35개·생략 7개·실패 0개를 확인했다. [CI 결과](../assets/issues-oldest-batch15-20261222/code-ci.json). trailing 검증 뒤 병합한다.

## 접수 정보

| 항목 | 값 |
|---|---|
| 원 PR·작성자·base | [#10625](https://github.com/edwardkim/rhwp/pull/10625) / planet6897 / devel |
| 원 head | `80bc9412fd78d0facc97318c466bfc130e0020f8` |
| 최신 기준 | `2edbfad2c835dbf6c030ebbe1e11f17b02ae1e60` |
| 통합 검토 브랜치 | `review/integration-20261222-batch15` |
| 최종 렌더링 소스 | `8397026e2cd8947b60c21fa40da54c5d38563b2d` |
| 리뷰어 | jangster77 |

| 원 커밋 | 체리픽 커밋 |
|---|---|
| `73fd05d8b5b62d277f6606c21d6f42a503f8f6d1` | `eeb2a77ecdd767c173487785eb036e7deb505f7f` |
| `b44eccdc300a7b194e579f1360fc009d6b13c8f5` | `15ba6ec13a211eb7ccb1c3bbd132266393e99aa9` |
| `80bc9412fd78d0facc97318c466bfc130e0020f8` | `ab98d865872e2602cbb58fa0212fe36231a43fbb` |

## 변경과 검토 범위

구역 1단 재시작, 구역 간격 1134 HU, 날짜 필드의 실제 16글자 및 서명란의 내용과 순서를 확인한다. 원 PR에서 빈 안내문이 남은 필드 및 비대상 개체의 조건을 분리했다.

## 검증 입력과 결과

[원 PR 주장과 검증](../../verification/docs20/README.md) · [공식 한컴 2020 대조 PDF](../../../pdf/docs20/receipt-2020.pdf)

기존 2022 PDF는 원 PR 제출 기록이다. 한컴 2020 11.0.0.9172와 Hancom PDF 1.3.0.550으로 다시 출력한 전 2쪽의 Native·fresh WASM은 모두 100.00%이다.

한컴 2020 공식 대조의 Native 기준 85.68% → 100.00%, WASM 기준 85.57% → 100.00%로 1쪽이 개선됐다. 2쪽은 두 경로 모두 100.00%를 유지한다. 원 PR의 2022 Print도 Native·WASM 두 쪽 100.00%다. 동일 환경 체리픽 직후 대비 하락 0쪽이다.

[Native 전쪽 비교](../assets/issues-oldest-batch15-20261222/pr10625/receipt/native/comparison.tsv) · [WASM 전쪽 비교](../assets/issues-oldest-batch15-20261222/pr10625/receipt/wasm/comparison.tsv) · [Native 1쪽](../assets/issues-oldest-batch15-20261222/pr10625/receipt/native/review-001.png) · [WASM 1쪽](../assets/issues-oldest-batch15-20261222/pr10625/receipt/wasm/review-001.png) · [Native 2쪽](../assets/issues-oldest-batch15-20261222/pr10625/receipt/native/review-002.png) · [WASM 2쪽](../assets/issues-oldest-batch15-20261222/pr10625/receipt/wasm/review-002.png).

## 시각 증적과 남은 차이

위 전쪽 비교표·대표 이미지와 최종 공통 검증을 함께 사용한다.

## 최종 공통 검증

[공통 분석](../assets/issues-oldest-batch15-20261222/README.md) · [보호문서](../assets/issues-oldest-batch15-20261222/protected-validation.json) · [최종 산출물 동일성](../assets/issues-oldest-batch15-20261222/final-routing-identity.json).

- 공식 대조 Native·fresh WASM 각각 전 247쪽, 98% 미만 0쪽.
- 보호문서 24문서·48 데이터셋·5,264행, 하락 및 누락 0행, 2행 상승.
- 최종 수식 라우팅 보정 뒤 원 PR의 모든 직접 비교 입력에서 전쪽 페이지 항목 동일성을 확인했다. 수식 재현의 각 3쪽 Native·fresh WASM PNG와 TSV도 바이트가 같다.
- 수정된 관계 회귀 focused 60건 통과. Studio TypeScript 검사와 npm test 3004건(기존 skip 2건), 실제 E2E 통과. Native Skia 라이브러리 2건과 CI 대응 21개 그룹 220건은 전부 통과했다. 공용 실행 파일 경합을 배제한 단독 전체 회귀 15,793건 모두 통과(기존 skip 43건). 모든 lint·release·workspace 빌드 통과. [최종 검증 기록](../assets/issues-oldest-batch15-20261222/local-validation.json).

## Merge 후 contributor PR comment 계획

원 기여자에게 반영 범위 및 보정 사유, 실제 한컴 인쇄본과 양쪽 전쪽 비교 결과를 한국어 존댓말로 설명한다. 통합 merge SHA 고정 이미지 및 CI 링크를 연결한다.
