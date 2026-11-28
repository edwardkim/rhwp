# PR #9493 누적 검토

## 판정

**해당 범위 수용 가능.** 통합 후보의 전체 필수 검사와 최종 GitHub CI 결과를 확인한 뒤 병합한다. [원 PR #9493](https://github.com/edwardkim/rhwp/pull/9493) · [검토 계획](../seo_rii_20261129_first30_review_plan.md)

## 적용과 의존성

원 head는 `d46879708d87c446a02a58c7adf3ecccc9b3d106`이다. `edwardkim`의 리뷰 요청을 확인했다. 30건 중 10번째로 `a52f079238e64f4a783bacadc68087098d982ab1`에서 원 이력을 보존해 반영했다. 현재 기준 `80d3dc3d3a` 및 누적 적용에서 충돌은 없었다. 포함된 선행 원 PR은 #9482·#9483·#9484·#9489·#9490이다.

## 검증 결과

실제 Windows 앱에서 공개 HWPX의 찾기가 두 항목을 반환했다. Windows Native 검사로 중첩 표 셀 내 일치의 위치, 바꾸기, 실행 취소를 확인했고 C ABI의 범위와 결과도 대조했다.

## Merge 후 contributor PR comment 계획

통합 PR 병합 커밋 13529aac69cecdff2c52cfd37ba53cde19266e3a에 원 head d46879708d87c446a02a58c7adf3ecccc9b3d106가 포함됐다. GitHub에서 확인한 원 PR 상태는 MERGED이다. 원 기여 감사, 통합 사실과 아래 검증 결과를 원 PR 댓글에 남긴다.

Windows 앱에서 공개 HWPX의 일치 두 곳을 찾았습니다. Native 명령 검사에서는 중첩 셀의 찾기·바꾸기·실행 취소를 확인했습니다. [통합 PR](https://github.com/edwardkim/rhwp/pull/9577) · [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46197253288) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46200108589)
