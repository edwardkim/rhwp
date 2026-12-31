# #11238 수행계획 — 일반 편집기 쪽 화면 캐시 재방문 적중 (1라운드)

2026-12-31, base `ba1e572b33`(devel 선두). 브랜치 `task/11238-canvas-view-cache`.

## 1. 배경과 정찰 결과

1차 실측은 일반 편집기(canvas-view)의 캐시 경로를 측정하지 않았다(보고서 §6 해석
범위에 명시). 정찰로 확인한 현재 구조:

- `page-surface-lru.ts`(186줄): DOM 무관 LRU 원장. **원인별 통계가 이미 있다**
  (hits/misses/evictions/rejected/invalidations) — Native(#11205 X1)와 달리 계측
  신설이 불필요하고, `canvas-view.getPageSurfaceCacheDiagnostics()`로 공개돼 있다.
- 예산: 픽셀 40M(`DEFAULT_RETAINED_SURFACE_PIXEL_BUDGET`), active·승인 작업 예약을
  뺀 headroom만 캐시가 쓴다. 편람 쪽 ~0.75M px이므로 수십 쪽 보관 가능 — 예산보다
  **키 요동·put 경로 누락**이 유력 가설이다.
- lookupKey = identity|page|geometry|backend|profile|scale|layers 합성
  (canvas-view.ts:1503). identity는 screenRevision pageKeys → surfaceKey →
  rendererDecisionKey → digest|generation 폴백 사슬이라 요동 지점이 여럿이다.
- 소비: detach 시 `put`(:828), attach/조회 시 `hasLookup`·takeLookup(:905 등).

## 2. 단계

| 단계 | 내용 | 산출 |
| --- | --- | --- |
| Z1 | **기준 실측**: CDP e2e로 일반 편집기에서 편람 로드 → 시나리오(인접 왕복 1→2→1, 먼 쪽 왕복 1→192→1, 연속 스크롤 통과 후 복귀)를 돌리며 요청별 diagnostics 증가량과 재그리기 수(렌더러 호출 계측)를 기록. 기준 TSV 고정 | 기준 수치 |
| Z2 | **원인 분해**: 미적중을 (a) 예산 축출(evictions), (b) lookupKey 요동 — 같은 쪽의 연속 descriptor를 덤프해 어느 성분(identity/scale/layers)이 바뀌는지, (c) put 미도달(detach 외 폐기 경로)로 귀속 | 판정 기록 |
| Z3 | **최소 개선 1건**: Z2 판정에 따름. 지배 원인이 계획 가설(키 요동·put 누락) 밖이면 중단하고 재승인 | 커밋 |
| Z4 | **검증**: 재사용 쪽 픽셀 동일성(재사용 vs 강제 재그리기 비교), 시나리오 전후 적중·재그리기 비교, 반례(편집·배율 변경 후 미재사용) | 전후 비교표 |
| Z5 | 게이트(rhwp-studio 범위): tsc·npm test·e2e | 게이트 로그 |

## 3. 검증 기준

출력 불변(픽셀 동일성)이 필수 증거. 효과는 Z1 기준 대비 재방문 재그리기 감소로
판정하되, Z2에서 "이미 충분히 적중"으로 드러나면 그 실측 자체를 성과로 기록하고
개선 없이 종료한다(측정이 정직한 결론이다). 반례: 편집(generation 변화)·배율 변경
(scale 성분) 후 낡은 화면 미재사용.

## 4. 비범위

픽셀 예산 기본값 변경(측정만), 부분 조판 경로(#11232), Native(#11205), 렌더 스케줄러
정책, 워커 전송 최적화.
