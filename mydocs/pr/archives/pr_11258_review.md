# PR #11258 셀프 리뷰 — #11253 rhwp-studio TS 정리와 로깅 프레임워크

- 검토 head: `48d6175ccc477eabaebca828ab5e89e868b3380d` (base devel `1144e12cca`), 작성자 겸 검토 기록: edwardkim 세션.
- 라운드 기록 정본: [수행계획·결과](../../working/task_m100_11253_stage1.md) §1~§8.

## 범위 요약

C1a 미사용 심볼 66건 정리 · C2a '영역 영역' 오염 26곳 복원 · C2b 로깅 프레임워크
(`src/core/log.ts`: 전역 레벨·채널 구분·stopwatch, console.* 335곳 이행, 재유입 금지
스캔 테스트) · C3 TODO 0건 · C5 `?rhwp-dev=0~5` 디버깅 레이어(4.3KB lazy chunk).
운영 보정: dev 기본 warn, persist 함정 제거, 중복 로그 멱등화, 게이트 우회 print 채널.
비범위: input-handler 111건(→ #11259), noUnused 플래그 상시화(동 이슈), ESLint.

## 코드 리뷰(/code-review high, 전체 diff)와 보정

발견 4건 전부 보정 완료 — ① 레이어 chunk 로드 실패의 초기화 전파 차단(try/catch)
② compare-debug 자체 opt-in 무음 → log.print ③ rhwpDev 대화형 출력 print/printTable
④ 비밀 봉인 e2e 2종 debug 레벨 복원. 상세는 기록 §8.

## CI 실패 2건의 원인·보정 (PR 오픈 후)

- Frontend package gates: sweep 하니스가 `canvas-metric-session.ts`를 직접 서빙하는데
  `./log.ts` 임포트를 파일 맵이 미제공 → `/log.ts` 서빙 추가.
- Canvas visual diff: renderer-contract가 고정한 죽은 래퍼 `glyphRunVariantReplayable`을
  C1a가 삭제 → 작업지시에 따라 래퍼는 제거 유지, 계약을 실경로
  (`glyphRunReplayStatus` → `canvasKitCanvasSupportsGlyphRunReplay` →
  `status.replayable && supported`)로 이전(계약명·보호 의미 동일, base 호출 0건 git grep 증빙).
- 교훈: "src 밖 소비자(서빙 맵·소스 정규식 계약·eval 샌드박스)가 src를 직접 읽는 경로"의
  전수 점검 누락이 반복 패턴 — PR 전 ci.yml 레인 목록 대조를 체크리스트화(메모리 반영).

## 검증

- tsc 0 · npm test **3,151/3,151**(신설 스캔 1·로깅 계약 7 포함) · Studio build OK.
- ci.yml Frontend 레인 로컬 소급 실행 전부 통과(바인딩·embed 7, canvas-gates 13,
  trace 14, SW 205, options 7, font-assets 8, ext-dist 3, vscode-outline 6, 각 빌드).
- CDP e2e: 레벨 다이얼 0/2/4/5·별칭·무매개변수, persist 회귀(STEP3c), debug 전환
  stopwatch, 기본 warn에서 print 채널 출력, edit-pipeline 49/49, hwpx-direct-save,
  ai-settings TC7. embed-password-save는 base 동일 호스트 WASM glue 문제로 CI 판정.
- 조판·렌더링 비접촉(Visual Sweep 비해당) · i18n 카탈로그 비접촉.

## head CI

[code head `48d6175ccc477eabaebca828ab5e89e868b3380d`](https://github.com/edwardkim/rhwp/commit/48d6175ccc477eabaebca828ab5e89e868b3380d): **성공 33건,
건너뜀 7건, 실패 0건**(총 40, 안정화 가드 2연속). Build & Test·Frontend package gates·
Canvas visual diff·Native Skia tests·Lint·CodeQL 포함 전부 성공.

## 판정

충족 — 승인·병합 가능 상태. 병합은 작업지시자 지시 대기.
