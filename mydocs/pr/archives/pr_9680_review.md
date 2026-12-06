# PR #9680 검토 · 편집·도형 API 통합과 분할 표 배치 보정

## 최종 판정

**승인**

[통합 PR #9680](https://github.com/edwardkim/rhwp/pull/9680)의 제출 head `3cf59fea540d4e8eb14edf0ed15012993c743a50`를 검토했다. 기준은 #9672와 #9657의 변경을 포함한 `devel` `2a507e9b823c01585782ec2a3433ffa3ec189a38`다. 검토 기록을 추가한 최종 head의 CI와 병합 가능 상태를 확인한 뒤 통합한다.

## 원 PR과 메인터너 보정

| 원 PR과 검토 | 반영 범위 |
| --- | --- |
| [#9621](pr_9621_review.md) | 여러 문단 지우기 뒤 다음 표의 저장 간격을 보존했다. 쪽·단 리셋과 분할 표의 종료 조각을 처리하는 메인터너 보정을 적용했다. |
| [#9633](pr_9633_review.md) | 삭제한 메모의 ID를 재사용할 때 이전 답글 관계가 이어지는 문제를 고쳤다. |
| [#9634](pr_9634_review.md) | 메모 삭제 도중 실패하면 앞서 지운 답글과 관계를 복원한다. |
| [#9635](pr_9635_review.md) | 문단 끝 링크 바깥에 넣은 글자가 저장·재열기 뒤에도 링크 바깥에 남는다. #9630의 항목 ①이다. |
| [#9671](pr_9671_review.md) | 직선 및 그룹의 실제 외곽을 반환한다. `turbobit`의 PR에는 첫 기여자 절차를 적용했다. |

[원 PR과 체리픽 SHA](../assets/issue_9593/maintainer/source-prs-after-9657.tsv) · [리베이스 전후 18개 패치](../assets/issue_9593/maintainer/rebase-after-9657.tsv)

#9620의 세 신고 문서에 표 뒤 문단 편집을 다시 적용했다. 표가 이동하면 현재 높이 예산에서 새로 나눈 컷을 사용하며, 실제 종료 조각이 차지한 위치를 후속 문단의 원점으로 전달한다. 두 저장 형식 모두 같은 쪽·문단·개체 관계를 유지하는지 대조했다. [한컴 2020·2024 Print, 전쪽 TSV와 대표 그림](../assets/issue_9593/maintainer/issue9620/README.md)

## 로컬 검증

- macOS arm64에서 최소 글꼴 환경을 확인했다. Rust fmt, Native·WASM Clippy, 워크스페이스 빌드와 전체 타깃 Clippy, 테스트 수집을 확인했다. Nextest 14,348건이 통과했고 45건은 프로필에서 제외됐다. Native Skia 라이브러리 4,035건과 21개 통합 모듈 194건이 통과했다. [실행 기록](../assets/issue_9593/maintainer/README.md#9657-반영-뒤-최종-검증)
- #9593의 여섯 편집본을 Native·fresh WASM에서 각각 전쪽 76쪽 인쇄본과 대조했다. 원 PR과 같은 한컴 2022 참고 PDF로도 각각 76쪽을 비교했고, 같은 글꼴을 공급해 확인한 하락은 0쪽이었다. `pic-in-head-02` 3쪽은 원 PR head와 후보 PNG가 각각 바이트까지 일치했다. 4쪽은 Native 59.92%에서 99.92%, fresh WASM 59.46%에서 99.91%로 올랐다. [원 PR 대비 TSV](../assets/issue_9593/maintainer/source-comparison-9621/pages.tsv)
- #9620 편집본 9건의 Native와 fresh WASM 각각 357쪽이 리베이스 전후에 픽셀 단위로 일치했다. 두 이슈의 저장본 30개도 바이트가 같았다. #9672의 다른 쪽 묶기 거절과 #9657의 중복 묶기 거절은 macOS 공개 API와 Ubuntu 집중 회귀로 재확인했다. [리베이스 재검증](../assets/issue_9593/maintainer/rebase-verification.json)
- 정본 보호 23개 문서의 Native·fresh WASM 4,046쪽에서 하락과 누락은 각각 0쪽이었다. 같은 실행에서 Native 28쪽과 WASM 102쪽을 상향했다. 갱신 후 기여자 공통 보호 8개 조합도 통과했다. [전쪽 비교](../assets/issue_9593/maintainer/protection/page-floors.tsv) · [하한 갱신 영수증](../assets/visual-protected-baseline/updates/integration-9593-20261130.json)

## 제출 head의 GitHub 검사

| 검사 | 결과 |
| --- | --- |
| [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46421368156/job/141874915225) | 성공 |
| [Native Skia tests](https://github.com/edwardkim/rhwp/actions/runs/46421368156/job/141857841947) | 성공 |
| [Lint](https://github.com/edwardkim/rhwp/actions/runs/46421368156/job/141857841960) | 성공 |
| [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/46421368011) | 성공 |
| [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/46421368215) | 성공 |
| [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/46421368102) | 성공 |
| [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/46421368191) | 성공 |
| [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/46421368081) | 성공 |
| [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46426621018) | 성공 |

## 후속 처리

병합한 코드를 `devel`에서 확인하고 해결 이슈 #9593, #9620, #9623, #9624, #9659에 병합 PR과 증거를 남긴다. #9630은 항목 ①의 검증 결과를 남기고 열어 둔다. 각 원 PR에는 기여한 변경과 검토 결과를 알린 뒤 통합 PR로 대체하여 닫는다. #9621의 검토·겹침 이미지는 병합 SHA로 고정해 게시한다. [비교 지표와 PNG 해시](../assets/issue_9593/maintainer/contributor-visuals/metrics.json)
