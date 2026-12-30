# PR #11216 검토 — 표 쪽 나눔·수식·그림과 편집 보존 개선 및 원 PR 22건 통합

## 최종 판정

**승인**. jangster77의 통합 브랜치에서 원 PR 22건을 검토했다. 원본 그대로 승인한 11건과 메인터너 보정을 포함해 수용한 11건을 구분했다. 병합 대상은 보정을 포함한 통합판이다.

[통합 PR #11216](https://github.com/edwardkim/rhwp/pull/11216)의 [코드와 검토 기록](https://github.com/edwardkim/rhwp/commit/210b717834e7a9c91a9f9a573e87ce087eccb55d)에서 성공 35건, 건너뜀 7건, 중립 0건을 확인했다. [CI 실행 범위 판정](https://github.com/edwardkim/rhwp/actions/runs/52857516344)도 성공했다. 기준 devel은 `1d9162a486336d29dbadf3197dd7fd5cad508943`이다.

| 원 PR | 작성자 | 원본 head | 판정 | 검토 기록 |
|---|---|---|---|---|
| [#11148](https://github.com/edwardkim/rhwp/pull/11148) | kyu7002 | `07950adcbce5` | 메인터너 보정 후 수용 가능 | [검토](./pr_11148_review.md) |
| [#11152](https://github.com/edwardkim/rhwp/pull/11152) | anthem82 | `16ebc93b6e6c` | 승인 | [검토](./pr_11152_review.md) |
| [#11153](https://github.com/edwardkim/rhwp/pull/11153) | anthem82 | `3097c97195e1` | 승인 | [검토](./pr_11153_review.md) |
| [#11156](https://github.com/edwardkim/rhwp/pull/11156) | anthem82 | `778bce2632bb` | 승인 | [검토](./pr_11156_review.md) |
| [#11157](https://github.com/edwardkim/rhwp/pull/11157) | planet6897 | `60eccf794f6d` | 승인 | [검토](./pr_11157_review.md) |
| [#11160](https://github.com/edwardkim/rhwp/pull/11160) | planet6897 | `ce2c8cea8522` | 승인 | [검토](./pr_11160_review.md) |
| [#11162](https://github.com/edwardkim/rhwp/pull/11162) | planet6897 | `a21ac42c3e03` | 승인 | [검토](./pr_11162_review.md) |
| [#11164](https://github.com/edwardkim/rhwp/pull/11164) | planet6897 | `f2d5fa6e16ec` | 메인터너 보정 후 수용 가능 | [검토](./pr_11164_review.md) |
| [#11166](https://github.com/edwardkim/rhwp/pull/11166) | planet6897 | `ae98f3ea4834` | 메인터너 보정 후 수용 가능 | [검토](./pr_11166_review.md) |
| [#11169](https://github.com/edwardkim/rhwp/pull/11169) | planet6897 | `3c689df5bffe` | 메인터너 보정 후 수용 가능 | [검토](./pr_11169_review.md) |
| [#11171](https://github.com/edwardkim/rhwp/pull/11171) | planet6897 | `ca4168bb06e1` | 승인 | [검토](./pr_11171_review.md) |
| [#11173](https://github.com/edwardkim/rhwp/pull/11173) | planet6897 | `b18083b785fd` | 메인터너 보정 후 수용 가능 | [검토](./pr_11173_review.md) |
| [#11176](https://github.com/edwardkim/rhwp/pull/11176) | planet6897 | `d81e26f84072` | 메인터너 보정 후 수용 가능 | [검토](./pr_11176_review.md) |
| [#11177](https://github.com/edwardkim/rhwp/pull/11177) | Yongseok-2 | `7305cc77d128` | 승인 | [검토](./pr_11177_review.md) |
| [#11180](https://github.com/edwardkim/rhwp/pull/11180) | planet6897 | `9f24a6156b9f` | 메인터너 보정 후 수용 가능 | [검토](./pr_11180_review.md) |
| [#11181](https://github.com/edwardkim/rhwp/pull/11181) | planet6897 | `045019807a4d` | 메인터너 보정 후 수용 가능 | [검토](./pr_11181_review.md) |
| [#11183](https://github.com/edwardkim/rhwp/pull/11183) | seo-rii | `5f0bff90fbfd` | 메인터너 보정 후 수용 가능 | [검토](./pr_11183_review.md) |
| [#11184](https://github.com/edwardkim/rhwp/pull/11184) | seo-rii | `027cda300aea` | 승인 | [검토](./pr_11184_review.md) |
| [#11186](https://github.com/edwardkim/rhwp/pull/11186) | seo-rii | `d402920bc752` | 메인터너 보정 후 수용 가능 | [검토](./pr_11186_review.md) |
| [#11187](https://github.com/edwardkim/rhwp/pull/11187) | planet6897 | `d44988ed0bb4` | 승인 | [검토](./pr_11187_review.md) |
| [#11192](https://github.com/edwardkim/rhwp/pull/11192) | seo-rii | `19c1d622f9c0` | 승인 | [검토](./pr_11192_review.md) |
| [#11193](https://github.com/edwardkim/rhwp/pull/11193) | seo-rii | `331380378999` | 메인터너 보정 후 수용 가능 | [검토](./pr_11193_review.md) |


## 검증과 남은 범위

[통합 검증 기록](https://github.com/edwardkim/rhwp/blob/210b717834e7a9c91a9f9a573e87ce087eccb55d/mydocs/pr/assets/integration_11148_11193_20261230/README.md)에 개별 적용 커밋, 실행 조건과 출력 경로별 그림을 남겼다. Native와 fresh WASM 각각 656쪽의 최저는 98.27%, 98.11%다. 동일 조건으로 원 PR과 재대조한 214건에 하락은 없었다. 별도 6종은 각 282쪽이며 보호문서 24종의 5,264건에서 15건이 개선됐다.

Studio 일반 열기에서 CanvasKit 요청 204회 중 196회에 CanvasKit을 사용했다. 글꼴이 준비되지 않은 8회는 Canvas2D로 처리했다. 기본 인쇄에서 98% 미만이던 11건은 글꼴 공급과 잘림 설정을 맞춰 다시 검증했다. 기본 설정의 차이는 남는다. [화면과 인쇄의 구분](../../manual/verification/renderer_backend_verification.md)을 검증 지침에 반영했다.

## CI

[최초 Render Diff](https://github.com/edwardkim/rhwp/actions/runs/52849496500/job/163603674921)는 그림을 비교하기 전에 글꼴 선택 검사가 `let local` 선언을 찾지 못해 실패했다. [검사 변경](https://github.com/edwardkim/rhwp/commit/210b717834e7a9c91a9f9a573e87ce087eccb55d)에서 실제 선택 함수에 로컬과 번들 후보를 함께 전달해 원본, 번들 대체, 문서가 정한 대체 이름의 우선순위를 확인했다. 우선순위를 뒤집은 로컬 반례는 실패했고, 정상 구현과 [수정 후 Render Diff](https://github.com/edwardkim/rhwp/actions/runs/52853008612)는 통과했다. 제품 코드의 차이는 없어 앞선 인쇄 대조를 유지했다.

- [CI Impact Policy Controller](https://github.com/edwardkim/rhwp/actions/runs/52853009571) · startup_failure
- [Cancel stale PR runs](https://github.com/edwardkim/rhwp/actions/runs/52853008657) · success
- [Cancel stale PR runs](https://github.com/edwardkim/rhwp/actions/runs/52853008310) · startup_failure
- [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/52853008835) · success
- [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/52853008819) · success
- [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/52853008656) · success
- [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/52853008612) · success
- [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/52853008756) · success
- [CI](https://github.com/edwardkim/rhwp/actions/runs/52853008766) · success

작업이 생성되기 전에 끝난 실행은 통과 집계에서 제외했다. 최신 head의 정책 상태와 실제로 완료한 실행을 대조했다.

## Merge 후 contributor PR comment 계획

28개 해결 이슈에 근거를 게시하고 종료를 확인한다. [#11147](https://github.com/edwardkim/rhwp/issues/11147)은 바깥 위첨자가 남아 종료하지 않는다. 각 원 PR에 위 개별 기록과 병합 SHA로 고정한 비교·겹침 그림을 사용해 지정 리뷰어의 Comment 리뷰를 제출하고, 요청 목록이 비었는지 확인한 뒤 닫는다.
