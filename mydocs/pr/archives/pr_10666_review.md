# PR #10666 리뷰 — SVG 자르기 배율과 명시한 원본 크기 구분

## 최종 판정

**승인.** 공개 SVG API의 합성 JPEG 자르기 회귀를 통합 후보에서 재실행했다. 공통 CI 성공 후 수용한다.

## 접수와 적용 범위

[원 PR #10666](https://github.com/edwardkim/rhwp/pull/10666), seo-rii, 원 head `503272251eebc16611602ed464b715f87c156735`. 기준 devel `05615001a3d4bd24b3fab6f28410cd028850627c`에서 체리픽 누적 충돌 없음. 최종 통합 제품 SHA `d62de3650feb17665c3a0b93ce4d9656017f2ee5`.

공개 `SvgRenderer::render_tree`에 16×12 JPEG를 넣어 실제 SVG viewBox를 추출한다. 추정 배율이 반대 축의 시작을 그림 밖으로 보내면 75 HU/px로 복귀하는 두 경계, 명시 원본 크기와 정상 추정 조건을 포함한 다섯 비교를 동일 테스트로 확인했다. 전체 nextest 중 이 테스트 1건이 통과했다. 합성 SVG 계산 검증이며 원 PR은 제품 구현·문서 조판을 변경하지 않는다.

별도 메인터너 보정 불필요. [공통 보호 검증](../assets/issues-oldest-batch21-20261223/protected-validation.json).

## Merge 후 contributor PR comment 계획

[통합 PR #10673](https://github.com/edwardkim/rhwp/pull/10673), 병합 SHA `9c0c76ff4864dd0030b2510c521905598521af0d` 및 [통합 리뷰](pr_10673_review.md)의 실제 최종 CI를 연결한다. 승인·합성 JPEG SVG 자르기 테스트 1건(5개 경계), 최신 전체 회귀 15,910건을 기록한다. 원 PR은 합성 좌표와 SVG 계산의 계약을 검증하며 별도 문서 이미지 주장이 없다. 원 기여 코드는 추가 메인터너 제품 보정 없이 수용했다. 지정 리뷰어가 Comment 리뷰 제출 후 대기 리뷰 요청이 빈 상태임을 확인하고 원 PR을 종료한다.
