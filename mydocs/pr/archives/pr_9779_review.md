# PR #9779 자체 검토 — PDF 블록 책갈피

## 최종 판정

**승인.** 블록 책갈피의 시작 문자와 내부 이동 링크를 SVG 호환 PDF, Native Skia Direct PDF, Native worker에서 검증했다. 이 기록을 포함한 최종 head의 필수 검사와 병합 가능 상태를 병합 전에 확인한다.

## 접수 정보

| 항목 | 확인값 |
| --- | --- |
| 작성자와 검토 경로 | `postmelee`의 collaborator self-review |
| PR과 base | [PR #9779](https://github.com/edwardkim/rhwp/pull/9779), `devel` |
| 코드 head와 제출 base | `ec0a59ac66a2119b7648216bce76c50583d5c3a6`, `d54705fe79251a355cf583e95783db4f2c39011d` |
| 해결 범위 | [이슈 #9715](https://github.com/edwardkim/rhwp/issues/9715), 상위 [이슈 #9712](https://github.com/edwardkim/rhwp/issues/9712) |

## 구현과 검증

블록 책갈피의 필드 범위 시작을 실제 PDF 텍스트 재생 위치에 연결했다. 본문과 중첩 셀에 같은 좌표 계산을 사용하며, 선택한 쪽 바깥의 목적지와 표시 영역을 확정할 수 없는 링크를 처리하는 경계도 확인했다. [#9761](https://github.com/edwardkim/rhwp/pull/9761)의 원본 쪽 진단이 정상 PDF의 링크 및 목적지 생성과 함께 작동했다. 줄 배치와 그림 그리기는 기존 공통 경로를 사용한다.

| 검증 | 결과 |
| --- | --- |
| SVG 호환 PDF와 Direct PDF | 블록 링크가 첫 출력 쪽의 같은 `XYZ 111 742`를 가리켰다. 중첩 표, 줄 경계, 출력 범위 밖 목적지와 링크 영역을 검증했다. |
| 최적화한 fresh WASM과 Chrome | HWPX를 편집·저장·재열기해 블록 시작·끝 인덱스 5·11, 링크 `Link`의 목적지 `block`, Canvas 표시를 확인했다. 브라우저 로컬 글꼴 접근을 차단했다. |
| Rust 정적 검사 | fmt, Native·WASM Clippy, workspace 빌드와 all-targets Clippy, 테스트 suite 정책이 통과했다. |
| macOS 최소 글꼴 환경 전체 회귀 | `release-test` 14,394건 통과, 45건 제외. 종료 경고가 난 꼬리말 검사 한 건은 같은 테스트 바이너리로 개별 실행해 통과했다. |
| Native Skia 라이브러리와 통합 검사 | 라이브러리 4,035건과 통합 모듈 21개 196건이 통과했다. |

두 통합 모듈은 같은 코드와 기능 조합으로 이미 생성된 테스트 바이너리에 동일한 CI 필터를 적용해 실행했다.

| Native Skia 통합 모듈 | 통과 |
| --- | ---: |

| `cli_exit_codes_native` | 2 |
| `issue_1144_native` | 1 |
| `issue_2225_missing_picture_placeholder` | 2 |
| `render_p37_direct_pdf_export` | 39 |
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

[CI](https://github.com/edwardkim/rhwp/actions/runs/46929740647), [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/46929740291), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/46929740509), [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/46929740250), [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/46929740454)가 같은 코드 head에서 통과했다. GitHub 장애 복구 뒤 같은 SHA의 Render Diff를 한 번 재실행해 [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46958251649) 성공을 확인했다.

## 병합 검증

최신 `devel` 기준 `d54705fe79251a355cf583e95783db4f2c39011d`로 두 브랜치를 합친 Git 트리 `c3fe5f0457e2cb1510e0a19a9e071bf2673df9f9`가 로컬 검증용 병합의 트리와 일치했다. 뒤의 기록 커밋에는 이 검토와 오늘할일만 포함한다.
