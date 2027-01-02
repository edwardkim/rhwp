# #11307 R4 — 본체 부트 장기 태스크 분해 수행계획 (2027-01-02)

base: `add2010fe8`. 브랜치 `task/11307-wasm-boot-r4`.

## 1. 배경 (R1 후 실측)

분리 후에도 초기 로드에 최대 **~987ms 장기 태스크**(main chunk)가 남아
TBT 1.3s·Max FID ~990ms — Lighthouse 성능 70의 주 감점. 내용은 22.9 MiB
wasm 컴파일·인스턴스화와 초기 문서 준비의 동기 구간으로 추정(미분해).

## 2. 단계

- **S1 — 내역 실측(게이트)**: production preview + CDP 로 장기 태스크 내역을
  분해한다. PerformanceObserver(longtask)·performance.mark/measure·기존
  stopwatch(#11253, initDoc 5 laps)·`?rhwp-dev` 디버깅 레이어 활용.
  wasm compile / instantiate / glue 초기화 / 첫 조판 / UI 부트를 구분해
  **987ms 의 지배 구간을 수치로 확정**한 뒤 보정 방향을 보고한다.
- S2 — 보정: 지배 구간에 따라 선택 —
  (a) `instantiateStreaming` 경로·compile 캐시 활용 확인,
  (b) 긴 동기 구간의 yield 분할(태스크 쪼개기),
  (c) 초기 조판·부가 초기화의 지연(lazy) 전환.
  부트 순서 변경은 회귀 면이 넓으므로 **한 번에 한 구간**씩, 커밋마다
  tsc·npm test·edit-pipeline e2e 를 돌린다.
- S3 — 검증: Lighthouse(동일 preview·CDP) 전후 비교 — TBT·Max FID·장기
  태스크 최대치. 목표: 최대 장기 태스크 **<500ms**, TBT 실질 감소.
  조판·렌더링 로직 비접촉 유지(Visual Sweep 비해당 범위로 한정).

## 3. 비범위

- 분리 모듈 경량화(후보 B)·본체 크기 추가 절감(후보 C)은 보류 기록만 유지.
- Lighthouse 비성능 수선은 #11352 로 분리.
