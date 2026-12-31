# PR #11269 셀프 리뷰 — #11268 확장 옵션의 뷰어 디버깅 로그 수준 설정

- 검토 head: `b305b6bb47bc74e23a29193cc4c8ff3986a5a9e1` (base devel `c2f5989a5f`), 작성자 겸 검토 기록: edwardkim 세션.
- 라운드 기록 정본: [수행계획·결과·리뷰 보정](../../working/task_m100_11268_stage1.md) §1~§5.

## 범위 요약

옵션 페이지(Chrome·Firefox) `viewerLogLevel` 3단 select(warn/info/debug,
`_locales` ko·en) · Chrome settings-store per-key 검증 확장+enum 키(백업 복구 계약
테스트 고정) · viewer 반영(`extension-settings.ts` 필드 + main.ts 적용 1줄) ·
log.ts 레벨 출처 추적과 `applyExternalDefaultLevel()`.

## 코드 리뷰(/code-review high, 전체 diff)와 보정

발견 1건(important) — 옵션 저장이 전체 키를 기록해 무관한 옵션 변경만으로
viewerLogLevel 기본값이 "저장된 명시값"이 되고, 사용자의 localStorage 고정을
매 로드마다 덮는 결함. 보정: 우선순위를 **URL > 수동 setLevel > localStorage
고정 > 확장 설정 > 빌드 기본**으로 조정(비대칭 근거 — localStorage 고정은
의도적 콘솔 호출로만 생성 — 를 log.ts 주석에 명문화). CDP e2e 3단계로 재검증.

## 검증

- tsc 0 · npm test 3,153/3,153 · options.test.mjs 8/8(select value 저장) ·
  settings-store 15/15(enum 백업 복구) · SW 205/205 · 양 확장 빌드 +
  frontend-extension-dist 11/11 · 옵션 페이지 ko·en 실표시 확인.
- CDP e2e(모의 chrome.storage): ① 설정→debug 반영 ② URL 다이얼 우선
  ③ localStorage 고정 유지(보정 후 기대 반전 포함) — PASS.
- 조판·렌더링 비접촉(Visual Sweep 비해당). i18n: 옵션 신규 문구 `_locales`
  ko·en 동시 추가, viewer 신규 사용자 문구 없음.

## head CI

[code head `b305b6bb47bc74e23a29193cc4c8ff3986a5a9e1`](https://github.com/edwardkim/rhwp/commit/b305b6bb47bc74e23a29193cc4c8ff3986a5a9e1): **성공 17건,
건너뜀 23건, 중립 1건, 실패 0건**(총 41, 안정화 가드). 확장·TS 변경 범위에 맞는
레인 구성으로 전부 통과.

## 판정

충족 — 병합 진행(작업지시자 "셀프 리뷰 후 머지까지 진행" 승인, 2027-01-01).
