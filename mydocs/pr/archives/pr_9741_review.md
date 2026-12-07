# PR #9741 자체 검토 — SVG PDF 쪽별 내보내기 결과

## 최종 판정

**승인.** 코드 head `e11d45437eda0f13f0b154a60735edefb7b9e49c`에서 SVG PDF의 쪽별 결과와 부분 출력 계약을 확인했다. 로컬 회귀와 해당 코드의 GitHub Actions가 통과했다. 이 기록을 포함한 최종 head의 필수 검사와 병합 가능 상태를 병합 직전에 확인한다.

## 접수 정보

| 항목 | 확인값 |
| --- | --- |
| 작성자와 검토 경로 | `postmelee`의 collaborator self-review |
| PR과 base | [PR #9741](https://github.com/edwardkim/rhwp/pull/9741), `devel` |
| 코드 head와 코드 CI base | `e11d45437eda0f13f0b154a60735edefb7b9e49c`, `01c7b48c06f35b74c654096b61303f0e7c0c79b7` |
| 해결 범위 | [이슈 #9717](https://github.com/edwardkim/rhwp/issues/9717), 상위 [이슈 #9712](https://github.com/edwardkim/rhwp/issues/9712) |
| 코드 검토 시점 | Open, 병합 가능, 지정된 reviewer 없음 |

## 구현 검토

SVG의 글꼴 부분집합 변환을 시도한 각 요청 쪽에 원본 쪽, 실제로 기록된 PDF 쪽과 변환 상태를 연결한다. 글꼴 임베딩을 끄고 재시도한 쪽과 두 변환이 실패해 빠진 쪽은 각각 별도 상태로 보고한다. 일부 쪽만 성공하면 나온 PDF와 JSON을 보존하고 CLI는 실패 종료 코드를 반환한다. 전부 실패하면 빈 PDF 대신 오류를 반환한다. 기존 쪽 선택과 순서를 따르며 남은 쪽의 링크와 책갈피 목적지를 실제 출력 위치에 매핑한다.

조판 원칙과 건별 정본 보호 측정의 적용 범위는 쪽 구성과 그리기 결과의 변경이다. 이번 diff는 Native SVG PDF 변환 결과의 집계와 CLI 보고를 추가한다. 기존 SVG 변환과 그리기 입력을 재사용하며, Native Direct와 WASM의 새 실행 경로는 없다.

## 검증 입력과 결과

- [개요 탐색 HWPX 원본](../../../samples/pr4093/outline_navigation_panel_demo.hwpx)의 추적 바이트와 SHA-256 `90e7442874bee1e5f774287b38323ed556e241539c783e100d0b7b93631aa6b4`을 확인했다. `-p 2 --json`으로 3쪽짜리 원본의 3쪽을 내보냈다. PDF는 1쪽이며 `sourcePage: 2`, `outputPage: 0`, `embeddingEnabled`, `exportStatus: complete`가 기록됐다. JSON 쪽 인덱스는 0부터 시작한다.
- 집중 검사 6건이 통과했다. 글꼴 부분집합 오류를 주입해 재시도 성공 3쪽, 일부 누락 3쪽 중 2쪽과 원본·출력 매핑, 전체 누락 시 오류를 확인했다. 일반 변환 오류는 문서 실패로 반환하는 대조군도 확인했다.
- Rust fmt, Native·WASM Clippy, workspace 빌드와 all-targets Clippy, 테스트 suite manifest가 통과했다.
- 최소 글꼴 macOS에서 추적 자료까지 포함한 checkout으로 `release-test` 전체를 실행했다. 14,390건이 통과하고 45건이 건너뛰어졌다. Nextest 실행 종료 경고 1건은 같은 바이너리의 해당 검사를 개별 재실행해 통과했다.
- 같은 코드 빌드의 Native Skia 라이브러리 4,035건과 CI 통합 모듈 21개 194건이 최소 글꼴 환경에서 통과했다.

| Native Skia 통합 모듈 | 통과 |
| --- | ---: |
| `cli_exit_codes_native` | 2 |
| `issue_1144_native` | 1 |
| `issue_2225_missing_picture_placeholder` | 2 |
| `render_p37_direct_pdf_export` | 37 |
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

[CI](https://github.com/edwardkim/rhwp/actions/runs/46728426957), [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/46728426982), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/46728426941), [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/46728426886), [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/46728426864), [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46728426970)가 같은 코드 head에서 통과했다. `Build & Test`와 `CI Impact Policy`의 최종 결과도 성공이다.
