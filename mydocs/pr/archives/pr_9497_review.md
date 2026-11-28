# PR #9497 누적 검토

## 판정

**해당 범위 수용 가능.** 통합 후보의 전체 필수 검사와 최종 GitHub CI 결과를 확인한 뒤 병합한다. [원 PR #9497](https://github.com/edwardkim/rhwp/pull/9497) · [검토 계획](../seo_rii_20261129_first30_review_plan.md)

## 적용과 의존성

원 head는 `156c1fbae47c9afbbbe574e678f54d641868751a`이다. `edwardkim`의 리뷰 요청을 확인했다. 30건 중 13번째로 `ce3a7904f35e83c5129e625f1b76e96640104c40`에서 원 이력을 보존해 반영했다. 현재 기준 `80d3dc3d3a` 및 누적 적용에서 충돌은 없었다. 포함된 선행 원 PR은 #9482·#9483·#9484·#9489·#9490·#9492·#9493·#9494이다.

## 검증 결과

Windows 관리 코드와 Native DLL을 통해 일반 글자 입력·범위 편집·한글 조합의 반영과 복구를 확인했다. 실제 WinUI에서 문서 열기와 편집 도구를 확인했다. 시스템 클립보드의 물리 키 조합은 직접 실행하지 않았다.

Windows Native 클립보드 계약을 추가로 실행했다. 동기·작업자 호출, 중첩 셀의 복사·잘라내기·붙여넣기·복구를 확인했고, 붙여넣은 뒤 HWP와 HWPX 각각 두 차례 저장·재열기에서 인접 셀의 내용을 함께 대조했다.

## Merge 후 contributor PR comment 계획

통합 PR 병합 커밋 13529aac69cecdff2c52cfd37ba53cde19266e3a에 원 head 156c1fbae47c9afbbbe574e678f54d641868751a가 포함됐다. GitHub에서 확인한 원 PR 상태는 MERGED이다. 원 기여 감사, 통합 사실과 아래 검증 결과를 원 PR 댓글에 남긴다.

Windows Native 검사에서 문단 범위 편집과 중첩 셀 클립보드 명령을 실행했습니다. 붙여넣기 뒤 두 형식에서 각각 두 번 저장·재열기해 인접 셀의 내용도 대조했습니다. [통합 PR](https://github.com/edwardkim/rhwp/pull/9577) · [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46197253288) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46200108589)
