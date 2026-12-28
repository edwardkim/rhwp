# PR #11045 검토 — 세로쓰기 칸이 든 얇은 이중선 행

## 최종 판정

**승인**. Native와 fresh WASM의 모든 비교 쪽이 98% 이상이며 같은 조건의 원 PR 및 기준판 대비 하락이 없다.

대상은 누적 통합판이다. 원본 PR은 직접 병합하지 않는다. 통합 PR 최신 head의 필수 검사 성공, 병합 가능 상태와 작업지시자의 승인 범위를 확인한 뒤 병합한다.

## 접수 정보와 누적 적용

| 원 PR | 작성자 | 대상 | 변경 파일 | 추가 / 삭제 | 검토 당시 병합 상태 |
|---|---|---|---:|---:|---|
| #11045 | @planet6897 | devel | 27 | +177 / −54 | MERGEABLE |

- [원 PR #11045](https://github.com/edwardkim/rhwp/pull/11045) · @planet6897 · 검토자 @jangster77 · [원 head](https://github.com/edwardkim/rhwp/commit/32b46e06d438859ad43290842057bd165547ec23) `32b46e06d438859ad43290842057bd165547ec23`
- 원 PR CI CANCELLED 1건, FAILURE 1건, NEUTRAL 1건, SKIPPED 17건, SUCCESS 58건 · [검사 내역](https://github.com/edwardkim/rhwp/pull/11045/checks)
- 기준판 `a124c511325be4b14ee621b1fce71589fdca66c7` 위 2번째 적용, Rust 검증 코드 `62dc5e8ae9e60a65570dfd2f36940ce331437c10`, Studio 포함 `193339e6938b32a3fe7981a16fc2a0e06abc1d03`, 최종 코드 `692856b53ed5e8edece128c8a7058f7b8ccf2c62`. [체리픽 이력](../assets/integration_11026_11054_20261228/picked.tsv)
- Closes [#11009](https://github.com/edwardkim/rhwp/issues/11009)
- `32b46e06d438859ad43290842057bd165547ec23` → `0c142b5c8083788fece0b186c62853ce8fc93d30`

## 변경과 검토 범위

저장 줄 폭의 하한 1,440 HU를 실제 높이로 잘못 반영해 두 이중선 행이 두꺼워졌다. 빈 칸과 글자가 있는 칸에서 선언 높이, 글자 한 자와 안 여백의 관계를 구분했다.

## 메인터너 보정

기여자의 구현을 그대로 반영했다.

[기존 실행](https://github.com/edwardkim/rhwp/actions/runs/52213430648)의 Archive E가 시간 제한에 걸렸다. 동일 head [후속 실행](https://github.com/edwardkim/rhwp/actions/runs/52229496589)의 Archive E와 Build & Test는 성공했다. 두 실행의 결과를 분리했다.


## 검증 입력과 결과

충족. 원 head와 통합판의 HWP·HWPX 및 한컴 인쇄본을 파일별로 대조했다. 아래는 두 버전에서 공통인 SHA-256이다.

- [dispute_mediation_notice.hwp](https://github.com/edwardkim/rhwp/blob/32b46e06d438859ad43290842057bd165547ec23/samples/issue11009/dispute_mediation_notice.hwp) · `4cf5b327be09c4a5e6a321adf51604f23dc1b278ebde55e5c134eebee40c4ac4`
- [dispute_mediation_notice-2020.pdf](https://github.com/edwardkim/rhwp/blob/32b46e06d438859ad43290842057bd165547ec23/pdf/issue11009/dispute_mediation_notice-2020.pdf) · `533f71ebfbf31aa29f626b7ae8e4305a15babf27cc357731bd961e51326f1378`
- [dispute_mediation_notice_vertical_empty.hwpx](https://github.com/edwardkim/rhwp/blob/32b46e06d438859ad43290842057bd165547ec23/samples/issue11009/dispute_mediation_notice_vertical_empty.hwpx) · `95e6e34c8c1c43cc3a5558d29004b41169ca20e8b72a28183f8c30f74df98fdd`
- [dispute_mediation_notice_vertical_empty-2020.pdf](https://github.com/edwardkim/rhwp/blob/32b46e06d438859ad43290842057bd165547ec23/pdf/issue11009/dispute_mediation_notice_vertical_empty-2020.pdf) · `a90a30e3f69a4a318acddcb02b4ad98fd67a9993183da57edd1dc9abf8189e0d`
- [dispute_mediation_notice_vertical_text.hwpx](https://github.com/edwardkim/rhwp/blob/32b46e06d438859ad43290842057bd165547ec23/samples/issue11009/dispute_mediation_notice_vertical_text.hwpx) · `b1455e7df630245536fb51a9cab4ef4c6296359149409c9a9742b78992aa0bf1`
- [dispute_mediation_notice_vertical_text-2020.pdf](https://github.com/edwardkim/rhwp/blob/32b46e06d438859ad43290842057bd165547ec23/pdf/issue11009/dispute_mediation_notice_vertical_text-2020.pdf) · `5dd9d258545579222dab4295bbf0f216886dce06f7f4e195b107542ccc50f9b6`

조판에 영향을 주므로 전쪽을 검증했다. Native와 Mac에서 새로 빌드한 WASM의 판정값은 [입력·글꼴·제출표 출처](../assets/integration_11026_11054_20261228/sources.json)와 [Studio 실행 결과](../assets/integration_11026_11054_20261228/studio.tsv)에 기록했다. 누락 쪽과 90% 미만 쪽은 모두 0개다. 공통 조판 원칙과 적용 경계는 [통합 검토](../assets/integration_11026_11054_20261228/README.md)를 따른다.

| 파일 | 경로 | 기준 → 후보 쪽수 | 전쪽 최저 | 확인한 쪽의 기준 → 후보 (%) |
|---|---|---:|---:|---|
| dispute_mediation_notice.hwp | native | 1 → 1 | 58.40% → 100.00% | 1쪽 58.40 → 100.00 |
| dispute_mediation_notice.hwp | wasm | 1 → 1 | 58.48% → 100.00% | 1쪽 58.48 → 100.00 |
| dispute_mediation_notice_vertical_empty.hwpx | native | 1 → 1 | 31.01% → 99.99% | 1쪽 31.01 → 99.99 |
| dispute_mediation_notice_vertical_empty.hwpx | wasm | 1 → 1 | 31.41% → 99.98% | 1쪽 31.41 → 99.98 |
| dispute_mediation_notice_vertical_text.hwpx | native | 1 → 1 | 32.37% → 99.65% | 1쪽 32.37 → 99.65 |
| dispute_mediation_notice_vertical_text.hwpx | wasm | 1 → 1 | 32.80% → 99.64% | 1쪽 32.80 → 99.64 |

제출표보다 낮은 쪽·출력 경로 조합 2건은 원 PR head를 같은 환경에서 다시 빌드해 대조했다. 같은 원본과 인쇄본, 글꼴, DPI, 호환 설정을 썼을 때 원 PR보다 낮은 쪽은 없었다. [전쪽 비교](../assets/integration_11026_11054_20261228/matched.tsv) · [측정과 회귀](../assets/integration_11026_11054_20261228/README.md) · [보호 문서](../assets/integration_11026_11054_20261228/protected.tsv)

## 시각 증적과 남은 차이

- dispute_mediation_notice 1쪽 native [비교판](../assets/integration_11026_11054_20261228/11045/native/dispute_mediation_notice/review_001.png) · [오버레이](../assets/integration_11026_11054_20261228/11045/native/dispute_mediation_notice/overlay_001.png)
- dispute_mediation_notice 1쪽 wasm [비교판](../assets/integration_11026_11054_20261228/11045/wasm/dispute_mediation_notice/review_001.png) · [오버레이](../assets/integration_11026_11054_20261228/11045/wasm/dispute_mediation_notice/overlay_001.png)
- dispute_mediation_notice_vertical_empty 1쪽 native [비교판](../assets/integration_11026_11054_20261228/11045/native/dispute_mediation_notice_vertical_empty/review_001.png) · [오버레이](../assets/integration_11026_11054_20261228/11045/native/dispute_mediation_notice_vertical_empty/overlay_001.png)
- dispute_mediation_notice_vertical_empty 1쪽 wasm [비교판](../assets/integration_11026_11054_20261228/11045/wasm/dispute_mediation_notice_vertical_empty/review_001.png) · [오버레이](../assets/integration_11026_11054_20261228/11045/wasm/dispute_mediation_notice_vertical_empty/overlay_001.png)
- dispute_mediation_notice_vertical_text 1쪽 native [비교판](../assets/integration_11026_11054_20261228/11045/native/dispute_mediation_notice_vertical_text/review_001.png) · [오버레이](../assets/integration_11026_11054_20261228/11045/native/dispute_mediation_notice_vertical_text/overlay_001.png)
- dispute_mediation_notice_vertical_text 1쪽 wasm [비교판](../assets/integration_11026_11054_20261228/11045/wasm/dispute_mediation_notice_vertical_text/review_001.png) · [오버레이](../assets/integration_11026_11054_20261228/11045/wasm/dispute_mediation_notice_vertical_text/overlay_001.png)

## Merge 후 contributor PR comment 계획

분쟁조정회부 통지서와 세로쓰기 칸을 바꾼 두 변형을 확인했습니다. 원본의 이중선 아래 행이 밀리던 현상이 사라졌습니다.

병합 SHA로 고정한 원 PR 검토 기록과 위 비교판·오버레이를 첨부하고, 원 head와 판정, 보정 여부와 사유, 통합 PR과 CI 결과를 안내한다. [Visual Sweep 정본](../../manual/verification/visual_sweep_guide.md)에 따라 위 각 쪽의 두 경로를 대응하고 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_11026_11054_20261228/11045/` 아래의 비교판과 오버레이를 `--body-file`로 게시한다. API 재조회와 그림 응답 검사를 거친 뒤 종료한다.
