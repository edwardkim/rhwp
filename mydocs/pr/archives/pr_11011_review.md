# PR #11011 검토 — OLE 순서도의 클립과 새 쪽의 표

## 최종 판정

**승인**. 검토한 문서 2종은 Native와 fresh WASM 각각 77쪽이며 각 쪽의 raw 실루엣이 98% 이상이다. 통합 PR의 원격 검사는 별도로 확인한다.

## 접수 정보

- [#11011](https://github.com/edwardkim/rhwp/pull/11011) · @planet6897 · [원본 커밋](https://github.com/edwardkim/rhwp/commit/22f64892b4a12ab1d1c81a9ff362766895ed77d4) `22f64892b4a12ab1d1c81a9ff362766895ed77d4`
- 지정 검토자 @jangster77 · [원 PR CI](https://github.com/edwardkim/rhwp/actions/runs/52183334769) 성공 33건, 건너뜀 7건, 중립 0건.
- 기준판 `9e96b23e110c27bf0a0144466a42d674bc3a4d63`, 렌더러 `962c8ac5e836d0c861c86da88bd7237a07850a41`. [체리픽 이력](../assets/integration_11005_11034_20261228/picked.tsv) 중 4번째 PR이며 적용 중 코드 충돌은 없었다.
- `f0f9befe25` → `772d2db534`, `22f64892b4` → `b30be58acc`
- 외부 문서 이슈 참조. 해당 저장소의 상태는 변경하지 않는다.

## 변경과 검토 범위

문서 이슈 [#870](https://github.com/planet6897/rhwp-issue-docs/issues/870)과 [#772](https://github.com/planet6897/rhwp-issue-docs/issues/772)를 구분했다. WMF 제외 클립이 실제 모양에서 사용될 때만 기록되는지, 저장한 그리기 상태를 복귀할 때 클립이 유지되는지, 무늬 브러시가 전체 그림으로 잘못 선택되지 않는지 확인했다. 표가 밀어낸 폭 0인 첫 줄도 별도로 확인했다.

## 메인터너 보정

기여자의 구현을 그대로 수용했다. 검증 환경의 차이는 코드 변경 사유로 삼지 않았다.

## 검증과 직접 판독

안전진단 42~44쪽의 순서도 상자와 연결선이 다시 보인다. Native 42쪽 29.82% → 98.44%, 43쪽 25.21% → 99.86%, 44쪽 26.29% → 100.00%다. 46쪽은 54.41% → 100.00%, 정책검토 8쪽은 6.97% → 99.64%다. 외부 저장소 이슈는 참조로 남긴다.

| 문서 | 기준 → 후보 쪽수 | 인쇄본 쪽수 | Native 최저 | WASM 최저 |
|---|---:|---:|---:|---:|
| policy_review_agenda.hwp | 24 → 24 | 24 | 98.94% | 98.95% |
| safety_diagnosis_ch2.hwp | 53 → 53 | 53 | 98.44% | 99.60% |

제출 TSV보다 낮았던 측정은 6건이다. 원 PR의 검토 커밋을 다시 빌드하고 같은 문서, 인쇄본, 글꼴 목록, 호환 세대, 96 DPI와 출력 경로를 적용해 대조했다. 재측정에서 후보가 원 PR보다 낮은 쪽은 없다. [해당 쪽의 픽셀 비교](../assets/integration_11005_11034_20261228/rgb.tsv)와 [원 PR 재측정](../assets/integration_11005_11034_20261228/matched.tsv)에서 확인할 수 있다.

[측정 조건 및 회귀](../assets/integration_11005_11034_20261228/README.md) · [전쪽 비교표](../assets/integration_11005_11034_20261228/matched.tsv) · [쪽별 이미지](../assets/integration_11005_11034_20261228/images.md) · [보호 문서](../assets/integration_11005_11034_20261228/protected.tsv)

대표 견본 `safety_diagnosis_ch2` 43쪽의 [native review](../assets/integration_11005_11034_20261228/11011/native/safety_diagnosis_ch2/review_043.png) · [native overlay](../assets/integration_11005_11034_20261228/11011/native/safety_diagnosis_ch2/overlay_043.png) · [wasm review](../assets/integration_11005_11034_20261228/11011/wasm/safety_diagnosis_ch2/review_043.png) · [wasm overlay](../assets/integration_11005_11034_20261228/11011/wasm/safety_diagnosis_ch2/overlay_043.png)

## Merge 후 contributor PR comment 계획

안전진단 42~44쪽의 순서도와 정책검토 8쪽의 표가 인쇄본과 같은 쪽에 놓인 것을 확인했습니다. 외부 문서 이슈 두 건은 원래 저장소에서 추적할 수 있도록 참조했습니다.

검토 head와 위 판정, 병합된 통합 PR, 회귀·CI 결과를 함께 안내한다. 이 PR의 [쪽별 이미지](../assets/integration_11005_11034_20261228/images.md)에서 각 주장에 대응하는 Native와 WASM 비교판과 오버레이를 병합 SHA로 고정해 표시한다. 보정이 있으면 이유와 커밋 링크를 포함한다.
