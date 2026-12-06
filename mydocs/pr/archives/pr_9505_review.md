# PR #9505 누적 검토

## 판정

**해당 범위 수용 가능.** 통합 후보의 전체 필수 검사와 최종 GitHub CI 결과를 확인한 뒤 병합한다. [원 PR #9505](https://github.com/edwardkim/rhwp/pull/9505) · [검토 계획](../seo_rii_20261129_first30_review_plan.md)

## 적용과 의존성

원 head는 `a1af9096566d254a1c7397509063de8e5108d888`이다. `edwardkim`의 리뷰 요청을 확인했다. 30건 중 21번째로 `e8ff9551ce74a4e898673562fdf665d35a3e12fa`에서 원 이력을 보존해 반영했다. 현재 기준 `80d3dc3d3a` 및 누적 적용에서 충돌은 없었다. 포함된 선행 원 PR은 #9482·#9483·#9484·#9489·#9490·#9492·#9493·#9494·#9497·#9498이다.

## 검증 결과

Windows Native의 BGRA 페이지·부분 타일 프레임 크기와 읽기 결과, 범위를 넘는 요청의 거절을 확인했다. 전체 페이지의 추가 중간 복사가 제거된 WinUI 경로를 코드에서 대조했다. 속도 향상 수치는 별도로 계측하지 않았다.

## Merge 후 contributor PR comment 계획

통합 PR 병합 커밋 13529aac69cecdff2c52cfd37ba53cde19266e3a에 원 head a1af9096566d254a1c7397509063de8e5108d888가 포함됐다. GitHub에서 확인한 원 PR 상태는 MERGED이다. 원 기여 감사, 통합 사실과 아래 검증 결과를 원 PR 댓글에 남긴다.

Windows Native의 BGRA 페이지·타일 프레임과 경계 밖 요청 거절을 확인했습니다. WinUI가 중간 전체 페이지 복사 없이 받은 프레임을 사용하는 경로를 대조했습니다. [통합 PR](https://github.com/edwardkim/rhwp/pull/9577) · [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46197253288) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46200108589)
