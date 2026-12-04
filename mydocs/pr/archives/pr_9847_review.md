# PR #9847 검토 — seo-rii 공용 렌더링과 Studio 통합

## 최종 판정

**승인.** 원 PR 14건의 검토와 통합 코드 CI를 완료했다. 최신 기록 head의 필수 검사와 병합 가능 상태를 확인한 뒤 병합한다.

## 병합 후보와 범위

- 통합 [PR #9847](https://github.com/edwardkim/rhwp/pull/9847), `devel` 대상
- 제출·코드 CI head `4ae7d31d188c6d6a7102a6d45c6fb346661d1397`, 로컬 검증 기준 devel `bf6a2bea11d27b4758e54f4da51176312b469fca`
- 기록 작성 당시 최신 devel `eaf01315a52527a6f5757882f7587f2905b80f91`의 변경은 문서 범위였다. 코드 후보와 현 base의 병합 예상 트리 `6d2aa748257102700e21249c90ecd81b75e379d2`에 충돌이 없다.
- 원 PR 14건에서 36개 커밋을 체리픽했다. Draft #9795의 공용 엔진 변경도 반영했다. #9599는 별도 앱 관리 결정을 따라 원 PR에서 계속 추적한다.
- [#9813 테스트 판독 보정](pr_9813_review.md)은 생성한 PDF에서 이미지 스트림의 길이를 정확히 읽도록 수정했다. Native Skia Direct PDF 회귀 48건을 통과했다.

## 로컬 및 GitHub 검증

- 전체 회귀 14,465건, Native Skia 통합 289건, Studio 단위 2,845건이 통과했다. [로컬 검증](../assets/seo_rii_9599_9832_20261204/local-validation.json)
- 보호 Native·fresh WASM의 총 4,046쪽 표시값에서 하락 0쪽, 상승 0쪽이었다. [정본 보호 비교](../assets/seo_rii_9599_9832_20261204/protection/protection-validation.json)
- #9795의 원본 26쪽은 같은 PDF·글꼴·compat에서 원 PR과 통합 후보 PNG의 SHA-256이 모두 같았다. [시각 증적과 출처](../assets/seo_rii_9599_9832_20261204/README.md)
- GitHub CI에서 성공 34개, 조건부 건너뜀 5개를 확인했다. [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/47287217967) · [CI](https://github.com/edwardkim/rhwp/actions/runs/47287218021) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/47287217873) · [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/47287217826) · [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/47287218028) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/47287217775)

## 개별 검토

[#9599](pr_9599_review.md) · [#9795](pr_9795_review.md) · [#9812](pr_9812_review.md) · [#9813](pr_9813_review.md) · [#9814](pr_9814_review.md) · [#9815](pr_9815_review.md) · [#9816](pr_9816_review.md) · [#9822](pr_9822_review.md) · [#9823](pr_9823_review.md) · [#9824](pr_9824_review.md) · [#9825](pr_9825_review.md) · [#9827](pr_9827_review.md) · [#9828](pr_9828_review.md) · [#9831](pr_9831_review.md) · [#9832](pr_9832_review.md)

## 후속 처리

통합 head와 병합 SHA를 확인하고 devel에 기록된 원 PR별 증적을 확인한다. #9397의 Native 명조 출력 해결을 확인해 종료한다. 통합 범위를 실제 병합한 원 PR에 한국어로 알리고 종료한다. #9599와 부분 개선을 기록한 Refs 이슈는 원 추적을 유지한다.
