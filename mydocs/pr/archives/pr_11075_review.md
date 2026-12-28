# PR #11075 검토 — 줄 격자를 적용한 보조금 신청서

## 최종 판정

**메인터너 보정 후 승인** — 큰 간격과 음수 위치를 함께 계산할 때 덧셈·뺄셈이 정수 범위를 벗어날 수 있어 경계 연산을 보완했다. 기존 신청서, 격자 간격을 변경한 표본, 문단 간격이 다른 표본을 함께 확인했다.

## 접수 정보와 누적 적용

원 PR을 누적 적용한 결과를 검토했다. 통합 PR의 필수 검사가 통과하고 병합 가능 상태가 확인된 뒤 통합 브랜치를 병합한다.

| 원 PR | 작성자 | 대상 | 변경 파일 | 추가 / 삭제 | 검토 당시 병합 상태 |
|---|---|---|---:|---:|---|
| #11075 | @planet6897 | devel | 27 | +464 / −2 | MERGEABLE |

- [검증한 렌더러](https://github.com/edwardkim/rhwp/commit/d2be2a02119446e09b19bd8ef92ce1c80de86937) · [원본·공식 인쇄본별 비교표](../assets/integration_11074_11075_20261229/claims/print-audit.tsv)
- [원 PR](https://github.com/edwardkim/rhwp/pull/11075) · @planet6897 · 검토자 @jangster77 · [원 head](https://github.com/edwardkim/rhwp/commit/fbf22b83ca87770e7009b76c7479032cd6621ff7) `fbf22b83ca87770e7009b76c7479032cd6621ff7`
- [이슈 #11016](https://github.com/edwardkim/rhwp/issues/11016)
- 기준판 `3f675c34bf01da88d15f070181b97d0e550f45ad` 위 2번째 적용 · [체리픽 이력](../assets/integration_11074_11075_20261229/picked.tsv)
- [원 PR 검사](https://github.com/edwardkim/rhwp/pull/11075/checks) · NEUTRAL 1건, SKIPPED 8건, SUCCESS 31건
- `fbf22b83ca87770e7009b76c7479032cd6621ff7` → `3268174ba1699967f642036bd361dcc0f136101b`

## 변경과 검토 범위

줄 격자 플래그와 간격이 유효한 구역에서만 줄이 차지할 격자 수와 가운데 위치를 계산한다. 표 칸에 별도 격자가 있으면 그 값을 존중하고 편집 원본의 줄 정보는 바꾸지 않는다.

## 메인터너 보정

보정 커밋 `6338c745b9`. 큰 간격과 음수 위치를 함께 계산할 때 덧셈·뺄셈이 정수 범위를 벗어날 수 있어 경계 연산을 보완했다. 기존 신청서, 격자 간격을 변경한 표본, 문단 간격이 다른 표본을 함께 확인했다.

## 검증 입력과 결과

[입력·PDF·글꼴 SHA-256](../assets/integration_11074_11075_20261229/claims/provenance.json) · [제출 인쇄본과 공식 인쇄본 대조](../assets/integration_11074_11075_20261229/claims/all.tsv) · [통합 검증](../assets/integration_11074_11075_20261229/README.md)

- [subsidy_application](https://github.com/edwardkim/rhwp/blob/fbf22b83ca87770e7009b76c7479032cd6621ff7/samples/issue11016/subsidy_application.hwp) · [한컴 2020](../../../pdf/issue11016/subsidy_application-2020.pdf) · 1쪽
- [subsidy_application_grid1000](https://github.com/edwardkim/rhwp/blob/fbf22b83ca87770e7009b76c7479032cd6621ff7/samples/issue11016/subsidy_application_grid1000.hwp) · [한컴 2020](../../../pdf/issue11016/subsidy_application_grid1000-2020.pdf) · 2쪽
- [subsidy_application_paragraph_gaps](https://github.com/edwardkim/rhwp/blob/fbf22b83ca87770e7009b76c7479032cd6621ff7/samples/issue11016/subsidy_application_paragraph_gaps.hwp) · [한컴 2020](../../../pdf/issue11016/subsidy_application_paragraph_gaps-2020.pdf) · 3쪽

## 시각 증적과 남은 차이

96 dpi, 2px 이웃 raw 실루엣 일치율(%). 각 행의 기준판과 통합판은 같은 공식 인쇄본과 글꼴을 사용했다. 제출값은 원 PR의 TSV다.

| 문서 | 쪽 | 경로 | 제출 | 기준판 | 통합판 | 기준판 그림 | 통합판 그림 |
|---|---:|---|---:|---:|---:|---|---|
| subsidy_application | 1 | native | 100.00 | 26.23 | 100.00 | [비교판](../assets/integration_11074_11075_20261229/claims/base/native/subsidy_application/review_001.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/base/native/subsidy_application/overlay_001.png) | [비교판](../assets/integration_11074_11075_20261229/claims/candidate/native/subsidy_application/review_001.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/candidate/native/subsidy_application/overlay_001.png) |
| subsidy_application | 1 | wasm | 100.00 | 26.40 | 100.00 | [비교판](../assets/integration_11074_11075_20261229/claims/base/wasm/subsidy_application/review_001.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/base/wasm/subsidy_application/overlay_001.png) | [비교판](../assets/integration_11074_11075_20261229/claims/candidate/wasm/subsidy_application/review_001.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/candidate/wasm/subsidy_application/overlay_001.png) |
| subsidy_application_grid1000 | 1 | native | 100.00 | 24.08 | 100.00 | [비교판](../assets/integration_11074_11075_20261229/claims/base/native/subsidy_application_grid1000/review_001.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/base/native/subsidy_application_grid1000/overlay_001.png) | [비교판](../assets/integration_11074_11075_20261229/claims/candidate/native/subsidy_application_grid1000/review_001.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/candidate/native/subsidy_application_grid1000/overlay_001.png) |
| subsidy_application_grid1000 | 2 | native | 100.00 | 46.12 | 100.00 | [비교판](../assets/integration_11074_11075_20261229/claims/base/native/subsidy_application_grid1000/review_002.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/base/native/subsidy_application_grid1000/overlay_002.png) | [비교판](../assets/integration_11074_11075_20261229/claims/candidate/native/subsidy_application_grid1000/review_002.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/candidate/native/subsidy_application_grid1000/overlay_002.png) |
| subsidy_application_grid1000 | 1 | wasm | 100.00 | 24.17 | 100.00 | [비교판](../assets/integration_11074_11075_20261229/claims/base/wasm/subsidy_application_grid1000/review_001.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/base/wasm/subsidy_application_grid1000/overlay_001.png) | [비교판](../assets/integration_11074_11075_20261229/claims/candidate/wasm/subsidy_application_grid1000/review_001.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/candidate/wasm/subsidy_application_grid1000/overlay_001.png) |
| subsidy_application_grid1000 | 2 | wasm | 100.00 | 46.05 | 100.00 | [비교판](../assets/integration_11074_11075_20261229/claims/base/wasm/subsidy_application_grid1000/review_002.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/base/wasm/subsidy_application_grid1000/overlay_002.png) | [비교판](../assets/integration_11074_11075_20261229/claims/candidate/wasm/subsidy_application_grid1000/review_002.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/candidate/wasm/subsidy_application_grid1000/overlay_002.png) |
| subsidy_application_paragraph_gaps | 1 | native | 100.00 | 100.00 | 100.00 | [비교판](../assets/integration_11074_11075_20261229/claims/base/native/subsidy_application_paragraph_gaps/review_001.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/base/native/subsidy_application_paragraph_gaps/overlay_001.png) | [비교판](../assets/integration_11074_11075_20261229/claims/candidate/native/subsidy_application_paragraph_gaps/review_001.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/candidate/native/subsidy_application_paragraph_gaps/overlay_001.png) |
| subsidy_application_paragraph_gaps | 2 | native | 100.00 | 27.00 | 100.00 | [비교판](../assets/integration_11074_11075_20261229/claims/base/native/subsidy_application_paragraph_gaps/review_002.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/base/native/subsidy_application_paragraph_gaps/overlay_002.png) | [비교판](../assets/integration_11074_11075_20261229/claims/candidate/native/subsidy_application_paragraph_gaps/review_002.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/candidate/native/subsidy_application_paragraph_gaps/overlay_002.png) |
| subsidy_application_paragraph_gaps | 3 | native | 100.00 | 50.00 | 100.00 | [비교판](../assets/integration_11074_11075_20261229/claims/base/native/subsidy_application_paragraph_gaps/review_003.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/base/native/subsidy_application_paragraph_gaps/overlay_003.png) | [비교판](../assets/integration_11074_11075_20261229/claims/candidate/native/subsidy_application_paragraph_gaps/review_003.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/candidate/native/subsidy_application_paragraph_gaps/overlay_003.png) |
| subsidy_application_paragraph_gaps | 1 | wasm | 100.00 | 100.00 | 100.00 | [비교판](../assets/integration_11074_11075_20261229/claims/base/wasm/subsidy_application_paragraph_gaps/review_001.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/base/wasm/subsidy_application_paragraph_gaps/overlay_001.png) | [비교판](../assets/integration_11074_11075_20261229/claims/candidate/wasm/subsidy_application_paragraph_gaps/review_001.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/candidate/wasm/subsidy_application_paragraph_gaps/overlay_001.png) |
| subsidy_application_paragraph_gaps | 2 | wasm | 100.00 | 27.11 | 100.00 | [비교판](../assets/integration_11074_11075_20261229/claims/base/wasm/subsidy_application_paragraph_gaps/review_002.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/base/wasm/subsidy_application_paragraph_gaps/overlay_002.png) | [비교판](../assets/integration_11074_11075_20261229/claims/candidate/wasm/subsidy_application_paragraph_gaps/review_002.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/candidate/wasm/subsidy_application_paragraph_gaps/overlay_002.png) |
| subsidy_application_paragraph_gaps | 3 | wasm | 100.00 | 49.94 | 100.00 | [비교판](../assets/integration_11074_11075_20261229/claims/base/wasm/subsidy_application_paragraph_gaps/review_003.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/base/wasm/subsidy_application_paragraph_gaps/overlay_003.png) | [비교판](../assets/integration_11074_11075_20261229/claims/candidate/wasm/subsidy_application_paragraph_gaps/review_003.png) · [오버레이](../assets/integration_11074_11075_20261229/claims/candidate/wasm/subsidy_application_paragraph_gaps/overlay_003.png) |

모든 비교 쪽이 원 PR 제출값과 기준판 이상이다. 소수 둘째 자리의 100.00%는 픽셀 전체가 동일하다는 뜻은 아니다.

## 통합 후보 확인

#11074 다음으로 적용했다. 줄 격자 변경은 앞 PR의 글상자 변경과 별개로 동작한다. 원 커밋을 순서대로 체리픽했고 충돌은 없었다. 기준판 이후 합쳐진 #11095를 포함한 `3d4af90cf4`와의 병합 시뮬레이션도 충돌이 없었다.

전체 회귀 재실행에서 16,481건이 통과했고 43건을 건너뛰었다. Native Skia의 CI 지정 21개 검사도 통과했다. [보호문서 24종의 Native·fresh WASM 5,264건](../assets/integration_11074_11075_20261229/protected.tsv)에서 공식 표시값 하락은 없었다. [빌드 조건 및 재검사 근거](../assets/integration_11074_11075_20261229/README.md)와 [실제 Studio 백엔드](../assets/integration_11074_11075_20261229/studio.json)를 함께 확인했다.

## Merge 후 contributor PR comment 계획

기여해 주셔서 감사합니다. 격자 간격과 문단 간격을 바꾼 표본까지 확인했고 큰 입력값에 대한 연산도 보완했습니다.

병합 SHA에 고정한 이 검토 기록, 보정 사유, 원 head와 통합 PR, CI 결과, 기준판과 통합판의 비교판·오버레이를 댓글에 첨부한다. 게시 결과와 이미지 접근을 확인한 뒤 원 PR을 종료한다.

## 통합 PR의 코드 검사

[통합 검토서](pr_11113_review.md)의 코드 후보 `7fc0d24d97`에 대해 [CI](https://github.com/edwardkim/rhwp/actions/runs/52363245110)와 [후속 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/52368840713)가 성공했다. 문서 추가 후의 검사와 병합 여부는 [#11113](https://github.com/edwardkim/rhwp/pull/11113)에서 확인한다.
