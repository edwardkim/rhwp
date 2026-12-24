# PR #10758 통합 리뷰 — 누름틀 저장, Studio 단축키, 표 칸 삭제

## 판정

세 원 PR의 최종 head를 순서대로 적용하고 각각의 실제 반례를 보정했다. 기준 `951ee60c8b7d9568075feb1ae3c006147c0e1f11`, 로컬에서 검증한 코드 `2d92de47126d1263cc7417ae812a1540054af406`, 코드를 제출한 head `eb4adb3fbfb7a5247c1030c60274ad768967a51a`.

| 원 PR | 최종 원 head | 판정 | 개별 분석 |
| --- | --- | --- | --- |
| [#10747](https://github.com/edwardkim/rhwp/pull/10747) | `e9927b82c5d93ee6c2c394cc59ff5afec6ab5c8e` | 메인터너 보정 후 승인 | [누름틀 저장 순서 및 빈 metaTag](pr_10747_review.md) |
| [#10749](https://github.com/edwardkim/rhwp/pull/10749) | `72c67569399a88cb00975881bf40d7b07491677d` | 메인터너 보정 후 승인 | [macOS 입력란의 Ctrl 단축키](pr_10749_review.md) |
| [#10750](https://github.com/edwardkim/rhwp/pull/10750) | `06f7059c90b258a946fe02976791936125299a0e` | 메인터너 보정 후 승인 | [표 칸 삭제 이후 저장 줄과 높이](pr_10750_review.md) |

## 검증

- 한컴 2024 Print 대비 #10747 저장본 Native와 fresh WASM 1쪽씩 100.00%. 실제 누름틀 17개·날짜 보존, Native 저장 6건 및 fresh WASM 16건 검증.
- #10749 Mac Chrome 포커스·IME·단축키 84건, fresh WASM E2E 5개, Studio 단위 3,061건 통과(2건 skip). 배포 빌드의 Studio 본체와 두 Worker가 같은 후보 WASM을 사용했다.
- #10750 두 HWP/HWPX 편집 단위의 Native 4쪽·fresh WASM 4쪽 전부 raw 100.00%, 집중 6건 통과. 실제 세로 위치를 10.67px 바로잡았고, 외곽 높이는 9,282 HU에서 7,682 HU로 바뀌어 재열기 후 유지됐다.
- Native·fresh WASM 보호문서 48개 실행, 5,264쪽 정본 일치. Mac 최소 글꼴 nextest 15,969건 통과와 43건 skip, Native Skia 21개 모듈 277건, Visual Sweep 292건. Native/WASM Clippy, workspace 빌드 및 all-target Clippy 통과.
- [입력 커밋 확인](../assets/issues-oldest-batch31-20261224/input-commit-manifest.json) · [전쪽 시각 증적](../assets/issues-oldest-batch31-20261224/claim-page-comparison.json) · [보호문서](../assets/issues-oldest-batch31-20261224/protected-validation.json) · [로컬 검사](../assets/issues-oldest-batch31-20261224/local-validation.json).

## 코드 CI

코드 head `eb4adb3fbfb7a5247c1030c60274ad768967a51a`에서 성공 33개, 생략 7개, 중립 1개였다. [CI](https://github.com/edwardkim/rhwp/actions/runs/51508342087) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/51508341621) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51508341903) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/51508341826) · [Proptest](https://github.com/edwardkim/rhwp/actions/runs/51508341840) · [Print receipt](https://github.com/edwardkim/rhwp/actions/runs/51508341652) · [최종 정책](https://github.com/edwardkim/rhwp/actions/runs/51513671665). CodeQL의 Rust·JavaScript/TypeScript 분석은 실제 병합 후보 SHA의 업로드를 확인했다. 변경 경로 분류에서 Python·Actions가 제외되어 GHAS 집계는 중립이다.

## 후속 처리

병합 후 [#10745](https://github.com/edwardkim/rhwp/issues/10745)와 [#10748](https://github.com/edwardkim/rhwp/issues/10748)에 증적을 게시하고 종료 상태를 확인한다. 원 PR 세 건에 보정 사유와 검증 증적을 게시한 뒤 종료하고, 최신 devel 동기화와 검토 브랜치 정리를 진행한다. #10747의 #1282·#1292는 [원 기여자 문서 저장소](https://github.com/planet6897/rhwp-issue-docs)의 이슈다.
