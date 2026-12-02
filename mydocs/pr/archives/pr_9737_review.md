# PR #9737 자체 검토 — PDF 책갈피 내부 이동

## 최종 판정

**승인.** 코드 head `4965c617cf8787a9a0a026cb3b0709c34d2a44c3`에서 두 PDF 경로의 내부 이동과 로컬·원격 필수 검증을 확인했다. 병합 전에는 이 기록이 포함된 최종 head의 필수 검사와 병합 가능 상태를 다시 확인한다.

## 접수 정보

| 항목 | 확인값 |
| --- | --- |
| 작성자와 검토 경로 | `postmelee`의 collaborator self-review |
| PR과 base | [PR #9737](https://github.com/edwardkim/rhwp/pull/9737), `devel` |
| 코드 head와 코드 CI base | `4965c617cf8787a9a0a026cb3b0709c34d2a44c3`, `0371225d0e3160d7228345f71b7c3b4fb5315c3a` |
| 해결 범위 | [이슈 #9714](https://github.com/edwardkim/rhwp/issues/9714)의 책갈피 링크, 상위 [이슈 #9712](https://github.com/edwardkim/rhwp/issues/9712) |
| 코드 검토 시점 | Open, 병합 가능, 지정된 reviewer 없음 |

## 구현 검토

한컴 문서의 `?참조`와 일반 문서 내부 링크를 PDF 이름 목적지와 연결한다. SVG 호환 PDF는 `GoTo` 동작을, Native Skia Direct PDF는 같은 이름의 `Dest`를 기록한다. 실제 출력 순서에 나타난 첫 유효 목적지를 사용한다. 선택 범위와 변환 결과에서 빠진 목적지의 링크는 경고를 남기고 제외한다. 기존 링크 사각형과 웹·메일·파일 링크 분류는 유지한다.

조판 원칙과 정본 보호 전체 시각 비교는 비해당이다. diff의 변경 범위는 링크 데이터와 출력 PDF 주석이다. 본문 줄 구성, 쪽 나눔과 그리기 형상에는 기존 결과를 그대로 사용한다. 96 DPI에서 같은 HWPX의 변경 전후 PDF를 래스터로 대조했고, SVG와 Direct 각각에서 페이지 이미지 바이트가 같았다.

## 검증 입력과 결과

| 실제 입력 | 출처 및 SHA-256 |
| --- | --- |
| [HWP 대조 원본](../../../samples/143E433F503322BD33.hwp) | 검토 커밋의 추적 샘플. `1bcdc7a2de38680cdb715556f40c8477f8242131d28de949b09e945022bf35fa` |
| [HWPX 재현 원본](../../../samples/hwpx/143E433F503322BD33.hwpx) | 검토 커밋의 추적 샘플. `1ee1e9045be4334fb9f940d7226cfda2884df9fecac6fa7fca76fb81c08a4a81` |

두 입력의 실제 바이트가 코드 head의 Git blob과 일치했다. 두 PDF backend 모두 원본 첫 쪽의 같은 이름 목적지와 좌표 `XYZ 67 480`을 기록했다. 대상이 빠진 부분 출력과 메일 링크를 함께 넣은 대조 입력에서 끊어진 이동 주석만 제외됐다. 새로 빌드한 WASM에서 브라우저·인쇄 SVG의 링크 좌표도 확인했다.

- Rust fmt, Native·WASM Clippy, workspace 빌드와 all-targets Clippy, 테스트 suite manifest 검사 통과.
- 최소 글꼴 macOS에서 `cargo nextest run --locked --cargo-profile release-test --tests --no-fail-fast` 실행. 14,391건 통과, 45건 건너뜀. Nextest 종료 경고 2건은 같은 바이너리에서 개별 재실행해 각각 통과했다.
- Native Skia 집중 검사 12건, `release-test --features native-skia --lib` 4,035건, CI와 같은 Native Skia 통합 모듈 21개 194건 통과. PDF 가져오기 보조 모듈의 첫 실행에서 2건이 실패했다. 같은 후보 바이너리와 T7 임시 경로를 명시하고 해당 모듈을 직렬로 재실행해 4건이 모두 통과하는 것을 확인했다.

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

[CI](https://github.com/edwardkim/rhwp/actions/runs/46711623785), [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/46711623525), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/46711623741), [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/46711623576), [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/46711623798), [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46711623443)가 같은 코드 head에서 통과했다. 이 기록을 추가한 뒤에는 최종 head의 required check가 병합 조건으로 남는다.
