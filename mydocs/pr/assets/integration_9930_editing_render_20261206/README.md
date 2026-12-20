# PR #9931·#9935·#9937·#9938·#9939 통합 검토 증적

- 통합 코드 `a30f253552a672f3636ba2175fa358de1ae96658`
- 통합 기준 `dba57115b5b7254568ffc24204db9a90e586e28d`
- 출력 기준 `530bd909b27a5b50b1d3bd8b58697ae9d9d3d18c`. 두 기준 사이에는 릴리즈 기록·CI 정책과 그 검증만 바뀌었고, 비교에 사용한 렌더러·인쇄 PDF·글꼴 설정은 동일하다.

| 원 PR | 검증한 동작 | 증적 |
| --- | --- | --- |
| [#9931](https://github.com/edwardkim/rhwp/pull/9931) | 구역 첫 문단의 정의 이관 및 두 번 저장 | [HWP·HWPX 재저장](9931-section-start/edit-verification.json) · [한컴 2020 Print 출처](9931-section-start/print-provenance.json) |
| [#9935](https://github.com/edwardkim/rhwp/pull/9935) | 표 뒤 글 거부, 앞 문단 글을 허용하는 정상 대조군 | [두 형식의 CLI와 교차 저장](9935-table-merge/edit-verification.json) |
| [#9937](https://github.com/edwardkim/rhwp/pull/9937) | Skia 원본 텍스트 데이터 재사용 | [PNG 4장과 Direct PDF 텍스트 일치](9937-native-text/parity.json) |
| [#9938](https://github.com/edwardkim/rhwp/pull/9938) | Direct PDF 원뿔형 벡터 채움 및 색상 정밀도 | [Direct 전쪽 TSV](9938-conical/direct/silhouette.tsv) · [Native](9938-conical/native/silhouette.tsv) · [fresh WASM](9938-conical/wasm/silhouette.tsv) · [RGB 72점 대조](9938-conical/direct/colors.tsv) |
| [#9939](https://github.com/edwardkim/rhwp/pull/9939) | CanvasKit 준비 비트맵 캐시 | [Chrome 계측](9939-bitmap-cache/canvas-observation.json) · [PNG](9939-bitmap-cache/raw-001.png) |

#9938의 Direct PDF 6쪽은 모두 100.00%였고 중심 이외의 66개 RGB 표본이 한컴 Print와 일치했다. 중심 6개 표본의 최대 채널 차이는 13으로 원 PR의 범위 안에 있다. Native와 fresh WASM은 각각 기준 6쪽과 PNG 바이트가 같고 최저 raw 실루엣은 99.98%다. 사전 검사의 도형 허용 범위와 기준 PDF를 유지했다.

## 보호문서

23개 문서·46개 실행 조건에서 기준과 후보 Native/fresh WASM 4,046쪽 PNG가 바이트 단위로 같았다. 정본 표시값 하락은 0쪽이었다. 편람 HWPX는 383쪽 전부가 같은 증적에 포함된다. [전쪽 증적](protection/comparison.tsv) · [집계](protection/summary.json)

[기여자 공통 검증 8조건](public-protection/results.json)에 해당하는 Native/fresh WASM TSV와 같은 대표 쪽의 review·overlay를 보존했다.

## 회귀 검사

최소 글꼴 환경에선 nextest 집중 **48건**, 전체 **14,653건**이 통과했다. Native Skia lib **57건**, 통합 **21개 모듈·209건**을 확인했다. Rust fmt, suite manifest, Native·WASM32·워크스페이스 Clippy와 워크스페이스 빌드가 통과했다. Studio TypeScript, 단위 검사 **2,854건**, 최종 fresh WASM의 Chrome CanvasKit 검사가 통과했다. WASM은 macOS에서 잠금된 `wasm-pack --no-opt`로 새로 빌드했다. [검사 집계](validation.json)
