# PR #11132 검토 — 분할 표 뒤의 표, 첫 문단이 두 단인 칸과 개행 뒤 표 줄

## 최종 판정

**메인터너 보정 후 수용 가능 — 분할 표·첫 문단 다단·개행 뒤 표 해결 범위의 로컬 검증 완료.**
메인터너가 충돌을 해소하며 첫 문단 안의 단 전환 검사를 유지했다. 갱신된 원 PR과 제출 세 문서의 출력은 같았다. 통합 PR은 최신 head의 CI와 병합 가능 여부를 다시 확인한 뒤 병합한다.

## 접수 정보

| 항목 | 확인한 내용 |
| --- | --- |
| 원 PR·작성자 | [#11132](https://github.com/edwardkim/rhwp/pull/11132) · planet6897 · 대상 devel. [#11117](https://github.com/edwardkim/rhwp/pull/11117) 기여 이력이 있다. |
| 접수 시점 | 일반 PR, 리뷰어 미지정에서 jangster77 지정. 처음 확인한 head `62aeb0620d8112d6d719f88d56b4261d162d3f55`는 devel과 충돌했다. |
| 작성자의 갱신 | 기준 `7acbe9e8bfa7bffbaae3a022d18a38016ab0e3b1`로 재배치된 [새 head `83d78f35b5`](https://github.com/edwardkim/rhwp/commit/83d78f35b5ecd1b08cf478561ab32376d9817ee9)는 커밋 3개, 파일 49개, +1657/−16, MERGEABLE이다. [새 head CI](https://github.com/edwardkim/rhwp/actions/runs/52528213232)에서 Lint, Native Skia, Build & Test 성공. |
| 통합 적용 | 같은 기준 위에서 원 PR 고유 커밋 3개를 `8b8bef8514` → `50ab3b63d3` → `15d4d6e503d0a0186331a7e3ef771cc5f98a764a`로 적용했다. |
| 관련 문서 | planet6897/rhwp-issue-docs의 [#472](https://github.com/planet6897/rhwp-issue-docs/issues/472)·[#137](https://github.com/planet6897/rhwp-issue-docs/issues/137)·[#455](https://github.com/planet6897/rhwp-issue-docs/issues/455)를 참조한다. |
| Native·WASM 검증 코드 | `f03abe846985e78789bd5e01d53982329dcc611f` |
| Studio 검증 코드 | `4af8a0df90260a15c25c540b05547f610227ecac` |

## 변경과 메인터너 보정 사유

접수 당시의 선행 커밋 6개는 [통합 #11142](https://github.com/edwardkim/rhwp/pull/11142)로 이미 들어와 중복 적용하지 않았다.
[충돌 안내](https://github.com/edwardkim/rhwp/pull/11132#issuecomment-8186473973) 뒤 작성자가 재배치한 세 커밋까지 대조했다.
메인터너는 [충돌 해소 커밋 `8b8bef8514`](https://github.com/edwardkim/rhwp/commit/8b8bef8514afcff0bf3d3fae2d58ffe2198b19b4)에서 [선행 변경](https://github.com/edwardkim/rhwp/commit/c4ab76432ff731320049dbdf81cf0d284e1bf565)의
첫 문단 내 전환 검사와 이번 변경의 명시적 두 단 시작을 함께 유지했다.
새 head는 `stored_single_column_cell_flow`에서 명시적 다단이 없을 때 둘째 문단부터 단 정의를 찾는다.
통합본은 이때 첫 문단 안의 저장 줄 세로 위치가 같거나 되감기는지도 확인한다.
두 판 모두 실제 다단 정의가 있으면 첫 문단부터 처리하고, 한 단으로만 구성된 문단의 줄 되감기는 후속 검사에서 제외한다.
이 분기를 제외하면 원 PR 변경분을 적용한 시점 `15d4d6e503`의 해당 조판 코드·회귀·제출 증적은 새 head와 같다.

[한 문단의 그림 두 개](../../../tests/cases/docs_848_cell_columns_and_split_table.rs),
[기존 다단 회귀](../../../tests/cases/docs_862_cell_columns_and_footer.rs)와
[이번 세 문서 회귀](../../../tests/cases/docs_472_split_table_tail_and_cell_rows.rs)가 함께 검증 대상이다.
옥외광고물 표는 앞쪽에서 넘어온 어울림 표 아래에 자리차지 표를 붙이면서 앵커 오프셋 17.3px의 중복을 막는다.
보훈 규정은 첫 문단부터 두 단인 구비 서류 칸에 31개 항목을 배치한다.
음식물류 폐기물 신고서는 개행 뒤 빈 줄 없이 다음 저장 줄에 표를 배치한다.

## 검증 입력과 결과

[파일별 입력](../assets/integration_11130_11146_20261229/11132/inputs.tsv) 및 [글꼴·출력 조건](../assets/integration_11130_11146_20261229/inputs.json)에서 원 head와 통합 후보의 문서·PDF·제출 TSV를 바이트 단위로 대조했다.
입력은 모두 두 커밋에 들어 있고 파일별 SHA-256이 일치했다. 기준은 기여자가 제출한 데스크톱 한글 2020
(`Hwp 2020 11.0.0.9172`, `Hancom PDF 1.3.0.550`) 인쇄본이다.
고정한 devel, 독립 빌드한 원 head, 통합 후보에 같은 입력·인쇄본과 글꼴을 공급했다.
`scripts/visual_sweep.py`로 96 DPI, 인쇄 프로필, `--compat 2022`에서
Native Skia와 새로 빌드한 WASM Canvas2D를 각각 전쪽 대조했다.
WASM은 macOS에서 `scripts/wasm-pack-locked.sh --target web --out-dir <pkg> --no-opt`로 빌드했다.

기여자는 이슈에 첨부된 PDF가 저장 방식으로 생성돼 원문을 한글 2020에서 다시 인쇄했다고 기록했다. 문서마다 기여자가 제출한 `font-environment.json`과 공통 글꼴 30개를 `--font-environment`, `--font-path`, `--embed-fonts=full`로 공급했다. [전쪽 결과](../assets/integration_11130_11146_20261229/claims.tsv) 중 34건의
raw 실루엣을 확인했다. 누락 및 98% 미만은 각각 0건이다. devel 대비 하락과 동일 환경 원 head 대비
하락이 없었다. 갱신된 원 PR과 후보의 PNG 34쌍은 바이트까지 같았다.

| 원본과 기준 인쇄본 | 전체 쪽수와 해당 쪽 | Native 기준판 → 후보 | fresh WASM 기준판 → 후보 | 원 PR 전쪽 TSV |
| --- | --- | ---: | ---: | --- |
| [옥외광고물 과태료](../../../samples/docs472/outdoor-advertising-penalty-table.hwp) · [PDF](../../../pdf/docs472/outdoor-advertising-penalty-table-2020.pdf) | 6쪽 중 5쪽 | 50.85 → 100.00% | 50.53 → 100.00% | [Native](../assets/issue_472_split_table_tail/penalty-native-fixed.tsv) · [WASM](../assets/issue_472_split_table_tail/penalty-wasm-fixed.tsv) |
| 같은 문서 | 6쪽 중 6쪽 | 33.13 → 100.00% | 33.46 → 100.00% | 두 경로 모두 전쪽 100.00% |
| [보훈 규정](../../../samples/docs472/veterans-benefit-rule-amendment.hwpx) · [PDF](../../../pdf/docs472/veterans-benefit-rule-amendment-2020.pdf) | 9쪽 중 6쪽 | 40.36 → 99.99% | 40.42 → 99.98% | [Native](../assets/issue_137_cell_columns/benefit-native-fixed.tsv) · [WASM](../assets/issue_137_cell_columns/benefit-wasm-fixed.tsv) |
| [음식물류 폐기물 신고서](../../../samples/docs472/food-waste-report-form.hwp) · [PDF](../../../pdf/docs472/food-waste-report-form-2020.pdf) | 2쪽 중 2쪽 | 68.88 → 100.00% | 68.89 → 100.00% | [Native](../assets/issue_455_table_after_line_break/waste-native-fixed.tsv) · [WASM](../assets/issue_455_table_after_line_break/waste-wasm-fixed.tsv) |

문서 순서대로 전쪽 최저는 Native 100.00·99.84·99.99%, WASM 100.00·99.84·100.00%였다.
제출 TSV보다 낮았던 곳은 보훈 규정의 Native 1쪽 99.91 → 99.84%, WASM 1쪽 99.92 → 99.84%와
8쪽 99.89 → 99.88%다. 같은 글꼴과 출력 조건에서 다시 측정한 원 head, 기준판과 후보가
이 세 곳에서 같은 값을 냈다. 기여자의 실행 환경에서 어느 차이가 영향을 줬는지는 특정하지 않았다.

독립 WASM 빌드 중 #11131과 같은 바이트를 재사용한 결과는 제외했다. 별도 빌드 경로에서
원 head의 `rhwp` 컴파일과 새 모듈 생성까지 확인했다. 재측정한 WASM의 SHA-256은
`84d9c05a0ec0bbfd59fabb611b85f450a4df5d23b0a7c873c5e95913f4f8c648`이다.

[기존 단 전환 비교](../assets/integration_11130_11146_20261229/11132/column-boundaries.tsv)는 별도 인쇄 프로필 SVG 검사다.
Native CLI의 `export-svg --compat 2022 --profile print`와 Node WASM의
`renderPageSvgWithProfile`로 같은 쪽끼리 비교했다. docs848 51쪽과 docs862 96쪽은 기준판·원 head·후보의
SVG가 경로별로 일치했고, 보훈 규정 6쪽은 기준판과 달라졌고 원 head와 후보가 일치했다. docs848의 그림 둘은
Native에서 모두 y=182.84px였다. docs862의 오프라인 CLI는 08서울남산체 L과 08서울한강체 L의
웹폰트 준비 경고를 세 판 모두 표시했다. 이 추가 비교에서는 같은 조건의 기존 단 전환 유지 여부만 판정했다.

위 Native 빌드의 `librhwp.rlib`를 `rustc --test --extern rhwp=<rlib>`로 연결했다.
`docs_472_split_table_tail_and_cell_rows`의 새 사례 3건, `docs_848_cell_columns_and_split_table`의 6건,
`docs_862_cell_columns_and_footer`의 4건이 모두 통과했다.

### Studio에서 사용한 렌더러

옥외광고물 5·6쪽, 신고서 1·2쪽, 보훈 규정 6쪽에 대해 세 가지 화면 모드를 확인했다.
[Studio 기록](../assets/integration_11130_11146_20261229/studio.json)에서 기준판과 통합 후보 각각 15건 모두 요청한 Canvas2D·CanvasKit 기본·CanvasKit 호환으로
그려졌다. 글꼴 누락과 폴백은 없었다. 사각 숫자 재생 보정 전후에도 같은 모드끼리 15개 PNG가 모두 같았다.

Headless Chrome 160.0.8195.19에서 로컬 글꼴을 허용하고 CanvasKit 소프트웨어 표면을 사용했다.
Studio와 Visual Sweep은 같은 WASM 모듈(`535e74b51817385b1814c395e3f18076101961e877d090e41bc30fa494b5bc99`)을 읽었다.
화면 검사는 인쇄 프로필의 실루엣 수치와 분리했다.

### 공통 검사

전체 회귀와 lint 결과는 [통합 검증 기록](../assets/integration_11130_11146_20261229/README.md), 보호문서 결과는 [전쪽 대조](../assets/integration_11130_11146_20261229/protected.tsv)에 기록한다.
Studio는 `node e2e/renderer-contract.test.mjs`, `./node_modules/.bin/tsc --noEmit`과 글꼴 범위 검사를 통과했다.
단위 검사 3,126건 중 3,124건이 통과했고 2건을 건너뛰었다.

## 공통 조판 원칙

| 검토 항목 | 판정 | 확인 근거 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 충족 | 일반 PR의 head와 CI는 접수 표에서, 통합 후보의 로컬 검사는 [공통 기록](../assets/integration_11130_11146_20261229/README.md), 보호문서 결과는 [전쪽 비교](../assets/integration_11130_11146_20261229/protected.tsv)에 기록했다. |
| 기존 이슈·해결 PR의 선행 분석 | 충족 | 선행 #11117, #11142의 저장 줄 및 그림 배치와 갱신된 원 PR의 세 커밋을 비교했다. |
| 구현 근거와 일반성 | 충족 | [표 시작 위치](../../../src/renderer/typeset/table/block/host_placement.rs)는 앞 표의 끝 조각을 소비한 경우에만 앵커와 아래 여백을 비교한다. 문서명으로 분기하지 않는다. |
| 측정·배치 일관성 | 충족 | [칸의 단 흐름](../../../src/renderer/float_placement.rs)이 저장한 단 정의와 줄 위치를 읽어 배치한다. 구비 서류 31개가 16개와 15개로 나뉜다. |
| 리베이스 반영 PR의 기능 보존 | 충족 | 새 원 head와 통합 후보에 대해 기존 그림·노래 가사와 새 두 단 사례를 각각 대조했다. |
| 최종 출력 소비 계약 | 충족 | Native·WASM의 실제 PNG와 별도 SVG, Studio 세 화면 모드에서 요청한 렌더러를 확인했다. |
| 분할·이어받기 계약 | 충족 | 끝 조각만큼의 점유를 보존했다. 과태료 표의 주석이 5쪽에 남고 마지막 줄이 6쪽에 중복되지 않는다. |
| 줄 소속과 점유 높이 | 충족 | [글줄 구성](../../../src/renderer/composer/composition.inc.rs)에서 개행 다음 줄의 표가 저장 줄을 소유하면 줄을 더하지 않는다. |
| 사례와 증거의 독립성 | 충족 | 한컴 인쇄본과 별도 docs848·862 대조군을 사용했다. 새 회귀 3건과 기존 6·4건 모두 통과했다. |
| 기준값 변경 | 비해당 | 원 PR과 해당 통합 범위에서 기준 PDF 교체나 기존 보호 하한 변경이 없다. |
| 회귀 추가·변경의 선행 조건 | 충족 | 제출 전쪽 TSV와 같은 입력의 양쪽 98% 이상 결과를 확인했다. 행·여백·글줄의 상대 위치를 검사한다. |
| 90% 통과 후 확대 판독 | 충족 | 변경 쪽과 최저 쪽에서 글줄·기호·괘선·여백을 독립 인쇄본과 대조했다. 수식 조판은 변경하지 않았다. |
| 주장과 검증 범위 | 충족 | PR #11132의 전쪽 실측과 추가 대조군을 구분했다. 기여자가 수행한 별도 대규모 비교를 통합본의 검사 수에 합치지 않았다. |

## 시각 증적과 남은 차이

수치는 raw 실루엣 / 픽셀 일치율 / 시각 정확도 근사값 순이다. 이상 후보 쪽은 두 경로 모두 0쪽이었다.

| 문서 | 쪽 | Native | fresh WASM |
| --- | ---: | --- | --- |
| 옥외광고물 | 5 | 100.00 / 95.82 / 27.48% [겹침](../assets/integration_11130_11146_20261229/images/native/outdoor-advertising-penalty-table/overlay_005.png) · [나란히](../assets/integration_11130_11146_20261229/images/native/outdoor-advertising-penalty-table/review_005.png) | 100.00 / 95.61 / 25.11% [겹침](../assets/integration_11130_11146_20261229/images/wasm/outdoor-advertising-penalty-table/overlay_005.png) · [나란히](../assets/integration_11130_11146_20261229/images/wasm/outdoor-advertising-penalty-table/review_005.png) |
| 옥외광고물 | 6 | 100.00 / 98.24 / 31.03% [겹침](../assets/integration_11130_11146_20261229/images/native/outdoor-advertising-penalty-table/overlay_006.png) · [나란히](../assets/integration_11130_11146_20261229/images/native/outdoor-advertising-penalty-table/review_006.png) | 100.00 / 98.13 / 28.79% [겹침](../assets/integration_11130_11146_20261229/images/wasm/outdoor-advertising-penalty-table/overlay_006.png) · [나란히](../assets/integration_11130_11146_20261229/images/wasm/outdoor-advertising-penalty-table/review_006.png) |
| 보훈 규정 | 6 | 99.99 / 92.70 / 58.33% [겹침](../assets/integration_11130_11146_20261229/images/native/veterans-benefit-rule-amendment/overlay_006.png) · [나란히](../assets/integration_11130_11146_20261229/images/native/veterans-benefit-rule-amendment/review_006.png) | 99.98 / 92.49 / 58.06% [겹침](../assets/integration_11130_11146_20261229/images/wasm/veterans-benefit-rule-amendment/overlay_006.png) · [나란히](../assets/integration_11130_11146_20261229/images/wasm/veterans-benefit-rule-amendment/review_006.png) |
| 보훈 규정 | 1 | 99.84 / 98.67 / 61.71% [겹침](../assets/integration_11130_11146_20261229/images/native/veterans-benefit-rule-amendment/overlay_001.png) · [나란히](../assets/integration_11130_11146_20261229/images/native/veterans-benefit-rule-amendment/review_001.png) | 99.84 / 98.67 / 61.70% [겹침](../assets/integration_11130_11146_20261229/images/wasm/veterans-benefit-rule-amendment/overlay_001.png) · [나란히](../assets/integration_11130_11146_20261229/images/wasm/veterans-benefit-rule-amendment/review_001.png) |
| 신고서 | 2 | 100.00 / 95.83 / 60.69% [겹침](../assets/integration_11130_11146_20261229/images/native/food-waste-report-form/overlay_002.png) · [나란히](../assets/integration_11130_11146_20261229/images/native/food-waste-report-form/review_002.png) | 100.00 / 95.60 / 58.89% [겹침](../assets/integration_11130_11146_20261229/images/wasm/food-waste-report-form/overlay_002.png) · [나란히](../assets/integration_11130_11146_20261229/images/wasm/food-waste-report-form/review_002.png) |

옥외광고물의 마지막 줄이 5쪽 주석에 남고 6쪽 시작에는 중복되지 않았다.
보훈 규정의 구비 서류는 두 단의 시작 높이가 같고 31번 항목까지 칸 안에 있다.
보훈 규정 1쪽의 제목과 8쪽 신·구조문대비표의 밑줄 주변에서 획과 선 굵기의 차이를 확인했다.
신고서는 ‘예시)’ 아래에서 표를 시작하고 표 다음의 3번 설명이 이어졌다.
글자의 획 굵기와 가는 괘선의 농도 차이는 남았다.

## Merge 후 contributor PR comment 계획

[Visual Sweep 게시 기준](../../manual/verification/visual_sweep_guide.md#github-merge-comment)에 따라
원 PR에 옥외광고물 5·6쪽, 보훈 규정 6쪽, 신고서 2쪽의 변경과 충돌 해소 사유, 새 head 대조 결과를 존댓말로 남긴다.
[전쪽 대조](../assets/integration_11130_11146_20261229/claims.tsv)와 [대표 쪽 지표](../assets/integration_11130_11146_20261229/panel-metrics.tsv)에서
PR #11132의 출력 경로별 수치, 이상 후보 쪽 수와 직접 판독 결과를 인용한다.
병합 커밋과 CI를 확인한 뒤 [그림 목록](../assets/integration_11130_11146_20261229/panels.tsv)의 `overlay`와 `review`를 본문에 표시한다.

`https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_11130_11146_20261229/images/<backend>/<document>/overlay_<NNN>.png`

`--body-file`로 게시하고 API와 GitHub 화면에서 본문과 이미지 표시를 다시 확인한다.

## 통합 PR 검사

[통합 PR #11159](https://github.com/edwardkim/rhwp/pull/11159)의 [코드와 검토 기록](https://github.com/edwardkim/rhwp/commit/bbcba8899502151888f206b2edb948b90fc955b5)에서 성공 35건, 건너뜀 7건, 중립 0건을 확인했다. [CI 실행 범위 판정](https://github.com/edwardkim/rhwp/actions/runs/52574326233)도 성공했다. [전체 검토 기록](pr_11159_review.md)에 개별 실행과 병합 후 처리 범위를 기록했다.
