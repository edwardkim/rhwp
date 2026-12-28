# PR #11094 검토 — 표 옆 글줄, 그림·수식 배치와 해양구조선 화면 재생

## 최종 판정

**메인터너 보정 후 승인**. jangster77이 제출한 [통합 PR #11094](https://github.com/edwardkim/rhwp/pull/11094)의 [코드 후보](https://github.com/edwardkim/rhwp/commit/b7ec0f87b2aa1b1f66361b6d783ed7a18c2735aa) `b7ec0f87b2aa1b1f66361b6d783ed7a18c2735aa`를 검토했다. 원 기여 13개 커밋과 보정 3개를 [#11072 반영 후 다시 대조](../assets/integration_11026_11054_20261228/rebase-11072.md)했다.

| 원 PR | 원 head | 변경 | 통합 판정 |
|---|---|---|---|
| [#11026](https://github.com/edwardkim/rhwp/pull/11026) | [`55f7ba3818`](https://github.com/edwardkim/rhwp/commit/55f7ba3818e5c2239b3c9e9fca155930ded5197a) | 떠 있는 개체와 함께 있는 글자처럼 취급한 표의 줄 나눔 | [승인](https://github.com/edwardkim/rhwp/blob/b7ec0f87b2aa1b1f66361b6d783ed7a18c2735aa/mydocs/pr/archives/pr_11026_review.md) |
| [#11045](https://github.com/edwardkim/rhwp/pull/11045) | [`32b46e06d4`](https://github.com/edwardkim/rhwp/commit/32b46e06d438859ad43290842057bd165547ec23) | 세로쓰기 칸이 든 얇은 이중선 행 | [승인](https://github.com/edwardkim/rhwp/blob/b7ec0f87b2aa1b1f66361b6d783ed7a18c2735aa/mydocs/pr/archives/pr_11045_review.md) |
| [#11047](https://github.com/edwardkim/rhwp/pull/11047) | [`c0b1ef8dac`](https://github.com/edwardkim/rhwp/commit/c0b1ef8dacc2005e6a2ccb6657b42104b60e6a52) | 자리 차지 표가 들어간 문단을 편집한 뒤의 글줄 | [승인](https://github.com/edwardkim/rhwp/blob/b7ec0f87b2aa1b1f66361b6d783ed7a18c2735aa/mydocs/pr/archives/pr_11047_review.md) |
| [#11048](https://github.com/edwardkim/rhwp/pull/11048) | [`05df0e3658`](https://github.com/edwardkim/rhwp/commit/05df0e365858baa222cee470b03c0fccff881a08) | 표가 섞인 문단의 누락 글자와 어울림 흐름 | [승인](https://github.com/edwardkim/rhwp/blob/b7ec0f87b2aa1b1f66361b6d783ed7a18c2735aa/mydocs/pr/archives/pr_11048_review.md) |
| [#11049](https://github.com/edwardkim/rhwp/pull/11049) | [`6cadb5ea7d`](https://github.com/edwardkim/rhwp/commit/6cadb5ea7d427e74a01f10407effac6c7fa27f43) | 각주의 옛 수식과 여러 줄 수식의 등호 | [승인](https://github.com/edwardkim/rhwp/blob/b7ec0f87b2aa1b1f66361b6d783ed7a18c2735aa/mydocs/pr/archives/pr_11049_review.md) |
| [#11050](https://github.com/edwardkim/rhwp/pull/11050) | [`21b127c3ab`](https://github.com/edwardkim/rhwp/commit/21b127c3abbb003dc7df73fa945dc4195d081cf0) | 문단 둘째 줄 이후에 놓인 그림과 도형의 세로 위치 | [메인터너 보정 후 수용 가능](https://github.com/edwardkim/rhwp/blob/b7ec0f87b2aa1b1f66361b6d783ed7a18c2735aa/mydocs/pr/archives/pr_11050_review.md) |
| [#11054](https://github.com/edwardkim/rhwp/pull/11054) | [`e055bf14ab`](https://github.com/edwardkim/rhwp/commit/e055bf14abc61bd1c1818cdb23c269d07c1643ca) | 해양구조선 보고서의 바탕쪽 표와 캡션 아래 글줄 | [메인터너 보정 후 수용 가능](https://github.com/edwardkim/rhwp/blob/b7ec0f87b2aa1b1f66361b6d783ed7a18c2735aa/mydocs/pr/archives/pr_11054_review.md) |

## 검증 범위

- [구현 검토](pr_11094_review_impl.md) · [전쪽 판정과 검증 방법](../assets/integration_11026_11054_20261228/README.md) · [비교판 및 오버레이](../assets/integration_11026_11054_20261228/images.md)
- Native와 fresh WASM에서 11종 각 336쪽의 최저값은 98.47%, 98.50%다. 원 제출표보다 낮았던 129건은 같은 환경에서 원 PR을 다시 빌드해 확인했다. 비교한 660개 PNG가 원 PR과 같았다.
- [보호 문서](../assets/integration_11026_11054_20261228/protected.tsv) 5,264건은 공식 기준 이상이다. [선행 병합의 14종](../assets/integration_11026_11054_20261228/prior.tsv)은 기존 98% 미만 21건을 포함해 992개 PNG가 최신 devel과 같다. 이 대조군의 기존 차이는 해결한 것으로 집계하지 않았다.
- 로컬 전체 nextest 16,469건, Native Skia 4,260건, Studio 3,113건이 통과했다. 전체 nextest 43건과 Studio 2건은 건너뛰었다. Rust 문서 테스트, fmt, 기본·WASM·워크스페이스 Clippy와 Studio 빌드도 통과했다.

## GitHub Actions

[전체 CI](https://github.com/edwardkim/rhwp/actions/runs/52317372973), [Canvas 시각 비교](https://github.com/edwardkim/rhwp/actions/runs/52317372944), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/52317373167), [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/52324226503)를 포함해 성공 34건, 조건부 생략 7건이었다. 12월 29일 00시 18분에 병합 가능 상태를 확인했다.

## 후속 처리 범위

문서 전용 후속 커밋의 필수 검사와 병합 가능 상태를 별도로 확인한다. 병합 뒤 #10968·#11009·#11015·#10916·#10940에 검증 근거를 게시하고 종료 상태를 확인한다. 각 원 PR에는 병합 SHA로 고정한 증적과 판정을 정식 댓글 리뷰로 남기고 대기 중인 요청을 확인한 뒤 종료한다. 외부 자료 저장소의 #868·#827·#867은 참조만 한다.
