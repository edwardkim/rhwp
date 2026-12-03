# PR #9802 자체 검토 — PDF 개요와 이동 목적지

## 최종 판정

**승인.** PDF에 개요 문단의 제목과 계층을 기록하고, 선택 출력에서 제목이 실제 출력 쪽으로 이동하는 것을 확인했다. 이 기록을 포함한 최종 커밋의 필수 검사와 병합 가능 상태를 병합 전에 확인한다.

| 항목 | 확인값 |
| --- | --- |
| 작성자와 검토 경로 | `postmelee`의 collaborator self-review |
| PR과 base | [PR #9802](https://github.com/edwardkim/rhwp/pull/9802), `devel` |
| 검증한 코드 head | `95c61a1092de45b5138e8a4a491f4d3e7e28ada6` |
| 해결 범위 | [이슈 #9716](https://github.com/edwardkim/rhwp/issues/9716), [상위 이슈 #9712](https://github.com/edwardkim/rhwp/issues/9712) |

## 동작과 검증

SVG 호환 PDF는 실제로 기록된 출력 쪽을 목적지로 사용한다. Native Skia Direct와 Native 호스트는 제목의 실제 그리기 위치를 목적지로 사용한다. 상위 제목이 빠진 경우에는 같은 계통에서 출력에 남은 가장 가까운 상위 제목을 사용하며, 남은 상위 제목이 없으면 최상위에 배치한다.

| 검증 | 결과 |
| --- | --- |
| SVG 호환 PDF | 개요 제목과 3단계 계층, 원본 두 쪽을 역순으로 출력했을 때의 목적지, 개요가 없는 문서를 확인했다. |
| Native Skia Direct PDF | 역순 출력의 목적지와 계층을 확인했다. 중간 쪽을 생략하는 공통 회귀 검사에서 SVG와 Direct 모두 상위 제목이 빠진 하위 항목을 최상위에 배치했다. 목적지는 실제 출력 2쪽이었다. |
| Chrome fresh WASM | 3쪽 HWPX의 개요 15개와 모든 항목의 조회 결과가 기준 WASM과 일치했다. |
| Rust 정적 검사 | fmt, Native·WASM Clippy, 워크스페이스 빌드, 전체 타깃 Clippy, suite 정책 통과. |
| 최소 글꼴 macOS 전체 회귀 | release-test 14,394건 통과, 45건 제외. |
| Native Skia | 라이브러리 4,035건, CI 지정 통합 모듈 21개 199건 통과. |

| Native Skia 통합 모듈 | 통과 |
| --- | ---: |
| `cli_exit_codes_native` | 2 |
| `issue_1144_native` | 1 |
| `issue_2225_missing_picture_placeholder` | 2 |
| `render_p37_direct_pdf_export` | 42 |
| `issue_7950_pdf_paint` | 4 |
| `issue_2083_hide_fill_page_background` | 1 |
| `issue_2292_chart_png_clip` | 1 |
| `issue_2293_chart_png_text` | 2 |
| `issue_7820_sixel_contract` | 7 |
| `issue_8150_kitty_contract` | 8 |
| `issue_4961_font_decision_trace` | 12 |
| `issue_7902_original_frame_and_content` | 7 |
| `issue_8160_hwp2022_paragraph_relations` | 3 |
| `native_fractional_glyph_origin` | 7 |
| `skia_native_glyph_replay` | 24 |
| `issue_8153_opaque_mixed_axis_image_sampling` | 2 |
| `issue_8153_print_glyph_geometry` | 9 |
| `issue_8153_symbol_fallback` | 2 |
| `issue_536_native_region_cache` | 40 |
| `skia_region_plan` | 10 |
| `skia_host_surface` | 13 |

## 코드 head 원격 검사

[CI](https://github.com/edwardkim/rhwp/actions/runs/47028718513), [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/47028718277), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/47028718416), [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/47028718271), [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/47028718336)가 같은 코드 head에서 통과했다. [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/47032580532)도 같은 코드 head에서 성공했다.

## 병합 검증

최신 `devel`의 `afb4d621a687b185ccfbe1feb887568d730e66b2`와 코드 head를 합친 Git 트리 `13be956c606d1922c059abbf48d4a9408de1c443`가 로컬 검증용 병합의 트리와 일치했다. 뒤의 기록 커밋에는 이 검토와 오늘할일을 포함한다.
