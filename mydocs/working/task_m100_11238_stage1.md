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

## 5. 진행 기록과 판정 (2026-12-31)

### Z1 기준 실측 (CDP e2e, 편람 383쪽, canvas2d)

열기 직후 7회 이동(인접 왕복 4 + 먼 쪽 왕복 3): 적중 2/조회 8, 축출 0·rejected 0,
예산 사용 8.9M/40M px — **예산은 원인이 아님**(계획 가설 ✓).

### Z2 원인 분해 — 세 겹으로 확정

1. **초기 리소스 세대 전진(1회성)**: 같은 쪽 기준 lookupKey 요동은 단 1건 —
   열기 직후 digest·`revision:1→3`·`resources:1→3`이 편집 없이 전진
   (`invalidateDocument`가 revision·resourceGeneration을 함께 올림). 그 전에
   저장·표시된 모든 키가 무효化돼 초반 재방문이 전부 miss. 5초 안정화+워밍업
   왕복 후에는 재현되지 않음.
2. **안정기 인접·복귀 축은 건강**: 안정화 후 재실측에서 인접 왕복은 DOM 유지
   (캐시 불요) 또는 적중, 먼 쪽에서 돌아오기(192→1)는 적중 2 — put/take가
   entryCount·cachedPixels 대칭으로 정확히 작동.
3. **그림 쪽 미완성 보호가 유일한 잔여 miss**: 1→192(재)만 반복 miss.
   entryCount 추적으로 192가 detach 시 put 탈락임을 확정, 분기 특정 결과
   overlay 무결·dataset 키 존재 상태에서 `reRenderJobs`(그림 decode 후속
   재그리기, page-renderer.ts:1180대) 보류가 원인. **2.5초 머문 뒤 떠나면
   put 성공(entryDelta +1)** — 즉 "도착 직후 떠나는 그림 쪽"의 시간 경계다.

### 판정 — 계획 §3 종료 조항 적용

탈락은 결함이 아니라 **미완성 화면(그림 미합성)을 캐시하지 않는 보호 장치**다.
이를 우회하는 put은 재방문 시 그림 빠진 쪽을 보여줄 위험(출력 정확성 훼손)이
있어, 조판·출력 안전 원칙상 이번 라운드의 "최소 개선 1건"으로 부적합하다.
안정기의 재방문 재사용은 이미 쪽 단위로 올바르게 작동함을 실측으로 확인했으므로,
계획 §3의 조항("이미 충분히 적중이면 실측 기록으로 종료")에 따라 **코드 변경 없이
실측·판정 기록으로 종료**한다. 후속 후보 2건을 남긴다:

- (후속 a) 초기 리소스 세대 전진의 쪽 단위화 — `invalidateDocument` 전역 전진
  대신 리소스가 실제로 바꾼 쪽만 `consumeScreenPageChanges`류 경로로 무효화.
  이미 쪽 단위 장치(pageKeys·deletePage)가 있어 접목 지점은 명확하나, 리소스→쪽
  매핑 산출이 필요해 별도 라운드 규모다.
- (후속 b) 그림 decode 완료(finish) 시점의 지연 put — detach된 완성본을 그때
  캐시에 넣는 설계. canvas 소유권이 pool로 반환된 뒤라 수명 설계가 필요하다.

증적: e2e 스크립트 4종(z1·z2·z2c·z2e)과 보고서를 `output/pr-review/11238/`에 보존.

## 6. 후속 ⓐ 구현계획 — 초기 글꼴 리소스 전진의 쪽 단위화 (2026-12-31 승인 선택)

정찰 보완: 그림은 이미 쪽 단위 이벤트(`document-page-invalidated` →
`refreshInvalidatedPageForMutation`)가 있고, 전역 무효화의 진원은 **지연 글꼴 도착의
`refreshFontResources()`**(canvas-view.ts:474) → `selectNextDocumentRevision(true)` →
`invalidateDocument`(revision·resources 동시 전진) → decisionKey 교체다. 한편 WASM
`screen_page_changes`(document_core/mod.rs:566)는 쪽별 세대 원장이라, 글꼴 재조판이
쪽 세대를 **쪽 단위로** 올린다면 기존 `consumeScreenPageChanges` 장치에 접목할 수 있다
(현재는 `previous.fonts !== canvasMetricFontGeneration` 가드가 글꼴 경로를 전역으로
밀어낸다).

