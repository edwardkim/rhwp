# 조판 PR 11건의 통합 검토

2026년 12월 26일에 고정한 `upstream/devel` `71afaa4498939f0fa84e8373457c0fe80152f6c0`에 기여자 세 명의 커밋 24개를 원 PR 순서대로 적용했다. 각 커밋은 원본 작성자와 출처를 보존한다. 뒤이어 #10850의 편집 위치와 #10832의 공개 글꼴을 보정했다. 검증 대상은 `6bdb7cfe106b5485a465dbd101f60f8c45e2b007`이다. 마지막 검토 기록은 코드와 테스트를 바꾸지 않는다.

## 원 PR별 판정

[원본 및 인쇄본 경로와 제출 TSV 해시](inputs.tsv)는 [후보의 Native·fresh WASM TSV 원문](raw/)과 연결된다. 각 행의 검토 기록에 원 head와 체리픽 순서, 적용 SHA, 회귀 검사 및 대표 이미지가 있다. 수치는 Native와 fresh WASM의 쪽 수를 합한 값이다.

| 검토 | 기여자 | 확인한 동작 | 제출값 미달 | 원 head 재측정 |
| --- | --- | --- | ---: | ---: |
| [#10832](../../archives/pr_10832_review.md) | jwgo | 표 칸 오른쪽 정렬과 공개 글꼴의 기호 대체 | 18 | 64 |
| [#10835](../../archives/pr_10835_review.md) | turbobit | 인라인 표가 있는 문단의 마지막 줄과 작은 글자의 기준선 | 0 | 0 |
| [#10842](../../archives/pr_10842_review.md) | planet6897 | 칸 자체 여백을 사용하는 분할 표의 높이 | 64 | 114 |
| [#10843](../../archives/pr_10843_review.md) | planet6897 | 쪽을 넘는 표의 저장 높이와 표 안의 캡션·글자 폭 | 37 | 80 |
| [#10849](../../archives/pr_10849_review.md) | planet6897 | 글자처럼 취급하는 표 앞뒤 상자의 저장 줄 위치 | 8 | 12 |
| [#10850](../../archives/pr_10850_review.md) | planet6897 | 글 앞·뒤 표 아래의 빈 줄과 편집 위치 | 163 | 798 |
| [#10856](../../archives/pr_10856_review.md) | planet6897 | 쪽 첫 줄 인라인 표의 저장 원점 | 2 | 8 |
| [#10860](../../archives/pr_10860_review.md) | planet6897 | 같은 문단에 연결된 어울림 표의 독립 위치 | 14 | 28 |
| [#10864](../../archives/pr_10864_review.md) | planet6897 | 글 앞으로 배치된 인라인 표 다음 줄의 흐름 | 2 | 6 |
| [#10866](../../archives/pr_10866_review.md) | planet6897 | 칸 안 인라인 그림의 문단 기준 오프셋 | 0 | 0 |
| [#10867](../../archives/pr_10867_review.md) | planet6897 | 도형 전용 줄의 끝과 후속 문단 간격 | 2 | 2 |

원 PR #10832의 [최종 검토](../../archives/pr_10832_review.md)에는 기여자의 후속 보정과 공개 글꼴의 [기호 모양 차이](symbol-review.tsv)를 포함했다. 최종 제출 편람과 후보의 383쪽 값이 모두 같다.

## 같은 쪽의 인쇄 결과

- [제출값·원 head·후보](source-pages.tsv)에서 독립 한컴 Print와 96 DPI, 반경 2px의 `silhouette_raw_match_percent`를 소수 둘째 자리로 비교했다. 각 행의 `compat`은 인쇄 연도와 구분한 호환 세대다. 주 표본은 양쪽 각각 315쪽이며 최저 98.20%다. 추가 대조군까지 1,132행을 확인했다. `—`는 해당 쪽의 제출 수치가 없거나 원 head를 따로 재실행하지 않은 경우다.
- 제출값보다 낮은 310행을 발견해 해당 원 PR 9건을 다시 빌드했다. 같은 입력·독립 PDF 해시, 쪽 번호, 공급 파일, 출력 경로와 DPI로 원 head를 다시 측정한 1112행 모두 후보와 PNG 해시가 같았다. 같은 조건에서 재현되는 하락은 0건이었다. 310행의 오버레이를 다시 산출해 실루엣 수치를 확인하고 13개 문서·인쇄 연도의 차이가 가장 큰 쪽을 각각 대조했다. 가장 큰 차이는 #10843의 Native 23쪽에서 100.00%와 98.29%였고 반복 글자의 획과 굵기가 인쇄본과 달랐다. 원 제출 환경과 다른 값을 새 기준으로 덮어쓰지 않았다.
- 오른쪽 정렬 표본에는 HY헤드라인M을 공급했다. 표와 간격 표본은 H2GTRE, H2GTRM, H2HDRM, HANBatang, HANDotum, HBATANG, HMKMM, 맑은 고딕 일반·굵은체를 함께 공급했다. #10709 Native에서는 환경 식별자와 KoPub돋움체 Light의 기호 대체 순서가 달랐다. 공급 파일과 전체 81쪽의 출력 해시가 같았다.
- #10850의 추가 비교 문서 중 #4514와 #5679는 일부 쪽이 98% 미만이다. 원 head와 같은 출력임을 확인했다. [#1891](aligned-1891.tsv)은 기준판에서도 72쪽 대 70쪽이므로 이번 통합에서만 동일 내용인 출력 64쪽과 인쇄본 63쪽을 비교했다. `current`는 초기 기준판 `87049403ba32`, `pr10850`은 원 head, `updated`는 최종 코드다. [커서 위치](cursor.tsv)는 빈 문단 42개와 다음 본문을 검사한다.
- 원 PR 5건의 [편람 제출값 1,915행](handbook.tsv)을 정본 공급 조건의 후보와 비교해 하락이 없었다. 별도로 #10832의 기본 공개 글꼴 검사에서 편람 HWPX Native 383쪽의 최저는 99.97%였다. [보정 전후 PNG 차이](public-fonts.tsv)가 있는 49쪽 중 258쪽은 99.99%에서 100.00%로 개선됐고 나머지는 표시값을 유지했다.

## 정본 보호 문서

[24개 문서의 전쪽](protected-pages.tsv)에서 기준판과 후보의 입력·인쇄본·글꼴 공급 조건, 쪽 수와 PNG를 대조했다. Native와 fresh WASM을 합한 5,264행에서 기준판보다 낮아진 값과 누락은 없다. [차이가 있는 쪽의 해시](protected-details.tsv)에서 `equal_png`는 두 PNG의 SHA-256 일치 여부다.

공식값을 밑도는 Native 266쪽과 WASM 20쪽은 같은 Mac의 기준판에서도 재현됐다. 각 쪽을 두 버전에서 다시 출력해 같은 해시를 확인하고 Native의 로컬 대체 기록 또는 브라우저의 글꼴 요청과 로드한 face 목록을 비교했다. 요청이나 대체 기록이 비어 있는 쪽은 빈 상태 그대로 비교했다. 농업 직업 교재에는 MG.TTF 대신 양쪽 모두 MunhwaGothicStd-Regular.woff2에서 변환한 글꼴을 공급했다. 중첩 표 Native 8쪽의 HY Junggothic 요청은 일반·굵은체 모두 시스템 HCR Dotum을 선택했다.

이 286쪽에는 승인된 환경별 기준판 하한을 적용했다. 최저인 decree Native 13쪽은 공식 100.00%, 기준판과 후보 모두 97.22%였다. 공식 TSV는 변경하지 않았다. 공급 경로와 파일 차이 때문에 정본 자동 판정과 구분하여 전쪽 TSV와 재출력 결과로 판단했다. 출력 PNG가 달라진 편람 HWP·HWPX 표지와 화학제품 보고서 95쪽은 모두 WASM에서 100.00%를 유지했다. 인쇄본과 함께 보면서 표지의 제목과 그림, 95쪽의 어린이보호포장 표시와 뒤 문장을 확인했다.

## 코드 검사

`cargo nextest run --locked --cargo-profile release-test --tests --test-threads 4 --no-fail-fast`와 `cargo test --locked --profile release-test --features native-skia --lib`을 실행했다. CI의 Native Skia 목록은 `scripts/run-rust-test.mjs --cargo-test`로 모듈별 검사 건수를 확인했다.

- 최소 글꼴 환경에서 Rust 테스트 수집 대상 48개를 확인하고 형식 검사를 통과했다. 임시 경로를 제한한 첫 실행에서 13건이 실패해 검증용 임시 폴더 접근을 바로잡고 전체를 다시 실행했다. nextest 16,169건이 통과하고 43건을 건너뛰었다.
- Native Skia 라이브러리 검사 4개 실행 단위에서 각각 3,855건, 15건, 165건, 2건이 통과했다. 아래 CI 통합 모듈 21개에서 220건이 통과했다.
- Native와 WASM의 Clippy, 워크스페이스 빌드와 전체 대상 Clippy, 문서 테스트를 통과했다. 문서 테스트 8건이 통과하고 3건은 제외됐다.
- #10881의 긴 문서 PDF 내보내기를 확인했다. 384쪽과 2,219쪽의 HWP·HWPX 네 입력에서 기준판과 후보의 PDF 바이트와 추출 텍스트가 같았다.

| Native Skia 모듈 | 통과 |
| --- | ---: |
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
| `skia_native_glyph_replay` | 26 |
| `issue_8153_opaque_mixed_axis_image_sampling` | 2 |
| `issue_8153_print_glyph_geometry` | 9 |
| `issue_8153_symbol_fallback` | 2 |
| `issue_536_native_region_cache` | 48 |
| `skia_region_plan` | 10 |
| `skia_host_surface` | 13 |
