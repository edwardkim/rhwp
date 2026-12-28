# PR #11048 검토 — 표가 섞인 문단의 누락 글자와 어울림 흐름

## 최종 판정

**승인**. Native와 fresh WASM의 모든 비교 쪽이 98% 이상이며 같은 조건의 원 PR 및 기준판 대비 하락이 없다.

대상은 누적 통합판이다. 원본 PR은 직접 병합하지 않는다. 통합 PR 최신 head의 필수 검사 성공, 병합 가능 상태와 작업지시자의 승인 범위를 확인한 뒤 병합한다.

## 접수 정보와 누적 적용

| 원 PR | 작성자 | 대상 | 변경 파일 | 추가 / 삭제 | 검토 당시 병합 상태 |
|---|---|---|---:|---:|---|
| #11048 | @turbobit | devel | 33 | +1527 / −81 | MERGEABLE |

- [원 PR #11048](https://github.com/edwardkim/rhwp/pull/11048) · @turbobit · 검토자 @jangster77 · [원 head](https://github.com/edwardkim/rhwp/commit/05df0e365858baa222cee470b03c0fccff881a08) `05df0e365858baa222cee470b03c0fccff881a08`
- 원 PR CI NEUTRAL 1건, SKIPPED 8건, SUCCESS 31건 · [검사 내역](https://github.com/edwardkim/rhwp/pull/11048/checks)
- 기준판 `a124c511325be4b14ee621b1fce71589fdca66c7` 위 4번째 적용, Rust 검증 코드 `62dc5e8ae9e60a65570dfd2f36940ce331437c10`, Studio 포함 `193339e6938b32a3fe7981a16fc2a0e06abc1d03`, 최종 코드 `692856b53ed5e8edece128c8a7058f7b8ccf2c62`. [체리픽 이력](../assets/integration_11026_11054_20261228/picked.tsv)
- Closes [#10916](https://github.com/edwardkim/rhwp/issues/10916) · Closes [#10940](https://github.com/edwardkim/rhwp/issues/10940)
- `559c18d7c63e06ede882355780b5edcac7106afa` → `f1f89735ab2cfbd15a7c4309137f669f046ee72f`
- `7051fbc5436b813c766944b127707536d5a21c19` → `a8c0f03d0b07b019fd2c84371e4261cdcbd19f70`
- `604ddad39a8da356bbfbfeafbdf0bde2f24a1ac2` → `eea99edae30d3cecb122452ab6bfc0098de3dd5f`
- `05df0e365858baa222cee470b03c0fccff881a08` → `2bec81f05b101f8c78dcb28c79ba80ef2373135e`

## 변경과 검토 범위

떠 있는 표의 자리 차지와 어울림을 따로 검사했다. #11026의 줄 나눔과 #11047의 자리 차지 높이를 유지하면서 다음 문단의 시작과 표 옆 글줄을 함께 확인했다.

## 메인터너 보정

기여자의 구현을 그대로 반영했다.

#11070 병합 전 자리 차지 사례는 46자 중 8자만 보였고, 새 devel에서도 46자를 모두 표시한다. 새 기준과 통합판의 차이는 어울림 및 표 주위 글줄 배치로 판정한다.


## 검증 입력과 결과

충족. 원 head와 통합판의 HWP·HWPX 및 한컴 인쇄본을 파일별로 대조했다. 아래는 두 버전에서 공통인 SHA-256이다.

- [lines-beside-wrapping-table.hwp](https://github.com/edwardkim/rhwp/blob/05df0e365858baa222cee470b03c0fccff881a08/samples/lines-beside-wrapping-table/lines-beside-wrapping-table.hwp) · `04dadf192f3706be146f4b30987f4e88fbf38c363a4be6741170cd665f23fc48`
- [lines-beside-wrapping-table-2024.pdf](https://github.com/edwardkim/rhwp/blob/05df0e365858baa222cee470b03c0fccff881a08/pdf/lines-beside-wrapping-table/lines-beside-wrapping-table-2024.pdf) · `b6a7a1ec50089a947d2be536b8dde0a681624b9811864bb5d24222245361f45c`

조판에 영향을 주므로 전쪽을 검증했다. Native와 Mac에서 새로 빌드한 WASM의 판정값은 [입력·글꼴·제출표 출처](../assets/integration_11026_11054_20261228/sources.json)와 [Studio 실행 결과](../assets/integration_11026_11054_20261228/studio.tsv)에 기록했다. 누락 쪽과 90% 미만 쪽은 모두 0개다. 공통 조판 원칙과 적용 경계는 [통합 검토](../assets/integration_11026_11054_20261228/README.md)를 따른다.

| 파일 | 경로 | 기준 → 후보 쪽수 | 전쪽 최저 | 확인한 쪽의 기준 → 후보 (%) |
|---|---|---:|---:|---|
| lines-beside-wrapping-table.hwp | native | 1 → 1 | 17.66% → 100.00% | 1쪽 17.66 → 100.00 |
| lines-beside-wrapping-table.hwp | wasm | 1 → 1 | 17.63% → 100.00% | 1쪽 17.63 → 100.00 |

원 PR 제출표보다 낮은 쪽은 없었다. [전쪽 비교](../assets/integration_11026_11054_20261228/matched.tsv) · [측정과 회귀](../assets/integration_11026_11054_20261228/README.md) · [보호 문서](../assets/integration_11026_11054_20261228/protected.tsv)

## 시각 증적과 남은 차이

- lines-beside-wrapping-table 1쪽 native [비교판](../assets/integration_11026_11054_20261228/11048/native/lines-beside-wrapping-table/review_001.png) · [오버레이](../assets/integration_11026_11054_20261228/11048/native/lines-beside-wrapping-table/overlay_001.png)
- lines-beside-wrapping-table 1쪽 wasm [비교판](../assets/integration_11026_11054_20261228/11048/wasm/lines-beside-wrapping-table/review_001.png) · [오버레이](../assets/integration_11026_11054_20261228/11048/wasm/lines-beside-wrapping-table/overlay_001.png)

## Merge 후 contributor PR comment 계획

자리 차지 표와 함께 있는 문단에서 글자 누락이 사라졌습니다. 어울림 표 옆 글줄과 다음 문단의 겹침도 함께 확인했습니다.

병합 SHA로 고정한 원 PR 검토 기록과 위 비교판·오버레이를 첨부하고, 원 head와 판정, 보정 여부와 사유, 통합 PR과 CI 결과를 안내한다. [Visual Sweep 정본](../../manual/verification/visual_sweep_guide.md)에 따라 위 각 쪽의 두 경로를 대응하고 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_11026_11054_20261228/11048/` 아래의 비교판과 오버레이를 `--body-file`로 게시한다. API 재조회와 그림 응답 검사를 거친 뒤 종료한다.
