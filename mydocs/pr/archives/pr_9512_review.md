# PR #9512 누적 검토

## 판정

**해당 범위 수용 가능.** 통합 후보의 전체 필수 검사와 최종 GitHub CI 결과를 확인한 뒤 병합한다. [원 PR #9512](https://github.com/edwardkim/rhwp/pull/9512) · [검토 계획](../seo_rii_20261129_first30_review_plan.md)

## 적용과 의존성

원 head는 `2f7c26659bdc47a8ce3d30248d54a8203055039c`이다. `edwardkim`의 리뷰 요청을 확인했다. 30건 중 27번째로 `9d82dedb3d081bc738a8573f52031effe2c2b266`에서 원 이력을 보존해 반영했다. 현재 기준 `80d3dc3d3a` 및 누적 적용에서 충돌은 없었다. 포함된 선행 원 PR은 #9482·#9483·#9484·#9489·#9490·#9492·#9493·#9494·#9497·#9498·#9502·#9507·#9508·#9510·#9511이다.

## 검증 결과

캐럿과 선택의 글자·문단 서식을 반환하는 Native 계약을 실행했고, 관리 검사에서 서식을 바꾼 뒤 현재 상태를 조회했다. 빈 선택과 바뀐 문서 버전도 함께 대조했다.

## Merge 후 contributor PR comment 계획

통합 PR 병합 커밋 13529aac69cecdff2c52cfd37ba53cde19266e3a에 원 head 2f7c26659bdc47a8ce3d30248d54a8203055039c가 포함됐다. GitHub에서 확인한 원 PR 상태는 MERGED이다. 원 기여 감사, 통합 사실과 아래 검증 결과를 원 PR 댓글에 남긴다.

Native 명령으로 현재 캐럿·선택의 글자와 문단 서식을 확인했습니다. 관리 검사에서는 서식 변경 뒤 상태와 빈 선택을 대조했습니다. [통합 PR](https://github.com/edwardkim/rhwp/pull/9577) · [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46197253288) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46200108589)
