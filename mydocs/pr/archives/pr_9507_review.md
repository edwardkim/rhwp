# PR #9507 누적 검토

## 판정

**해당 범위 수용 가능.** 통합 후보의 전체 필수 검사와 최종 GitHub CI 결과를 확인한 뒤 병합한다. [원 PR #9507](https://github.com/edwardkim/rhwp/pull/9507) · [검토 계획](../seo_rii_20261129_first30_review_plan.md)

## 적용과 의존성

원 head는 `c1c8e774f0d438e350242c895b977667b18940d7`이다. `edwardkim`의 리뷰 요청을 확인했다. 30건 중 22번째로 `7e0016916cbff331cabed69f7fc8311663d95aec`에서 원 이력을 보존해 반영했다. 현재 기준 `80d3dc3d3a` 및 누적 적용에서 충돌은 없었다. 포함된 선행 원 PR은 #9482·#9483·#9484·#9489·#9490·#9492·#9493·#9494·#9497·#9498·#9502이다.

## 검증 결과

실제 Windows 앱에서 검색·새 문서 명령을 사용했고 기존 보기 메뉴의 쪽 맞춤도 실행했다. 같은 실행 파일에서 HWP와 HWPX가 모두 열렸다.

## Merge 후 contributor PR comment 계획

통합 PR 병합 커밋 13529aac69cecdff2c52cfd37ba53cde19266e3a에 원 head c1c8e774f0d438e350242c895b977667b18940d7가 포함됐다. GitHub에서 확인한 원 PR 상태는 MERGED이다. 원 기여 감사, 통합 사실과 아래 검증 결과를 원 PR 댓글에 남긴다.

실제 Windows 앱에서 명령 모음의 찾기·새 문서와 보기 메뉴의 한 쪽 맞춤을 확인했습니다. [통합 PR](https://github.com/edwardkim/rhwp/pull/9577) · [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46197253288) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46200108589)
