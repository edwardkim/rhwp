# #11253 수행계획 — rhwp-studio TS 미사용 심볼 정리와 noUnused 상시화 (1라운드)

2026-12-31, base `1144e12cca`(devel 선두). 브랜치 `task/11253-studio-ts-cleanup`.
선행 확인: 열린 PR #11251(기록 전용, 병합 지시 대기)은 merge-tree 무충돌.

## 1. 범위와 단계

| 단계 | 내용 | 검증 |
| --- | --- | --- |
| C1 | tsconfig에 `noUnusedLocals`·`noUnusedParameters` 활성화, 위반 174건 해소. 원칙: 실사용 없는 선언·임포트는 제거, 시그니처 유지가 필요한 매개변수는 `_` 접두, 제거가 동작 질문을 낳는 경우(예: 부수효과 있는 호출 결과) 보존 근거 주석 | 단계별 tsc + 전체 npm test |
| C2 | `console.log` 37곳 분류표 작성 → 디버그 잔재 제거, 의도적 보고 유지(근거 기록) | npm test |
| C3 | TODO/FIXME 3건: 즉시 처리 가능하면 처리, 아니면 이슈화 후 주석에 번호 연결 | — |
| C4 | CDP e2e 스모크(열기·타이핑·쪽 이동·저장)와 게이트(tsc·npm test 전체) | e2e PASS |

## 2. 원칙

- 기계적·컴파일러 검증 가능한 변경만. 동작 변경 의심이 1%라도 있으면 보존하고
  분류표에 사유를 남긴다(정리를 빙자한 동작 변경 금지).
- `input-handler.ts`(111건)는 삭제만 하고 구조 개편은 하지 않는다(별도 캠페인).
- 커밋 단위: C1은 파일 묶음별(최대 파일 분리), 각 커밋 tsc 통과.

## 3. 비범위

ESLint 도입, 미사용 export 전수(knip), 대형 파일 분할, src/dev 프로브, npm/editor·
rhwp-shared 패키지(별도 소유 범위).

## 4. C2 개정 — Studio 로깅 프레임워크 구축 (2026-12-31 작업지시 3건 반영)

작업지시: ① `console.log` 방식은 이번에 제거하고 전역 디버깅 레벨로 출력 수준을
결정한다. ② 체계적인 로깅 프레임워크로 개발자와 사용자의 구분을 확실하게 한다.
③ 정밀한 구간 성능 측정을 위한 stopwatch를 도입해 개발모드 성능 측정의 토대를 만든다.

### 4.1 새 모듈 `src/core/log.ts` (의존성 없는 단일 파일)

- **전역 레벨**: `silent < error < warn < info < debug`.
  결정 우선순위 URL `?rhwp-log=<level>` → `localStorage['rhwp:log-level']` →
  기본값(DEV=`info`, 프로덕션=`warn`, node 테스트=`info`).
  런타임 전환 `window.rhwpLog.setLevel()` 노출(현장 debug 수집용).
- **API**: `log.error/warn/info/debug/table`. 호출 시점에 `console.*`로 전달해
  테스트의 `console.warn` 몽키패치 스파이와 호환. `log.scope('WasmBridge')`로
  `[WasmBridge]` 접두 하위 로거.
- **개발자/사용자 채널 구분 계약**: 콘솔(log.*)은 개발자 전용(한국어 평문 허용,
  i18n 불요). 사용자가 보고 행동해야 하는 메시지는 기존 `ui/toast.ts`(i18n `t()`
  필수)·대화상자가 유일한 경로. 계약을 log.ts 머리 주석에 명문화. 이행 중
  "사용자에게 보였어야 할 console.warn" 발견분은 분류표에 기록만 하고 toast
  승격은 후속 라운드(i18n 카탈로그 동반 필요).
- **stopwatch**: `const sw = stopwatch('initDoc'); sw.lap('폰트 로딩'); sw.stop()`.
  `performance.now()` 기반 lap별 ms+총계를 debug 레벨에 출력하고
  `performance.mark/measure` 연동으로 DevTools 타임라인에 구간 표시.
  레벨이 debug 미만이면 no-op 객체 반환(오버헤드 0). 첫 적용은 main.ts initDoc
  1~9 단계 로그의 lap 대체.

### 4.2 전면 이행과 게이트

