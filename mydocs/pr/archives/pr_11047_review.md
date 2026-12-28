# PR #11047 검토 — 자리 차지 표가 들어간 문단을 편집한 뒤의 글줄

## 최종 판정

**승인**. Native와 fresh WASM의 모든 비교 쪽이 98% 이상이며 같은 조건의 원 PR 및 기준판 대비 하락이 없다.

대상은 누적 통합판이다. 원본 PR은 직접 병합하지 않는다. 통합 PR 최신 head의 필수 검사 성공, 병합 가능 상태와 작업지시자의 승인 범위를 확인한 뒤 병합한다.

## 접수 정보와 누적 적용

| 원 PR | 작성자 | 대상 | 변경 파일 | 추가 / 삭제 | 검토 당시 병합 상태 |
|---|---|---|---:|---:|---|
| #11047 | @turbobit | devel | 19 | +275 / −7 | MERGEABLE |

- [원 PR #11047](https://github.com/edwardkim/rhwp/pull/11047) · @turbobit · 검토자 @jangster77 · [원 head](https://github.com/edwardkim/rhwp/commit/c0b1ef8dacc2005e6a2ccb6657b42104b60e6a52) `c0b1ef8dacc2005e6a2ccb6657b42104b60e6a52`
- 원 PR CI NEUTRAL 1건, SKIPPED 8건, SUCCESS 31건 · [검사 내역](https://github.com/edwardkim/rhwp/pull/11047/checks)
- 기준판 `a124c511325be4b14ee621b1fce71589fdca66c7` 위 3번째 적용, Rust 검증 코드 `62dc5e8ae9e60a65570dfd2f36940ce331437c10`, Studio 포함 `193339e6938b32a3fe7981a16fc2a0e06abc1d03`, 최종 코드 `692856b53ed5e8edece128c8a7058f7b8ccf2c62`. [체리픽 이력](../assets/integration_11026_11054_20261228/picked.tsv)
- Closes [#11015](https://github.com/edwardkim/rhwp/issues/11015)
- `78140bf2339864c45c0f1551419e907ab2401c69` → `6ab70d009256dac327ff1796cd8bd449a41f3b4c`
- `c0b1ef8dacc2005e6a2ccb6657b42104b60e6a52` → `bb473c87d2037f1b90acd37846500745341ce7d6`

## 변경과 검토 범위

편집으로 줄이 다시 구성되어도 같은 문단이 소유한 자리 차지 표의 높이를 보존한다. #11026과 같은 줄 나눔 코드에 적용되므로 두 편집 동작을 누적 검사했다.

## 메인터너 보정

기여자의 구현을 그대로 반영했다.


## 검증 입력과 결과

충족. 원 head와 통합판의 HWP·HWPX 및 한컴 인쇄본을 파일별로 대조했다. 아래는 두 버전에서 공통인 SHA-256이다.

- [text-beside-own-float.hwp](https://github.com/edwardkim/rhwp/blob/c0b1ef8dacc2005e6a2ccb6657b42104b60e6a52/samples/text-beside-own-float/text-beside-own-float.hwp) · `80a1e280b08aed8f963b255934adbfd3b00e1bc1c34b05e0081aead64d3ec1c7`
- [text-beside-own-float-2024.pdf](https://github.com/edwardkim/rhwp/blob/c0b1ef8dacc2005e6a2ccb6657b42104b60e6a52/pdf/text-beside-own-float/text-beside-own-float-2024.pdf) · `cc6ee63c7ffa1dce931d0f9767eea4023f57e5ad9a94d6bf01abf29fece6580e`

조판에 영향을 주므로 전쪽을 검증했다. Native와 Mac에서 새로 빌드한 WASM의 판정값은 [입력·글꼴·제출표 출처](../assets/integration_11026_11054_20261228/sources.json)와 [Studio 실행 결과](../assets/integration_11026_11054_20261228/studio.tsv)에 기록했다. 누락 쪽과 90% 미만 쪽은 모두 0개다. 공통 조판 원칙과 적용 경계는 [통합 검토](../assets/integration_11026_11054_20261228/README.md)를 따른다.

| 파일 | 경로 | 기준 → 후보 쪽수 | 전쪽 최저 | 확인한 쪽의 기준 → 후보 (%) |
|---|---|---:|---:|---|
| text-beside-own-float.hwp | native | 4 → 4 | 100.00% → 100.00% | 1쪽 100.00 → 100.00 · 2쪽 100.00 → 100.00 · 3쪽 100.00 → 100.00 · 4쪽 100.00 → 100.00 |
| text-beside-own-float.hwp | wasm | 4 → 4 | 100.00% → 100.00% | 1쪽 100.00 → 100.00 · 2쪽 100.00 → 100.00 · 3쪽 100.00 → 100.00 · 4쪽 100.00 → 100.00 |

원 PR 제출표보다 낮은 쪽은 없었다. [전쪽 비교](../assets/integration_11026_11054_20261228/matched.tsv) · [측정과 회귀](../assets/integration_11026_11054_20261228/README.md) · [보호 문서](../assets/integration_11026_11054_20261228/protected.tsv)

## 시각 증적과 남은 차이

- text-beside-own-float 1쪽 native [비교판](../assets/integration_11026_11054_20261228/11047/native/text-beside-own-float/review_001.png) · [오버레이](../assets/integration_11026_11054_20261228/11047/native/text-beside-own-float/overlay_001.png)
- text-beside-own-float 2쪽 native [비교판](../assets/integration_11026_11054_20261228/11047/native/text-beside-own-float/review_002.png) · [오버레이](../assets/integration_11026_11054_20261228/11047/native/text-beside-own-float/overlay_002.png)
- text-beside-own-float 3쪽 native [비교판](../assets/integration_11026_11054_20261228/11047/native/text-beside-own-float/review_003.png) · [오버레이](../assets/integration_11026_11054_20261228/11047/native/text-beside-own-float/overlay_003.png)
- text-beside-own-float 4쪽 native [비교판](../assets/integration_11026_11054_20261228/11047/native/text-beside-own-float/review_004.png) · [오버레이](../assets/integration_11026_11054_20261228/11047/native/text-beside-own-float/overlay_004.png)
- text-beside-own-float 1쪽 wasm [비교판](../assets/integration_11026_11054_20261228/11047/wasm/text-beside-own-float/review_001.png) · [오버레이](../assets/integration_11026_11054_20261228/11047/wasm/text-beside-own-float/overlay_001.png)
- text-beside-own-float 2쪽 wasm [비교판](../assets/integration_11026_11054_20261228/11047/wasm/text-beside-own-float/review_002.png) · [오버레이](../assets/integration_11026_11054_20261228/11047/wasm/text-beside-own-float/overlay_002.png)
- text-beside-own-float 3쪽 wasm [비교판](../assets/integration_11026_11054_20261228/11047/wasm/text-beside-own-float/review_003.png) · [오버레이](../assets/integration_11026_11054_20261228/11047/wasm/text-beside-own-float/overlay_003.png)
- text-beside-own-float 4쪽 wasm [비교판](../assets/integration_11026_11054_20261228/11047/wasm/text-beside-own-float/review_004.png) · [오버레이](../assets/integration_11026_11054_20261228/11047/wasm/text-beside-own-float/overlay_004.png)

## Merge 후 contributor PR comment 계획

두 실제 문서의 문단에 가를 삽입한 뒤 표와 글줄의 위치를 확인했습니다. 저장 형식을 바꿔 재개방해도 글줄이 표 영역으로 올라가지 않았습니다.

병합 SHA로 고정한 원 PR 검토 기록과 위 비교판·오버레이를 첨부하고, 원 head와 판정, 보정 여부와 사유, 통합 PR과 CI 결과를 안내한다. [Visual Sweep 정본](../../manual/verification/visual_sweep_guide.md)에 따라 위 각 쪽의 두 경로를 대응하고 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_11026_11054_20261228/11047/` 아래의 비교판과 오버레이를 `--body-file`로 게시한다. API 재조회와 그림 응답 검사를 거친 뒤 종료한다.
