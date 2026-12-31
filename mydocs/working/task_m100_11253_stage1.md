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
