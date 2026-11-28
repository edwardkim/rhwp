# PR #9484 누적 검토

## 판정

**해당 범위 수용 가능.** 통합 후보의 전체 필수 검사와 최종 GitHub CI 결과를 확인한 뒤 병합한다. [원 PR #9484](https://github.com/edwardkim/rhwp/pull/9484) · [검토 계획](../seo_rii_20261129_first30_review_plan.md)

## 적용과 의존성

원 head는 `a7f959f446f49224766fb7aea617858c8eb7644f`이다. `edwardkim`의 리뷰 요청을 확인했다. 30건 중 3번째로 `157c3aa07592919f589a885c876bab3e4717921a`에서 원 이력을 보존해 반영했다. 현재 기준 `80d3dc3d3a` 및 누적 적용에서 충돌은 없었다. 포함된 선행 원 PR은 #9482·#9483이다.

## 검증 결과

Windows UI Automation으로 공개 HWP와 HWPX 첫 쪽의 실제 본문을 조회했다. Native 검사에서는 중첩 표 접근성 트리와 문자 범위·편집 버전 연결을 확인했다. Rust 전체 회귀에 갱신된 접근성 계약 검사가 포함됐다.
