# PR #11113 검토 — 학습 문서의 주석·수식과 보도자료·신청서

## 최종 판정

**승인**. [통합 PR #11113](https://github.com/edwardkim/rhwp/pull/11113)의 코드 후보 [`7fc0d24d97`](https://github.com/edwardkim/rhwp/commit/7fc0d24d97d93c03f2ad36b4e5690a87e0c5dd6f)를 jangster77이 자체 검토했다. 기준 브랜치는 devel `3d4af90cf4f1b87f707b0c499a1500d405df9f0e`이다. 로컬 비교 기준 `3f675c34bf` 이후 #11095가 들어와 충돌이 없는지 확인하고 새 기준과의 조합으로 CI를 통과했다.

| 원 PR | 원 head | 판정 | 반영 근거 |
|---|---|---|---|
| [#11074](pr_11074_review.md) | `27ec6d25ee` | 메인터너 보정 후 승인 | 글상자 위치 계산 유지, 보도자료 4종의 기준 인쇄본 교체 |
| [#11075](pr_11075_review.md) | `fbf22b83ca` | 메인터너 보정 후 승인 | 줄 격자 정규화, 음수 위치와 큰 간격의 정수 경계 보완 |

## 변경과 검토 범위

- [원인과 조건](../../tech/investigations/learning-layout-20261229/analysis.md)을 구분해 저장 줄 없는 주석 문단, 미주 자동번호 뒤 수식, 연산자와 기호, 다단 경계, 꼬리말과 탭을 검토했다. PDF 글꼴 준비가 원문에 기록되지 않는지도 검사했다.
- [전체 검증](../assets/integration_11074_11075_20261229/README.md)에서 기본 CLI를 별도로 고정해 회귀 16,481건 통과와 43건 건너뜀을 확인했다. Native Skia 라이브러리와 지정 21개 검사, rustfmt, 기본·WASM·전체 대상 Clippy, 문서 테스트가 통과했다.
- [공개 문서 비교](../assets/integration_11074_11075_20261229/claims/README.md)에서 7종 15쪽의 Native 최저는 99.98%, fresh WASM은 99.99%였다. [2단 경계](../assets/integration_11074_11075_20261229/columns/all.tsv) 4종은 두 경로 모두 100.00%다. [보호문서 5,264건](../assets/integration_11074_11075_20261229/protected.tsv)은 모두 공식 표시값과 같았다.
- [비공개 최소 예제 집계](../assets/integration_11074_11075_20261229/minimal.tsv)의 최저는 Native 98.64%, WASM 99.50%다. 4·5번 한컴 인쇄는 대체 글꼴 조건이다. 별도 자체 PDF와 PNG의 옛한글 모양 차이 및 수학 실물의 영역 이탈 경고는 남는다. 비공개 표본과 그림은 공개하지 않았다.

## GitHub Actions

코드 후보의 검사 32건 성공, 8건 건너뜀, 1건 중립을 확인했다. [CI](https://github.com/edwardkim/rhwp/actions/runs/52363245110), [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/52363245187), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/52363245084), [Adapter](https://github.com/edwardkim/rhwp/actions/runs/52363245128), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/52363245061), [Print receipt](https://github.com/edwardkim/rhwp/actions/runs/52363245278)가 성공했다. [최초 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/52363244938)는 작업이 만들어지기 전 startup_failure로 종료됐다. [후속 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/52368840713)가 같은 코드 후보와 위 기준에 성공 상태를 게시했다.

## 병합과 후속 처리 조건

문서만 추가한 최신 head의 검사와 원 PR head를 재확인한 뒤 병합한다. #11016은 신청서와 두 변형의 검증 근거를 게시하고 종료한다. 두 원 PR은 개별 검토서 계획대로 병합 SHA에 고정한 비교판과 오버레이를 게시하고 리뷰 요청을 확인한 뒤 종료한다.
