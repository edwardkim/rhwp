# #7153 문자표 PUA와 사용자 정의 글머리표

2026-12-21 · [이슈](https://github.com/edwardkim/rhwp/issues/7153) · [계획](../plans/task_m100_7153_impl.md) · [구현 경로](../working/task_m100_7153_stage1.md) · [쪽별 검증과 확대 비교](assets/issue7153/README.md)

## 변경과 확인 범위

기준은 `upstream/devel`의 `2e6d839302`다. 한컴 편집 화면은 기호의 모양·크기를, 독립 PDF는 글리프·전진·기준선을 확인하는 데 사용했다. 편집기 내부 글꼴 선택 알고리즘은 화면과 PDF만으로 확정할 수 없다.

- `ea0a57c0c5`에서 U+F09E와 U+F0A0의 문자표 주소를 보존하고 전진폭을 641/2048 em으로 공유한다. 같은 위치와 크기에서 작은 원과 작은 네모를 구분한다. U+F06C의 세로 반지름도 인쇄본의 윤곽 상자에 맞췄다.
- 원문과 표시 문자열을 분리하고 CanvasKit에도 표시 위치별 윤곽을 전달한다. 한양 옛한글 한 글자가 여러 자모로 확장되거나 하나의 글리프로 표시돼도 뒤 기호가 원래 위치를 찾는다. HWP 3의 조합형 한자와 KS 완성형 기호, 일반 Unicode 원·가운뎃점에 같은 숫자의 PUA 규칙을 덮어쓰지 않는다.
- 근거가 있는 기호에 한정했다. 모든 PUA를 해독하는 변환표, 세로쓰기나 글자 겹치기 전용 경로의 변경, 외부 글꼴 추가는 포함하지 않았다. 일반 U+26AB는 여전히 실제 글꼴의 글리프 공급에 의존한다.

## 결과

1. Native와 새 웹 WASM에서 11가지 입력을 각각 114쪽씩 측정했다. 기존 6종 109쪽은 두 경로에서 쪽별 점수를 유지했다. 시험 입력 5종은 양쪽에서 모두 상승했다. 제보본 1쪽은 수정 전후 100.00%였지만 작은 네모의 실제 픽셀이 바뀌었다. [본문과 머리 기호 비교](assets/issue7153/controls-four.png)에서 공개 시험 입력은 Native 94.02%와 WASM 93.99%에서 각각 100.00%로 개선됐다.
2. Wingdings를 추가로 공급해도 대상 기호의 출력이 각 경로에서 같았다. [CanvasKit 화면 대조](assets/issue7153/canvaskit.png)에서는 큰 원이 뒤 글자와 닿는 문제와 머리 기호 모양을 확인했다.
3. 브라우저에서 편집 후 두 형식 20회 재열기를 확인했다. 공개 표본에서 두 형식의 첫 번째·두 번째 저장본을 [한컴 2020에서 재출력](assets/issue7153/hancom-roundtrip.png)한 결과 96·288 DPI 모두 독립 편집본과 0픽셀 차이였다. 같은 저장본을 Native와 웹으로 각각 읽은 8개 실루엣은 모두 100.00%였다.

## 자동 검사

- 새 Rust 회귀 4건과 인접 문자·글머리표 관련 57건이 통과했다. 새 파일은 기존 수집 경로에서 `regression_suite_017`로 실행했다. suite 매니페스트 검사와 관련 Node 테스트 24건도 통과했다.
- 수정 전 실패를 확인한 CanvasKit 테스트 2건을 포함해 Studio 3,006건이 모두 통과했다. 웹·Node WASM을 각각 빌드하고 TypeScript와 Studio 배포 빌드도 확인했다.
- Rust 서식, Native·WASM Clippy, 워크스페이스 빌드와 전체 대상 Clippy를 통과했다.
- 최소 글꼴 5개를 노출한 환경에서 전체 Rust nextest 55개 실행 파일의 15,765건이 통과했다. 3건은 60초를 넘겼지만 모두 끝났다. 별도 목록 조회 결과 기본 제외 43건은 모두 저장소에서 무시하도록 지정한 검사다. nextest는 저장소 권장 0.9.140보다 이전인 0.9.137을 사용했다.
- 같은 격리 조건에서 CI의 Native Skia 라이브러리 4,038건과 통합 21개 모듈 221건, 합계 4,259건이 통과했다. 라이브러리 11건은 기본 제외다. 아래 표는 CI가 지정한 모듈과 실제 실행 순서·건수를 대조한 결과다.

| Native Skia 통합 모듈 | 통과 건수 |
|---|---:|
| `cli_exit_codes_native` | 3 |
| `issue_1144_native` | 1 |
| `issue_2225_missing_picture_placeholder` | 2 |
| `render_p37_direct_pdf_export` | 51 |
| `issue_7950_pdf_paint` | 4 |
| `issue_2083_hide_fill_page_background` | 1 |
| `issue_2292_chart_png_clip` | 1 |
| `issue_2293_chart_png_text` | 2 |
| `issue_7820_sixel_contract` | 7 |
| `issue_8150_kitty_contract` | 8 |
| `issue_4961_font_decision_trace` | 12 |
| `issue_7902_original_frame_and_content` | 7 |
| `issue_8160_hwp2022_paragraph_relations` | 4 |
| `native_fractional_glyph_origin` | 7 |
| `skia_native_glyph_replay` | 27 |
| `issue_8153_opaque_mixed_axis_image_sampling` | 2 |
| `issue_8153_print_glyph_geometry` | 9 |
| `issue_8153_symbol_fallback` | 2 |
| `issue_536_native_region_cache` | 48 |
| `skia_region_plan` | 10 |
| `skia_host_surface` | 13 |

## 제출과 종료 판단

로컬에서 기호와 원문 보존을 구현하고 검증했다. 정식 제출은 [쪽별 재검토 기준](../manual/verification/visual_verification_governance.md)에 따라 보류한다. `samples/hwpx/pr-1674.hwpx` 3쪽에서 표 뒤 문단이 30.45px 위로 이동한다. 일치율은 Native 80.70%, WASM 80.95%이고 같은 경로의 기준과 수정본은 점수와 PNG가 동일하다. 해당 쪽에 대상 PUA가 없고, 같은 문서에서 이번 수정으로 달라진 기호는 11쪽에 있다. [비교 근거](assets/issue7153/README.md#제출-전-재검토할-쪽)를 남겼으며 표 간격에는 변경이나 예외를 적용하지 않았다.

제출하려면 그 차이에 대한 재검토를 마치고 제출 후보의 편람 및 정본 보호 전쪽 검사를 수행해야 한다. 위 228쪽은 이 이슈와 관련된 표본을 비교한 결과다. 이번 작업에서 원격 변경은 승인된 담당자 `edwardkim` 지정만 수행했고 이슈는 열려 있다.
