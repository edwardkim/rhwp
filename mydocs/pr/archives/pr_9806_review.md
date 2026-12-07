# PR #9806 검토 — 이월 표·그림과 저장 글줄의 한컴 인쇄 일치 보정

## 검토 결과

planet6897의 원 PR 네 건을 같은 누적 브랜치에서 검사했다. 표 사이의 저장 간격, 이월한 표 밑 여백,
인라인 그림의 줄 위치, 첫 쪽 제목과 둘째 쪽 표의 분리를 확인했다. 공개 원본의 남은 줄·글리프·그림
차이는 메인터너가 보정했다. [원 PR별 검토](https://github.com/edwardkim/rhwp/pull/9806) · [#9687](pr_9687_review.md) · [#9708](pr_9708_review.md) · [#9730](pr_9730_review.md) · [#9751](pr_9751_review.md)

## 검증

- 코드 CI는 제출 head `9a581e7822f00bbfe7b47a0b1266f9b8aba8e4de`에서 통과했다. 검토 시점의 PR 검사는 성공 34개, 조건부 생략 5개였다. [코드 CI](https://github.com/edwardkim/rhwp/actions/runs/47091693061)
- 최소 글꼴 환경의 macOS 전체 회귀 14,448건과 Native Skia 4,232건이 통과했다. Clippy와 workspace 빌드도 통과했다.
- 데스크톱 한컴 2020·2024 Hancom PDF Print로 Native와 fresh WASM의 각 15개 조건 331쪽을 비교했다. 최저 98.06%, 98% 미만·누락·쪽수 차이 0쪽이다. [증적 인덱스](../assets/planet6897_20261203/final/case-evidence.json)
- 보호문서 23개 조건의 Native 2,023쪽과 fresh WASM 2,023쪽 모두 기존 점수를 유지했다. [보호문서 결과](../assets/planet6897_20261203/final/protected-validation.json)
- 리베이스로 반영된 #9788 표본 두 파일의 1쪽은 동일 환경에서 devel과 후보 PNG SHA-256이 일치했다. [리베이스 검증](../assets/planet6897_20261203/final/incoming-9788-preservation.json)

## 남은 병합 조건

검토 문서와 오늘할일을 추가한 제출 head의 CI 성공을 확인한 뒤 병합한다. 병합 후 원 PR 네 건과
관련 이슈 #9673, #9698, #9709, #8651의 처리 상태를 확인하고 각 원 PR의 검토 쪽을 댓글에 연결한다.
