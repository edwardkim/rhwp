# PR #9772 리뷰 — fix: 셀 편집·연결선·그림 저장과 WASM 뷰어 동작 수정

## 최종 판정

**메인터너 보정 후 수용 가능 — 편집·미리보기 원 PR 7건의 로컬 검증 완료.** 검증한 code head의 CI가 통과했다. 이 기록을 추가한 최종 head의 필수 검사와 병합 가능 상태를 확인한 뒤 병합한다.

## 접수 정보

[통합 PR #9772](https://github.com/edwardkim/rhwp/pull/9772)은 `jangster77`의 collaborator 자체 검토다. 대상은 `devel`이며 기여자는 [#9693](https://github.com/edwardkim/rhwp/pull/9693) 등 기존 기여 이력이 있는 `turbobit`이다. 코드와 실행 파일을 비교한 devel은 `ca27cfa3a9faaed2829e69e8178f4fe43239fe2a`, 제품 검증 커밋은 `b12c034fd2672ab42ad126d146db52b31b2045f1`, 원격 CI를 통과한 제출 커밋은 `7c6c96cb99dad04456ce5016f0df1bb8cfafe4f1`다. 2026-12-03 KST에 확인한 최신 devel은 `ca27cfa3a9faaed2829e69e8178f4fe43239fe2a`다.

## 원 PR별 변경과 증적

| 원 PR 검토 | 관련 이슈 | 확인 범위 |
| --- | --- | --- |
| [#9733](pr_9733_review.md) | [#9696](https://github.com/edwardkim/rhwp/issues/9696) | 폼 요청의 주소·값 검증과 셀 단위 변경 |
| [#9740](pr_9740_review.md) | [#9691](https://github.com/edwardkim/rhwp/issues/9691) | 머리말·꼬리말 편집기의 실제 구역 본문 쪽 |
| [#9742](pr_9742_review.md) | [#9694](https://github.com/edwardkim/rhwp/issues/9694) | 이전 세대 Canvas 글자 폭 응답 거절 |
| [#9745](pr_9745_review.md) | [#9692](https://github.com/edwardkim/rhwp/issues/9692) | 연결선 이동 직후 미리보기와 저장한 양끝 제어점 |
| [#9746](pr_9746_review.md) | [#9667](https://github.com/edwardkim/rhwp/issues/9667) | 본문·표 안 그림 잠금 조회와 저장 |
| [#9753](pr_9753_review.md) | [#9689](https://github.com/edwardkim/rhwp/issues/9689) | 교체한 그림의 원본 크기·자르기와 그림자 보존 |
| [#9757](pr_9757_review.md) | [#9755](https://github.com/edwardkim/rhwp/issues/9755) | 뷰포트의 쪽 검색과 렌더 작업 예약 |

연결선이 가진 명시적 끝점을 유지하고 셀 안 그림의 잠금 상태를 개체 목록에도 반영했다. 그림의 원본 치수를 바꿀 때 CMYK 그림자 속성을 보존하고, 쪽 높이가 아직 없는 편집 화면에서 처음 그릴 쪽을 선택하도록 보완했다. 각 반례·검사·원 기여의 범위는 위 검토 문서에 기록했다.

## 검증 입력과 결과

최소 글꼴 macOS의 전체 Rust 회귀 결과는 `Summary [ 599.551s] 14407 tests run: 14407 passed (1 slow), 45 skipped`다. 공개 WASM API의 Chrome·WebKit 동작, Studio 화면, Skia 검사 및 빌드 조건은 [전체 실행 결과](../assets/turbobit-20261202/validation.json)와 [증적 색인](../assets/turbobit-20261202/README.md)에 있다.

한컴 2020 Hancom PDF 인쇄본을 기준으로 HWP와 HWPX 저장본의 전쪽을 Native와 fresh WASM에서 비교했다. 곡선과 꺾은선의 1쪽, 교체 그림의 1·2쪽은 각각 100.00%였다. 그림 2쪽의 기준 출력은 62.31~62.34%였다. [연결선 페이지별 TSV](../assets/turbobit-20261202/pr-9745/comparison.tsv) · [교체 그림 페이지별 TSV](../assets/turbobit-20261202/pr-9753/comparison.tsv) · [그림 2쪽 review](../assets/turbobit-20261202/pr-9753/candidate-wasm-hwpx-p002-review.png) · [같은 쪽 overlay](../assets/turbobit-20261202/pr-9753/candidate-wasm-hwpx-p002-overlay.png)

문서별 공식 글꼴로 검사한 보호 기준은 두 출력 경로를 합쳐 4,046행이다. 상승 0행, 동일 4,046행, 하락 0행을 확인했다. [보호 문서 전쪽 비교표](../assets/turbobit-20261202/protected-comparison.tsv)

## GitHub 검사와 후속 처리

코드 제출 커밋 `7c6c96cb99dad04456ce5016f0df1bb8cfafe4f1`의 GitHub 검사 결과는 성공 35건, 조건부 생략 5건, 중립 0건이다. [코드 CI](https://github.com/edwardkim/rhwp/actions/runs/46907344383) · [전체 검사](https://github.com/edwardkim/rhwp/pull/9772/checks)

## Merge 후 contributor PR comment 계획

병합 직후 원 PR 7건에 개별 판정과 새 `devel`의 검토 기록을 연결하고, 연결선과 그림을 검증한 PR에는 각각 해당 쪽의 raw·한컴 PDF·review·overlay를 병합 SHA의 URL로 표시한다. 각 검토 문서에서 계획한 댓글의 본문과 PNG를 다시 확인하고, 해결된 이슈의 완료 여부를 확인한다. [Visual Sweep 댓글 지침](../../manual/verification/visual_sweep_guide.md#github-merge-comment) · [병합 후 절차](../../manual/pr_review/post_merge.md)
