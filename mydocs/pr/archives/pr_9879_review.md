# PR #9879 통합 검토 — 중첩 표·부동 개체 편집과 문서 필드 저장

## 판정

**메인터너 보정 후 승인.** 원 PR 9건을 통합했습니다. #9754는 최신 devel과의 셀 속성 편집 충돌을
해소하고 Native 저장 스트림 무효화의 회귀 가드를 실제 위임 경로와 일치시켰습니다. #9876은 저장 후
다시 열린 바탕쪽에서 현재 쪽과 전체 쪽 수를 표시하도록 보정했습니다.

| 원 PR | 판정 |
| --- | --- |
| [#9754](pr_9754_review.md) | 충돌 해결·메인터너 검증 보정 후 승인 |
| [#9851](pr_9851_review.md) | 승인 |
| [#9852](pr_9852_review.md) | 승인 |
| [#9853](pr_9853_review.md) | 승인 |
| [#9854](pr_9854_review.md) | 승인 |
| [#9856](pr_9856_review.md) | 승인 |
| [#9857](pr_9857_review.md) | 승인 |
| [#9872](pr_9872_review.md) | 승인 |
| [#9876](pr_9876_review.md) | 메인터너 보정 후 승인 |

## 검증

- 최종 회귀 커밋 `ad0c0fe691d55892904cc8e341a6f2f981917e16`의 전체 Rust 회귀 14,560건이 통과했습니다. Native Skia 4,244건, Studio 2,845건, release 라이브러리 3,979건도 통과했습니다.
- 한컴 2020·2024의 Hancom PDF Print와 대조했습니다. 주 비교 56쪽과 추가 재현 5쪽은 Native와 fresh WASM에서 모두 98% 이상이었습니다.
- #9856은 같은 Mac에서 원 PR head와 통합 후보가 각각 출력한 Native 18쪽과 fresh WASM 18쪽의 PNG가 바이트 단위로 일치했습니다.
- 보호문서 23개·2,023쪽을 두 출력으로 확인해 정본과 같은 Mac의 devel 대비 하락이 없었습니다. 기여자 공통 검사 8조건도 통과했습니다. [검증 자료](../assets/integration_9146_20261205/README.md)

## 원격 CI

코드 제출 head `2d8900120301c78c560075828c77133bd219dc5e`의 검사 34건이 성공했고 5건이 건너뛰었습니다.

- Archive A–E와 Native Skia, Lint, Frontend package gates, 필수 Build & Test를 통과했습니다. [전체 CI](https://github.com/edwardkim/rhwp/actions/runs/47394372249)
- 실제 CanvasKit 준비 검사와 Canvas Render Diff를 통과했습니다. [Canvas visual diff](https://github.com/edwardkim/rhwp/actions/runs/47394371863/job/145256058994)
- [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/47394372068), [어댑터 비교](https://github.com/edwardkim/rhwp/actions/runs/47394371989), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/47394371948), [Print receipt](https://github.com/edwardkim/rhwp/actions/runs/47394371858), [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/47400292821)도 통과했습니다.

이 기록을 추가한 head의 필수 검사를 확인한 뒤 병합합니다. #9146과 #8138은 Studio 편집 명령의 중첩 경로를 계속 추적합니다.
