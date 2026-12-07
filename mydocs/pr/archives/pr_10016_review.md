# PR #10016 리뷰 — 번호·글머리표 서식의 글꼴 이름과 테두리

## 최종 판정

**승인.** 로컬 통합 후보 `b5285f2331bd`에서 원 PR의 변경을 검증했습니다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR | [#10016](https://github.com/edwardkim/rhwp/pull/10016) · `ArcSolver` · devel |
| 원 head | `6e62424e1c28c9fe8fb2b905908bc1ea2e2c23ec` |
| 기준 devel | `13aec302fce22bc112653673261fb83279268e7d` |
| 통합 코드 후보 | `f799fe906a1030ab9f3129514aeae0cc92e4d707` |
| 관련 이슈 | [#10010](https://github.com/edwardkim/rhwp/issues/10010) |

## 변경과 검토 범위

- 번호 수준 직접 설정, 전체 번호 정의, 글머리표 정의에서 본문 글자 서식과 같은 글꼴 이름 해석과 테두리 생성을 적용한다.
- 이름과 ID를 동시에 주면 거절하고 뒤 수준 오류에서 먼저 등록한 모양·글꼴·테두리를 되돌린다.
- HWP와 HWPX 재저장 결과에서 세 경로의 글꼴 이름, 굵기와 네 변의 선을 확인한다.

## 체리픽과 보정

| 원 커밋 | 통합 커밋 |
| --- | --- |
| `c981be1a6a4f8922e9eb7beadd4faaabfc87f3ca` | `487dec1488759fe61f51957ff2a93519035dfe88` |
| `6e62424e1c28c9fe8fb2b905908bc1ea2e2c23ec` | `2efe47e16398ed520a78332dcbfda3ed59093ec1` |

## 최신 devel 재현

세 경로가 굵게는 적용하지만 지정 글꼴과 네 변의 선을 버린다. 실제 저장 후 원래 함초롬바탕과 테두리 없음이 확인됐다.

## 검증 입력과 결과

최종 증적과 검증 결과를 이 절에 갱신한다.


## 현재 코드 실측

- 최종 WASM에서 번호 수준·번호 정의·글머리표 정의를 적용했다. 두 차례 저장·재열기와 HWP에서 다시 HWPX로 저장한 산출물에서 `ArcSolve Test Face`, 굵게, 네 변 모두 빨간 0.15mm 실선을 확인했다. 각 HWPX의 글꼴 이름과 테두리 원시 속성도 읽어 검증했다.

## 재현 증적

- [두 차례 저장·재열기](../assets/planet_arc_10013_20261207/studio/edit-save-results.json)
- [HWPX 글꼴·테두리 세부값](../assets/planet_arc_10013_20261207/studio/numbering-storage.json)

## 통합 후보의 로컬 검사

최소 글꼴 환경의 Rust 회귀와 Native Skia 검사 결과입니다. [검증 기록](../assets/planet_arc_10013_20261207/rust-validation.json)

## Merge 후 contributor PR comment 계획

- 원 head와 **승인** 판정을 본문의 체리픽·검증 기록과 함께 확인합니다. 통합 PR 링크, 실제 병합 SHA, 통과한 검사, 원 기여에 대한 감사를 남깁니다.
- 기능 검증 결과와 위의 실제 재현 증적을 연결합니다.
