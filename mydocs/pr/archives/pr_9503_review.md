# PR #9503 누적 검토

## 판정

**해당 범위 수용 가능.** 통합 후보의 전체 필수 검사와 최종 GitHub CI 결과를 확인한 뒤 병합한다. [원 PR #9503](https://github.com/edwardkim/rhwp/pull/9503) · [검토 계획](../seo_rii_20261129_first30_review_plan.md)

## 적용과 의존성

원 head는 `29d48737d42d554704264a7c31e984e6cef5878a`이다. `edwardkim`의 리뷰 요청을 확인했다. 30건 중 19번째로 `aed264d1eca209e27955c61739bf1d238bdf3cec`에서 원 이력을 보존해 반영했다. 현재 기준 `80d3dc3d3a` 및 누적 적용에서 충돌은 없었다. 포함된 선행 원 PR은 #9482·#9483·#9484·#9489·#9490·#9492·#9493·#9494·#9497·#9498이다.

## 검증 결과

실제 WinUI가 EditorTitleBar를 UI Automation에 노출했다. 최소화·복원·최대화 후 본문을 표시했다. 제목 표시줄의 Acrylic 픽셀과 마우스 드래그는 독립 검증 범위에서 제외했다.

## Merge 후 contributor PR comment 계획

통합 PR 병합 커밋 13529aac69cecdff2c52cfd37ba53cde19266e3a에 원 head 29d48737d42d554704264a7c31e984e6cef5878a가 포함됐다. GitHub에서 확인한 원 PR 상태는 MERGED이다. 원 기여 감사, 통합 사실과 아래 검증 결과를 원 PR 댓글에 남긴다.

실제 WinUI에서 사용자 지정 제목 표시줄을 UI Automation으로 확인했습니다. 최소화·복원·최대화 뒤에도 본문이 표시됐습니다. [통합 PR](https://github.com/edwardkim/rhwp/pull/9577) · [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46197253288) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46200108589)
