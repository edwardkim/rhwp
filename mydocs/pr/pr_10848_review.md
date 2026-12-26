# PR #10848 검토 — 긴 문서의 호환 PDF 내보내기

## 최종 판정

**머지 보류 — 최신 devel과의 충돌을 해소하고 PDF의 낱말 공백과 병렬 변환 시 글꼴 메모리를 재검증해야 한다.**

## 접수 정보

| 항목 | 확인 내용 |
| --- | --- |
| PR | [#10848](https://github.com/edwardkim/rhwp/pull/10848) · dicebattle · devel 대상 · Open · 리뷰어 edwardkim |
| 제출 커밋 | `b7caf5641b616023e75322dd7cf1a3f2dfdfb36b` · 원격 PR, 포크의 `task/10409-pdf-bounded-text`, 검토 시작 커밋이 일치 |
| 비교 기준 | `87049403ba32bc0957f747955f3feed39730cb74` · [#10841](https://github.com/edwardkim/rhwp/pull/10841) 병합 |
| 참조 이슈 | [#10409](https://github.com/edwardkim/rhwp/issues/10409)는 검증 방법에 관한 문의로 완료 상태다. 이번 PR은 해당 이슈를 참조한다. |
| 검사 | [CI](https://github.com/edwardkim/rhwp/actions/runs/51795411238) 등 6건은 `action_required`, [CI Impact Policy Controller](https://github.com/edwardkim/rhwp/actions/runs/51795410838)는 `startup_failure`다. |
| 병합 가능성 | GitHub `dirty`. 두 SHA로 `git merge-tree --write-tree`를 실행하면 `src/document_core/queries/rendering.rs` 한 파일에서 충돌한다. |

## 변경과 검토 범위

공통 조상이 두 개다. 기여자가 선행 PR과 당시 devel을 합친 `cea2379e7ffaca117fbc5715bdf6ff718679975a` 이후의 구현 `6e5b351445`와 표본·인쇄 증적 두 커밋을 구분해 검토했다. 선행 PR의 기여 원본 `51c0f12c7f`는 포함되며, 이후의 공백 보정 `eb418a9c66`은 포함되지 않는다.

연속 64쪽 이상을 내보낼 때 다음 쪽의 인쇄 순서를 구한 뒤 앞쪽 트리를 해제한다. 작은 SVG 입력을 최대 네 개씩 처리하고 결과를 요청 순서대로 모은다. 256 KiB 초과, 그림, 필터, 내장 데이터와 글꼴 전환은 대기열을 먼저 비우고 순차 처리한다. 처리 결과를 요청 순번에 대응시키는 이유는 일부 쪽이 빠져도 링크와 책갈피가 원래 쪽을 가리켜야 하기 때문이다.

### 충돌과 PDF 글자층

[선행 검토](archives/pr_10841_review.md)에서 [#10818](https://github.com/edwardkim/rhwp/pull/10818)의 낱말 공백을 쪽별 PDF 변환에도 유지했다. 제출본의 `render_pages_pdf_native_with_fontdb`는 일반 SVG를 만들고 있다. 해당 블록을 그대로 선택하면 기존 보정을 잃고, devel 쪽 블록만 선택하면 뒤에서 필요한 `snapshot_font`가 정의되지 않는다.

이전 트리 해제와 글꼴 보관 시점 계산을 유지한 뒤 `render_layer_tree_svg_for_pdf`로 만든 SVG를 `queue_document_page`에 넘겨야 한다. 글꼴 관측에도 같은 PDF 전용 호출을 유지한다. 화면·일반 인쇄 SVG의 출력은 그대로 두고 [pdf_word_spaces](../../tests/cases/pdf_word_spaces.rs)의 실제 PDF 문자 검사로 확인한다.

### 글꼴 공유의 경계

`src/renderer/pdf.rs`의 `snapshot_pdf_fonts`는 자동 선택한 파일이 16 MiB를 넘으면 파일 경로를 유지한다. `SvgPdfPages::append`는 이 경우에도 워커를 활성화한다. 명시 경로가 있는 경우에는 실제 사용한 글꼴의 공유 여부를 검사하기 전에 병렬 처리를 허용한다. `vendor/svg2pdf/src/render/text.rs`의 `fill_fonts`에서 `Source::Binary`는 원본을 공유하지만 파일 기반 글꼴은 작업마다 전체 바이트를 복사한다. SVG 입력 합계인 512 KiB에는 이 비용이 포함되지 않는다.

## 검증 입력과 결과

`release-test` 프로필에서 양쪽 모두 `cargo build --locked --profile release-test --features native-skia --bin rhwp`로 새로 빌드했다. 실행한 CLI는 `export-pdf --compat 2022 --backend svg --profile print --json`이며, 메모리는 Linux의 프로세스별 최대 상주량이다. 빌드와 병행한 단회 시간은 경향을 확인하는 용도다.

- [노동력조사 HWPX](../../samples/issue9213/labor-survey-2022h1-caption-ladder.hwpx)를 첫 3쪽 각각 내보냈다. `pdf_oxide::PdfDocument::extract_chars`로 읽은 공백은 devel이 23·228·0개, 제출본이 0·0·0개다. 나머지 1,081자의 내용과 순서, 96 DPI의 세 쪽 픽셀은 일치한다. devel의 `pdf_word_spaces` 검사 원문을 원 PR 라이브러리에 연결해 실행하면 첫 구절 `보 도 자 료`를 찾지 못한다. 제출본은 선행 보정 전 이력을 포함하므로 병렬화가 손실을 일으켰다고 단정할 수 없다.
- [2,219쪽 HWPX](../../tests/fixtures/issue_10409_pdf_export/issue10409-2219.hwpx)에 같은 함초롬바탕·함초롬돋움 파일이 있는 폴더를 직접 지정했다. devel 55.08초·455.50 MiB, 제출본 4개 워커 27.34초·255.27 MiB이며 PDF SHA-256이 같다.
- 원 표본을 67쪽으로 줄이고 본문을 `가`와 0부터 시작하는 세 자리 쪽 번호·두 자리 줄 번호로 바꾼 대조본을 사용했다. 두 빌드와 워커 1개·4개의 PDF가 동일하고 문단 1,608개를 순서대로 확인했다.
- 같은 방식으로 만든 별도 384쪽 문서에서 글꼴 표의 두 이름을 모두 한컴바탕으로 바꿨다. `RHWP_FONT_PATH`로 32,361,044바이트 한컴바탕을 공급하고 `--font-path`는 생략했다. 첫 측정은 devel 206.39 MiB, 제출본 워커 1개 127.84 MiB, 4개 351.17 MiB다. PDF는 모두 동일했다. 실제 PDF 안에 포함된 글꼴은 `Haansoft Batang`이다. 명시 폴더에 함초롬 계열만 두고 실제 한컴바탕을 별도 경로에서 가져온 67쪽에서도 제출본이 107.27 MiB에서 297.17 MiB로 증가했다.


- 같은 한컴바탕 대조를 3회 반복했다. 384쪽의 최대 상주량 중앙값은 워커 1개 128.05 MiB, 4개 351.05 MiB다. 명시 경로 밖의 글꼴을 사용한 67쪽은 107.27 MiB와 297.65 MiB다. 각 입력에서 매회 같은 PDF가 나왔다. 실제 한컴바탕을 명시 폴더에 두면 67쪽은 76.40 MiB와 83.15 MiB였다.
- [384쪽 인쇄 원본](../../tests/fixtures/issue_10409_pdf_export/issue10409-long-text-reference.hwpx)의 본문 9,216개는 쪽·줄 번호와 공백을 뺀 내용 184,320자, 96 DPI의 화면 384쪽이 모두 일치한다. 공백은 devel 46,080개, 원 PR 0개다. 이 표본의 공백은 순차 변환에서도 빠졌다.
- 각 쪽에 고유한 제목과 URI를 둔 별도 67쪽 문서에서 네 번째 쪽에 그림을 넣고 전체, 0부터 센 순번 `[66, 0, 3, 66]`의 부분·중복 선택, 재내보내기를 검증했다. 원 PR에서 워커 1개와 4개 모두 본문과 링크 67개, 그림 위치와 쪽 세대를 유지했고 범위를 벗어난 요청을 거부했다.
- 포맷과 기준 SHA 대비 테스트 구성·단위 검사 분류가 통과했다. 공통 조상이 두 개라 구성 검사에서 Git이 `def3f766ef`를 선택했다. 통합 후에는 현행 devel을 기준으로 다시 확인한다.

## 시각 증적과 남은 차이

[기여자가 제출한 인쇄 기록과 비교 자료](assets/issue_10409_pdf_export/)에서 HWPX와 한컴 인쇄 PDF 두 쌍의 해시 및 2,219쪽·384쪽을 대조했다. 원 커밋에 고정한 본문 링크 43개가 가리키는 파일이 있으며 TSV 12개의 쪽 번호는 연속이다. 공통 4쪽을 더한 Native와 WASM 각 2,607행의 제출 최저 일치율은 모두 100.00%다. 2,219쪽 표본 첫 쪽의 Native 비교 그림과 384쪽 표본 첫 쪽의 WASM 겹쳐 보기를 판독했다. 줄 누락이나 문단 위치가 크게 바뀐 부분은 보이지 않았다.

2,219쪽의 53,256개 문단은 모두 같은 문자열이다. 쪽 순서와 보이지 않는 공백은 출력 이미지의 실루엣만으로 검증할 수 없다. 따라서 별도로 PDF 안의 글자를 읽고, 번호를 넣은 67쪽 대조군으로 순서와 누락을 확인한다. 제출된 TSV는 기여자의 실행 결과다. 충돌 해소 뒤 최종 소스의 독립 검증이 남는다.

## 패키지와 병합 전 확인

두 커밋에서 각각 `python3 scripts/crates_io_source_preflight.py --ref HEAD`로 검사했다. `rhwp.source.tar.gz`는 devel 10,159,365바이트, 제출본 10,146,861바이트로 양쪽 모두 10,000,000바이트 기준을 넘는다. 기준이 동일한 이전 빌드부터 실패하는 배포 문제다. 단순 차이값으로 이번 PR의 증감량을 계산할 수 없다. 두 소스의 포함 이력이 다르기 때문이다.

이번 변경은 `rhwp-svg2pdf = 0.13.0-rhwp.2`를 정확히 요구한다. 새 버전의 선행 게시와 공개 PDF 가져오기 패키지의 API 호환은 실제 배포 전에 확인할 사항이다. 이번 검토에서는 공개 게시나 검사 기준 변경을 하지 않았다.

## 재검토 조건

1. 최신 devel을 반영할 때 캐시 해제와 병렬 대기열을 유지하고 두 PDF 호출에서 공백 보존을 확인한다. 실제 PDF 글자층과 일반 SVG를 구분해 검사한다.
2. 실제 사용 글꼴을 공유할 수 없는 쪽은 변환을 직렬화하거나 사용량을 제한한다. 자동 공급, 명시 경로 밖의 대체 글꼴, 공유 가능한 대조군에서 각각 워커 1개·4개의 출력과 메모리를 측정한다.
3. 부분 선택·재사용·링크·그림·실패한 쪽 뒤의 보고 순서를 검사한다. 384쪽·2,219쪽 문서의 HWP와 HWPX, 편람 대조를 포함해 최종 병합 후보의 출력과 기존 기능을 재확인한다. 필수 로컬 검사와 실제 제출 커밋의 CI를 거쳐 재판정한다.

## 병합 후 안내 계획

글꼴 원본 공유와 트리 해제, 한컴 인쇄 자료 제공에 감사드리고 최종 통합에서 유지한 기능과 재검증 범위를 설명한다. [#10409](https://github.com/edwardkim/rhwp/issues/10409)의 기존 완료 상태는 유지한다.
