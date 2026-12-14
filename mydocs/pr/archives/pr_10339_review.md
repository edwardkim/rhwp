# PR #10339 리뷰 — 표 탐색·저장 조판·기호 통합 및 nextest 게시 확인 보정

## 최종 판정

**승인.** [통합 PR #10339](https://github.com/edwardkim/rhwp/pull/10339)의 head `65a26c9866adca5cf8f7b5844c659d84bbd76f63`에서 원격 CI를 완료하고
[`bf7256c4e4918d0bf8a39ef9e5fb0354632d263b`](https://github.com/edwardkim/rhwp/commit/bf7256c4e4918d0bf8a39ef9e5fb0354632d263b)로 병합했습니다. CI 게시 코드 변경이 있어 후속 기록은 옵션 2로 반영합니다.

| 원 PR | 판정 | 검증 근거 |
| --- | --- | --- |
| [#10328](https://github.com/edwardkim/rhwp/pull/10328) | 승인 | 실제 Studio에서 표 끝에서 본문으로 이동하고 문서 끝에서는 캐럿을 보존했습니다. [개별 검토](pr_10328_review.md) |
| [#10329](https://github.com/edwardkim/rhwp/pull/10329) | 메인터너 보정 후 승인 | 공통 표 위 여백의 중복과 잘린 BMP의 인쇄를 보정했습니다. 120쪽 최저 Native 99.04%, fresh WASM 99.03%입니다. [개별 검토 및 증적](pr_10329_review.md) |
| [#10332](https://github.com/edwardkim/rhwp/pull/10332) | 승인 | 한양신명조 U+22C5의 전진을 확인했습니다. 5쪽 최저 Native 98.41%, fresh WASM 98.20%입니다. [개별 검토 및 증적](pr_10332_review.md) |

원 PR head와 통합 후보를 같은 데스크톱 한글 2020 Hancom PDF와 글꼴 공급으로 다시 비교했습니다.
Native·fresh WASM 250건에서 원 head 대비 하락이 없었습니다.
로컬 최소 글꼴 전체 nextest 15,191건과 Native Skia 4,256건이 통과했습니다.
[쪽별 대조](../assets/integration_10298_10330_duration/comparison.json) · [로컬 검증](../assets/integration_10298_10330_duration/local-validation.json)

보호 문서 48개 문서·백엔드 조합 5,264쪽을 검증했습니다. 농업직업교육 보고서 WASM 211쪽은
정본 99.85%, 동일 Mac의 devel·후보 99.84%입니다. 두 PNG의 해시가 같아 동일 환경의 검토 하한을 적용했고
정본 TSV는 유지했습니다. [전쪽 보호 검증](../assets/integration_10298_10330_duration/protected-validation.json)

## 원격 CI

| 워크플로 | 결과 | 근거 |
| --- | --- | --- |
| Adapter inter-diff | 통과 | [실행](https://github.com/edwardkim/rhwp/actions/runs/49351436172) |
| CI | 통과 | [실행](https://github.com/edwardkim/rhwp/actions/runs/49351436453) |
| CodeQL | 통과 | [실행](https://github.com/edwardkim/rhwp/actions/runs/49351436333) |
| Print receipt index | 통과 | [실행](https://github.com/edwardkim/rhwp/actions/runs/49351436180) |
| Proptest roundtrip | 통과 | [실행](https://github.com/edwardkim/rhwp/actions/runs/49351436250) |
| Render Diff | 통과 | [실행](https://github.com/edwardkim/rhwp/actions/runs/49351436129) |

## 병합 후 duration 게시

병합 SHA를 대상으로 한 [duration 게시](https://github.com/edwardkim/rhwp/actions/runs/49358829064)의 1차 실행에서 `published`를 확인했습니다. 원격 메타데이터 커밋은 `feba7c129de8d4a67eedbdd76cf1d9ddd8415e3d`, 정책 blob은 `3889313a54e7e5925e6a11e3a8a2fc07776d2500`입니다. 첫 실행에서 게시를 완료하고 원격 ref와 새 정책을 대조했습니다.
게시 쓰기를 반복하지 않고, 직전 ref가 읽힐 때만 1·2·4초 간격으로 재조회합니다.
[원인·회귀 검증](../assets/integration_10298_10330_duration/duration-publication-review.md) · [원격 게시 확인](../assets/integration_10298_10330_duration/duration-result.json)

## 연결 작업

[#10298](https://github.com/edwardkim/rhwp/issues/10298)과 [#10330](https://github.com/edwardkim/rhwp/issues/10330)에 결과와 이미지를 게시합니다.
후속 기록이 병합된 devel에서 원 PR 3건의 검토한 head를 다시 확인하고,
개별 근거를 제출한 뒤 리뷰 요청을 정리하고 종료합니다.
