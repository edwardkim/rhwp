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

## 4. 결과 (2027-01-01)

| 단계 | 결과 |
| --- | --- |
| S1 | log.ts 레벨 출처 추적(LogLevelSource) + `applyExternalDefaultLevel()` — url·manual 출처는 불가침, external·localStorage·default만 대체 |
| S2 | `ExtensionViewerSettings.viewerLogLevel`('warn'·'info'·'debug', 무효값 무시) + main.ts 설정 로드 직후 적용 |
| S3 | Chrome settings-store per-key 검증(`isValidSettingValue`) + `viewerLogLevel` 키(기본 'warn'), options.html 3단 select, options.js checkbox/select 분기, `_locales` ko·en 5키 |
| S4 | Firefox options.html/js 동일 사양(수동 i18n·직접 storage), `_locales` ko·en |
| S5 | tsc 0 · npm test 3,153/3,153 · options 8/8 · settings-store 15/15(enum 백업 복구 포함) · SW 205/205 · 양 확장 빌드+extension-dist 11/11 · CDP e2e 3단계(설정→debug 반영 / URL 다이얼 우선 / 설정이 localStorage 고정보다 우선) PASS · 옵션 페이지 ko·en 실표시 확인("뷰어 디버깅 로그 수준"·"Viewer debug log level"+3단 라벨) |

비고: 정적 모의 표시 검증에서 select 초기값은 기본값으로 보였는데, 모의 storage가
promise형 get 미구현이어서다(값 반영 계약은 options 유닛이 storage mock으로 검증).

## 5. 리뷰 보정 (/code-review high, 전체 diff)

발견 1건(important) — 옵션 저장이 전체 키를 기록(normalizeCompleteSettings 백필·
Firefox saveSettings 전 키 기록)하므로, **무관한 옵션 변경만으로 viewerLogLevel
기본값 'warn'이 "저장된 명시값"이 되어** 사용자의 localStorage 고정
(`rhwpLog.setLevel('debug', true)`)을 매 로드마다 덮는 결함.

보정: 우선순위에서 확장 설정을 localStorage 아래로 조정 —
**URL > 수동 setLevel > localStorage 고정 > 확장 설정 > 빌드 기본**.
근거: localStorage 고정은 반드시 의도적 콘솔 호출로만 생기지만 옵션값은
부수적으로 저장될 수 있다(저장 경로 구조). §1 S1·§2의 이전 우선순위 기록은
이 보정으로 대체된다. applyExternalDefaultLevel이 'localStorage' 출처를
불가침에 추가(log.ts 주석에 근거 명문화).

재검증: tsc 0 · npm test 3,153/3,153 · CDP e2e 3단계 재실행 —
설정 반영 debug / URL 우선 warn / **localStorage 고정 info 유지** PASS.
