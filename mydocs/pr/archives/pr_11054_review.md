# PR #11054 검토 — 해양구조선 보고서의 바탕쪽 표와 캡션 아래 글줄

## 최종 판정

**메인터너 보정 후 수용 가능**. Native와 fresh WASM의 모든 비교 쪽이 98% 이상이며 같은 조건의 원 PR 및 기준판 대비 하락이 없다.

대상은 누적 통합판이다. 원본 PR은 직접 병합하지 않는다. 통합 PR 최신 head의 필수 검사 성공, 병합 가능 상태와 작업지시자의 승인 범위를 확인한 뒤 병합한다.

## 접수 정보와 누적 적용

| 원 PR | 작성자 | 대상 | 변경 파일 | 추가 / 삭제 | 검토 당시 병합 상태 |
|---|---|---|---:|---:|---|
| #11054 | @planet6897 | devel | 29 | +1197 / −23 | MERGEABLE |

- [원 PR #11054](https://github.com/edwardkim/rhwp/pull/11054) · @planet6897 · 검토자 @jangster77 · [원 head](https://github.com/edwardkim/rhwp/commit/e055bf14abc61bd1c1818cdb23c269d07c1643ca) `e055bf14abc61bd1c1818cdb23c269d07c1643ca`
- 원 PR CI SKIPPED 7건, SUCCESS 34건 · [검사 내역](https://github.com/edwardkim/rhwp/pull/11054/checks)
- 기준판 `a124c511325be4b14ee621b1fce71589fdca66c7` 위 7번째 적용, Rust 검증 코드 `62dc5e8ae9e60a65570dfd2f36940ce331437c10`, Studio 포함 `193339e6938b32a3fe7981a16fc2a0e06abc1d03`, 최종 코드 `692856b53ed5e8edece128c8a7058f7b8ccf2c62`. [체리픽 이력](../assets/integration_11026_11054_20261228/picked.tsv)
- Refs [문서 #867](https://github.com/planet6897/rhwp-issue-docs/issues/867)
- `e055bf14abc61bd1c1818cdb23c269d07c1643ca` → `616db945aebeed7372efa36bf0285ea5af4b4815`

## 변경과 검토 범위

154쪽 분량은 기준판에서도 같았다. 문단·단 기준 표의 가로 원점과 76쪽 첫 표·위 캡션·아래 글줄의 순서를 점검했다. 77·112·124·134쪽도 인쇄본과 대조했다.

## 메인터너 보정

기준판과 통합판 모두 24쪽 WMF 두 개와 115쪽 EMF 하나를 CanvasKit에서 처리할 수 없었다. [62dc5e8ae9](https://github.com/edwardkim/rhwp/commit/62dc5e8ae9e60a65570dfd2f36940ce331437c10)에서 단일 PNG를 내장한 화면용 변환본만 처리했다. 그림 위치와 자르기를 유지하고, 154쪽 사전 검사와 Chrome의 실제 쪽 이동을 확인했다. 첫 전체 회귀 검사에서 #6140의 사진이 내장 SVG 대신 PNG로 내보내지는 문제를 발견했다. [692856b53e](https://github.com/edwardkim/rhwp/commit/692856b53ed5e8edece128c8a7058f7b8ccf2c62)에서 SVG 출력 시 원본을 다시 해석하도록 분리하고 같은 캐시를 거친 24·115쪽 내장 SVG 검사를 추가했다. [원인과 범위](../assets/integration_11026_11054_20261228/canvaskit-cause.md)

[193339e693](https://github.com/edwardkim/rhwp/commit/193339e6938b32a3fe7981a16fc2a0e06abc1d03)에서 원본 수식 글꼴이 없을 때 98쪽 위첨자 2에 설치된 HyhwpEQ를 쓰도록 했다. 전용 코드·뺄셈표는 제외했고 원본이 있으면 우선한다. [실제 Chrome 검사](../assets/integration_11026_11054_20261228/canvaskit.json)


## 검증 입력과 결과

충족. 원 head와 통합판의 HWP·HWPX 및 한컴 인쇄본을 파일별로 대조했다. 아래는 두 버전에서 공통인 SHA-256이다.

- [coastal-rescue-boat-report.hwp](https://github.com/edwardkim/rhwp/blob/e055bf14abc61bd1c1818cdb23c269d07c1643ca/samples/docs867/coastal-rescue-boat-report.hwp) · `215a390471ba3c3e915d528a05655682356a74f0f7d6e681cf890c51337b8e48`
- [coastal-rescue-boat-report-2020.pdf](https://github.com/edwardkim/rhwp/blob/e055bf14abc61bd1c1818cdb23c269d07c1643ca/pdf/docs867/coastal-rescue-boat-report-2020.pdf) · `ab17b6ae6335ad3419abc8c30ee581c49e773a000a1f2450e521e377fb651231`

조판에 영향을 주므로 전쪽을 검증했다. Native와 Mac에서 새로 빌드한 WASM의 판정값은 [입력·글꼴·제출표 출처](../assets/integration_11026_11054_20261228/sources.json)와 [Studio 실행 결과](../assets/integration_11026_11054_20261228/studio.tsv)에 기록했다. 누락 쪽과 90% 미만 쪽은 모두 0개다. 공통 조판 원칙과 적용 경계는 [통합 검토](../assets/integration_11026_11054_20261228/README.md)를 따른다.

| 파일 | 경로 | 기준 → 후보 쪽수 | 전쪽 최저 | 확인한 쪽의 기준 → 후보 (%) |
|---|---|---:|---:|---|
| coastal-rescue-boat-report.hwp | native | 154 → 154 | 95.40% → 98.77% | 24쪽 98.96 → 99.85 · 76쪽 95.75 → 99.20 · 77쪽 98.17 → 99.99 · 80쪽 98.09 → 98.77 · 98쪽 99.15 → 99.87 · 112쪽 96.88 → 99.52 · 115쪽 98.36 → 99.53 · 122쪽 95.99 → 99.39 · 124쪽 96.75 → 98.84 · 131쪽 96.02 → 99.40 · 134쪽 95.40 → 99.30 |
| coastal-rescue-boat-report.hwp | wasm | 154 → 154 | 95.54% → 98.88% | 24쪽 98.93 → 99.85 · 76쪽 95.85 → 99.29 · 77쪽 98.08 → 99.99 · 80쪽 98.21 → 98.92 · 98쪽 99.12 → 99.86 · 112쪽 96.87 → 99.51 · 115쪽 98.12 → 99.34 · 122쪽 96.07 → 99.39 · 124쪽 96.85 → 98.88 · 131쪽 96.10 → 99.41 · 134쪽 95.54 → 99.30 |

제출표보다 낮은 쪽·출력 경로 조합 96건은 원 PR head를 같은 환경에서 다시 빌드해 대조했다. 같은 원본과 인쇄본, 글꼴, DPI, 호환 설정을 썼을 때 원 PR보다 낮은 쪽은 없었다. [전쪽 비교](../assets/integration_11026_11054_20261228/matched.tsv) · [측정과 회귀](../assets/integration_11026_11054_20261228/README.md) · [보호 문서](../assets/integration_11026_11054_20261228/protected.tsv)

## 시각 증적과 남은 차이

- coastal-rescue-boat-report 24쪽 native [비교판](../assets/integration_11026_11054_20261228/11054/native/coastal-rescue-boat-report/review_024.png) · [오버레이](../assets/integration_11026_11054_20261228/11054/native/coastal-rescue-boat-report/overlay_024.png)
- coastal-rescue-boat-report 76쪽 native [비교판](../assets/integration_11026_11054_20261228/11054/native/coastal-rescue-boat-report/review_076.png) · [오버레이](../assets/integration_11026_11054_20261228/11054/native/coastal-rescue-boat-report/overlay_076.png)
- coastal-rescue-boat-report 77쪽 native [비교판](../assets/integration_11026_11054_20261228/11054/native/coastal-rescue-boat-report/review_077.png) · [오버레이](../assets/integration_11026_11054_20261228/11054/native/coastal-rescue-boat-report/overlay_077.png)
- coastal-rescue-boat-report 80쪽 native [비교판](../assets/integration_11026_11054_20261228/11054/native/coastal-rescue-boat-report/review_080.png) · [오버레이](../assets/integration_11026_11054_20261228/11054/native/coastal-rescue-boat-report/overlay_080.png)
- coastal-rescue-boat-report 98쪽 native [비교판](../assets/integration_11026_11054_20261228/11054/native/coastal-rescue-boat-report/review_098.png) · [오버레이](../assets/integration_11026_11054_20261228/11054/native/coastal-rescue-boat-report/overlay_098.png)
- coastal-rescue-boat-report 112쪽 native [비교판](../assets/integration_11026_11054_20261228/11054/native/coastal-rescue-boat-report/review_112.png) · [오버레이](../assets/integration_11026_11054_20261228/11054/native/coastal-rescue-boat-report/overlay_112.png)
- coastal-rescue-boat-report 115쪽 native [비교판](../assets/integration_11026_11054_20261228/11054/native/coastal-rescue-boat-report/review_115.png) · [오버레이](../assets/integration_11026_11054_20261228/11054/native/coastal-rescue-boat-report/overlay_115.png)
- coastal-rescue-boat-report 122쪽 native [비교판](../assets/integration_11026_11054_20261228/11054/native/coastal-rescue-boat-report/review_122.png) · [오버레이](../assets/integration_11026_11054_20261228/11054/native/coastal-rescue-boat-report/overlay_122.png)
- coastal-rescue-boat-report 124쪽 native [비교판](../assets/integration_11026_11054_20261228/11054/native/coastal-rescue-boat-report/review_124.png) · [오버레이](../assets/integration_11026_11054_20261228/11054/native/coastal-rescue-boat-report/overlay_124.png)
- coastal-rescue-boat-report 131쪽 native [비교판](../assets/integration_11026_11054_20261228/11054/native/coastal-rescue-boat-report/review_131.png) · [오버레이](../assets/integration_11026_11054_20261228/11054/native/coastal-rescue-boat-report/overlay_131.png)
- coastal-rescue-boat-report 134쪽 native [비교판](../assets/integration_11026_11054_20261228/11054/native/coastal-rescue-boat-report/review_134.png) · [오버레이](../assets/integration_11026_11054_20261228/11054/native/coastal-rescue-boat-report/overlay_134.png)
- coastal-rescue-boat-report 24쪽 wasm [비교판](../assets/integration_11026_11054_20261228/11054/wasm/coastal-rescue-boat-report/review_024.png) · [오버레이](../assets/integration_11026_11054_20261228/11054/wasm/coastal-rescue-boat-report/overlay_024.png)
- coastal-rescue-boat-report 76쪽 wasm [비교판](../assets/integration_11026_11054_20261228/11054/wasm/coastal-rescue-boat-report/review_076.png) · [오버레이](../assets/integration_11026_11054_20261228/11054/wasm/coastal-rescue-boat-report/overlay_076.png)
- coastal-rescue-boat-report 77쪽 wasm [비교판](../assets/integration_11026_11054_20261228/11054/wasm/coastal-rescue-boat-report/review_077.png) · [오버레이](../assets/integration_11026_11054_20261228/11054/wasm/coastal-rescue-boat-report/overlay_077.png)
- coastal-rescue-boat-report 80쪽 wasm [비교판](../assets/integration_11026_11054_20261228/11054/wasm/coastal-rescue-boat-report/review_080.png) · [오버레이](../assets/integration_11026_11054_20261228/11054/wasm/coastal-rescue-boat-report/overlay_080.png)
- coastal-rescue-boat-report 98쪽 wasm [비교판](../assets/integration_11026_11054_20261228/11054/wasm/coastal-rescue-boat-report/review_098.png) · [오버레이](../assets/integration_11026_11054_20261228/11054/wasm/coastal-rescue-boat-report/overlay_098.png)
- coastal-rescue-boat-report 112쪽 wasm [비교판](../assets/integration_11026_11054_20261228/11054/wasm/coastal-rescue-boat-report/review_112.png) · [오버레이](../assets/integration_11026_11054_20261228/11054/wasm/coastal-rescue-boat-report/overlay_112.png)
- coastal-rescue-boat-report 115쪽 wasm [비교판](../assets/integration_11026_11054_20261228/11054/wasm/coastal-rescue-boat-report/review_115.png) · [오버레이](../assets/integration_11026_11054_20261228/11054/wasm/coastal-rescue-boat-report/overlay_115.png)
- coastal-rescue-boat-report 122쪽 wasm [비교판](../assets/integration_11026_11054_20261228/11054/wasm/coastal-rescue-boat-report/review_122.png) · [오버레이](../assets/integration_11026_11054_20261228/11054/wasm/coastal-rescue-boat-report/overlay_122.png)
- coastal-rescue-boat-report 124쪽 wasm [비교판](../assets/integration_11026_11054_20261228/11054/wasm/coastal-rescue-boat-report/review_124.png) · [오버레이](../assets/integration_11026_11054_20261228/11054/wasm/coastal-rescue-boat-report/overlay_124.png)
- coastal-rescue-boat-report 131쪽 wasm [비교판](../assets/integration_11026_11054_20261228/11054/wasm/coastal-rescue-boat-report/review_131.png) · [오버레이](../assets/integration_11026_11054_20261228/11054/wasm/coastal-rescue-boat-report/overlay_131.png)
- coastal-rescue-boat-report 134쪽 wasm [비교판](../assets/integration_11026_11054_20261228/11054/wasm/coastal-rescue-boat-report/review_134.png) · [오버레이](../assets/integration_11026_11054_20261228/11054/wasm/coastal-rescue-boat-report/overlay_134.png)

## Merge 후 contributor PR comment 계획

해양구조선 보고서의 머리글 표와 76쪽 캡션 배치를 확인했습니다. 기존에 CanvasKit 사용을 막던 24·115쪽 메타파일 세 개도 화면에서 처리하도록 보완했습니다.

병합 SHA로 고정한 원 PR 검토 기록과 위 비교판·오버레이를 첨부하고, 원 head와 판정, 보정 여부와 사유, 통합 PR과 CI 결과를 안내한다. [Visual Sweep 정본](../../manual/verification/visual_sweep_guide.md)에 따라 위 각 쪽의 두 경로를 대응하고 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_11026_11054_20261228/11054/` 아래의 비교판과 오버레이를 `--body-file`로 게시한다. API 재조회와 그림 응답 검사를 거친 뒤 종료한다.