- src 전체 `console.*` 335곳(log 37·warn 200·error 73·info/debug/table 25)을
  `log.*`로 치환하고 import 자동 삽입(스크립트+수동 검수). 예외는 log.ts 내부뿐.
- 소스 스캔 테스트 추가: `src/**`의 `console.` 직접 호출 검출 시 실패(재유입 방지).
- 검증: tsc·npm test 전체(스파이 호환 확인)·CDP e2e 스모크(레벨 전환·stopwatch
  출력·토스트 무영향)·사용자 문구 무변경(i18n 카탈로그 비접촉).

## 5. 결과 (2026-12-31)

| 단계 | 결과 | 커밋 |
| --- | --- | --- |
| C1a | input-handler 외 미사용 심볼 66건 정리 + 죽은 코드 소스 정규식 테스트 1건 보정 | e8834f9791 |
| C2a | '영역 영역' 자동 치환 오염 문구 26곳 복원(동작 무변경) | c852c1e95c |
| C2b | 로깅 프레임워크(src/core/log.ts): 전역 레벨·채널 구분 계약·stopwatch. console.* 335곳(62파일) 전면 이행, 소스 스캔 테스트 신설 | 3044d3a1a0 |
| C3 | insert.ts의 /* TODO */를 의도 설명 주석으로 교체 — src TODO/FIXME 0건 | ef0676cd89 |
| C5 | 디버깅 출력 레이어: `?rhwp-dev=1`/`?mode=dev` → lazy chunk(4.3KB 독립 분리, 매개변수 없으면 미로드). log.ts에 onLogEntry 구독 API(게이트 독립 스트림, 구독자 없으면 비용 0)·stopwatch 구독자-활성 조건 추가, CanvasView.debugDiagnostics() 신설. e2e: 패널 표시·전역 info에서 initDoc stopwatch 표시·LRU 진단·닫기·별칭·무매개변수 미표시 전부 PASS, 대표 캡처 output/pr-review/11253/ | (C5 커밋) |
| C4 | tsc 0 · npm test 3,144/3,144 · CDP e2e: 레벨/stopwatch 스모크 PASS, edit-pipeline 49/49, hwpx-direct-save 재오픈 일치 | — |

### 범위 조정

- **input-handler군 미사용 멤버 111건은 이번 라운드에서 제외**: 자동 수술 2회
  실패(쓰기 전용 상태 기계가 sibling 파일과 얽혀 텍스트 절단이 코어 멤버를 침범).
  별도 캠페인(심볼별 선언 삭제→고아 대입처 정리 반복)으로 이관한다.
- 이에 따라 `noUnusedLocals/Parameters` 상시화도 그 캠페인 완료 후로 보류
  (현재 켜면 input-handler 111건으로 빌드가 붉어진다).
- C2는 2026-12-31 작업지시 3건으로 "분류·정리"에서 §4의 프레임워크 구축으로 확대.

### C2b 이행에서 확정한 계약

- log import는 상대 경로 `.ts` 확장자(node ESM strip 모드 요건). 컴파일 CJS
  경로(load-compiled-engine·memo 인라인 tsc)는 `--rewriteRelativeImportExtensions`로
  `.ts` specifier를 `.js`로 재작성.
- 빌드 모드 감지는 `import.meta` 금지(CJS 구문 오류) — Vite가 정적 치환하는
  `process.env.NODE_ENV`를 try/catch로 읽는다.
- 기본 레벨: Vite dev=info, 프로덕션=warn, Vite 밖(node 테스트)=debug
  (이행 전과 같은 전량 출력 — console.debug 캡처 테스트 호환).
- 사용자 문구 무변경: i18n 카탈로그 비접촉(커밋 범위 86파일 중 locales 0).

### 남은 후속

- input-handler 미사용 멤버 111건 캠페인 이슈 등록(승인 대기).
- "사용자에게 보였어야 할 console.warn"의 toast 승격 분류는 후속 라운드
  (이번 이행에서는 발견 즉시 기록 대상 없음 — 전부 개발자 진단으로 판정).

## 6. 검토 — URL 매개변수로 여는 디버깅 출력 레이어 (2026-12-31 지시)

`http://localhost:7700/?lang=ko&mode=dev`처럼 매개변수 지정 시 디버깅 출력
레이어를 표시하는 방식의 검토 기록.

