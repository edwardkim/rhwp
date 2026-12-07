# turbobit 기여 7건 통합 검증

고정 기준은 `ca27cfa3a9faaed2829e69e8178f4fe43239fe2a`, 메인터너 보정을 포함한 검증 코드 커밋은 `b12c034fd2672ab42ad126d146db52b31b2045f1`이다. 아래 표에서 원 PR이 주장한 현상을 재현한 문서와 결과를 확인할 수 있다.

| 원 PR | 검증한 동작 | 결과 기록 |
| --- | --- | --- |
| [#9733](../../archives/pr_9733_review.md) | 명시된 셀만 변경하고 잘못된 폼 요청 45가지 거절 | [브라우저 편집·저장](pr-9733/browser.json) |
| [#9740](../../archives/pr_9740_review.md) | 뒤 구역의 머리말·꼬리말 편집 화면에 전역 3쪽 본문 표시 | [구역과 쪽, 재열기](pr-9740/browser.json) |
| [#9742](../../archives/pr_9742_review.md) | 이전 Canvas 폭 응답 거절, 최신 실측값 적용 | [Chrome·WebKit 실행값](browser-api/9742/browser-results.json) |
| [#9745](../../archives/pr_9745_review.md) | 갱신 직후 연결선의 끝점과 저장된 제어점 유지 | [기준·원 PR·후보 전쪽 비교](pr-9745/comparison.tsv) · [Studio 화면](pr-9745/studio/results.json) |
| [#9746](../../archives/pr_9746_review.md) | 본문·표의 그림 잠금 조회, 변경, 두 번 저장 | [형식·주소별 결과](browser-api/9746/browser-results.json) |
| [#9753](../../archives/pr_9753_review.md) | 그림을 교체한 문서의 원본 치수·자르기 영역·그림자 보존 | [기준·원 PR·후보 전쪽 비교](pr-9753/comparison.tsv) · [Studio 화면](pr-9753/studio/results.json) |
| [#9757](../../archives/pr_9757_review.md) | 확대와 스크롤 후 표시할 쪽 결정 및 작업 큐 보존 | [32쪽 브라우저에서 1,000회 이동](browser-api/9757/browser-results.json) |

연결선은 꺾은선과 곡선을 각각 HWP·HWPX로 저장한 뒤 한컴 2020 Hancom PDF와 비교했다. 두 출력 경로 모두 꺾은선은 70.57%에서 100.00%, 곡선은 77.48%에서 100.00%로 올랐다. 그림 교체 문서의 2쪽은 62.31~62.34%에서 두 저장 형식과 두 출력 경로 모두 100.00%가 됐다. 각 표의 값은 96 DPI 인쇄 출력의 2px 이웃 raw 실루엣이다. 개별 리뷰에는 같은 쪽의 원본 PNG, PDF, review, overlay와 실제 Studio 화면이 있다.

## 보호문서

23개 문서의 Native 2,023쪽과 fresh WASM 2,023쪽을 같은 한컴 기준 PDF와 해당 문서에 지정된 글꼴 공급으로 재검증했다. 4,046개 공식 표시값이 모두 기존 하한과 같았고 누락된 쪽은 없었다. [페이지별 기준·후보 TSV](protected-comparison.tsv)

최소 글꼴 환경의 전체 Rust 회귀 14,407건과 Studio 단위 테스트 2,841건이 통과했다. macOS에서 다시 빌드한 Native 및 로컬 fresh WASM의 해시와 검사별 결과를 확인할 수 있다. [통합 검증 기록](validation.json)
