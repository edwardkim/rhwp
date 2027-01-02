# PR #11354 셀프 리뷰 — #11307 R4 부트 장기 태스크 귀속·폰트 적재 분할

- 검토 head: `dd72a83e3cae71917f30ed547daabf18309366b6` (base devel `add2010fe8`), 작성자 겸 검토 기록: edwardkim 세션.
- 기록 정본: [R4 계획·S1 결과](../../working/task_m100_11307_stage2.md).

## 범위 요약

부트 장기 태스크 3블록(①main chunk 평가 ②wasm 인스턴스화 ③빈 문서 첫
조판)을 관측 마크 3종 신설과 CDP 실측으로 수치 귀속. 문서 폰트 로컬
프로그램 적재의 이름별 직렬 블록을 태스크 양보로 분할. Lighthouse 70→71.
**Rust 무변경**(studio TS), 조판 로직 비접촉.

## 코드 리뷰(/code-review high)

발견 1건(important) — 보정 완료(`dd72a83e3c`): setTimeout(0) 양보의 숨김
탭 스로틀(≥1s)·중첩 클램프(4ms) → MessageChannel 양보 + 적재 후보 있는
이름만 양보. 보정 중 Node 러너의 열린 포트 핸들로 npm test 가 행(1시간)
하는 것을 실측, 양보 직후 양 포트를 닫아 해소.

## 검증

tsc 0 · npm test 3,194 · edit-pipeline e2e 49/49 · PDF 분리 e2e PASS ·
studio build · production preview 실측(부트 타임라인 2회 반복 측정).

## head CI

[code head `dd72a83e3cae71917f30ed547daabf18309366b6`](https://github.com/edwardkim/rhwp/commit/dd72a83e3cae71917f30ed547daabf18309366b6):
neutral 1, skipped 24, success 17, 실패 0건(안정화 가드 2연속).

## 판정

충족 — 병합 가능(작업지시자 사전 승인 범위).
