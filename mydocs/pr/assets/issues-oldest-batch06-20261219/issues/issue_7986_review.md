# 이슈 #7986 검토 — 페이지 렌더 캐시 수명 API

## 신고 및 재현

[원 이슈 #7986](https://github.com/edwardkim/rhwp/issues/7986)

최신 기준의 WASM 선형 메모리는 205쪽 문서 왕복에서 약 212.88MiB로 신고의 571MB는 재현하지 못했지만 공개적인 페이지별 캐시 회수 API가 없었다.

## 보정

Document 및 Viewer에 쪽별 회수, 전체 회수, 보존 쪽 수 제한을 제공한다. 기존 LRU와 메모리 예산, 문서 세대와 출력 동일성을 유지한다.

## 회귀 검사

`issue_10269_page_cache,issue_10269_page_generations`

## 최종 검증

**신고 재현 및 수정 검증 통과**. 통합 병합 후 종료 대상이다.

[fresh WASM 실제 캐시 호출](../issue7986-wasm-cache-probe.json): 205쪽 문서에서 선택한 5쪽을 20회 왕복하여 기본과 2쪽 제한·쪽별 회수의 SVG SHA-256 모두 일치, 전체 캐시 회수 뒤 205쪽 유지. 두 경로의 WASM 선형 메모리는 212.88MiB였고, 선형 메모리 축소를 성능 효과로 기록하지 않는다.


공통 회귀: 최소 글꼴 release-test 15,605/15,605 통과, 실패 0, 43 skipped. [공통 공개 웹폰트 검증](../contributor-gate.json).
