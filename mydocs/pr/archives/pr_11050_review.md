# PR #11050 검토 — 문단 둘째 줄 이후에 놓인 그림과 도형의 세로 위치

## 최종 판정

**메인터너 보정 후 수용 가능**. Native와 fresh WASM의 모든 비교 쪽이 98% 이상이며 같은 조건의 원 PR 및 기준판 대비 하락이 없다.

대상은 누적 통합판이다. 원본 PR은 직접 병합하지 않는다. 통합 PR 최신 head의 필수 검사 성공, 병합 가능 상태와 작업지시자의 승인 범위를 확인한 뒤 병합한다.

## 접수 정보와 누적 적용

| 원 PR | 작성자 | 대상 | 변경 파일 | 추가 / 삭제 | 검토 당시 병합 상태 |
|---|---|---|---:|---:|---|
| #11050 | @planet6897 | devel | 30 | +704 / −6 | MERGEABLE |

- [원 PR #11050](https://github.com/edwardkim/rhwp/pull/11050) · @planet6897 · 검토자 @jangster77 · [원 head](https://github.com/edwardkim/rhwp/commit/21b127c3abbb003dc7df73fa945dc4195d081cf0) `21b127c3abbb003dc7df73fa945dc4195d081cf0`
- 원 PR CI NEUTRAL 1건, SKIPPED 8건, SUCCESS 31건 · [검사 내역](https://github.com/edwardkim/rhwp/pull/11050/checks)
- 기준판 `a124c511325be4b14ee621b1fce71589fdca66c7` 위 6번째 적용, Rust 검증 코드 `62dc5e8ae9e60a65570dfd2f36940ce331437c10`, Studio 포함 `193339e6938b32a3fe7981a16fc2a0e06abc1d03`, 최종 코드 `692856b53ed5e8edece128c8a7058f7b8ccf2c62`. [체리픽 이력](../assets/integration_11026_11054_20261228/picked.tsv)
- Refs [문서 #827](https://github.com/planet6897/rhwp-issue-docs/issues/827)
- `7081ac7183a1eb2064a20a5fdf908cb4fe87924c` → `3a5fa7bcebb152faede52b1e220fe917c3ff5782`
- `21b127c3abbb003dc7df73fa945dc4195d081cf0` → `97625f8233a8e7df1e3f017e54c15cba9489ed8a`

## 변경과 검토 범위

문단 첫 줄 대신 개체가 달린 줄을 기준으로 세로 간격을 계산한다. 관세청 보도자료 1쪽의 로고, 해상풍력 사업계획서 7쪽의 그림과 둘로 나뉜 문단의 2쪽을 확인했다. 앞 조각에 남아 있는 개체의 페이지 귀속은 이번 위치 보정 범위에서 제외한다.

## 메인터너 보정

검증 TSV 7개의 CRLF가 누적 변경 공백 검사에서 실패해 [62dc5e8ae9](https://github.com/edwardkim/rhwp/commit/62dc5e8ae9e60a65570dfd2f36940ce331437c10)에서 LF로 통일했다. 표의 수치와 구현은 유지했다.


## 검증 입력과 결과

충족. 원 head와 통합판의 HWP·HWPX 및 한컴 인쇄본을 파일별로 대조했다. 아래는 두 버전에서 공통인 SHA-256이다.

- [customs_press_note.hwpx](https://github.com/edwardkim/rhwp/blob/21b127c3abbb003dc7df73fa945dc4195d081cf0/samples/docs827/customs_press_note.hwpx) · `811ba8dca93199a986409ea54fde65ca19f38152c86112cd9532cf5b839e8323`
- [customs_press_note-2020.pdf](https://github.com/edwardkim/rhwp/blob/21b127c3abbb003dc7df73fa945dc4195d081cf0/pdf/docs827/customs_press_note-2020.pdf) · `3a85104066edaae1b22bedeee56dc61423408d6e861a3faea6b713ca99a4924a`
- [offshore_service_plan.hwp](https://github.com/edwardkim/rhwp/blob/21b127c3abbb003dc7df73fa945dc4195d081cf0/samples/docs827/offshore_service_plan.hwp) · `ecc8852c5ebb585dddf621e743045fb99cb960d2c0284293dcf49c9f5da795e5`
- [offshore_service_plan-2020.pdf](https://github.com/edwardkim/rhwp/blob/21b127c3abbb003dc7df73fa945dc4195d081cf0/pdf/docs827/offshore_service_plan-2020.pdf) · `23d278e33e4f809d26bd09e47d7ab99c1cca9e113f2262cece81f14aff67b27a`
- [split_paragraph_picture.hwp](https://github.com/edwardkim/rhwp/blob/21b127c3abbb003dc7df73fa945dc4195d081cf0/samples/docs827/split_paragraph_picture.hwp) · `e5eed53a33e4715b8ae3b5e4118bf77124d5818630fa32c57f90302fe93a14f1`
- [split_paragraph_picture-2020.pdf](https://github.com/edwardkim/rhwp/blob/21b127c3abbb003dc7df73fa945dc4195d081cf0/pdf/docs827/split_paragraph_picture-2020.pdf) · `cbefc5cb2d733ce4c9750fb41e84384c77bcf956bc6d95e8bb4a5ca98d7ba456`

조판에 영향을 주므로 전쪽을 검증했다. Native와 Mac에서 새로 빌드한 WASM의 판정값은 [입력·글꼴·제출표 출처](../assets/integration_11026_11054_20261228/sources.json)와 [Studio 실행 결과](../assets/integration_11026_11054_20261228/studio.tsv)에 기록했다. 누락 쪽과 90% 미만 쪽은 모두 0개다. 공통 조판 원칙과 적용 경계는 [통합 검토](../assets/integration_11026_11054_20261228/README.md)를 따른다.

| 파일 | 경로 | 기준 → 후보 쪽수 | 전쪽 최저 | 확인한 쪽의 기준 → 후보 (%) |
|---|---|---:|---:|---|
| customs_press_note.hwpx | native | 1 → 1 | 94.98% → 100.00% | 1쪽 94.98 → 100.00 |
| customs_press_note.hwpx | wasm | 1 → 1 | 95.02% → 100.00% | 1쪽 95.02 → 100.00 |
| offshore_service_plan.hwp | native | 32 → 32 | 76.60% → 99.87% | 3쪽 99.87 → 99.87 · 7쪽 76.60 → 100.00 |
| offshore_service_plan.hwp | wasm | 32 → 32 | 76.86% → 99.87% | 3쪽 99.87 → 99.87 · 7쪽 76.86 → 100.00 |
| split_paragraph_picture.hwp | native | 2 → 2 | 87.00% → 100.00% | 1쪽 100.00 → 100.00 · 2쪽 87.00 → 100.00 |
| split_paragraph_picture.hwp | wasm | 2 → 2 | 87.24% → 100.00% | 1쪽 100.00 → 100.00 · 2쪽 87.24 → 100.00 |

제출표보다 낮은 쪽·출력 경로 조합 1건은 원 PR head를 같은 환경에서 다시 빌드해 대조했다. 같은 원본과 인쇄본, 글꼴, DPI, 호환 설정을 썼을 때 원 PR보다 낮은 쪽은 없었다. [전쪽 비교](../assets/integration_11026_11054_20261228/matched.tsv) · [측정과 회귀](../assets/integration_11026_11054_20261228/README.md) · [보호 문서](../assets/integration_11026_11054_20261228/protected.tsv)

## 시각 증적과 남은 차이

- customs_press_note 1쪽 native [비교판](../assets/integration_11026_11054_20261228/11050/native/customs_press_note/review_001.png) · [오버레이](../assets/integration_11026_11054_20261228/11050/native/customs_press_note/overlay_001.png)
- customs_press_note 1쪽 wasm [비교판](../assets/integration_11026_11054_20261228/11050/wasm/customs_press_note/review_001.png) · [오버레이](../assets/integration_11026_11054_20261228/11050/wasm/customs_press_note/overlay_001.png)
- offshore_service_plan 3쪽 native [비교판](../assets/integration_11026_11054_20261228/11050/native/offshore_service_plan/review_003.png) · [오버레이](../assets/integration_11026_11054_20261228/11050/native/offshore_service_plan/overlay_003.png)
- offshore_service_plan 7쪽 native [비교판](../assets/integration_11026_11054_20261228/11050/native/offshore_service_plan/review_007.png) · [오버레이](../assets/integration_11026_11054_20261228/11050/native/offshore_service_plan/overlay_007.png)
- offshore_service_plan 3쪽 wasm [비교판](../assets/integration_11026_11054_20261228/11050/wasm/offshore_service_plan/review_003.png) · [오버레이](../assets/integration_11026_11054_20261228/11050/wasm/offshore_service_plan/overlay_003.png)
- offshore_service_plan 7쪽 wasm [비교판](../assets/integration_11026_11054_20261228/11050/wasm/offshore_service_plan/review_007.png) · [오버레이](../assets/integration_11026_11054_20261228/11050/wasm/offshore_service_plan/overlay_007.png)
- split_paragraph_picture 1쪽 native [비교판](../assets/integration_11026_11054_20261228/11050/native/split_paragraph_picture/review_001.png) · [오버레이](../assets/integration_11026_11054_20261228/11050/native/split_paragraph_picture/overlay_001.png)
- split_paragraph_picture 2쪽 native [비교판](../assets/integration_11026_11054_20261228/11050/native/split_paragraph_picture/review_002.png) · [오버레이](../assets/integration_11026_11054_20261228/11050/native/split_paragraph_picture/overlay_002.png)
- split_paragraph_picture 1쪽 wasm [비교판](../assets/integration_11026_11054_20261228/11050/wasm/split_paragraph_picture/review_001.png) · [오버레이](../assets/integration_11026_11054_20261228/11050/wasm/split_paragraph_picture/overlay_001.png)
- split_paragraph_picture 2쪽 wasm [비교판](../assets/integration_11026_11054_20261228/11050/wasm/split_paragraph_picture/review_002.png) · [오버레이](../assets/integration_11026_11054_20261228/11050/wasm/split_paragraph_picture/overlay_002.png)

## Merge 후 contributor PR comment 계획

로고와 본문 그림의 세로 위치를 세 문서에서 대조했습니다. 쪽을 넘는 문단은 해당 쪽의 기준 줄을 확인했고 앞 조각의 별도 귀속 문제는 해결 범위에 넣지 않았습니다.

병합 SHA로 고정한 원 PR 검토 기록과 위 비교판·오버레이를 첨부하고, 원 head와 판정, 보정 여부와 사유, 통합 PR과 CI 결과를 안내한다. [Visual Sweep 정본](../../manual/verification/visual_sweep_guide.md)에 따라 위 각 쪽의 두 경로를 대응하고 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_11026_11054_20261228/11050/` 아래의 비교판과 오버레이를 `--body-file`로 게시한다. API 재조회와 그림 응답 검사를 거친 뒤 종료한다.
