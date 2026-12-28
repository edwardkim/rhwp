# PR #11074 검토 — 연락처 표 다음 줄에 붙은 글상자

## 최종 판정

**메인터너 보정 후 승인** — 첨부 인쇄본 4개의 파일명에는 2020이 들어가지만 PDF Creator는 Hwp 2018이다. 제출본과 먼저 대조한 뒤 각 원본을 한글 2020 Hancom PDF로 다시 인쇄했다. 새 기준에서도 각 쪽을 다시 검사했다. 글상자 위치를 계산한 원 PR의 코드는 유지했다.

## 접수 정보와 누적 적용

원 PR을 누적 적용한 결과를 검토했다. 통합 PR의 필수 검사가 통과하고 병합 가능 상태가 확인된 뒤 통합 브랜치를 병합한다.

| 원 PR | 작성자 | 대상 | 변경 파일 | 추가 / 삭제 | 검토 당시 병합 상태 |
|---|---|---|---:|---:|---|
| #11074 | @planet6897 | devel | 42 | +696 / −27 | MERGEABLE |

- [검증한 렌더러](https://github.com/edwardkim/rhwp/commit/d2be2a02119446e09b19bd8ef92ce1c80de86937) · [원본·공식 인쇄본별 비교표](../assets/integration_11074_11075_20261229/claims/print-audit.tsv)
- [원 PR](https://github.com/edwardkim/rhwp/pull/11074) · @planet6897 · 검토자 @jangster77 · [원 head](https://github.com/edwardkim/rhwp/commit/27ec6d25eeb6adedd7f1bd72b3a297a0e27df0f8) `27ec6d25eeb6adedd7f1bd72b3a297a0e27df0f8`
- 외부 문서 이슈 [#144](https://github.com/planet6897/rhwp-issue-docs/issues/144), [#145](https://github.com/planet6897/rhwp-issue-docs/issues/145), [#216](https://github.com/planet6897/rhwp-issue-docs/issues/216), [#136](https://github.com/planet6897/rhwp-issue-docs/issues/136)
- 기준판 `3f675c34bf01da88d15f070181b97d0e550f45ad` 위 1번째 적용 · [체리픽 이력](../assets/integration_11074_11075_20261229/picked.tsv)
- [원 PR 검사](https://github.com/edwardkim/rhwp/pull/11074/checks) · NEUTRAL 1건, SKIPPED 17건, SUCCESS 61건
- 최초 checkout 시간 초과 후 같은 head에서 [실패 작업 재실행](https://github.com/edwardkim/rhwp/actions/runs/52300821195) 성공.
- `596d48261105a395244366921c9afd66488deda0` → `891edfd5ced0820ba924a0cb8cd4438f529d8ce3`
- `1c5d1dbff9164143d2555070c930930ab35168df` → `b02b05ac3a5b7811ae76cbc155b2bb0a003c0b9f`
- `27ec6d25eeb6adedd7f1bd72b3a297a0e27df0f8` → `dfab06a5d34e7053cd4bb2f96b7d951b576e3f6d`

## 변경과 검토 범위

글자처럼 취급한 표 다음 줄에 매달린 글상자의 기준점을 앞 표의 높이와 다음 줄의 위치로 결정한다. 앞 표가 없는 문단과 다른 배치 속성을 가진 글상자로 조건이 퍼지지 않는지 확인했다.

## 메인터너 보정

보정 커밋 `6338c745b9`. 첨부 인쇄본 4개의 파일명에는 2020이 들어가지만 PDF Creator는 Hwp 2018이다. 제출본과 먼저 대조한 뒤 각 원본을 한글 2020 Hancom PDF로 다시 인쇄했다. 새 기준에서도 각 쪽을 다시 검사했다. 글상자 위치를 계산한 원 PR의 코드는 유지했다.

## 검증 입력과 결과

[입력·PDF·글꼴 SHA-256](../assets/integration_11074_11075_20261229/claims/provenance.json) · [제출 인쇄본과 공식 인쇄본 대조](../assets/integration_11074_11075_20261229/claims/all.tsv) · [통합 검증](../assets/integration_11074_11075_20261229/README.md)

- [bio_aviation_fuel](https://github.com/edwardkim/rhwp/blob/27ec6d25eeb6adedd7f1bd72b3a297a0e27df0f8/samples/docs144/bio_aviation_fuel.hwpx) · [한컴 2020](../../../pdf/docs144/bio_aviation_fuel-2020.pdf) · 3쪽
- [nuclear_safety_225](https://github.com/edwardkim/rhwp/blob/27ec6d25eeb6adedd7f1bd72b3a297a0e27df0f8/samples/docs144/nuclear_safety_225.hwp) · [한컴 2020](../../../pdf/docs144/nuclear_safety_225-2020.pdf) · 2쪽
- [price_meeting_0418](https://github.com/edwardkim/rhwp/blob/27ec6d25eeb6adedd7f1bd72b3a297a0e27df0f8/samples/docs144/price_meeting_0418.hwpx) · [한컴 2020](../../../pdf/docs144/price_meeting_0418-2020.pdf) · 2쪽
- [price_meeting_0515](https://github.com/edwardkim/rhwp/blob/27ec6d25eeb6adedd7f1bd72b3a297a0e27df0f8/samples/docs144/price_meeting_0515.hwpx) · [한컴 2020](../../../pdf/docs144/price_meeting_0515-2020.pdf) · 2쪽

## 시각 증적과 남은 차이

96 dpi, 2px 이웃 raw 실루엣 일치율(%). 각 행의 기준판과 통합판은 같은 공식 인쇄본과 글꼴을 사용했다. 제출값은 원 PR의 TSV다.

| 문서 | 쪽 | 경로 | 제출 | 기준판 | 통합판 | 기준판 그림 | 통합판 그림 |
|---|---:|---|---:|---:|---:|---|---|
| bio_aviation_fuel | 1 | native | 100.00 | 96.44 | 100.00 | [비교판](../assets/integration_11074_11075_20261229/claims/base/native/bio_aviation_fuel/review_001.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/base/native/bio_aviation_fuel/overlay_001.png) | [비교판](../assets/integration_11074_11075_20261229/claims/candidate/native/bio_aviation_fuel/review_001.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/candidate/native/bio_aviation_fuel/overlay_001.png) |
| bio_aviation_fuel | 2 | native | 100.00 | 79.66 | 100.00 | [비교판](../assets/integration_11074_11075_20261229/claims/base/native/bio_aviation_fuel/review_002.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/base/native/bio_aviation_fuel/overlay_002.png) | [비교판](../assets/integration_11074_11075_20261229/claims/candidate/native/bio_aviation_fuel/review_002.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/candidate/native/bio_aviation_fuel/overlay_002.png) |
| bio_aviation_fuel | 3 | native | 99.98 | 99.98 | 99.98 | [비교판](../assets/integration_11074_11075_20261229/claims/base/native/bio_aviation_fuel/review_003.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/base/native/bio_aviation_fuel/overlay_003.png) | [비교판](../assets/integration_11074_11075_20261229/claims/candidate/native/bio_aviation_fuel/review_003.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/candidate/native/bio_aviation_fuel/overlay_003.png) |
| bio_aviation_fuel | 1 | wasm | 99.99 | 96.49 | 100.00 | [비교판](../assets/integration_11074_11075_20261229/claims/base/wasm/bio_aviation_fuel/review_001.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/base/wasm/bio_aviation_fuel/overlay_001.png) | [비교판](../assets/integration_11074_11075_20261229/claims/candidate/wasm/bio_aviation_fuel/review_001.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/candidate/wasm/bio_aviation_fuel/overlay_001.png) |
| bio_aviation_fuel | 2 | wasm | 100.00 | 79.93 | 100.00 | [비교판](../assets/integration_11074_11075_20261229/claims/base/wasm/bio_aviation_fuel/review_002.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/base/wasm/bio_aviation_fuel/overlay_002.png) | [비교판](../assets/integration_11074_11075_20261229/claims/candidate/wasm/bio_aviation_fuel/review_002.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/candidate/wasm/bio_aviation_fuel/overlay_002.png) |
| bio_aviation_fuel | 3 | wasm | 99.98 | 99.99 | 99.99 | [비교판](../assets/integration_11074_11075_20261229/claims/base/wasm/bio_aviation_fuel/review_003.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/base/wasm/bio_aviation_fuel/overlay_003.png) | [비교판](../assets/integration_11074_11075_20261229/claims/candidate/wasm/bio_aviation_fuel/review_003.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/candidate/wasm/bio_aviation_fuel/overlay_003.png) |
| nuclear_safety_225 | 1 | native | 99.99 | 100.00 | 100.00 | [비교판](../assets/integration_11074_11075_20261229/claims/base/native/nuclear_safety_225/review_001.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/base/native/nuclear_safety_225/overlay_001.png) | [비교판](../assets/integration_11074_11075_20261229/claims/candidate/native/nuclear_safety_225/review_001.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/candidate/native/nuclear_safety_225/overlay_001.png) |
| nuclear_safety_225 | 2 | native | 100.00 | 78.08 | 100.00 | [비교판](../assets/integration_11074_11075_20261229/claims/base/native/nuclear_safety_225/review_002.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/base/native/nuclear_safety_225/overlay_002.png) | [비교판](../assets/integration_11074_11075_20261229/claims/candidate/native/nuclear_safety_225/review_002.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/candidate/native/nuclear_safety_225/overlay_002.png) |
| nuclear_safety_225 | 1 | wasm | 100.00 | 100.00 | 100.00 | [비교판](../assets/integration_11074_11075_20261229/claims/base/wasm/nuclear_safety_225/review_001.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/base/wasm/nuclear_safety_225/overlay_001.png) | [비교판](../assets/integration_11074_11075_20261229/claims/candidate/wasm/nuclear_safety_225/review_001.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/candidate/wasm/nuclear_safety_225/overlay_001.png) |
| nuclear_safety_225 | 2 | wasm | 100.00 | 78.15 | 100.00 | [비교판](../assets/integration_11074_11075_20261229/claims/base/wasm/nuclear_safety_225/review_002.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/base/wasm/nuclear_safety_225/overlay_002.png) | [비교판](../assets/integration_11074_11075_20261229/claims/candidate/wasm/nuclear_safety_225/review_002.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/candidate/wasm/nuclear_safety_225/overlay_002.png) |
| price_meeting_0418 | 1 | native | 100.00 | 100.00 | 100.00 | [비교판](../assets/integration_11074_11075_20261229/claims/base/native/price_meeting_0418/review_001.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/base/native/price_meeting_0418/overlay_001.png) | [비교판](../assets/integration_11074_11075_20261229/claims/candidate/native/price_meeting_0418/review_001.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/candidate/native/price_meeting_0418/overlay_001.png) |
| price_meeting_0418 | 2 | native | 100.00 | 76.30 | 100.00 | [비교판](../assets/integration_11074_11075_20261229/claims/base/native/price_meeting_0418/review_002.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/base/native/price_meeting_0418/overlay_002.png) | [비교판](../assets/integration_11074_11075_20261229/claims/candidate/native/price_meeting_0418/review_002.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/candidate/native/price_meeting_0418/overlay_002.png) |
| price_meeting_0418 | 1 | wasm | 99.99 | 100.00 | 100.00 | [비교판](../assets/integration_11074_11075_20261229/claims/base/wasm/price_meeting_0418/review_001.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/base/wasm/price_meeting_0418/overlay_001.png) | [비교판](../assets/integration_11074_11075_20261229/claims/candidate/wasm/price_meeting_0418/review_001.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/candidate/wasm/price_meeting_0418/overlay_001.png) |
| price_meeting_0418 | 2 | wasm | 100.00 | 76.36 | 100.00 | [비교판](../assets/integration_11074_11075_20261229/claims/base/wasm/price_meeting_0418/review_002.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/base/wasm/price_meeting_0418/overlay_002.png) | [비교판](../assets/integration_11074_11075_20261229/claims/candidate/wasm/price_meeting_0418/review_002.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/candidate/wasm/price_meeting_0418/overlay_002.png) |
| price_meeting_0515 | 1 | native | 100.00 | 100.00 | 100.00 | [비교판](../assets/integration_11074_11075_20261229/claims/base/native/price_meeting_0515/review_001.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/base/native/price_meeting_0515/overlay_001.png) | [비교판](../assets/integration_11074_11075_20261229/claims/candidate/native/price_meeting_0515/review_001.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/candidate/native/price_meeting_0515/overlay_001.png) |
| price_meeting_0515 | 2 | native | 100.00 | 75.88 | 100.00 | [비교판](../assets/integration_11074_11075_20261229/claims/base/native/price_meeting_0515/review_002.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/base/native/price_meeting_0515/overlay_002.png) | [비교판](../assets/integration_11074_11075_20261229/claims/candidate/native/price_meeting_0515/review_002.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/candidate/native/price_meeting_0515/overlay_002.png) |
| price_meeting_0515 | 1 | wasm | 100.00 | 100.00 | 100.00 | [비교판](../assets/integration_11074_11075_20261229/claims/base/wasm/price_meeting_0515/review_001.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/base/wasm/price_meeting_0515/overlay_001.png) | [비교판](../assets/integration_11074_11075_20261229/claims/candidate/wasm/price_meeting_0515/review_001.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/candidate/wasm/price_meeting_0515/overlay_001.png) |
| price_meeting_0515 | 2 | wasm | 100.00 | 76.09 | 100.00 | [비교판](../assets/integration_11074_11075_20261229/claims/base/wasm/price_meeting_0515/review_002.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/base/wasm/price_meeting_0515/overlay_002.png) | [비교판](../assets/integration_11074_11075_20261229/claims/candidate/wasm/price_meeting_0515/review_002.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/candidate/wasm/price_meeting_0515/overlay_002.png) |

모든 비교 쪽이 원 PR 제출값과 기준판 이상이다. 소수 둘째 자리의 100.00%는 픽셀 전체가 동일하다는 뜻은 아니다.

## 통합 후보 확인

첫 번째로 적용했다. 다른 PR에 대한 선행 의존성은 없었다. 원 커밋을 순서대로 체리픽했고 충돌은 없었다. 기준판 이후 합쳐진 #11095를 포함한 `3d4af90cf4`와의 병합 시뮬레이션도 충돌이 없었다.

전체 회귀 재실행에서 16,481건이 통과했고 43건을 건너뛰었다. Native Skia의 CI 지정 21개 검사도 통과했다. [보호문서 24종의 Native·fresh WASM 5,264건](../assets/integration_11074_11075_20261229/protected.tsv)에서 공식 표시값 하락은 없었다. [빌드 조건 및 재검사 근거](../assets/integration_11074_11075_20261229/README.md)와 [실제 Studio 백엔드](../assets/integration_11074_11075_20261229/studio.json)를 함께 확인했다.

## Merge 후 contributor PR comment 계획

기여해 주셔서 감사합니다. 제출하신 보도자료 네 건의 연락처 표와 글상자 위치를 확인했습니다. 한글 2020에서 다시 인쇄한 자료로도 전쪽을 확인했습니다.

병합 SHA에 고정한 이 검토 기록, 보정 사유, 원 head와 통합 PR, CI 결과, 기준판과 통합판의 비교판·오버레이를 댓글에 첨부한다. 게시 결과와 이미지 접근을 확인한 뒤 원 PR을 종료한다.

## 통합 PR의 코드 검사

[통합 검토서](pr_11113_review.md)의 코드 후보 `7fc0d24d97`에 대해 [CI](https://github.com/edwardkim/rhwp/actions/runs/52363245110)와 [후속 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/52368840713)가 성공했다. 문서 추가 후의 검사와 병합 여부는 [#11113](https://github.com/edwardkim/rhwp/pull/11113)에서 확인한다.
