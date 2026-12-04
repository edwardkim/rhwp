# 중첩 표·부동 개체·문서 필드 통합 검토 증적

기준 devel은 `60db1898c7edc668ffb3e906aa0657ce1714709e`, 출력에 사용한 코드 후보는
`ab77244498d15a70736c2fd4c7a876ea043e1a9c`입니다. 최종 회귀 헤드는
`ad0c0fe691d55892904cc8e341a6f2f981917e16`입니다. 마지막 커밋은 테스트에서 확인하는
Native 셀 속성·셀 영역 무효화의 위임 대상을 실제 호출과 맞췄습니다.

## 원 PR과 관련 검증

| 원 PR | 검토 초점 |
| --- | --- |
| [#9754](../../archives/pr_9754_review.md) | 중첩 표·글상자 표 ByPath API와 기존 Native 셀 편집의 무효화·실행 취소 보존 |
| [#9851](../../archives/pr_9851_review.md) | 부동 수식의 표시 층, 사각형 어울림과 본문 시작점 |
| [#9852](../../archives/pr_9852_review.md) | 같은 층 도형 이동, 다른 층의 순위 보존과 Studio 실행 취소·다시 실행 |
| [#9853](../../archives/pr_9853_review.md) | 음수 위치 이동 및 HWP·HWPX 재저장 |
| [#9854](../../archives/pr_9854_review.md) | 동일 행간 다시 적용과 저장 글줄 위치 |
| [#9856](../../archives/pr_9856_review.md) | HWPX 변환·도형 묶기와 앵커 쪽 |
| [#9857](../../archives/pr_9857_review.md) | 32비트 순위 경계에서 이동과 재저장 |
| [#9872](../../archives/pr_9872_review.md) | Native HWP의 머리말·꼬리말 필드 저장 |
| [#9876](../../archives/pr_9876_review.md) | 바탕쪽의 현재 쪽·전체 쪽 수·파일 이름 필드 재열기 |

- [원본·PDF 입력 목록과 SHA-256](claim-inputs.json) · [데스크톱 한컴 Print 판독](claim-print-provenance.json) · [새 MCP 출력 영수증](additional-print-receipts.json)
- [35개 조건의 쪽별 점수 대조](claim-pages.tsv) · [devel·후보의 원본 TSV 목록과 SHA-256](claim-tsv-files.json) · [원 PR 댓글에 사용할 review·overlay와 판정값](original-review-image-index.json)
- [같은 조건의 #9856 원 head 대조](9856/same-condition-original-head.tsv) · [새 WASM으로 실제 편집·재저장한 결과](reopened-claim-edits.json)
- [Studio에서 수신한 WASM 해시와 실제 화면 출력 경로](studio/backend-verification.json) · [보호문서 전쪽 판정](protected-validation.json)

한컴 2020 `11.0.0.9172`와 2024 `13.0.0.4225`의 Hancom PDF Print `1.3.0.550`를
기준으로 했습니다. raw 실루엣은 96dpi의 내용 픽셀에 2px 이웃 허용 범위를 적용한 보조값입니다.
원 test·PDF가 같은 쪽인지, 줄과 표·개체가 실제로 보존되는지는 쪽별 review·overlay에서 확인했습니다.
