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

## 4. S1 실측 결과 (2027-01-02)

부트 장기 태스크 3블록 귀속 완료(production preview, 실머신·Lighthouse 4×
스로틀 환산):

| 블록 | 실머신 | 4× 환산 | 정체 |
| --- | --- | --- | --- |
| ① ~110ms | ×4≈440 | main chunk 평가(JS 파싱·top-level 실행) |
| ② ~55ms | ×4≈220 | wasm instantiateStreaming(인스턴스화+start) — `rhwp:wasm-init` mark 로 측정 |
| ③ ~135ms | ×4≈540 | `createNewDocument` 직후 빈 문서 첫 조판·배치(wasm 동기, engine 호출 자체는 7~12ms) |

- 폰트 로컬 프로그램 적재(`loadLocalProgram`: 바이트 로드+SFNT 파싱+cmap
  체크섬)는 dev 프로파일 누적 603+228ms — **문서 열기 경로**의 직렬 블록.
  이름 단위 yield 를 삽입해 분할(S2-a, 기존 isCurrent 가드 패턴 유지).
- 관측 마크 신설(상시 무해): `rhwp:wasm-init`, `rhwp:boot:webfonts`,
  `rhwp:boot:new-doc(-engine)`.
- Lighthouse 실증: 70→71, TBT 1,360→1,320ms, Max FID 990→950 — 부트(빈
  문서) 경로의 ①②③은 JS yield 로 쪼갤 수 없는 구간이라 효과는 문서 열기
  경로에 있음. 잔여 947ms(4×)는 ①+② 인접 구간.

## 5. 판단 대기

- 남은 카드: (i) 빈 문서 생성을 idle 뒤로 지연(TTI 창 밖 이동 — 효과 불확실,
  초기화 경합 리스크), (ii) main chunk 코드 스플리팅(중규모), (iii) 엔진
  paginate 분할(대수술·별도 이슈감). JS 측 저위험 보정은 소진.
