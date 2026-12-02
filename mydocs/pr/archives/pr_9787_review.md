# PR #9787 자체 검토 — Direct PDF의 SVG 그림과 평행 실선

## 최종 판정

**승인.** Native Skia Direct PDF에서 편람의 130쪽 SVG 그림과 274쪽 평행 실선을 확인했다. 기본 설정과 한컴 2024 호환 설정으로 원본 전쪽을 내보냈다. 이 기록을 포함한 최종 head의 필수 검사와 병합 가능 상태를 병합 전에 확인한다.

| 항목 | 확인값 |
| --- | --- |
| 작성자와 검토 경로 | `postmelee`의 collaborator self-review |
| PR과 base | [PR #9787](https://github.com/edwardkim/rhwp/pull/9787), `devel` |
| 코드 head와 제출 base | `630539be50d8a5c74be36ffa3d5f90a22059e527`, `900c98fa5f4bb0de16c73f7e5593146310ffd5b3` |
| 해결 범위 | [이슈 #9719](https://github.com/edwardkim/rhwp/issues/9719), 상위 [이슈 #9712](https://github.com/edwardkim/rhwp/issues/9712) |

## 동작과 근거

배치된 SVG 그림을 기존 Skia 이미지 디코더에 넘긴다. 손상된 SVG는 재생 단계에서 오류를 반환하며, 페이지 실패의 원본 쪽을 보고하는 [#9761](https://github.com/edwardkim/rhwp/pull/9761)의 계약을 보존한다. 화살표·파선·그림자가 없는 평행 실선을 기존 Skia 벡터 경로로 재생한다. 편람 274쪽의 가는 획과 굵은 획은 PDF의 별도 선으로 기록됐다.

| 검증 | 결과 |
| --- | --- |
| 편람 전체 Direct PDF | 기본 설정과 한컴 2024 호환 설정 각각 383/383쪽. CLI 결과와 PDF 쪽 수가 일치했다. 기본 설정에서 원본과 출력 쪽의 순서가 일치했다. |
| 독립 한컴 Print PDF | 원본 130쪽 그림과 274쪽의 두 획을 확대 대조했다. |
| 검증 글꼴 공급 | [#9769](https://github.com/edwardkim/rhwp/pull/9769)의 편람 Native 글꼴 48개를 해시로 확인했다. 같은 383쪽을 다시 출력한 PDF의 SHA-256은 기존 호환 설정 출력과 같은 `7663e0eb3cc4c4e3e0da082f0ae36167a706cb39daf94b91cf54d13871a32fa0`였다. |
| Direct 집중 회귀 | 40건 통과. 정상·손상 SVG, 평행 실선의 벡터 기록, 지원 범위를 벗어난 선 스타일을 확인했다. |
| Rust 정적 검사 | fmt, Native·WASM Clippy, workspace 빌드와 all-targets Clippy, 테스트 suite 정책 통과. |
| 최소 글꼴 macOS 전체 회귀 | `release-test` 14,392건 통과, 45건 제외. |
| Native Skia 라이브러리와 통합 검사 | 라이브러리 4,035건, 통합 모듈 21개 197건 통과. |

먼저 통과한 모듈 2개의 결과를 고정하고, 남은 19개는 CI가 지정한 테스트 모듈을 Cargo nextest로 필터링해 같은 후보에서 실행했다.

| Native Skia 통합 모듈 | 통과 |
| --- | ---: |
| `cli_exit_codes_native` | 2 |
| `issue_1144_native` | 1 |
| `issue_2225_missing_picture_placeholder` | 2 |
| `render_p37_direct_pdf_export` | 40 |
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

[CI](https://github.com/edwardkim/rhwp/actions/runs/46969950458), [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/46969950544), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/46969950265), [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/46969950812), [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/46969950569)가 같은 코드 head에서 통과했다. [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46975969939)도 같은 코드 head에서 성공했다.

## 병합 검증

최신 `devel` 기준 `900c98fa5f4bb0de16c73f7e5593146310ffd5b3`로 두 브랜치를 합친 Git 트리 `82b7fbc0e058547ee9fdc7b157e567f149e1ab63`가 로컬 검증용 병합의 트리와 일치했다. 뒤의 기록 커밋에는 이 검토와 오늘할일만 포함한다.
