# PR #9483 누적 검토

## 판정

**해당 범위 수용 가능.** 통합 후보의 전체 필수 검사와 최종 GitHub CI 결과를 확인한 뒤 병합한다. [원 PR #9483](https://github.com/edwardkim/rhwp/pull/9483) · [검토 계획](../seo_rii_20261129_first30_review_plan.md)

## 적용과 의존성

원 head는 `2ec8a745b1cf99ce3a6f2f94842cda55e3c117e5`이다. `edwardkim`의 리뷰 요청을 확인했다. 30건 중 2번째로 `7611938673fef1b540bcd7ec90024cdd29102c84`에서 원 이력을 보존해 반영했다. 현재 기준 `80d3dc3d3a` 및 누적 적용에서 충돌은 없었다. 포함된 선행 원 PR은 #9482이다.

## 검증 결과

Windows Native 편집 검사에서 문단 입력·선택·글자 위치를 확인했다. 수정 전 버전의 배치 요청을 거부했고, 새 버전으로 다시 조회하면 편집 결과로 바뀐 문단 위치를 받았다. HWPX 저장본에서도 편집 상태가 보존됐다.

## Merge 후 contributor PR comment 계획

통합 PR 병합 커밋 13529aac69cecdff2c52cfd37ba53cde19266e3a에 원 head 2ec8a745b1cf99ce3a6f2f94842cda55e3c117e5가 포함됐다. GitHub에서 확인한 원 PR 상태는 MERGED이다. 원 기여 감사, 통합 사실과 아래 검증 결과를 원 PR 댓글에 남긴다.

Windows Native 편집에서 문단 입력·선택을 실행했습니다. 편집 직전의 배치 요청은 거절했고, 새 문서 버전으로 조회한 위치와 HWPX 저장 결과를 확인했습니다. [통합 PR](https://github.com/edwardkim/rhwp/pull/9577) · [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46197253288) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46200108589)
