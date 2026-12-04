# PR #9836 검토 · feat(cli): Direct PDF 사전 검사에서 여러 문제를 JSON으로 보고

## 최종 판정

**메인터너 보정 후 수용 가능.** 사전 검사 계약을 확인했고 공개 CLI 도움말을 보완했습니다. 통합 PR의 최신 head 필수 CI 성공을 병합 전에 확인합니다.

## 검토 대상과 적용 순서

- 원 PR [#9836](https://github.com/edwardkim/rhwp/pull/9836) · seo-rii · 리뷰어 `jangster77`
- 원 PR head `0825296aa94dfc2503f85a5e00613555b1441375`
- 기준 devel `8f667a44b3f35d17be7793038ed39c06ec9f91d9`
- 통합 코드 `a38a9d87fa91741ff517a05cfd59828eea36910f`

- `c7af848bc13fd7d3ad7696dd1df6447e4ed9043a` → `4e9909c3090d653c63439381d10743646e5ae424`
- `d1f00fe0d0eaecb1e8fe14316cef85f4a71b9315` → `28ea60a2880e32677ee7fb23cfc9649736d330dd`
- `28ec2b0c1bf9fd0e73cbb2c67c84fc561deec2f4` → `b3611f1e11d5d6653fccf21a45308fec63ac3e83`
- `0825296aa94dfc2503f85a5e00613555b1441375` → `1b3ffda0bcb7508ca4d81c0e5df7c755878b9bc1`

## 원 PR의 주장과 검증 경계

출력 파일을 만들기 전에 검사한다. 쪽·노드·연산 위치와 오류 순서, 조사 예산을 넘는 쪽의 지연 준비, 선택하지 않은 백엔드·출력 경로의 사용법 오류를 확인한다.

## 검증 결과

공개 복합선 입력으로 `pdf --pdf-backend=direct --preflight`를 실행했습니다. 사전 검사에서 작업 268개를 확인하고 문제 0건을 반환했으며 PDF를 생성하지 않았습니다. 잘못된 backend와 파일 출력 지정은 종료 코드 2를 반환했습니다. Direct PDF 집중 회귀 49건에서 진단 순서와 작업량 제한을 확인했습니다. 메인터너가 추가한 공개 CLI 도움말에서도 사용법을 확인했습니다.

[실행 결과와 증적](../assets/seo_rii_9834_9846_20261204/pr9836/preflight.json)

## 메인터너 보정

코드 `a38a9d87fa91741ff517a05cfd59828eea36910f`에 `--preflight` 공개 도움말을 추가했습니다. 실제 CLI의 사전 검사 입력과 종료 코드는 도움말과 함께 검증했습니다.

## 보호 문서

동일 입력·기준 PDF·글꼴 조건에서 Native 및 fresh WASM 각 2,023쪽을 대조했습니다. 페이지 PNG가 모두 같고 공식 두 자리 보호값 하락이 없습니다.

[전쪽 비교](../assets/seo_rii_9834_9846_20261204/protection/protected-comparison.tsv)

## Merge 후 contributor PR comment 계획

통합 PR 병합과 원 head를 확인한 뒤 한국어 존댓말로 감사와 검토 결과를 남깁니다. 본문에 기록한 해당 PR의 기능·회귀 실행 결과를 인용하고 개별 검토와 실행 영수증을 연결합니다. 증적 링크는 병합 SHA로 고정합니다.
