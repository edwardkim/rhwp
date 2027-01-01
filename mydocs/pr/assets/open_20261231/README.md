# 외부 PR 11건 통합 검토

비교 기준 [`43babb2e50`](https://github.com/edwardkim/rhwp/commit/43babb2e501b1eccf084cdfd49b014925fb36baa)에 #11312가 포함돼 있다. Native Skia와 새로 빌드한 WASM Canvas2D의 전쪽 비교는 [`433d1be0f7`](https://github.com/edwardkim/rhwp/commit/433d1be0f729e59726faaa54cb5aa686b4f6418a)에서 수행했다. 회귀 테스트를 추가한 후보는 [`93681000e5`](https://github.com/edwardkim/rhwp/commit/93681000e53e1a7d37466c907396353ed6e7bb0f)다. 태그 PDF 테스트 주석을 정리한 뒤 [`cafec37dfc`](https://github.com/edwardkim/rhwp/commit/cafec37dfcc13e31e1951c28c0c5687dfd09f0fc)에서 Native의 한컴바탕 프라임 기호만 소수점 위치를 유지하도록 수정했다.

| 원 PR | 검토 head | 검토 범위 | 판정과 근거 |
| --- | --- | --- | --- |
| [#10922](https://github.com/edwardkim/rhwp/pull/10922) | `e1b85833db` | 스타일 상속·편집·접근성·태그 PDF | [메인터너 보정 후 수용 가능](../../archives/pr_10922_review.md) |
| [#10958](https://github.com/edwardkim/rhwp/pull/10958) | `326dedefd8` | 편집된 표의 줄 구성과 분할 | [메인터너 보정 후 수용 가능](../../archives/pr_10958_review.md) |
| [#10962](https://github.com/edwardkim/rhwp/pull/10962) | `e26eda68e1` | 그림 재사용과 대체 글꼴·수식 | [메인터너 보정 후 수용 가능](../../archives/pr_10962_review.md) |
| [#11229](https://github.com/edwardkim/rhwp/pull/11229) | `1efe5f5472` | 표 삽입 뒤 저장한 줄의 위치 | [메인터너 보정 후 수용 가능](../../archives/pr_11229_review.md) |
| [#11230](https://github.com/edwardkim/rhwp/pull/11230) | `ba0081b6ae` | 옛 수식의 첨자·분수·합 기호 | [메인터너 보정 후 수용 가능](../../archives/pr_11230_review.md) |
| [#11237](https://github.com/edwardkim/rhwp/pull/11237) | `0e09ec51c9` | 표 여백·탭 폭·하이픈과 EMF | [승인](../../archives/pr_11237_review.md) |
| [#11239](https://github.com/edwardkim/rhwp/pull/11239) | `f087862b92` | 표·글줄·그림·차트 및 글꼴 폭 | [메인터너 보정 후 수용 가능](../../archives/pr_11239_review.md) |
| [#11244](https://github.com/edwardkim/rhwp/pull/11244) | `5b85d22fdb` | 자리차지 표 다음 문단 간격 | [메인터너 보정 후 수용 가능](../../archives/pr_11244_review.md) |
| [#11247](https://github.com/edwardkim/rhwp/pull/11247) | `a0d7398aa4` | 개체를 포함한 여러 문단 붙여넣기 | [메인터너 보정 후 수용 가능](../../archives/pr_11247_review.md) |
| [#11252](https://github.com/edwardkim/rhwp/pull/11252) | `cb4ee86223` | 병합 칸 옆 행 분할과 가로 막대 | [승인](../../archives/pr_11252_review.md) |
| [#11257](https://github.com/edwardkim/rhwp/pull/11257) | `2c5281aab4` | 표 뒤 글줄·나뉜 행·글상자 | [승인](../../archives/pr_11257_review.md) |

## 쪽별 비교

- [전쪽 비교](pages.tsv)와 [원 PR별 요약](pr-summary.tsv)에서 Native와 WASM 각각 112종 6,678쪽이 모두 98% 이상이다. 최저는 Native synam 15쪽 98.13%, WASM slots 1쪽 98.11%다. [원본·기준 PDF 파일과 SHA-256](inputs.tsv)은 검증한 커밋에 고정했다. 두 자리 표시값과 2px 이웃의 색상 보정 전 실루엣으로 판정했다. 30개 행은 기준판의 쪽 수가 인쇄본과 달라 앞뒤 쪽을 임의로 대응시키지 않았다.
- 원 제출표 7,840행 중 [발표값보다 낮은 1,094행](submitted-decreases.tsv)을 모두 포함해 [7,300행](originals.tsv)의 원 PR을 같은 입력·인쇄본·글꼴·호환 모드로 비교했다. 전체 대상 중 동일 조건 하락은 0행이다. 동일한 PNG는 5,550개다. 일부 구버전 WASM 내보내기 도구에는 로깅 모듈을 제공하는 경로가 없었다. 해당 파일의 차이와 실제 렌더링 성공, 인쇄 PNG 해시를 구분해 확인했다. [판독 대상 470쪽과 대표 이미지](details.tsv)에 입력과 PDF의 해시를 기록했다.
- [devel보다 낮은 8행](devel-decreases.tsv) 중 기술기획 115쪽은 인쇄본에 없는 세로선을 제거했고, tacline의 가로 막대는 인쇄본 위치로 1px 이동했다. 지역고용 23쪽과 slots 1쪽은 기호의 획과 간격을 대조했다. 두 경로 모두 최대 하락 0.91%p이며 보호 문서의 하락은 없다.
- [수식이 있는 문서](native-scope.tsv) 18종은 [2,059쪽 재검사](native-retest.tsv)로 9pt 수식의 프라임 획과 인쇄본 해시를 확인했다. 9pt Native 1쪽은 원 제출 99.15%, 같은 조건의 원 PR 99.43%, 통합 99.41%에서 보정 후 99.43%다. 수식이 없는 94종과 WASM에 영향을 주지 않는 Skia 전용 변경이다. [PNG 변화 16쪽](native-changes.tsv)은 모두 배치 트리의 SHA-256이 유지됐다. 파생상품 보고서 3쪽과 수학 시험지 두 종류의 6쪽씩에서 픽셀이 바뀌었고 쪽별 점수는 유지됐다. 9pt와 18pt는 모두 원본 HWPX 및 한컴 2024 인쇄본을 사용했다.
- [공식 보호값](protected.tsv) 24종 5,264쪽 중 농업직업교육 보고서 101·196쪽이 양 경로에서 올랐다. [상승 4건](differences.tsv)과 [측정 조건](protected-validation.json)을 함께 남겼다. 편람은 보호 범위에 포함했다.

## 실행 결과

- `node scripts/with-test-cli.mjs cargo nextest run --locked --cargo-profile release-test --tests --test-threads 4 --no-fail-fast`에서 17,235건 통과, 43건 건너뜀. 집중 검사 309건 통과. `cargo test --locked --doc`, 릴리스 빌드와 라이브러리 검사, Metal·AppKit, FFI 및 Flutter 테스트 통과. Clippy가 지적한 테스트 주석의 목록 구분을 수정했다.
- `cargo build --locked -p rhwp-cli --bin rhwp --profile release-test --features native-skia`와 `scripts/wasm-pack-locked.sh --target web --out-dir pkg --no-opt`로 macOS에서 빌드했다. Docker 최적화 빌드는 실행하지 않았다. macOS에서 `issue_7642_equation_glyph_sources` 모듈의 6건을 확인했다. Linux에서만 실행하는 프라임 검사는 보정 뒤 Ubuntu에서 확인했다. Ubuntu Native Skia 5개 모듈 82건과 보호값 갱신 뒤 Visual Sweep Python 검사 294건이 통과했다. 보정 전 차이는 9pt 실측 이미지에서 검출했다. Native Skia 라이브러리와 CI의 모듈, 워크스페이스 Clippy를 다시 검사했다.
- 실제 Chrome에서 양식 키보드, 쪽 텍스트 접근성, 여러 문단 붙여넣기를 확인했다. [편집과 재열기](edits.tsv), [인쇄](print-10922.tsv), [인쇄 면적](print-ink-10922.tsv)은 원 PR의 처음 열기 검사와 분리했다.
- #11312 이후 표 붙여넣기와 그림 뒤 여백을 다시 확인했다. [기준판 표](base11312-table.tsv) · [통합판 표](final18o-table.tsv) · [기준판 SVG](base11312-svgs.tsv) · [통합판 SVG](final18o-svgs.tsv) · [그림 간격 분석](picture-spacing-analysis.md)
