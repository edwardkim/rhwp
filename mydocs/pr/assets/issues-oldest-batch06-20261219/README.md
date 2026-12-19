# 오래된 열린 이슈 제6차 및 원 PR 3건 통합 검토

검토 기준 devel `354bd4eb889f46c78d574b4e5dd66f397b1c3a03`. 원본 인쇄 기준은 데스크톱 한컴 2020 또는 2024 Hancom PDF Print이며, 각 비교의 실제 원본·PDF SHA-256과 전쪽 raw 실루엣 공식 표시값을 기록한다.

## 이슈별 개선 및 검토

| 번호 | 검토 문서 |
| --- | --- |
| #7282 | [전폭 표와 다단 흐름](issues/issue_7282_review.md) |
| #7535 | [HWPX 편집 뒤 자동 쪽 경계](issues/issue_7535_review.md) |
| #7536 | [세로 칸 분할과 빈 문단 높이](issues/issue_7536_review.md) |
| #7537 | [표 뒤 줄간격](issues/issue_7537_review.md) |
| #7793 | [빈 누름틀 화면과 인쇄](issues/issue_7793_review.md) |
| #7826 | [시험지 머리 표 및 번호 줄 경계](issues/issue_7826_review.md) |
| #7986 | [쪽 렌더 캐시 수명 API](issues/issue_7986_review.md) |
| #7989 | [F5 범위 확장](issues/issue_7989_review.md) |
| #7990 | [Enter 대기 밑줄 서식](issues/issue_7990_review.md) |
| #8084 | [구역 첫 문단 삽입 글자](issues/issue_8084_review.md) |

## 원 PR별 수용 판정

- [#10540 승인](../../archives/pr_10540_review.md)
- [#10541 승인](../../archives/pr_10541_review.md)
- [#10542 승인](../../archives/pr_10542_review.md)

## 시각 및 실제 편집 증적

- [Native 원본 16종 54쪽](claims-native.json), 최저 98.16%.
- [fresh WASM 원본 16종 54쪽](claims-wasm.json), 최저 98.18%.
- [실제 편집본 2종 11쪽의 양쪽 출력](edited-claims.json), 모두 100.00%.
- [WASM 글꼴 프로그램 공급 재검증](wasm-font-supply-retry.json).
- [실제 Studio 브라우저 안내문 검증](studio-guide/7793-assertions.txt), [키 입력 및 재열기 검증](studio-guide/7989-7990-headless-assertions.txt).
- [캐시 수명 API 실측](issue7986-wasm-cache-probe.json).
- [공개 웹폰트 공통 8조건](contributor-gate.json).
- [독립 편집 인쇄 영수증](edited-claim-print-receipts.json), [원 PR 인쇄 영수증](pr-print-receipts.json).

[분석과 전체 회귀 기록](analysis.md). 이미 해결된 이슈의 별도 종료와 의견 충돌로 제외한 이슈는 해당 분석 기록을 참조한다.

[최종 로컬 검증](local-validation.json) · [공식 보호문서 전쪽 5,264쪽](protected-validation.json). 최소 글꼴 전체 회귀 15,605건, Native Skia 4,257건, 신규 샘플 코퍼스 집중 91건, Studio 3,000건이 통과했으며 보호값 하락·상승은 각각 0쪽이다.
