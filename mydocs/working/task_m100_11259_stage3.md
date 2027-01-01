# #11259 stage3 — F3·F4: 진짜 미사용 정리와 noUnused 상시화

2027-01-01, base `9af62421fe`(devel 선두, F1+F2 병합). 브랜치 `task/11259-f3-dead-members-flags`.

## 1. 설계 조정 — 직접 import 재배선의 생략

stage2 설계의 F3(교차 호출을 직접 import로 전환)은 **불필요해졌다**: F2의
`this: InputHandler` 전환으로 sibling의 `this.래퍼()` 호출이 이미 컴파일러가
추적하는 실참조가 됐다. 플래그 측정 결과 잔여 TS61xx는 111이 아니라 **16건**
(진짜 지역·모듈 미사용 + rhwp-shared 파라미터 1)이다. 따라서 위험한 교차
import 재배선 없이 ① 16건 해소 ② 플래그 상시화(F4)로 캠페인을 완결한다.
래퍼 이중 디스패치 해소는 구조 정리로서의 가치만 남아 후속 선택 과제로 둔다.

## 2. 단계

| 단계 | 내용 | 검증 |
| --- | --- | --- |
| G1 | 16건 각각: 외부 소비자 스캔(tests·e2e·scripts·확장, stage1 교훈) + src 참조 재확인 → 삭제/보존(`_`접두는 파라미터만) 판정표 | 판정표 |
| G2 | 판정대로 처리(심볼 단위, 각 처리 후 tsc) | tsc 0 |
| G3 | `noUnusedLocals`/`noUnusedParameters` 상시화 커밋(rhwp-shared `_scope` 1줄 포함 — 플래그 전제조건, 최소 침범 기록) | tsc 0 |
| 게이트 | npm test 전체 · edit-pipeline e2e · studio build · Frontend 레인 핵심(renderer-contract·sweep 폰트 바인딩) | 전부 PASS |

## 3. 원칙

stage1·2와 동일: 삭제 전 외부 소비자 전수 스캔, 쓰기 전용 의심 시 보존,
동작 변경 금지. PR 생성은 별도 승인.