| 단계 | 내용 | 산출 |
| --- | --- | --- |
| V1 | **분기 실측**: e2e로 열기 revision 토큰을 저장하고, 지연 글꼴 공급 완료 후 `getScreenPageChanges(token)` delta가 full인지 쪽 목록인지 확인. 두 차례 세대 전진 각각의 발화 이벤트(eventBus 구독 로깅)와 documentGeneration·canvasMetricFontGeneration 변화를 기록 | 판정 기록 |
| V2 | **조건부 구현**: delta가 쪽 단위면 — 글꼴 refresh 경로에서 전역 invalidate 대신 ① rendererSession에 키 보존형 리소스 전진(identity에서 resources 성분을 쪽 무효화와 분리) ② fonts 가드를 "delta 소비 + 변경 쪽 pageKeys 갱신·deletePage·재그리기"로 완화. **delta가 full이면 중단·재승인**(WASM 글꼴 재조판의 쪽 세대 정밀화가 선행 과제로, 범위가 Rust로 확대) | 커밋 |
| V3 | **반례**: 글꼴로 실제 변한 쪽은 반드시 재그리기(픽셀 변화 검증), 미변경 쪽은 재사용 시 픽셀 동일 | 테스트 |
| V4 | **효과 재실측**: Z1 시나리오를 워밍업 없이 재실행 — 초기 재방문 miss 소멸(적중 2→6 수준) 기대. tsc·npm test·e2e 게이트 | 전후 비교표 |

중단 조건: V1에서 delta full(쪽 단위 불성립), V3 반례 실패(변한 쪽 재사용), 기존
테스트 회귀. 비범위: 그림 경로(이미 쪽 단위), 후속 ⓑ(지연 put), WASM 쪽 세대 변경.

## 7. 후속 ⓐ 진행 기록 — V2′ 선회와 완료 (2026-12-31)

**V1 분기 실측**: 글꼴 도착 전후 `getScreenPageChanges` delta가 **full**(baseline 전진)
— 원안 V2의 중단 조건 성립. 동시에 더 좋은 사실 발견: 이 흐름에서 WASM의
`documentGeneration`(2)·`canvasMetricFontGeneration`(0)은 **불변** — 화면이 달라질
이유가 없는데 TS `rendererSession`의 revision·resources 카운터만 올라 키를 깨뜨렸다.
→ **V2′(TS 전용, WASM 비접촉) 선회를 승인받음**.

**V2′ 구현** `e2f9c69613`: `canPreserveScreenKeys` — decisionKey 교체가
revision·resources 성분만의 차이이고 화면 결정 인자(문서·글꼴 세대, 배율, DPR,
뷰포트, backend·profile·mode·digest)가 전부 불변이며 **모든 활성 표면이 완성 상태**
(keepScreen과 동일한 물리 가드 — 미완성 그림 decode·CanvasKit 준비 중 제외)일 때만
screenRevision·LRU를 보존한다.

**검증**:
- 효과(워밍업 없는 Z1 재실행): 7이동 재그리기 **5→3회** — 인접 왕복 재그리기 0,
  잔여는 192쪽 첫 방문(정당)과 그림 미완성 보호(§5 판정 유지)뿐.
- 픽셀 동일성: 재사용 표면 = 강제 재그리기(배율 왕복) 결과와 SHA-256 일치.
  (첫 시도 FAIL은 그림 재렌더 완료 전 digest를 찍은 측정 결함 — 소화 대기 후
  `firstEqual: true`까지 확인.)
- 반례: 배율 변경은 보존 거부·재그리기 발생·픽셀 상이. 문서·글꼴 세대는 가드 구성상
  + 기존 suite(issue-10356 경계 15종)로 보호.
- 회귀: 최초 전체 실행에서 issue-10356의 `image` 경계(미완성 표면 → 전체 갱신 계약)
  1건 실패 — 보존 조건에 표면 완성 가드를 추가해 **계약을 존중**하는 쪽으로 교정,
  3,141/3,141 통과. 기존 계약이 결함을 잡아 준 사례로 기록한다.
