# PR #9490 누적 검토

## 판정

**해당 범위 수용 가능.** 통합 후보의 전체 필수 검사와 최종 GitHub CI 결과를 확인한 뒤 병합한다. [원 PR #9490](https://github.com/edwardkim/rhwp/pull/9490) · [검토 계획](../seo_rii_20261129_first30_review_plan.md)

## 적용과 의존성

원 head는 `62269db708abd39e91c2339779f25f6f5077bfc2`이다. `edwardkim`의 리뷰 요청을 확인했다. 30건 중 7번째로 `1e40f20728a169ce5ac4dbb4f791636caa885b37`에서 원 이력을 보존해 반영했다. 현재 기준 `80d3dc3d3a` 및 누적 적용에서 충돌은 없었다. 포함된 선행 원 PR은 #9482·#9483·#9484·#9489이다.

## 검증 결과

Windows에서 원 PR의 인수 스크립트로 공개 HWP·HWPX의 첫 쪽 렌더링과 UI Automation 본문을 확인했다. 실제 메뉴의 새 문서·찾기·쪽 맞춤도 실행했다.

## Merge 후 contributor PR comment 계획

통합 PR 병합 커밋 13529aac69cecdff2c52cfd37ba53cde19266e3a에 원 head 62269db708abd39e91c2339779f25f6f5077bfc2가 포함됐다. GitHub에서 확인한 원 PR 상태는 MERGED이다. 원 기여 감사, 통합 사실과 아래 검증 결과를 원 PR 댓글에 남긴다.

실제 Windows 앱에서 두 문서 형식을 열고 UI Automation으로 첫 쪽을 읽었습니다. 새 문서·찾기·쪽 맞춤 메뉴도 실행했습니다. [통합 PR](https://github.com/edwardkim/rhwp/pull/9577) · [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46197253288) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46200108589)
