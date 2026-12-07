# 표 조판·필드 저장 통합 검토

정책 기준은 `14b9250ea9a03b805cba67c16637f710bbbb851a`입니다. 제품 출력은
`51b25a0403a6124e1ed4277e52f8ad668738ac4d`에서 검증했습니다. 다음 커밋
`99f527126f`에서는 같은 브라우저 검사를 독립 E2E 파일로 이동했습니다.

| 원 PR | 개별 검토 | 핵심 검증 |
| --- | --- | --- |
| #9900 | [0254 조판](../../archives/pr_9900_review.md) | 32쪽 전쪽, 표·차트·중첩 표 |
| #9901 | [HWP 차트 복사](../../archives/pr_9901_review.md) | 원본·복사본의 값과 저장 참조 |
| #9902 | [HWPX 그림 저장](../../archives/pr_9902_review.md) | 두 그림 바이트와 원 차트 보존 |
| #9903 | [누름틀 안내문·메모](../../archives/pr_9903_review.md) | 키워드와 앞뒤 공백 보존 |
| #9904 | [주소와 책갈피](../../archives/pr_9904_review.md) | 두 PDF 경로의 링크 주석과 Studio 클릭 |
| #9905 | [영문 줄나눔](../../archives/pr_9905_review.md) | 문단 모양의 세 단위와 재개방 |
| #9907 | [메모·링크 범위](../../archives/pr_9907_review.md) | 두 방향으로 엇갈린 필드와 정상 중첩 |
| #9908 | [한컴 2024 저장 배치](../../archives/pr_9908_review.md) | 66쪽 전쪽 및 24쪽 긴 줄표 뒤 전진폭 |

- [원 커밋과 체리픽 대응표](cherry-picks.json)
- [원본·독립 PDF·글꼴 공급·렌더러 SHA-256](evidence-index.json)
- [원 PR 제출과 동일 조건 재측정의 쪽별 비교](claim-comparison.json) 및 [동일 기준 래스터 확인](claim-raw-identity.json)
- [구버전 입력의 반복 저장 결과](legacy-repeat-save.json), [PDF 목적지](bookmark-print-destinations.json)
- [보호 문서 전쪽 대조](protected-page-comparison.tsv) 및 [검사 요약](protected-validation.json)
- [실제 Chrome Canvas2D·CanvasKit software 실행](studio-consumers.json)

대표 review와 overlay는 전쪽 TSV를 계산한 PNG로 만들었습니다.
Desktop 한컴 2020·2024의 Hancom PDF Print를 독립 기준으로 사용했습니다.
