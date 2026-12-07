# PR #9888 리뷰 — HWPX 도형 채우기 없음 재저장

## 최종 판정

**승인.** 최신 fresh WASM에서 HWPX 채우기 없음이 두 차례 저장·재열기 후에도 유지됐다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR과 작성자 | [#9888](https://github.com/edwardkim/rhwp/pull/9888) · ArcSolver님 |
| 원 head | `3de3e2f3486168b711224ef2ae14d2b4a10bd1f5` |
| 검증 기준 `devel` | `b120fedb4f5ef4e2251215f3182517e12be47b63` |
| 관련 이슈 | [#9887](https://github.com/edwardkim/rhwp/issues/9887) |

## 변경과 검토 범위

도형 채우기를 없음으로 변경하면 실제 색이 남아 있던 단색 붓을 HWPX에 다시 쓰지 않는다. 색 없음 표식과 음수 무늬 종류를 함께 가진 기존 빈 `winBrush`는 그대로 저장한다. 단색과 HWP 저장을 정상 대조군으로 사용한다.

## 검증 입력과 결과

합성 사각형을 노란 단색으로 채운 후, 속성 조회에 남은 색을 포함해 채우기 없음으로 편집했다. `devel`의 WASM HWPX 재열기 결과는 두 번 모두 `solid`였고 HWP는 두 번 모두 `none`이었다. 원 PR의 Rust 회귀는 저장된 `<hp:rect>`의 `fillBrush`와 다시 연 모델을 함께 검사한다. 변경은 HWPX 저장의 채우기 구문에 한정되므로 시각 검증은 해당하지 않는다.

최신 후보 `b62a153b73`의 fresh WASM에서 HWPX 재열기 두 회 모두 `none`이며, 저장본의 사각형에는 `fillBrush`가 없다. HWP 두 회 재열기는 `none`, 단색 대조군 HWPX 두 회 재열기는 `solid`와 `#FFFF00`을 유지했다. 기준 `devel`과 같은 입력으로 비교했다.

[최종 fresh WASM 반복 저장](../assets/pr9849_9888_9891_9892_20261205/9888/fresh-wasm-repeated-save.json)

## 적용한 원 커밋

- `3dc1365b994829204b668e5490067d6bf2b75dea` → `ff309f58eb`
- `3de3e2f3486168b711224ef2ae14d2b4a10bd1f5` → `fb54452ab8`

통합 후보의 구현은 `b62a153b735b2878210b9895aba8ba3483341a87`에서 검증했다. 이후 증적·보호 자료 갱신에서 저장과 렌더러 구현은 유지됐다. 통합 PR의 최신 CI는 병합 전에 확인한다.

## Merge 후 contributor PR comment 계획

도형의 이전 단색이 다시 나타나는 저장 결함을 해결해 주신 데 감사드린다. 통합 PR과 반복 저장 영수증을 연결하고, 도형의 채우기 없음·단색 대조군·HWP 저장의 결과를 안내한다.
