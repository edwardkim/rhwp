# PR #9619 검토 · 다단 안내와 표 칸 그림의 배치

## 최종 판정

**승인**

[PR #9619](https://github.com/edwardkim/rhwp/pull/9619)의 제출 코드 `ec2a67b652d1fe092eb0a59643077d3400bddd99`를 검토했다. 기준은 [#9616](https://github.com/edwardkim/rhwp/pull/9616)이 포함된 `44e7aecbb73c113864a72452a4abbf1dcc2cf5ca`다. 최종 병합은 이 검토를 포함한 head의 필수 검사와 병합 가능 상태를 확인한 뒤 수행한다.

## 구현과 근거

- [#7794](https://github.com/edwardkim/rhwp/issues/7794). 저장된 다단 경계의 이전 줄 또는 글자 취급 머리표의 실제 끝을 다음 영역의 원점으로 사용한다. `inline_box_flow_bottom` 또는 현재 줄 상자의 점유 끝에 저장된 간격 1,134 HWPUNIT을 한 번 더한다. 2단 머리표·1단 안내·2단 본문 순서와 쪽 소속을 두 가지 머리표 배치에서 확인했다.
- [#7797](https://github.com/edwardkim/rhwp/issues/7797). 표 칸의 `reflow_picture_cell_frame`을 높이 측정과 실제 배치에서 공유한다. 위 캡션과 즉시 뒤따르는 저장 출처 줄의 간격이 캡션·간격·그림 높이와 맞는 경우 저장 줄의 점유 범위를 사용한다. 높이 측정과 표 칸 정렬이 같은 범위를 소비하고 실제 출력은 개체 원점에 캡션 높이를 한 번 적용한다. 캡션·그림·출처·표 뒤 본문의 소속과 순서를 재현본과 인쇄본으로 확인했다.
- [#7798](https://github.com/edwardkim/rhwp/issues/7798)은 [#8148](https://github.com/edwardkim/rhwp/pull/8148)의 병합 전후에서 해결을 확인했다. [재현 HWPX·한컴 인쇄본·실측 TSV](../assets/issue7798-resolution/README.md)를 남겼다.
- #7794·#7797의 이슈 assignee가 `jangster77`로 반영됐음을 GitHub에서 재조회했다. 읽기 전용 상태 확인에서 개선으로 바뀌는 경우와 여러 이슈를 함께 고치는 경우에도 담당자를 지정하도록 [AGENTS.md](../../../AGENTS.md#공통-원칙), [CLAUDE.md](../../../CLAUDE.md#이슈-개선-착수)와 [공통 이슈 작업 절차](../../manual/codex/docs_and_git_workflow.md#issue-workflow)를 갱신했다.

## 로컬 검증

- macOS arm64 최소 글꼴 환경에서 사용자 설치 글꼴 탐색 경로를 차단했다. 테스트 등록, `cargo fmt --all -- --check`, Native·WASM Clippy, 워크스페이스 빌드와 전체 타깃 Clippy가 통과했다.
- `release-test` 집중 회귀 3건과 전체 Nextest 14,320건이 통과했다. 전체 검사에서 프로필 제외 45건이 별도 집계됐고 SVG 스냅샷 4건도 통과했다.
- Native Skia `release-test` 라이브러리는 4,035건 통과, 12건 ignored였다. CI에서 같은 프로필로 실행한 통합 모듈 21개는 194건 모두 통과했다. 아래 모듈별 건수를 확인했다.
- 공개 재현본 6쪽을 한컴 2024 Print PDF, Native Skia, 새 최적화 WASM으로 96 DPI에서 비교했다. raw 실루엣 최저값은 Native 99.88%, WASM 99.96%였다. 안내 시작은 290.5px에서 248.4px로 보정됐고 인쇄본은 248.3px였다. 저장 위 캡션 사례의 그림과 출처는 32.4px 중첩에서 29.8px 간격으로 보정됐다. [쪽별 TSV](../assets/issue7794-7797/pages.tsv) · [인쇄본·확대 비교](../assets/issue7794-7797/README.md)
- 공개 차트는 34쪽을 확인했다. 최신 devel 대비 양쪽의 5·6·7쪽이 개선됐으며 다른 31쪽의 이미지 해시는 같았다. 기존 실루엣 90% 미만 12쪽도 모두 해시가 같았다. 보호 문서 23종·양쪽 총 4,046쪽의 공식 하한 미달과 누락은 각각 0쪽이었다. 편람 HWPX Native 383쪽의 최저값은 99.97%였고 기여자 공통 보호 조합 8건이 통과했다. [공개 차트 TSV](../assets/issue7794-7797/public-chart-pages.tsv) · [정본 보호 TSV](../assets/issue7794-7797/protected-pages.tsv) · [기준 대비 공식 하한 비교](../assets/issue7794-7797/protected-floor-context.tsv)
- 리베이스 전후 재현본 6쪽과 공개 차트 34쪽의 각 backend PNG는 해시가 같았다. 기준과 후보 모두 Native 영역 캐시 검사 40건과 사용자 입력 서식·표 크기 조절·undo/redo·HWP/HWPX 재열기를 통과했다. macOS 최적화 FFI의 링크 편집 오류를 피하도록 로컬 확인용 dylib는 `cargo rustc --locked --profile release-test -p rhwp-native-ffi --lib -- -C strip=none`으로 빌드했다. [리베이스와 패치 비교](../assets/issue7794-7797/rebase-range-diff.txt) · [Rust #157750](https://github.com/rust-lang/rust/issues/157750)

### Native Skia 통합 모듈

| 모듈 | 통과 |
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

## 제출 커밋의 GitHub 검사

| 검사 | 결과 |
| --- | --- |
| [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46281615796/job/141413455910) | 성공 |
| [Native Skia tests](https://github.com/edwardkim/rhwp/actions/runs/46281615796/job/141405569975) | 성공 |
| [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/46281615692) | 성공 |
| [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/46281615717) | 성공 |
| [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/46281615701) | 성공 |
| [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/46281615765) | 성공 |
| [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/46281615736) | 성공 |
| [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46281615662) | 제출 커밋 상태 `success` |

## Merge 후 contributor PR comment 계획

[Visual Sweep의 GitHub merge comment 절차](../../manual/verification/visual_sweep_guide.md#github-merge-comment)를 따른다. 구조 후보 감지는 재현본 6개에서 각각 0/1이었고, 공개 차트 집중 검사에서 양쪽 0/1이었다. 픽셀 일치율은 전체 화면, 내용 픽셀 보조 일치율은 내용 영역의 색과 윤곽을 비교한다. #7794 확대 오버레이에서 글자 윤곽의 작은 차이를 확인했다. 머리표·안내·다음 본문에 해당하는 세 영역의 위치와 순서를 인쇄본과 대조해 확인했다. 실루엣과 위치·순서 대조를 판정에 사용했다.

| 대표 쪽 | Native pixel / proxy / raw (%) | WASM pixel / proxy / raw (%) |
| --- | --- | --- |
| #7794 머리표와 안내 1쪽 | 99.70183 / 18.63887 / 99.88 | 99.72954 / 21.56820 / 99.96 |
| #7797 가운데 정렬 1쪽 | 99.84706 / 70.86187 / 99.97 | 99.85080 / 71.37108 / 99.97 |
| #7797 위 캡션 1쪽 | 99.81163 / 67.36733 / 99.97 | 99.81537 / 67.62543 / 99.97 |
| #7797 공개 차트 6쪽 | 93.75890 / 72.62998 / 99.87 | 94.79092 / 76.88058 / 99.97 |

[대표 비교 PNG 8개](../assets/issue7794-7797/README.md)를 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/issue7794-7797/<파일명>`에 고정한다. 병합된 devel의 원본과 응답 해시를 대조한 뒤 UTF-8 `--body-file`로 PR과 이슈에 게시한다. 게시된 Markdown과 이미지 URL을 다시 조회한다. #7798의 기존 종료 댓글에도 검증 자료 링크를 추가한다.
