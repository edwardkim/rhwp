# PR #9846 검토 · fix(flutter): macOS Metal 콜백 수명과 AppKit SDK 검증 수정

## 최종 판정

**승인.** 통합 코드에서 원 PR의 주장 범위와 관련 회귀를 확인했습니다. 통합 PR의 최신 head 필수 CI 성공을 병합 전에 확인합니다.

## 검토 대상과 적용 순서

- 원 PR [#9846](https://github.com/edwardkim/rhwp/pull/9846) · seo-rii · 리뷰어 `jangster77`
- 원 PR head `ffc8f529a7cc46e01ca1158e66ddb3e73316ab46`
- 기준 devel `8f667a44b3f35d17be7793038ed39c06ec9f91d9`
- 통합 코드 `a38a9d87fa91741ff517a05cfd59828eea36910f`

- `17018be1e2d4b04d4f02f3cdf387f1f2900ba53e` → `1900847e2f5b9ae72ac06c12855f114d00acdf14`
- `75eae85014562014661232e1ab7fadac294adbd6` → `a27abdd4d534c1df9ec6d62e09f58510cc5155af`
- `a3066139fe09dc2f9057e907d467af0629f5af50` → `c796520b8636cc062b2f0b8980439186ee5c750e`
- `d3efbf17e14e0dbe06a142be59097270dd50ea9b` → `4d13f9e3b4eb964162ffbf0ede8d6147633df924`
- `e87cb9a1351bac6ba616b6edd7d0fd12e4f12496` → `057164247b01b56e26a3e487ed1ee94cf5ee48f0`
- `ffc8f529a7cc46e01ca1158e66ddb3e73316ab46` → `dabad660915d2a62a03318105558150d2240cfe5`

## 원 PR의 주장과 검증 경계

producer callback은 device scale을 사용하고 큐로 전달할 때 소유권을 보존한다. 창 크기 변경·이전 세대 거절·최대 8프레임 응답을 확인한다.

## 검증 결과

Mac arm64의 Apple SDK 27.2와 FlutterMacOS로 C++ 플러그인·브리지를 컴파일하고 CoreVideo terminal 검사와 AppKit 애니메이션 검사를 실행했습니다. 실제 WindowServer에서 타일 그룹 79개 검사가 통과했습니다. 원 PR Apple SDK 검증의 원격 성공도 확인했습니다. 같은 SDK에서 실제 Metal producer의 픽셀 readback을 확인했습니다. GPU compositor 완료나 Flutter 소비자 샘플링은 이 실험의 범위 밖입니다. [원 PR macOS CI](https://github.com/seo-rii/rhwp/actions/runs/47281450256/job/144867950493)

[실행 결과와 증적](../assets/seo_rii_9834_9846_20261204/pr9846/sdk-metal.json)

## 보호 문서

동일 입력·기준 PDF·글꼴 조건에서 Native 및 fresh WASM 각 2,023쪽을 대조했습니다. 페이지 PNG가 모두 같고 공식 두 자리 보호값 하락이 없습니다.

[전쪽 비교](../assets/seo_rii_9834_9846_20261204/protection/protected-comparison.tsv)

## Merge 후 contributor PR comment 계획

통합 PR 병합과 원 head를 확인한 뒤 한국어 존댓말로 감사와 검토 결과를 남깁니다. 본문에 기록한 해당 PR의 기능·회귀 실행 결과를 인용하고 개별 검토와 실행 영수증을 연결합니다. 증적 링크는 병합 SHA로 고정합니다.
