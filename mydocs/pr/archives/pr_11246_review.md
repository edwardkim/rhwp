# PR #11246 검토 — 조판·인쇄 및 편집 후 쪽 나눔 개선과 CanvasKit 차트·수식 재생 보정 (원 PR 8건)

## 최종 판정

**승인**. #11202는 원본 그대로 수용했다. 나머지 7건은 메인터너 보정 후 수용했다. 보정을 포함한 통합판을 병합 대상으로 판정했다.

[통합 PR #11246](https://github.com/edwardkim/rhwp/pull/11246)의 [코드와 검토 기록](https://github.com/edwardkim/rhwp/commit/18320530eb8567c48e814608c2351f5c8a0c89b1)에서 성공 34건, 건너뜀 7건, 중립 0건을 확인했다. 병합 전에 문서 커밋의 최종 CI와 head도 확인한다.

| 원 PR과 기여자 | 검토 범위 | Native / fresh WASM 최저 | 판정과 개별 검토 |
| --- | --- | --- | --- |
| [#11194](https://github.com/edwardkim/rhwp/pull/11194) · @planet6897 | 문서 #644의 병합 칸·수식과 그림 테두리 | 98.05% / 98.04% | [메인터너 보정 후 수용 가능](https://github.com/edwardkim/rhwp/blob/18320530eb8567c48e814608c2351f5c8a0c89b1/mydocs/pr/archives/pr_11194_review.md) |
| [#11202](https://github.com/edwardkim/rhwp/pull/11202) · @planet6897 | #11172·#11175의 쪽 경계와 줄·기호 위치 | 98.13% / 98.14% | [수용 가능](https://github.com/edwardkim/rhwp/blob/18320530eb8567c48e814608c2351f5c8a0c89b1/mydocs/pr/archives/pr_11202_review.md) |
| [#11204](https://github.com/edwardkim/rhwp/pull/11204) · @planet6897 | #11188~#11191의 쪽 나눔·각주·그림과 꺾은선 차트 | 98.58% / 98.58% | [메인터너 보정 후 수용 가능](https://github.com/edwardkim/rhwp/blob/18320530eb8567c48e814608c2351f5c8a0c89b1/mydocs/pr/archives/pr_11204_review.md) |
| [#11206](https://github.com/edwardkim/rhwp/pull/11206) · @planet6897 | 표 앞 제어 줄과 글상자의 줄바꿈 | 98.60% / 98.57% | [메인터너 보정 후 수용 가능](https://github.com/edwardkim/rhwp/blob/18320530eb8567c48e814608c2351f5c8a0c89b1/mydocs/pr/archives/pr_11206_review.md) |
| [#11215](https://github.com/edwardkim/rhwp/pull/11215) · @planet6897 | 쪽 번호·병합 행·중첩 표·짧은 용지의 인쇄 | 98.41% / 98.23% | [메인터너 보정 후 수용 가능](https://github.com/edwardkim/rhwp/blob/18320530eb8567c48e814608c2351f5c8a0c89b1/mydocs/pr/archives/pr_11215_review.md) |
| [#11220](https://github.com/edwardkim/rhwp/pull/11220) · @planet6897 | #11212~#11214의 병합 행·WMF·옛 수식 | 99.05% / 99.02% | [메인터너 보정 후 수용 가능](https://github.com/edwardkim/rhwp/blob/18320530eb8567c48e814608c2351f5c8a0c89b1/mydocs/pr/archives/pr_11220_review.md) |
| [#11223](https://github.com/edwardkim/rhwp/pull/11223) · @planet6897 | #11203의 표가 지나간 쪽 경계 | 98.10% / 98.08% | [메인터너 보정 후 수용 가능](https://github.com/edwardkim/rhwp/blob/18320530eb8567c48e814608c2351f5c8a0c89b1/mydocs/pr/archives/pr_11223_review.md) |
| [#11224](https://github.com/edwardkim/rhwp/pull/11224) · @turbobit | 편집 직후와 저장·재열기 뒤의 쪽 나눔 | 100.00% / 100.00% | [메인터너 보정 후 수용 가능](https://github.com/edwardkim/rhwp/blob/18320530eb8567c48e814608c2351f5c8a0c89b1/mydocs/pr/archives/pr_11224_review.md) |

## 검증과 남은 범위

[검증 기록](../assets/integration_11194_11220_20261231/README.md)과 [측정 기준](../assets/integration_11194_11220_20261231/reuse.md)에 측정 커밋을 구분했다. 인쇄 2,472건 모두 98% 이상이다. #11215의 31쪽은 같은 환경에서 0.01%p 낮게 표시됐으나 그림에서 변경된 모든 화소가 한컴 PDF와 일치했고, 미일치 마스크가 동일했다. [화소 대조](../assets/integration_11194_11220_20261231/upgrade31.json)에 근거를 남겼다. 보호문서 5,264건에서 하락은 없었고 4행을 상향했다.

화면은 [Chrome 실측](../assets/integration_11194_11220_20261231/studio.tsv) 174건을 대조했다. 꺾은선 차트와 겹분수 2쪽 모두 기본·호환 모드에서 CanvasKit으로 표시됐다. 외부 원본 집합과 #11224의 별도 미해결 사례는 이번 판정에 포함하지 않았다.

## CI

- [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/52930796429) · success
- [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/52930796456) · success
- [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/52930796419) · success
- [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/52930796477) · success
- [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/52930796487) · success
- [CI](https://github.com/edwardkim/rhwp/actions/runs/52930796526) · success
- [CI Impact Policy Controller](https://github.com/edwardkim/rhwp/actions/runs/52930794949) · startup_failure

실제 작업이 생성되지 않은 실행은 통과에 포함하지 않았다. 동일 head의 완료된 검사와 정책 상태를 따로 확인했다.

## Merge 후 contributor PR comment 계획

개별 검토 문서에 적은 원 PR별 범위로 한정한다. 병합 SHA의 그림을 확인해 완료 이슈 17건에 근거를 게시하고 실제 종료 여부를 확인한다. 원 PR 8건에 각각 검토와 증거를 제출하고 리뷰 요청이 해소됐는지 확인한 뒤 종료한다.
