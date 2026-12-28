# PR #11049 검토 — 각주의 옛 수식과 여러 줄 수식의 등호

## 최종 판정

**승인**. Native와 fresh WASM의 모든 비교 쪽이 98% 이상이며 같은 조건의 원 PR 및 기준판 대비 하락이 없다.

대상은 누적 통합판이다. 원본 PR은 직접 병합하지 않는다. 통합 PR 최신 head의 필수 검사 성공, 병합 가능 상태와 작업지시자의 승인 범위를 확인한 뒤 병합한다.

## 접수 정보와 누적 적용

| 원 PR | 작성자 | 대상 | 변경 파일 | 추가 / 삭제 | 검토 당시 병합 상태 |
|---|---|---|---:|---:|---|
| #11049 | @planet6897 | devel | 28 | +1252 / −9 | MERGEABLE |

- [원 PR #11049](https://github.com/edwardkim/rhwp/pull/11049) · @planet6897 · 검토자 @jangster77 · [원 head](https://github.com/edwardkim/rhwp/commit/6cadb5ea7d427e74a01f10407effac6c7fa27f43) `6cadb5ea7d427e74a01f10407effac6c7fa27f43`
- 원 PR CI SKIPPED 7건, SUCCESS 34건 · [검사 내역](https://github.com/edwardkim/rhwp/pull/11049/checks)
- 기준판 `a124c511325be4b14ee621b1fce71589fdca66c7` 위 5번째 적용, Rust 검증 코드 `62dc5e8ae9e60a65570dfd2f36940ce331437c10`, Studio 포함 `193339e6938b32a3fe7981a16fc2a0e06abc1d03`, 최종 코드 `692856b53ed5e8edece128c8a7058f7b8ccf2c62`. [체리픽 이력](../assets/integration_11026_11054_20261228/picked.tsv)
- Refs [문서 #868](https://github.com/planet6897/rhwp-issue-docs/issues/868)
- `6cadb5ea7d427e74a01f10407effac6c7fa27f43` → `b6a9c8cd487e72427a9b05d05677cd94d8ac79a2`

## 변경과 검토 범위

본문과 달리 각주에는 별도 배치 항목이 없는 옛 수식이 있었다. 20·131쪽의 각주 수식과 27쪽 대조군을 검사했다. 정렬 기호가 모든 줄에 있는 경우에만 등호를 묶는 분기도 확인했다.

## 메인터너 보정

기여자의 구현을 그대로 반영했다.


## 검증 입력과 결과

충족. 원 head와 통합판의 HWP·HWPX 및 한컴 인쇄본을 파일별로 대조했다. 아래는 두 버전에서 공통인 SHA-256이다.

- [red-crab-loss-survey.hwp](https://github.com/edwardkim/rhwp/blob/6cadb5ea7d427e74a01f10407effac6c7fa27f43/samples/docs868/red-crab-loss-survey.hwp) · `e8791bfcaa3b227fd8e8f54eaa0913e997c971ea21d2af0d816ea5efab40f84a`
- [red-crab-loss-survey-2020.pdf](https://github.com/edwardkim/rhwp/blob/6cadb5ea7d427e74a01f10407effac6c7fa27f43/pdf/docs868/red-crab-loss-survey-2020.pdf) · `559acc00a0dcd18882fcf6337e4f6b9bded87732bdef67276181801fe1d032c5`

조판에 영향을 주므로 전쪽을 검증했다. Native와 Mac에서 새로 빌드한 WASM의 판정값은 [입력·글꼴·제출표 출처](../assets/integration_11026_11054_20261228/sources.json)와 [Studio 실행 결과](../assets/integration_11026_11054_20261228/studio.tsv)에 기록했다. 누락 쪽과 90% 미만 쪽은 모두 0개다. 공통 조판 원칙과 적용 경계는 [통합 검토](../assets/integration_11026_11054_20261228/README.md)를 따른다.

| 파일 | 경로 | 기준 → 후보 쪽수 | 전쪽 최저 | 확인한 쪽의 기준 → 후보 (%) |
|---|---|---:|---:|---|
| red-crab-loss-survey.hwp | native | 138 → 138 | 93.87% → 98.47% | 20쪽 97.82 → 99.61 · 27쪽 99.87 → 99.87 · 131쪽 93.87 → 98.47 |
| red-crab-loss-survey.hwp | wasm | 138 → 138 | 93.86% → 98.50% | 20쪽 97.84 → 99.62 · 27쪽 99.87 → 99.87 · 131쪽 93.86 → 98.50 |

제출표보다 낮은 쪽·출력 경로 조합 30건은 원 PR head를 같은 환경에서 다시 빌드해 대조했다. 같은 원본과 인쇄본, 글꼴, DPI, 호환 설정을 썼을 때 원 PR보다 낮은 쪽은 없었다. [전쪽 비교](../assets/integration_11026_11054_20261228/matched.tsv) · [측정과 회귀](../assets/integration_11026_11054_20261228/README.md) · [보호 문서](../assets/integration_11026_11054_20261228/protected.tsv)

## 시각 증적과 남은 차이

- red-crab-loss-survey 20쪽 native [비교판](../assets/integration_11026_11054_20261228/11049/native/red-crab-loss-survey/review_020.png) · [오버레이](../assets/integration_11026_11054_20261228/11049/native/red-crab-loss-survey/overlay_020.png)
- red-crab-loss-survey 27쪽 native [비교판](../assets/integration_11026_11054_20261228/11049/native/red-crab-loss-survey/review_027.png) · [오버레이](../assets/integration_11026_11054_20261228/11049/native/red-crab-loss-survey/overlay_027.png)
- red-crab-loss-survey 131쪽 native [비교판](../assets/integration_11026_11054_20261228/11049/native/red-crab-loss-survey/review_131.png) · [오버레이](../assets/integration_11026_11054_20261228/11049/native/red-crab-loss-survey/overlay_131.png)
- red-crab-loss-survey 20쪽 wasm [비교판](../assets/integration_11026_11054_20261228/11049/wasm/red-crab-loss-survey/review_020.png) · [오버레이](../assets/integration_11026_11054_20261228/11049/wasm/red-crab-loss-survey/overlay_020.png)
- red-crab-loss-survey 27쪽 wasm [비교판](../assets/integration_11026_11054_20261228/11049/wasm/red-crab-loss-survey/review_027.png) · [오버레이](../assets/integration_11026_11054_20261228/11049/wasm/red-crab-loss-survey/overlay_027.png)
- red-crab-loss-survey 131쪽 wasm [비교판](../assets/integration_11026_11054_20261228/11049/wasm/red-crab-loss-survey/review_131.png) · [오버레이](../assets/integration_11026_11054_20261228/11049/wasm/red-crab-loss-survey/overlay_131.png)

## Merge 후 contributor PR comment 계획

홍게 피해 조사 보고서 138쪽을 대조했습니다. 20·131쪽의 각주 수식과 131쪽의 등호 위치를 집중 확인했습니다.

병합 SHA로 고정한 원 PR 검토 기록과 위 비교판·오버레이를 첨부하고, 원 head와 판정, 보정 여부와 사유, 통합 PR과 CI 결과를 안내한다. [Visual Sweep 정본](../../manual/verification/visual_sweep_guide.md)에 따라 위 각 쪽의 두 경로를 대응하고 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_11026_11054_20261228/11049/` 아래의 비교판과 오버레이를 `--body-file`로 게시한다. API 재조회와 그림 응답 검사를 거친 뒤 종료한다.
