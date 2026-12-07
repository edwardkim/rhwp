# PR #9949 통합 검토 — 구역 시작·표 병합과 Native/Studio 출력

## 최종 판정

**메인터너 보정 후 승인.** 원 PR 네 건은 원 변경 범위에서 승인했고, 원뿔형 Direct PDF의 색상 정밀도를 보정한 뒤 다섯 건을 함께 승인했다.

## 적용 범위

| 원 PR | 검토한 원 head | 판정과 증적 |
| --- | --- | --- |
| [#9931](https://github.com/edwardkim/rhwp/pull/9931) | `7fa8d46f7a6ce6007f65fed0531d01c20b7275cb` | 승인. 구역 첫 문단 삽입 뒤 구역·단 정의의 이동과 HWP·HWPX 재저장을 확인했다. [개별 검토](pr_9931_review.md) |
| [#9935](https://github.com/edwardkim/rhwp/pull/9935) | `b2dcb8bba59dbcc8036b10f162ff8af0ca9b2c88` | 승인. 앞 표 뒤에 글·컨트롤이 있으면 병합을 거부하고, 글이 표 앞에 있는 대조군은 4행 2열을 유지했다. [개별 검토](pr_9935_review.md) |
| [#9937](https://github.com/edwardkim/rhwp/pull/9937) | `add68b5d89be96d0f361a12fe0f4706f7fd8aa6e` | 승인. Skia가 원본 텍스트 데이터를 재사용해도 Native Screen·Print PNG 4장과 Direct PDF 추출 텍스트가 같았다. [개별 검토](pr_9937_review.md) |
| [#9938](https://github.com/edwardkim/rhwp/pull/9938) | `dcad28a8026ce8e28b3d5ac0507e75ff2d728331` | 메인터너 보정 후 승인. Direct PDF의 8비트 색상 구간을 유지한 뒤 6쪽이 100.00%였다. [개별 검토](pr_9938_review.md) |
| [#9939](https://github.com/edwardkim/rhwp/pull/9939) | `6fae34e9bae9b373e096e8724d1d518751cfc948` | 승인. CanvasKit 디코딩 11→2회, 캐시 9회 적중, RGBA 7조건 일치를 Chrome에서 확인했다. [개별 검토](pr_9939_review.md) |

메인터너 보정 `a30f253552a672f3636ba2175fa358de1ae96658`은 Direct PDF의 원뿔형 채움에서 Skia의 Type 4 상수 정밀도로 인해 옅은 띠의 8비트 색상 채널이 한 단계 낮아지는 문제를 해결한다. 같은 데스크톱 한컴 2020 `Hancom PDF` 인쇄본으로 대조한 결과 3쪽은 96.88%에서 100.00%, 5쪽은 96.60%에서 100.00%가 됐다. 중심 이외의 RGB 표본 66점이 일치했다. [전쪽 TSV](../assets/integration_9930_editing_render_20261206/9938-conical/direct/silhouette.tsv) · [색상 증적](../assets/integration_9930_editing_render_20261206/9938-conical/direct/colors.tsv)

## 검증

- 통합 기반은 `dba57115b5b7254568ffc24204db9a90e586e28d`다. 제품과 시각 증적은 `a30f253552a672f3636ba2175fa358de1ae96658`에서 검증했다. 이후 증적과 개별 검토를 포함한 `dd8505b4610fdcf19b529cc092848b58bd6473f9`에서 GitHub Actions를 통과했다. [검증 증적 목록](../assets/integration_9930_editing_render_20261206/README.md)
- macOS 최소 글꼴 환경에서 집중 회귀 48건과 전체 nextest 14,653건이 통과했다. 전체 검사에서 실패 0건, 건너뜀 45건으로 기록됐다. Native Skia는 라이브러리 57건과 CI 대응 통합 검사 21개 모듈 209건, Studio는 단위 검사 2,854건이 통과했다. [검증 집계](../assets/integration_9930_editing_render_20261206/validation.json)
- 보호문서 23종의 Native·fresh WASM 46조건에서 4,046쪽 PNG가 기준과 바이트 단위로 같았다. 공식 표시값의 하락은 0쪽이다. 기여자 공통 8조건과 편람 HWPX Native 383쪽을 확인했다. [보호문서 전체 TSV](../assets/integration_9930_editing_render_20261206/protection/comparison.tsv) · [기여자 공통 결과](../assets/integration_9930_editing_render_20261206/public-protection/results.json)
- 코드 head에서 Build & Test 집계와 CI Impact Policy가 성공했다. CodeQL, Render Diff, Adapter inter-diff, Proptest, 인쇄 영수증 검사도 통과했다. [Full CI](https://github.com/edwardkim/rhwp/actions/runs/47640134648) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/47643088640) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/47640134397) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/47640134493) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/47640134430) · [Proptest](https://github.com/edwardkim/rhwp/actions/runs/47640134418) · [인쇄 영수증 검사](https://github.com/edwardkim/rhwp/actions/runs/47640134415)

## 병합과 후속 처리

검토 문서와 오늘할일을 기록하는 커밋의 필수 검사와 병합 가능 상태를 확인한 뒤 `devel`에 병합한다. 병합 뒤에는 duration 갱신과 [#9930](https://github.com/edwardkim/rhwp/issues/9930)·[#9933](https://github.com/edwardkim/rhwp/issues/9933)의 종료 상태를 확인한다. 원 PR 다섯 건의 종료 리뷰에는 각 개별 검토에서 확인한 동작과 병합 커밋에 고정한 증적을 남긴다. [#8701](https://github.com/edwardkim/rhwp/issues/8701)은 관련 작업을 계속 추적한다.
