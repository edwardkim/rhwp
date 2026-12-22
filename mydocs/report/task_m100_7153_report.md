# #7153 문자표 PUA와 사용자 정의 글머리표

2026-12-21~22 KST · [이슈](https://github.com/edwardkim/rhwp/issues/7153) · [계획](../plans/task_m100_7153_impl.md) · [구현 경로](../working/task_m100_7153_stage1.md) · [쪽별 검증과 확대 비교](assets/issue7153/README.md)

## 변경과 확인 범위

기준 `11cf24faa93b3f8b7ef897f5e5157afb69c86f7d`과 보완 소스 `cbea59819343de0e217e3df5c034aa6af4cd8d51`을 각각 빌드했다. 한컴 2020 편집 화면에서 기호의 모양과 상대 크기를, 독립 인쇄 PDF에서 윤곽 상자·전진·기준선을 확인했다. 편집기 내부의 글꼴 선택 방식까지 화면과 인쇄로 확정할 수는 없다.

- `ea0a57c0c5`에서 U+F09E와 U+F0A0의 문자표 주소를 보존하고 전진폭을 641/2048 em으로 공유한다. 같은 위치와 크기에서 작은 원과 작은 네모를 구분한다. U+F06C의 세로 반지름도 인쇄본의 윤곽 상자에 맞췄다. 원형 기호는 측정한 경계에 맞춘 타원이다.
- 원문과 표시 문자열을 분리하고 CanvasKit에도 표시 위치별 윤곽을 전달한다. 한양 옛한글 한 글자가 여러 자모로 확장되거나 하나의 글리프로 표시돼도 뒤 기호가 원래 위치를 찾는다. HWP 3의 조합형 한자와 KS 완성형 기호, 일반 Unicode 원·가운뎃점은 각각의 해석을 유지한다.
- `cbea598193`에서 HWPX의 저장 줄이 연속인 경우 같은 문단의 첫 표 뒤에 남은 앵커 줄을 한 번만 반영한다. 이월할 두 번째 표의 순서, 편집 중인 줄과 불연속 줄의 처리를 유지했다. [원문 속성과 배치에서의 소비](../working/task_m100_7153_stage1.md)와 [회귀 검사](../../tests/cases/issue_7153_deferred_sibling_line.rs)를 연결했다.

## 결과

1. Native와 최적화한 브라우저 WASM에서 11종을 각각 114쪽씩 확인했다. 양쪽에서 각각 6쪽이 개선되고 108쪽은 점수가 같았다. 하락과 누락은 없고 전체 최저는 98.06%다. [기준·후보의 TSV 원본](../pr/assets/issue_7153_symbols/README.md)에는 공개 가능한 10종 113쪽의 각 측정값과 파일 해시를 보존했다.
2. 로컬 제보본 1쪽은 수정 전후 100.00%였지만 작은 네모의 실제 픽셀이 바뀌었다. [본문과 머리 기호 비교](assets/issue7153/controls-four.png)에서 공개 입력은 Native 94.02%와 WASM 93.99%에서 각각 100.00%로 개선됐다. Wingdings 추가 공급 전후의 기호 출력도 경로별로 확인했다. [CanvasKit 비교](assets/issue7153/canvaskit.png)에서 큰 원과 후속 글자의 간격, 머리 기호의 모양을 확인했다.
3. `pr-1674.hwpx` 3쪽의 제목은 454.3px에서 484.8px로 이동했다. 한컴 인쇄의 시작점은 약 484.7px다. Native 80.70% → 99.69%, WASM 80.95% → 99.70%로 같은 내용의 HWP와 일치했다. 이 문서 35쪽의 최저는 각각 98.52%, 98.35%다.
4. 브라우저에서 두 형식의 편집·저장·재열기 20단계를 확인했다. 공개 표본의 HWP·HWPX 첫 번째와 두 번째 저장본을 [한컴 2020에서 다시 인쇄](assets/issue7153/hancom-roundtrip.png)한 결과 96·288 DPI 모두 독립 편집본과 0픽셀 차이였다. HWP 재인쇄 시 스크립트 비활성화를 적용했다. 기준은 별도로 편집한 HWPX를 전처리 없이 인쇄해 확보했다. 같은 저장본을 Native와 웹으로 각각 읽은 8개 실루엣은 모두 100.00%였다.

## 보호 문서

[보호 문서 24종](assets/issue7153/README.md#보호-문서-24종)의 5,264행은 모두 기준과 점수가 같았다. 과거 하한보다 낮은 Native 431행과 WASM 210행은 모두 기준과 PNG도 같아 환경별 리뷰 하한을 적용했다. 농업직업교육 보고서에는 두 빌드의 양쪽 경로에 동일한 대체 글꼴을 공급했다. 과거 하한을 넘은 38행도 기준과 점수가 같았다. 전체 실행에 과거 하한 미달이 남아 정본과 허용 목록은 변경하지 않았다.

## 자동 검사

- 최소 글꼴 5개를 노출해 문자표·옛한글·반복 저장 관련 새 검사 4건과 형제 표 이월 1건을 실행했다. 각각 `regression_suite_003`과 `regression_suite_024`에 자동 수집됐다. 이월 검사는 수정 전 실패하고 보완 후 통과했다. suite 매니페스트 검사와 관련 Node 테스트 24건, Rust 단위 테스트 수 정책 검사도 통과했다.
- Studio 3,013건이 모두 통과했다. 여기에는 CanvasKit 검사 2건이 포함된다. TypeScript, Studio 배포 빌드와 웹·Node WASM 빌드도 확인했다. 한컴 인쇄 영수증 색인 검증 및 관련 검사 8건을 통과했다.
- Rust 서식, Native·WASM Clippy, 워크스페이스 빌드 및 전체 대상 Clippy를 통과했다.
- 최소 글꼴 환경의 전체 Rust nextest에서 55개 실행 파일, 15,857건이 통과했다. 6건은 60초를 넘겼고 43건은 기본 제외다. 설치한 nextest 버전은 0.9.137이며 저장소 권장은 0.9.140이다.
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

## 적용 경계

확인된 문자표 기호와 사용자 정의 글머리표의 원문 보존, 측정·출력과 두 형식의 재열기를 #7153의 완료 범위로 삼았다. [한컴 전용 기호 조사](../tech/hancom_pua_symbols.md)와 [한양 옛한글 조사](../tech/hanyang_pua_glyphs.md)의 모든 코드에 이 규칙을 확대하지 않았다. 세로쓰기와 글자 겹치기 전용 경로는 유지했고 일반 U+26AB는 실제 글꼴의 글리프 공급에 의존한다. 글꼴 바이너리는 추가하지 않았다.

검증 중 [#10658](https://github.com/edwardkim/rhwp/pull/10658)이 `devel`에 반영돼 별도로 등록한 [#10657](https://github.com/edwardkim/rhwp/issues/10657)이 종료됐다. `81ce56b35c60a60342f252e3812b85e30d26595e`와 자동 병합한 결과에서 U+F00DA의 1em 전진과 ‘예’ 추출을 유지한다. 같은 파일에서 #7153은 U+F09E와 U+F0A0의 과거 근삿값만 제거했다. 위 전체 측정은 두 변경을 결합하기 전 기준과 #7153의 비교다.
