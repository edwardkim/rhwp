# PR #9514 누적 검토

## 판정

**해당 범위 수용 가능.** 통합 후보의 전체 필수 검사와 최종 GitHub CI 결과를 확인한 뒤 병합한다. [원 PR #9514](https://github.com/edwardkim/rhwp/pull/9514) · [검토 계획](../seo_rii_20261129_first30_review_plan.md)

## 적용과 의존성

원 head는 `d1670eb03ae9dafe807fda6362ea29ced1e7cde9`이다. `edwardkim`의 리뷰 요청을 확인했다. 30건 중 29번째로 `4b75bae4ab546764fc430ce964a93cc61906556c`에서 원 이력을 보존해 반영했다. 현재 기준 `80d3dc3d3a` 및 누적 적용에서 충돌은 없었다. 포함된 선행 원 PR은 #9482·#9483·#9484·#9489·#9490·#9492·#9493·#9494·#9497·#9498·#9502·#9507·#9508·#9510·#9511·#9512이다.

## 검증 결과

실제 Windows에서 배율을 100%에서 80%로 조정한 뒤 ‘한 쪽 맞춤’을 실행하자 123%가 표시됐다. 17쪽 HWP를 16/17쪽까지 스크롤하는 연속 보기도 함께 확인했다.

## Merge 후 contributor PR comment 계획

통합 PR 병합 커밋 13529aac69cecdff2c52cfd37ba53cde19266e3a에 원 head d1670eb03ae9dafe807fda6362ea29ced1e7cde9가 포함됐다. GitHub에서 확인한 원 PR 상태는 MERGED이다. 원 기여 감사, 통합 사실과 아래 검증 결과를 원 PR 댓글에 남긴다.

실제 WinUI에서 배율을 80%로 바꾼 뒤 한 쪽 맞춤을 실행해 123%를 확인했고, 17쪽 문서를 연속으로 스크롤했습니다. [통합 PR](https://github.com/edwardkim/rhwp/pull/9577) · [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46197253288) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46200108589)
