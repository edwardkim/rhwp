# PR #10366 리뷰 — 렌더링 재생 자원과 비용 개선

## 최종 판정

**승인.** 캐시 키 생성과 조회, Native·SVG·Canvas 재생에 드는 반복 작업을 줄였고 실제 공개 입력의 출력을 보존했다.

## 접수와 체리픽

- [원 PR #10366](https://github.com/edwardkim/rhwp/pull/10366) · 작성자 `seo-rii` · 검토 head `b80736852fc7e4fe41d7f39eaee5603f0b069913`.
- 통합 순서 1번. 선행 [#10355](https://github.com/edwardkim/rhwp/pull/10355)는 [#10364](https://github.com/edwardkim/rhwp/pull/10364)로 이미 병합됐다. 원 브랜치는 적층 때문에 GitHub 병합 충돌 상태였다. 아직 반영되지 않은 8개 커밋은 고정한 devel 위에서 충돌 없이 적용했다. 마지막 적용 SHA는 `c46bd4c0cc`이다.
- [#10262](https://github.com/edwardkim/rhwp/issues/10262)의 캐시·재생 비용 개선을 반영한다. 장기 범위인 [#536](https://github.com/edwardkim/rhwp/issues/536)과 [#8701](https://github.com/edwardkim/rhwp/issues/8701)을 참조한다.

## 변경과 검증

LRU를 슬롯 연결로 갱신하고, 변하지 않은 그림과 글리프의 내용 키를 다시 계산하던 작업을 줄였다. TTC 원본 바이트와 기본 시스템 글꼴 목록을 공유한다. 페이지 가시성과 재생 평면, 셰이핑 Face를 재사용하고 색 JPEG를 필요한 시점에 RGBA로 변환한다. 캐시 적중·무효화·레이어 순서 계약을 확인했다. 원 PR이 기록한 키 비교·해시 바이트·트리 방문 횟수는 결정적 작업량 지표다. 이 Mac에서 하드웨어 시간 개선율은 별도로 측정하지 않았다.

| 문서 | 쪽수 | Native 후보 최저 | fresh WASM 후보 최저 | 두 경로에서 변경된 PNG |
| --- | ---: | ---: | ---: | ---: |
| 방송위원회 회의 결과 | 2 | 99.96% | 99.85% | 0 |
| 국립수산과학원 기후 자료 | 4 | 99.97% | 99.97% | 0 |
| 서울 남부 서식 | 3 | 99.99% | 99.99% | 0 |
| 서울 서부 위임 전결 규정 | 6 | 99.86% | 99.86% | 0 |

공개 문서 4종의 데스크톱 한글 2020 Hancom PDF Print와 96dpi raw 실루엣을 대조했다. 각 백엔드 15쪽 모두 같은 Mac의 devel과 후보의 PNG 해시가 같고 원 PR의 제출값보다 낮은 쪽이 없다. 서울 서부는 같은 Mac에서 로컬 글꼴을 공급한 결과다. [제출 전쪽 TSV 대조](../assets/integration_10366_10369_20261215/claim-pages.tsv) · [입력과 빌드 출처](../assets/integration_10366_10369_20261215/validation.json)

이 Mac에서 Native SVG 15쪽과 편람 383쪽을 포함한 Direct PDF 5개, 총 398쪽의 파일 바이트가 기준판과 후보에서 같았다. [보호 문서 전쪽 대조](../assets/integration_10366_10369_20261215/protected-page-comparison.tsv)

## 대표 증적

원 PR 본문에서 최저값을 제시한 쪽을 같은 출력 경로에서 확인했다.

| 문서와 쪽 | 경로 | 결과 |
| --- | --- | --- |
| 방송위원회 회의 결과 2쪽 | native | [review](../assets/integration_10366_10369_20261215/10366/kmcc/native/review-002.png) · [overlay](../assets/integration_10366_10369_20261215/10366/kmcc/native/overlay-002.png) |
| 방송위원회 회의 결과 1쪽 | wasm | [review](../assets/integration_10366_10369_20261215/10366/kmcc/wasm/review-001.png) · [overlay](../assets/integration_10366_10369_20261215/10366/kmcc/wasm/overlay-001.png) |
| 국립수산과학원 기후 자료 4쪽 | native | [review](../assets/integration_10366_10369_20261215/10366/nifs/native/review-004.png) · [overlay](../assets/integration_10366_10369_20261215/10366/nifs/native/overlay-004.png) |
| 국립수산과학원 기후 자료 2쪽 | wasm | [review](../assets/integration_10366_10369_20261215/10366/nifs/wasm/review-002.png) · [overlay](../assets/integration_10366_10369_20261215/10366/nifs/wasm/overlay-002.png) |
| 서울 남부 서식 3쪽 | native | [review](../assets/integration_10366_10369_20261215/10366/south/native/review-003.png) · [overlay](../assets/integration_10366_10369_20261215/10366/south/native/overlay-003.png) |
| 서울 남부 서식 3쪽 | wasm | [review](../assets/integration_10366_10369_20261215/10366/south/wasm/review-003.png) · [overlay](../assets/integration_10366_10369_20261215/10366/south/wasm/overlay-003.png) |

| 문서와 쪽 | Native | fresh WASM |
| --- | --- | --- |
| 서울 서부 1쪽 | [review](../assets/integration_10366_10369_20261215/10366/west/native/review-001.png) · [overlay](../assets/integration_10366_10369_20261215/10366/west/native/overlay-001.png) | [review](../assets/integration_10366_10369_20261215/10366/west/wasm/review-001.png) · [overlay](../assets/integration_10366_10369_20261215/10366/west/wasm/overlay-001.png) |
| 서울 서부 2쪽 | [review](../assets/integration_10366_10369_20261215/10366/west/native/review-002.png) · [overlay](../assets/integration_10366_10369_20261215/10366/west/native/overlay-002.png) | [review](../assets/integration_10366_10369_20261215/10366/west/wasm/review-002.png) · [overlay](../assets/integration_10366_10369_20261215/10366/west/wasm/overlay-002.png) |

공통 검증의 기준판은 `39de0c7a465e065ccd130d130c8f7fa106e7e8f0`이다.

## 리베이스로 반영한 기능 검증

[#10372](https://github.com/edwardkim/rhwp/pull/10372)에서 #10238을 먼저 반영했다. 기존 통합 후보 #10373의 나머지 12개 커밋을 `39de0c7a465e065ccd130d130c8f7fa106e7e8f0` 위로 충돌 없이 옮겼다. 새 코드 후보는 `2220004e28ccb983ef35d78676e65f5716bb62ae`이다. 최신 devel의 뒤이은 문서 이동과 오늘할일 변경도 병합 시뮬레이션에서 확인했다.

## Merge 후 contributor PR comment 계획

병합 SHA에 고정한 Native와 fresh WASM의 원본 PNG·한컴 Print 비교·오버레이를 게시한다. 방송위원회 2·1쪽, 국립수산과학원 4·2쪽, 서울 남부 3쪽, 서울 서부 1·2쪽을 원 PR의 출력 경로와 대조해 첨부한다. 두 경로 전쪽 대조와 Native SVG·Direct PDF 보존 결과를 포함한다. [Visual Sweep 가이드](../../manual/verification/visual_sweep_guide.md#github-merge-comment)

새 devel의 그림 밑줄 재현본 4종 10쪽과 #10366의 공개 문서 4종 15쪽을 두 백엔드로 각각 출력했다. 기준판과 후보의 PNG 및 점수가 총 50개 쪽·출력 경로에서 같았다. Studio가 최종 WASM을 로드하고 CanvasKit으로 공고문 1쪽을 그린 것도 확인했다. [리베이스 후 쪽별 대조](../assets/integration_10366_10369_20261215/claim-pages.tsv) · [CanvasKit 입찰 공고문 1쪽](../assets/integration_10366_10369_20261215/10372/gne/studio-canvaskit-page-001.png)

최소 글꼴 환경의 전체 회귀 15,238건과 Native Skia 4,280건이 통과했다. 보호문서 24종의 5,264개 쪽·출력 경로 조합에서 공식 하한 미달, 기준판 대비 하락 및 누락은 모두 없었다. [검증과 출처](../assets/integration_10366_10369_20261215/validation.json) · [보호문서 판정](../assets/integration_10366_10369_20261215/protected-verdict.json)

[통합 PR #10376](https://github.com/edwardkim/rhwp/pull/10376)의 [검토 기록](pr_10376_review.md)에서 정확한 코드 후보의 CI와 후속 범위를 확인할 수 있다.
