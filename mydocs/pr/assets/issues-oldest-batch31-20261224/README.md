# 31차 통합 검증 증적

기준 `951ee60c8b7d9568075feb1ae3c006147c0e1f11`, 실행 후보 `2d92de47126d1263cc7417ae812a1540054af406`.

[원 PR의 최종 head와 체리픽 커밋](source-cherry-picks.json).

| 원 PR | 개별 검토 | 주장 및 근거 |
| --- | --- | --- |
| #10747 | [누름틀 및 metaTag](../../archives/pr_10747_review.md) | [두 번 저장·재열기](10747/native-preservation.json) · [Native 실제 출력](10747/native/17745693/review.png) · [fresh WASM 실제 출력](10747/wasm/17745693/review.png) |
| #10749 | [Studio 단축키](../../archives/pr_10749_review.md) | [Mac 입력란 반례 및 보정](../../../tech/investigations/pr10749/macos-native-text-shortcuts.md) |
| #10750 | [표 셀 삭제 이후 배치](../../archives/pr_10750_review.md) | [보정 전 차이](10745/before/before-height-u0-hwpx/overlay.png) · [최종 Native](10745/native/u0-hwpx/review.png) · [최종 fresh WASM](10745/wasm/u0-hwpx/review.png) |

- [실행 입력과 기준 PDF의 SHA-256](input-commit-manifest.json) · [Native 및 fresh WASM 전체 비교](claim-page-comparison.json). 두 백엔드 각 5쪽 전부 한컴 2024 Print 대조의 raw 표시값 100.00%.
- 보호문서 24종을 두 백엔드로 48회 실행했다. 총 5,264쪽의 보호 기준이 일치했다. [전쪽 비교 및 TSV](protected-validation.json) · [실제 공급 글꼴 영수증](protected-font-receipts.json).
- [전체 로컬 검증](local-validation.json) · [오래된 이슈 검토](old-issues-review.md).