### 현재 기반 (이미 있는 것)

- URL 파라미터 부트스트랩 패턴: `?scrollProbe=1`이 `src/dev/page-scroll-probe`를
  **lazy import**로 로드(파라미터 없으면 로드 0, 코드 스플릿으로 번들 비오염).
  render backend/profile·`?rhwp-log=`(이번 라운드)도 같은 자리에서 해석.
- 표시할 진단 데이터 소스가 이미 구조화돼 있음:
  ① log.* 스트림과 stopwatch 결과(현재 콘솔 전용) ② page-surface-lru 통계
  (hits/misses/evictions/rejected) ③ renderer selection diagnostics
  (decisionKey·renderProfile·fallbackReason) ④ scheduler diagnostics(settle 소비).

### 설계안

- 파라미터: `?rhwp-dev=1` 권장(`rhwp-log`와 짝, 기존 `mode=` 계열 e2e 인자와
  충돌 회피). main.ts 부트스트랩에서 감지 → `import('./dev/debug-layer')`.
- 레이어(우하단 고정 패널, 접기/닫기): log 테일(레벨 필터)·stopwatch 최근 측정
  표·표면 LRU 통계·렌더러 결정·레벨 전환 버튼(window.rhwpLog 연동).
- log.ts 확장 1건 필요: `onLogEntry(listener)` 구독 API — 레이어가 열려 있을
  때만 리스너가 존재하므로 평시 오버헤드 0. stopwatch 결과도 entry로 발행.
- 프로덕션 빌드에도 lazy chunk로 포함 권장(현장 진단 — `window.rhwpLog`와 일관).
  파라미터 없으면 네트워크 요청도 없음.
- i18n 판정: 메뉴에 노출하지 않고 URL로만 진입하는 **개발자 전용 표면** —
  C2 채널 구분 계약상 사용자 UI가 아니므로 한국어 평문 허용, 카탈로그 불요.
  (메뉴 항목으로 승격하는 순간 i18n 요건 발생 — 그때 두 언어 카탈로그 동반.)

### 결정 (2026-12-31 작업지시)

후속 분리 권고였으나 **이번 라운드에 포함**하기로 지시받아 C5로 구현했다.
(아래 원문은 권고 당시 기록으로 보존.)

이번 PR에는 포함하지 않고 **후속 라운드**로 분리한다. 이번 라운드는 이미
정리 66건+오염 복원+프레임워크 이행(86파일)으로 리뷰 단위가 크고, 레이어는
UI 컴포넌트·구독 API·자체 e2e가 붙는 독립 증분이다. 파라미터 이름
`rhwp-dev`만 여기서 예약해 둔다.

## 7. C5 운영 보정 (2026-12-31 작업지시 3건)

실사용 피드백(기본 로딩 콘솔에 stopwatch·전량 출력)으로 확정한 변경:

1. **레이어 레벨 버튼의 localStorage 고정 함정 제거** — 버튼은 세션 한정,
   고정 감지 시 '고정 해제' 버튼 노출. 영구 고정은 `rhwpLog.setLevel(level, true)`
   명시 호출로만. (원인 실측: 사용 탭의 `rhwp:log-level`='debug' 고정)
2. **dev 서버 기본 레벨 info → warn** — 기본 로딩 콘솔은 조용하게.
   §4·§5의 "Vite dev=info" 기록은 이 결정으로 대체된다. Vite 밖(node 테스트)은
   debug 유지(이행 전과 같은 전량 출력, 캡처 테스트 호환).
3. **`?rhwp-dev=0~5` 숫자 다이얼** — 0=silent 1=error 2=warn 3=info 4=debug
   **5=debug+디버깅 레이어**. `rhwp_dev` 언더스코어 표기 허용, `mode=dev`는
   5(레이어)의 별칭. 우선순위: rhwp-dev 다이얼 > rhwp-log 이름 > localStorage >
   기본값. 기존 `rhwp-dev=1`의 "레이어 열기" 의미는 5로 이동(1은 error 레벨).

검증: tsc 0 · npm test 3,150/3,150(다이얼 해석 유닛 추가) · CDP e2e —
다이얼 5/4/2/0·언더스코어·mode=dev·무매개변수, dev 기본 warn, debug 전환 시
stopwatch 출력, 콘솔 오류 0 전부 PASS.

