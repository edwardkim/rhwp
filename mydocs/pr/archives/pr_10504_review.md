# PR #10504 리뷰 — 프런트엔드 단독 변경의 중복 CI 검사 개선

## 최종 판정

**승인 — 코드 변경 및 GitHub CI 검증 완료, 병합 완료.**

- 관련 이슈 [#10503](https://github.com/edwardkim/rhwp/issues/10503), 문제 재현 PR [#10500](https://github.com/edwardkim/rhwp/pull/10500).
- 검증 code head `3f4d44dbcfac400c9a47708b4a5f4bde987ed3b9`, base `eb28dfb61f4f673eb997f3d842cc68bc08821d4c`, merge SHA `5bf8f0d865aba3e31e0f62d9af1e6088002f5974`.

## 원인 및 개선

#10500의 두 파일만 분류했을 때 기존 E2E catch-all이 Render Diff를 선택했고, Proptest·Adapter는 코드 PR에 항상 Rust worker를 선택했다. 저장 단축키 테스트를 기존 frontend Canvas gate에서 실행하도록 옮겨 별도 Native PDF Render Diff를 줄였다. Proptest와 Adapter는 신뢰된 devel base SHA의 공용 분류기를 사용해 확인된 frontend-only를 생략한다. 변경 목록 불완전·분류 실패·미확인 경로·Rust/WASM/렌더링과 실행 정의·suite 변경·수동 전체 실행에는 기존 검증을 유지한다.

| #10500 기준 검사 | 기존 실측 runner 시간 | 새 정책의 판정 |
| --- | ---: | --- |
| [Canvas visual diff](https://github.com/edwardkim/rhwp/actions/runs/50238155813/job/155009749441) | 22분 04초 | 생략 |
| [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/50238155830/job/155009991752) | 15분 08초 | 생략 |
| [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/50238155953/job/155010014533) | 10분 39초 | 생략 |
| Frontend package/Canvas · JS/TS CodeQL | — | 유지, 저장 단축키 E2E 포함 |

합계 47분 51초는 기존 #10500의 세 개 병렬 worker 관측값이다. 새 정책의 실제 적용 후 실행시간 또는 PR wall-clock 단축 실측으로 세지 않는다. 새 분류 결과는 `render_required=false`, `rust_required=false`, `frontend_canvas_required=true`, `frontend_mode=package`다.

## 검증 결과

- Node 분류기·정책·runner 계약 186건 통과. Python workflow 계약 373건 통과. 혼합 변경, 이전 base 분류기·파일 목록 실패, 수동 실행에서 검사를 유지하는 계약 확인. actionlint, 공백과 Markdown 링크 통과.
- Mac Chrome headless의 기존 local WASM 패키지로 원본 E2E 9건, #10500 exact source patch 임시 적용 E2E 11건 통과. 두 파일을 원상 복원했다. 로컬 fresh 최적화 빌드 검증으로 보고하지 않는다.
- #10504 자체는 검사 실행 정의를 변경하므로 전체 GitHub CI를 실제 실행했다. Proptest·Adapter의 execution-surface 유지 조건 및 [Frontend package gates](https://github.com/edwardkim/rhwp/actions/runs/50260995885/job/155019809694)의 신규 저장 단축키 E2E 실행을 확인했다.
- 코드 head의 검사 39개 중 33개 성공, 6개 정책상 생략. [CI](https://github.com/edwardkim/rhwp/actions/runs/50260995885) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/50260995913) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50260995742) · [Proptest](https://github.com/edwardkim/rhwp/actions/runs/50260995808) · [Adapter](https://github.com/edwardkim/rhwp/actions/runs/50260995878) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50265469363) 통과.
- [검증·기준 실행 시간과 새 분류 기록](../assets/issue10503-ci-frontend-scope/validation.json). CI 변경이므로 옵션 2로 이 기록을 별도 PR에 반영한다. 제품 조판·렌더링 소스를 바꾸지 않았다.

## 병합 후 실제 PR 검증

사용자 요청으로 #10500을 GitHub Update branch로 최신 devel `5bf8f0d865aba3e31e0f62d9af1e6088002f5974`와 정렬했다. 새 head `3ffc483888363bb5d1fb14477070ed7d837d9e11`의 tree가 사전 충돌 없는 병합 시뮬레이션과 일치하고, 고유 변경 두 파일이 보존됐다.

- [Proptest](https://github.com/edwardkim/rhwp/actions/runs/50266674272/job/155039763270)는 `frontend-only-no-rust-roundtrip-impact`, [Adapter](https://github.com/edwardkim/rhwp/actions/runs/50266674289/job/155039853066)는 `frontend-only-no-rust-adapter-impact`로 실제 SKIPPED. 새 정책 분류 적용을 preflight 로그에서 확인했다.
- [Canvas visual diff](https://github.com/edwardkim/rhwp/actions/runs/50266674411/job/155042862275)와 [Frontend package gates](https://github.com/edwardkim/rhwp/actions/runs/50266674361/job/155041944667)는 현재 base 병합 트리를 검증하고 이전 head의 성공 결과를 재사용해 SKIPPED. 이번 실행을 새 frontend package/Render Diff 분류에 따른 fresh 실행 실측으로 계산하지 않는다. 신규 Render Diff 분류는 로컬 exact PR 파일 목록의 판정으로 확인했다.
- 새 #10500의 검사 36개 중 성공 11개, 생략 25개, [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50268119726) 성공, MERGEABLE/CLEAN. 원 PR의 머지는 이번 CI 개선의 범위 밖이므로 열린 상태다.
- #10504 병합 SHA의 [duration 갱신](https://github.com/edwardkim/rhwp/actions/runs/50265606876) 성공, `published=true`, 메타데이터 commit `7454d400ed7205cb392700d0f7299a898898c573`.
