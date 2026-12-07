# PR #10017 리뷰 — 기존 글자 겹치기의 저장된 내부 크기 편집

## 최종 판정

**승인.** 로컬 통합 후보 `b5285f2331bd`에서 원 PR의 변경을 검증했습니다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR | [#10017](https://github.com/edwardkim/rhwp/pull/10017) · `ArcSolver` · devel |
| 원 head | `531eda3c6d5cf0ba968665fa61c01cb4c3ff25bc` |
| 기준 devel | `13aec302fce22bc112653673261fb83279268e7d` |
| 통합 코드 후보 | `b5285f2331bdfc0b98c9486a89994f4cdebd71b2` |
| 관련 이슈 | [#10011](https://github.com/edwardkim/rhwp/issues/10011) |

## 변경과 검토 범위

- 기존 겹치기의 저장 내부 크기 3을 그대로 주면 다른 속성은 수정된다.
- 다른 범위 밖 크기와 신규 겹치기의 범위 밖 크기는 거절한다.
- 한컴 저장 HWP·HWPX 두 종류에서 고친 모양과 기존 내부 크기를 각각 두 번 저장한 뒤 확인한다.

## 체리픽과 보정

| 원 커밋 | 통합 커밋 |
| --- | --- |
| `df14d1a0c13518086b77d3d34a8ee36a5a3122d2` | `4101fd383cb98785fcfc4726e7519bd5864b016d` |
| `531eda3c6d5cf0ba968665fa61c01cb4c3ff25bc` | `ef6474a67274a760ba47585d1e4b700adb4c865f` |

## 최신 devel 재현

원본 HWP·HWPX 모두 내부 크기 3을 그대로 둔 편집이 거절됐다.

## 검증 입력과 결과


## 현재 코드 실측

- 최종 WASM에서 한컴이 저장한 HWP·HWPX의 내부 크기 3을 그대로 유지하며 겹치기 모양을 수정했다. HWP·HWPX 두 형식의 두 차례 저장·재열기에서 크기 3과 편집값이 그대로 남았다. 새 겹치기의 범위 밖 크기와 기존 값에서 다른 범위 밖 크기로의 변경은 거절됐다.

## 재현 증적

- [두 형식에서 내부 크기·편집값 검증](../assets/planet_arc_10013_20261207/studio/edit-save-results.json)

## 통합 후보의 로컬 검사

최소 글꼴 환경의 Rust 회귀와 Native Skia 검사 결과입니다. [검증 기록](../assets/planet_arc_10013_20261207/rust-validation.json)

## Merge 후 contributor PR comment 계획

- 원 head와 **승인** 판정을 본문의 체리픽·검증 기록과 함께 확인합니다. 통합 PR 링크, 실제 병합 SHA, 통과한 검사, 원 기여에 대한 감사를 남깁니다.
- 기능 검증 결과와 위의 실제 재현 증적을 연결합니다.
