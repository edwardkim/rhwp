# #11268 수행계획 — 확장 옵션 페이지의 뷰어 디버깅 로그 수준 설정

2026-12-31, base `c2f5989a5f`(devel 선두). 브랜치 `task/11268-extension-log-level-option`.
선행: #11253 로깅 프레임워크(기본 warn), 영향도 평가에서 확인한 인프라 재사용.

## 1. 범위와 단계

| 단계 | 내용 | 검증 |
| --- | --- | --- |
| S1 | `log.ts`에 `applyExternalDefaultLevel()` — 레벨 출처 추적(level source) 1비트를 더해 "명시 출처 없음(빌드 기본)"일 때만 적용. 우선순위 URL rhwp-dev > URL rhwp-log > 확장 설정 > localStorage > 빌드 기본 | 유닛(log-framework) |
| S2 | `extension-settings.ts`에 `viewerLogLevel`('warn'·'info'·'debug') + normalize 검증, `main.ts` 설정 로드 직후 적용 1줄 | 유닛 + tsc |
| S3 | Chrome: settings-store(SETTINGS_KEYS·DEFAULT_SETTINGS·boolean 전제 검증→per-key 검증), options.html select 3단, options.js 입력 타입 분기(checkbox checked / select value), `_locales` ko·en | options.test.mjs 갱신·통과 |
| S4 | Firefox: 자체 options.html/js(수동 i18n·직접 storage) 동일 사양 반영, `_locales` ko·en | firefox 빌드 |
| S5 | 게이트: npm test 전체, 양 확장 빌드 + frontend-extension-dist·font-assets, CDP e2e — `page.evaluateOnNewDocument`로 chrome.storage 모의(viewerLogLevel:'debug') 주입 → loadApp → `rhwpLog.getLevel()==='debug'`, URL `?rhwp-dev=2` 동시 지정 시 URL 우선 확인 | 전부 PASS |

## 2. 원칙

- 옵션 노출은 3단(warn/info/debug)으로 제한 — silent는 지원 저해로 제외(평가 기록).
- 신규 사용자 문구는 `_locales` ko·en 동시 추가(i18n 규칙). viewer 쪽 추가 문구 없음.
- settings-store 검증 확장은 기존 boolean 키의 계약(복구·fail-closed)을 바꾸지 않는다.
- PR 생성은 별도 승인. 조판·렌더링 비접촉(Visual Sweep 비해당).

## 3. 비범위

silent 단계 노출, 디버깅 레이어 옵션 토글(URL 전용 유지), content-script/background
자체 로그의 레벨화, Edge 별도 처리(Chrome 산출물 공용).