## 8. 전체 diff 코드 리뷰(/code-review high)와 보정 (2026-12-31)

작업지시자의 품질 우려 표명에 따라 PR 전 단계에서 라운드 전체 diff
(1144e12cca..HEAD)에 고강도 리뷰를 실행했다. 발견 4건 전부 타당 판정, 전부 보정:

| # | 지점 | 결함 | 보정 |
| --- | --- | --- | --- |
| 1 | main.ts 레이어 로드 | `?rhwp-dev=5`에서 lazy chunk 로드 실패(재배포 직후 404 등)가 initialize()의 바깥 try에 잡혀 편집기 전체가 'WASM 초기화 실패'로 죽음 | 자체 try/catch로 격리, log.warn만 |
| 2 | compare-debug.ts | 자체 opt-in(?compareDebug=1 등)을 켜도 log.info가 전역 기본 warn에 눌려 무음 — 문서화된 스위치가 비문서화 2차 스위치를 요구 | log.print(게이트 우회 채널)로 전환 |
| 3 | rhwp-dev.ts | help()·search()·goto() 등 명시 호출 출력이 기본 warn에서 전부 무음 | 대화형 출력을 print/printTable로 전환(로드 배너는 info 유지 — 조용한 기본 의도) |
| 4 | 비밀 봉인 e2e 2종 | embed-password-save·ai-settings TC7의 "콘솔에 비밀 없음" 검사가 기본 warn에서 info/debug를 못 봐 봉인이 형해화 | 두 테스트가 레벨을 debug로 올려 전체 스트림 검사 복원 |

- log.ts에 `print`/`printTable` 채널 공식화: "자체 opt-in 스위치를 통과한
  진단·대화형 개발 도구 전용, 전역 레벨 게이트 우회, 일반 코드 금지" 계약을
  주석으로 명문화. 구독 스트림에도 흐름(레이어 표시 유지).
- 검증: tsc 0 · npm test 3,151/3,151(print 계약 유닛 추가) · CDP 실측 기본
  warn에서 helpVisible·compareVisible 모두 true · ai-settings e2e TC7 PASS.
- embed-password-save e2e는 보정 전후 동일하게 이 호스트에서 WASM glue 불일치
  (`Import #33 ./rhwp_bg.js … requires a callable`)로 실패 — 이번 변경과 무관한
  기존 환경 문제로 기록(수정 내용은 레벨 상향 한 줄이라 CI에서 판정).
- persist 함정 회귀 e2e(STEP3c: 버튼 세션 한정·기본 로딩 격리)도 스모크에 추가.

### §8 추기 — 죽은 렌더러 래퍼의 처리 역전 (2026-12-31 작업지시)

CI 보정 1차에서는 renderer-contract가 고정한 `glyphRunVariantReplayable`를
"계약 완화는 범위 밖"으로 보고 복원했으나, 작업지시자가 "사용 안 하는 과거를
일부러 남기는 것도 문제"로 방향을 지시해 역전했다: **죽은 래퍼를 제거하고
계약 검사를 살아 있는 선택 경로로 갱신**했다.

- 근거: base(1144e12cca)에서 `git grep`으로 src 내 호출 0건(선언만) 확인.
  보호 의미(실제 Canvas의 drawGlyphs feature-detect가 재생 판정을 게이트)는
  실경로 `glyphRunReplayStatus` — `glyphRunFonts.replayStatus` →
  `canvasKitCanvasSupportsGlyphRunReplay(canvas)` → `status.replayable &&
  supported` — 가 수행하므로, 계약 정규식을 그 경로로 옮겨 같은 계약명으로
  고정했다. 환각이 테스트로 제도화되는 사슬(#3363 교훈)의 역방향 해소.
- PR 전 CI급 검증 누락 지적에 따라 ci.yml Frontend package gates 레인을
  로컬 소급 실행: wasm-bindings/editor-embed 7, canvas-gates(test) 13,
  render-build-cache(py), font_decision_trace 14, npm/editor, SW 205,
  chrome options 7, Studio/chrome/firefox/vscode 빌드, font-assets 8(빌드 후),
  extension-dist 3, vscode-outline 6 — 전부 통과. sweep 폰트 바인딩 스위트는
  fetch 해소 후 base 워크트리와 동일한 로컬 chromium 3건만 남음(호스트 환경).
