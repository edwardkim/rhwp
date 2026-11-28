# PR #9494 누적 검토

## 판정

**해당 범위 수용 가능.** 통합 후보의 전체 필수 검사와 최종 GitHub CI 결과를 확인한 뒤 병합한다. [원 PR #9494](https://github.com/edwardkim/rhwp/pull/9494) · [검토 계획](../seo_rii_20261129_first30_review_plan.md)

## 적용과 의존성

원 head는 `0010b7d3f87ac665b61fdd8d84a16c9ece20091f`이다. `edwardkim`의 리뷰 요청을 확인했다. 30건 중 11번째로 `59442af6e22bbc8dd8cc596166bdbca122e5a4c6`에서 원 이력을 보존해 반영했다. 현재 기준 `80d3dc3d3a` 및 누적 적용에서 충돌은 없었다. 포함된 선행 원 PR은 #9482·#9483·#9484·#9489·#9490이다.

## 검증 결과

최종 자체 포함 게시 폴더에 WebView2 런타임 파일이 없었다. 같은 게시물로 공개 HWP와 HWPX를 모두 열어 렌더링했다.

## Merge 후 contributor PR comment 계획

통합 PR 병합 커밋 13529aac69cecdff2c52cfd37ba53cde19266e3a에 원 head 0010b7d3f87ac665b61fdd8d84a16c9ece20091f가 포함됐다. GitHub에서 확인한 원 PR 상태는 MERGED이다. 원 기여 감사, 통합 사실과 아래 검증 결과를 원 PR 댓글에 남긴다.

Windows 자체 포함 게시 폴더의 파일 목록에서 WebView2 런타임이 빠진 것을 확인했습니다. 그 폴더의 앱으로 HWP와 HWPX를 열었습니다. [통합 PR](https://github.com/edwardkim/rhwp/pull/9577) · [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46197253288) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46200108589)
