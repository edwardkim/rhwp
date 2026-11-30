# PR #9657 검토 — 중복 선택 시 이웃 도형 삭제 방지

## 최종 판정

**승인.** 같은 개체 주소가 반복되는 요청을 그룹 생성과 삭제 전에 거절한다. 삭제에는 기존 내림차순 주소를 그대로 사용하고, 유효한 선택의 묶음 순서는 기존 z-order와 문서 순서를 따른다.

## 접수와 기준

| 항목 | 확인값 |
| --- | --- |
| 원 PR·기여자 | [#9657](https://github.com/edwardkim/rhwp/pull/9657) · turbobit |
| 원 커밋·리뷰어 | `28965dd50d8bb4d48fe37e0cb549d508df0368cc` · `edwardkim` 리뷰 요청 지정 확인 |
| 검토 기준 | 최초 검토 당시 `upstream/devel` `0a9750ae810a9c552e20759e5cbb774016ad4b33` |
| 최신 기준 병합 | 단독 트리 `71fe21ada0999a3e39c5b2bbf8e3f0e1379200dc`. 집중 검사는 #9655도 합친 로컬 후보 `63cd22adc7ce8a8aa45e5c0013622f3f632c0f1a`에서 실행 |
| 연결 이슈 | PR 본문에 종료 대상 없음 |
| 원 커밋 CI | [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46360225490) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/46360225370) · [Adapter](https://github.com/edwardkim/rhwp/actions/runs/46360225409) · [Proptest](https://github.com/edwardkim/rhwp/actions/runs/46360225450) · [정책 검사](https://github.com/edwardkim/rhwp/actions/runs/46363751263) 성공 |

## 독립 검토

- 최신 `devel`과 단독 병합을 시뮬레이션해 충돌이 없음을 확인했다. 누적 병합도 충돌이 없고 `git diff --check`를 통과했다.
- Rust 1.93.1과 최소 글꼴 환경에서 `cargo test --locked --profile release-test --test regression_suite_005 --test regression_suite_007 group_shapes_ -- --nocapture`를 실행했다. #9657의 집중 회귀 1건에서 연속 중복과 다른 선택을 사이에 둔 중복 모두 거절됐고, HWP 저장 바이트와 1쪽 개체 배치가 보존됐다. 누적 후보에서 #9655가 추가한 일반 도형 검사 2건도 통과했다. 집중 실행 결과를 이 기록에 보존했다.
- [묶기 명령](../../../src/document_core/commands/object_ops/shape.rs)에서 중복 목록은 문서를 바꾸기 전에 검사한다. 이 경로는 쪽 판정에 앞서 실행되고 #9655의 쪽 검사에 의존하지 않는다. 이번 PR에는 제품 보정이나 조판·렌더링·저장 형식 변경이 없다. 원 커밋의 전체 Rust 회귀와 lint 결과를 사용했다.

## 병합과 최종 확인

- 병합 직전 [#9672](https://github.com/edwardkim/rhwp/pull/9672)가 포함된 `devel` `cb0e19c27152103236d7c96b0cbd9ec31a98d1d9`과 병합을 시뮬레이션했다. 충돌이 없고 결과 tree `9dd55f4f0fc0348ab6ae1466d15bd4fe3acb981c`에서 중복 검사가 쪽 판정과 문서 수정 전에 실행되는 것을 확인했다.
- 원 커밋 `28965dd50d8bb4d48fe37e0cb549d508df0368cc`의 필수 CI와 정책 감사가 모두 통과했다. `edwardkim`으로 해당 커밋에 승인 리뷰를 남겼고, 원 PR을 일반 병합했다. [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46360225490/job/141664467768) · [최종 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/46363751263)
- 병합 커밋 `53c71a0ce19c82d200c5492a1aecf4c4ce7f686b`의 tree는 시뮬레이션과 같다. 원 기여 커밋이 `devel`에 포함됐다. 종료할 연결 이슈는 없다. [병합 커밋](https://github.com/edwardkim/rhwp/commit/53c71a0ce19c82d200c5492a1aecf4c4ce7f686b)
- 병합 후 nextest 실행 시간 자료가 `ci-metrics/nextest-target-durations`의 `68eac346e7c9fd25790339fd050004b79f97ef8c`에 게시됐다. [실행 시간 갱신](https://github.com/edwardkim/rhwp/actions/runs/46407947257)

## Merge 후 contributor PR comment 계획

검토 기록을 `devel`에 반영한 뒤 원 PR에 감사, 실제 병합 SHA, 중복 선택 검증과 CI 결과를 남긴다. 편집 명령의 거절 계약을 검증했으며 시각 비교는 적용 범위에 해당하지 않는다.
