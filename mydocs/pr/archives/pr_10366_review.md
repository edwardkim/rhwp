# PR #10366 리뷰 — 렌더링 재생 자원과 비용 개선

## 최종 판정

**승인.** 캐시 키 생성과 조회, Native·SVG·Canvas 재생에 드는 반복 작업을 줄였고 실제 공개 입력의 출력을 보존했다.

## 접수와 체리픽

- [원 PR #10366](https://github.com/edwardkim/rhwp/pull/10366) · 작성자 `seo-rii` · 검토 head `b80736852fc7e4fe41d7f39eaee5603f0b069913`.
- 통합 순서 2번. 선행 [#10355](https://github.com/edwardkim/rhwp/pull/10355)는 [#10364](https://github.com/edwardkim/rhwp/pull/10364)로 이미 병합됐다. 원 브랜치는 적층 때문에 GitHub 병합 충돌 상태였다. 아직 반영되지 않은 8개 커밋은 고정한 devel 위에서 충돌 없이 적용했다. 마지막 적용 SHA는 `32569df86cacdf063d87f96ec8128188109b907c`이다.
- [#10262](https://github.com/edwardkim/rhwp/issues/10262)의 캐시·재생 비용 개선을 반영한다. 장기 범위인 [#536](https://github.com/edwardkim/rhwp/issues/536)과 [#8701](https://github.com/edwardkim/rhwp/issues/8701)을 참조한다.

## 변경과 검증

LRU를 슬롯 연결로 갱신하고, 변하지 않은 그림과 글리프의 내용 키를 다시 계산하던 작업을 줄였다. TTC 원본 바이트와 기본 시스템 글꼴 목록을 공유한다. 페이지 가시성과 재생 평면, 셰이핑 Face를 재사용하고 색 JPEG를 필요한 시점에 RGBA로 변환한다. 캐시 적중·무효화·레이어 순서 계약을 확인했다. 원 PR이 기록한 키 비교·해시 바이트·트리 방문 횟수는 결정적 작업량 지표다. 이 Mac에서 하드웨어 시간 개선율은 별도로 측정하지 않았다.

| 문서 | 쪽수 | Native 후보 최저 | fresh WASM 후보 최저 | 두 경로에서 변경된 PNG |
| --- | ---: | ---: | ---: | ---: |
| 방송위원회 회의 결과 | 2 | 99.96% | 99.85% | 0 |
| 국립수산과학원 기후 자료 | 4 | 99.97% | 99.97% | 0 |
| 서울 남부 서식 | 3 | 99.99% | 99.99% | 0 |
| 서울 서부 위임 전결 규정 | 6 | 99.86% | 99.86% | 0 |

공개 문서 4종의 데스크톱 한글 2020 Hancom PDF Print와 96dpi raw 실루엣을 대조했다. 각 백엔드 15쪽 모두 같은 Mac의 devel과 후보의 PNG 해시가 같고 원 PR의 제출값보다 낮은 쪽이 없다. 서울 서부는 같은 Mac에서 로컬 글꼴을 공급한 결과다. [제출 전쪽 TSV 대조](../assets/integration_10238_10366_20261215/submitted-page-comparison.tsv) · [입력과 빌드 출처](../assets/integration_10238_10366_20261215/provenance.json)

이 Mac에서 Native SVG 15쪽과 편람 383쪽을 포함한 Direct PDF 5개, 총 398쪽의 파일 바이트가 기준판과 후보에서 같았다. Studio Canvas2D의 서울 서부 1쪽도 편집 커서 표시를 숨겨 대조한 결과 변경 픽셀이 0개다. [Studio 화면 대조](../assets/integration_10238_10366_20261215/studio-comparison.json) · [보호 문서 전쪽 대조](../assets/integration_10238_10366_20261215/protected-pages.tsv)

## 대표 증적

| 문서와 쪽 | Native | fresh WASM |
| --- | --- | --- |
| 서울 서부 1쪽 | [review](../assets/integration_10238_10366_20261215/10366/west/native/review-001.png) · [overlay](../assets/integration_10238_10366_20261215/10366/west/native/overlay-001.png) | [review](../assets/integration_10238_10366_20261215/10366/west/wasm/review-001.png) · [overlay](../assets/integration_10238_10366_20261215/10366/west/wasm/overlay-001.png) |
| 서울 서부 2쪽 | [review](../assets/integration_10238_10366_20261215/10366/west/native/review-002.png) · [overlay](../assets/integration_10238_10366_20261215/10366/west/native/overlay-002.png) | [review](../assets/integration_10238_10366_20261215/10366/west/wasm/review-002.png) · [overlay](../assets/integration_10238_10366_20261215/10366/west/wasm/overlay-002.png) |

공통 검증의 기준판은 `781ba14247e8e0a54d9961d6d716b13ff412e651`이다.

## 통합 후보 검증

검증한 코드 커밋은 `b74f97bcbb43ffd2effc203aa1aa0fb465187114`이다. 최소 글꼴 환경에서 release-test 15,236건과 Native Skia 4,278건이 통과했다. Studio는 2,934건 통과, 2건 건너뜀이다.
최종 코드의 Native와 fresh WASM을 다시 빌드해 원 PR 주장 문서와 대조군 총 50개 쪽·경로 조합의 PNG 및 TSV가 앞선 후보에서 그대로 유지됨을 확인했다. 보호 문서 5,264개 쪽·경로의 판정은 주석 가져오기 코드가 실행되지 않는 원본 열기·출력 경로의 기존 결과를 사용했다.
[검증 결과와 빌드 출처](../assets/integration_10238_10366_20261215/validation.json) · [최종 후보 출력 보존](../assets/integration_10238_10366_20261215/final-claims-preservation.json)
