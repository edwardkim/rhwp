# PR #11367 셀프 리뷰 — #11365 Studio production 확인 환경

- 검토 head: `9e2f594df777be6acd6e77b2d621385dd2f9813a` (base devel `b319c061bd`), 작성자 겸 검토 기록: edwardkim 세션.
- 기록 정본: [수행계획·결과](../../working/task_m100_11365_stage1.md).

## 범위 요약

`scripts/studio_prod_refresh.py`(python3, 3 OS 공통): rs·Cargo 변경 시에만
OS wrapper 로 본편(분리 구성 #11307)+pkg-pdf 재빌드, 항상 vite build, 요약
출력, `--serve`(7701). 가이드에 포트 규약(7700 dev/7701 production)·PWA
하드 리로드·OS별 상시화(선택) 기록. 근거 실측: dev 59 vs production 95
(실기 Desktop Lighthouse).

## 코드 리뷰(/code-review high)

발견 2건(important) — 보정 완료(`9e2f594df7`):
1. 미커밋 엔진 변경 미감지 → 작업 트리 더티 검사(untracked 포함) 추가,
   더티 빌드는 SHA 기록 생략(해소 시까지 재빌드).
2. Windows npx.cmd 가 list 형 subprocess 에서 PATHEXT 미적용 →
   shutil.which 해석.

## 검증

스크립트 실측 — 전체 경로(초기 state, wasm 2종+dist)·변경 없음 생략 경로·
더티 주입→감지→원복·npx 해석. tsc 0 · npm test 3,194 · Rust 무변경 ·
조판 비접촉.

## head CI

[code head `9e2f594df777be6acd6e77b2d621385dd2f9813a`](https://github.com/edwardkim/rhwp/commit/9e2f594df777be6acd6e77b2d621385dd2f9813a):
skipped 8, success 32, 실패 0건(안정화 가드 2연속).

## 판정

충족 — 병합 가능(작업지시자 사전 승인 범위).
