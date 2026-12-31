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
