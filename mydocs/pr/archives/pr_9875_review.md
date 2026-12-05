# PR #9875 통합 검토 — 자리차지 표와 PDF 편집 가져오기

## 판정

**메인터너 보정 후 승인.** 원 PR 두 건을 충돌 없이 체리픽했다. #9861의 대응 범위에 이전 rhwp 12바이트 1단 저장본의 간격·구분선 보존을 추가했다. 기록 커밋의 검사가 성공하고 최종 병합 상태를 확인하면 병합한다.

| 원 PR | 판정 및 증적 |
| --- | --- |
| #9860 | 승인. [자리차지 표 검토](pr_9860_review.md) |
| #9861 | 메인터너 보정 후 승인. [PDF 편집 가져오기 검토](pr_9861_review.md) |

## 로컬 검증

- 코드 `62a500a295afa78f64a8497e1e4bb2812b7c6a3f`에서 전체 Rust 회귀 14,501건 통과, 실패 0, 제외 45. Native Skia 라이브러리 및 CI 통합 모듈 21개도 통과했다.
- Native·fresh WASM 145쪽의 최저는 99.30%다. 편집 가져오기 6건과 한컴 2020·2024 Print의 Native·fresh WASM 24조건은 모두 100.00%다.
- 정본 보호 문서 Native·fresh WASM 각각 23조건·2,023쪽에서 공식 표시값 하락이 없었으며, 기여자 공통 검증 8조건도 통과했다.
- 실제 macOS Chrome에서 로컬 글꼴 1,632개를 감지했다. 기본 Canvas2D와 명시적 CanvasKit으로 13·15·24쪽을 표시했고, 기본 인쇄 미리보기는 145쪽을 모두 준비했다. 해당 브라우저 경로에서 Visual Sweep의 글꼴 후보 일괄 등록 한도 오류는 발생하지 않았다. 명시적 CanvasKit의 첫 로컬 글꼴 준비 시간은 이 실행에서 약 21초였다.
- [전쪽 TSV, 대표 review·overlay, Studio 15쪽과 인쇄 미리보기](../assets/pr9860_9861_integration_20261204/README.md)

## 코드 후보 CI

제출 head `a9206feef54501a2f43383844f44292319f8e64b`의 [CI](https://github.com/edwardkim/rhwp/actions/runs/47359286399), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/47359286429), [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/47359286149), [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/47359286308), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/47359286235), [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/47365708563)가 통과했다.

병합 후에는 원 PR 두 건에 검토 결과와 증적을 남기고 종료한다. #8481과 #8406은 남은 범위를 추적한다.
