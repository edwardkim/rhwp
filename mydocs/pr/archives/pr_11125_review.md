# PR #11125 검토 — 표와 그림의 저장 줄 위치

## 최종 판정

**메인터너 보정 후 승인. #11019~#11025 해결 범위의 로컬 검증 완료.** [통합 PR #11142](https://github.com/edwardkim/rhwp/pull/11142)의 `a29f1c0539611a7a7c74bf53cab747a3328a5404`에서 [CI](https://github.com/edwardkim/rhwp/actions/runs/52514687371)와 필수 상태 검사를 통과해 devel에 반영했다. [병합 커밋 `606626851756b4d3aac897d85ec118608d93315c`](https://github.com/edwardkim/rhwp/commit/606626851756b4d3aac897d85ec118608d93315c) · [통합 검토](pr_11142_review.md)

## 접수 정보

| 번호 | 작성자 | 대상 | 원 PR의 파일 수 | 최종 로컬 검증 시 원 PR 상태 |
| --- | --- | --- | ---: | --- |
| [#11125](https://github.com/edwardkim/rhwp/pull/11125) | planet6897 | devel | 322 | DIRTY |

- PR 상태는 2026-12-29의 참고값이다. #11124·#11125는 원 PR에 충돌이 있어 선행 변경을 분리한 통합본에서 해결했다. #11133을 반영한 통합본의 병합 시뮬레이션은 충돌이 없었다.

- [원 PR #11125](https://github.com/edwardkim/rhwp/pull/11125) · planet6897 · 대상 `devel` · 검토자 jangster77
- 착수 시 일반 PR, 리뷰 요청 없음. 담당 지정 후 가져온 원 head `150e4650e2b084f5ef5f2c588e36ae44dde7997d`에서 7개 커밋을 적용했다. [대응표](../assets/integration_11117_11128_20261229/picked.tsv)의 마지막 적용 지점은 `893763f336148f20f55ed19b3fef3f92db871679`이다.
- 기준 `00760157ba0ecaeef5ccdbd3857438ebd6e03cfe` · 통합 검증 코드 `56ff248701d05bdbc2c2b958cfc1c25feb8d7bfc`
- 관련 항목 [#11019](https://github.com/edwardkim/rhwp/issues/11019) [#11020](https://github.com/edwardkim/rhwp/issues/11020) [#11021](https://github.com/edwardkim/rhwp/issues/11021) [#11022](https://github.com/edwardkim/rhwp/issues/11022) [#11023](https://github.com/edwardkim/rhwp/issues/11023) [#11024](https://github.com/edwardkim/rhwp/issues/11024) [#11025](https://github.com/edwardkim/rhwp/issues/11025)

## 변경과 검토 범위

빈 띠와 얇은 잔여 공간에서의 행 분할, 나란한 중첩 표, 그림 앞뒤 간격, 음수 오프셋, 행별 열 폭, 차례 쪽 번호와 주석, 기호의 전진을 나누어 검토했다. 일부 문단의 줄 정보가 없어도 저장된 줄을 쓸 수 있는 범위를 확인했다.

## 메인터너 보정과 의존 관계

선행 변경을 분리하자 한 칸 표 안의 두 중첩 표를 함께 자르는 조건을 찾지 못해 컴파일에 실패했다. 필요한 판정만 원 head에서 복구했다. 농업직업교육 보고서 147쪽에서 원래 글꼴의 한점 리더까지 도형으로 바꾸는 문제도 발견했다. 지정 프로그램의 해당 글리프와 일치할 때는 원래 윤곽을 보존한다. c7422b48b1의 분할 함수와 b78af57713의 U+2024 처리, 56ff248701의 표 경계 병합까지 적용했다. [분리 근거와 재현](../assets/integration_11117_11128_20261229/dependencies.md)

## 공통 조판 원칙

| 검토 항목 | 판정 | 확인 근거 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 충족 | 원 PR head를 고정한 뒤 해당 범위를 새로 빌드했다. 통합본의 원격 CI 성공을 확인했다. |
| 기존 이슈·해결 PR의 선행 분석 | 충족 | 위 관련 항목과 적용 SHA를 대조했다. [선행 변경 분리](../assets/integration_11117_11128_20261229/dependencies.md)와 기준판의 출력을 검토했다. |
| 구현 근거와 일반성 | 충족 | 중첩 표의 분할 조건과 지정 글꼴의 글리프 유무를 검사한다. |
| 측정·배치 일관성 | 충족 | 인쇄본과 같은 쪽수에서 두 경로의 위치와 폭을 대조했다. 경고와 남은 차이는 아래에 기록한다. |
| 리베이스 반영 PR의 기능 보존 | 충족 | #11133을 병합한 뒤 [전쪽 픽셀](../assets/integration_11117_11128_20261229/claims-integration-check.tsv)과 [보호문서](../assets/integration_11117_11128_20261229/protected-integration-check.tsv)를 비교했다. |
| 최종 출력 소비 계약 | 충족 | Native Skia와 WASM Canvas2D의 PNG를 검사하고 Studio의 요청·실제 경로를 구분했다. CanvasKit의 미지원 경로는 전환 결과로 남겼다. |
| 분할·이어받기 계약 | 충족 | 중첩 표의 분할 조건과 지정 글꼴의 글리프 유무를 검사한다. |
| 줄 소속과 점유 높이 | 충족 | 행 경계와 첫 글줄 또는 그림의 기준점을 인쇄본과 비교했다. |
| 사례와 증거의 독립성 | 충족 | 원 입력과 독립된 한컴 인쇄본을 사용하고 원 PR의 TSV를 같은 글꼴 조건의 실측과 대조했다. |
| 기준값 변경 | 충족 | 공식 보호값을 낮추지 않았다. 새 입력의 검사 항목과 기존 하한을 구분했다. |
| 회귀 추가·변경의 선행 조건 | 충족 | 기준판과 후보의 차이를 확인하고 `issue_11019_stored_line_frames` 관련 회귀와 전체 검사를 실행했다. |
| 90% 통과 후 확대 판독 | 충족 | [주장별 그림과 측정값](../assets/integration_11117_11128_20261229/panels.tsv)에서 낮은 쪽과 경계를 따로 확인했다. |
| 주장과 검증 범위 | 충족 | 위 변경에 해당하는 11종의 전쪽을 두 경로로 비교했다. |

검증 입력 커밋 확인 결과는 **충족**이다. 아래 입력과 인쇄본의 SHA-256이 원 PR head와 통합 코드에 있는 파일과 일치했다. 전쪽에서 누락과 90% 미만은 모두 0건이다.

## 검증 입력과 결과

`issue_11019_stored_line_frames`와 통합 회귀를 [공통 검증 기록](../assets/integration_11117_11128_20261229/README.md)에서 확인할 수 있다. 입력·인쇄본과 공급 조건의 해시는 [문서별 기록](../assets/integration_11117_11128_20261229/claims.json)에 적었다. 데스크톱 한글 2020 Hancom PDF 인쇄본을 사용했다. Native와 새 WASM Canvas2D에서 96dpi로 문서별 전쪽을 검사했다.

| 입력과 인쇄본 | 쪽수 변화 | Native 최저 | WASM 최저 |
| --- | ---: | --- | --- |
| [bar-on-top-aligned-line](../../../samples/issue11019/bar-on-top-aligned-line.hwp) · [PDF](../../../pdf/issue11019/bar-on-top-aligned-line-2020.pdf) | 2 → 2 | 94.29 → 99.88% [최저 2쪽](../assets/integration_11117_11128_20261229/images/native/bar-on-top-aligned-line/overlay_002.png) · [대조](../assets/integration_11117_11128_20261229/images/native/bar-on-top-aligned-line/review_002.png) | 98.69 → 99.98% [최저 2쪽](../assets/integration_11117_11128_20261229/images/wasm/bar-on-top-aligned-line/overlay_002.png) · [대조](../assets/integration_11117_11128_20261229/images/wasm/bar-on-top-aligned-line/review_002.png) |
| [contents-and-stacked-tables](../../../samples/issue11019/contents-and-stacked-tables.hwp) · [PDF](../../../pdf/issue11019/contents-and-stacked-tables-2020.pdf) | 4 → 4 | 72.62 → 98.92% [최저 2쪽](../assets/integration_11117_11128_20261229/images/native/contents-and-stacked-tables/overlay_002.png) · [대조](../assets/integration_11117_11128_20261229/images/native/contents-and-stacked-tables/review_002.png) | 72.72 → 98.93% [최저 1쪽](../assets/integration_11117_11128_20261229/images/wasm/contents-and-stacked-tables/overlay_001.png) · [대조](../assets/integration_11117_11128_20261229/images/wasm/contents-and-stacked-tables/review_001.png) |
| [float-below-inline-table](../../../samples/issue11019/float-below-inline-table.hwpx) · [PDF](../../../pdf/issue11019/float-below-inline-table-2020.pdf) | 5 → 4 | 77.08 → 100.00% [최저 1쪽](../assets/integration_11117_11128_20261229/images/native/float-below-inline-table/overlay_001.png) · [대조](../assets/integration_11117_11128_20261229/images/native/float-below-inline-table/review_001.png) | 77.07 → 100.00% [최저 1쪽](../assets/integration_11117_11128_20261229/images/wasm/float-below-inline-table/overlay_001.png) · [대조](../assets/integration_11117_11128_20261229/images/wasm/float-below-inline-table/review_001.png) |
| [nested-rows-over-page](../../../samples/issue11019/nested-rows-over-page.hwp) · [PDF](../../../pdf/issue11019/nested-rows-over-page-2020.pdf) | 3 → 3 | 65.42 → 99.99% [최저 2쪽](../assets/integration_11117_11128_20261229/images/native/nested-rows-over-page/overlay_002.png) · [대조](../assets/integration_11117_11128_20261229/images/native/nested-rows-over-page/review_002.png) | 65.38 → 99.95% [최저 2쪽](../assets/integration_11117_11128_20261229/images/wasm/nested-rows-over-page/overlay_002.png) · [대조](../assets/integration_11117_11128_20261229/images/wasm/nested-rows-over-page/review_002.png) |
| [one-dot-leaders](../../../samples/issue11019/one-dot-leaders.hwp) · [PDF](../../../pdf/issue11019/one-dot-leaders-2020.pdf) | 6 → 6 | 91.36 → 98.70% [최저 4쪽](../assets/integration_11117_11128_20261229/images/native/one-dot-leaders/overlay_004.png) · [대조](../assets/integration_11117_11128_20261229/images/native/one-dot-leaders/review_004.png) | 91.72 → 98.75% [최저 4쪽](../assets/integration_11117_11128_20261229/images/wasm/one-dot-leaders/overlay_004.png) · [대조](../assets/integration_11117_11128_20261229/images/wasm/one-dot-leaders/review_004.png) |
| [picture-raised-in-cell](../../../samples/issue11019/picture-raised-in-cell.hwp) · [PDF](../../../pdf/issue11019/picture-raised-in-cell-2020.pdf) | 2 → 2 | 96.39 → 100.00% [최저 1쪽](../assets/integration_11117_11128_20261229/images/native/picture-raised-in-cell/overlay_001.png) · [대조](../assets/integration_11117_11128_20261229/images/native/picture-raised-in-cell/review_001.png) | 96.39 → 100.00% [최저 1쪽](../assets/integration_11117_11128_20261229/images/wasm/picture-raised-in-cell/overlay_001.png) · [대조](../assets/integration_11117_11128_20261229/images/wasm/picture-raised-in-cell/review_001.png) |
| [row-ending-above-thin-band](../../../samples/issue11019/row-ending-above-thin-band.hwp) · [PDF](../../../pdf/issue11019/row-ending-above-thin-band-2020.pdf) | 3 → 3 | 80.49 → 99.82% [최저 3쪽](../assets/integration_11117_11128_20261229/images/native/row-ending-above-thin-band/overlay_003.png) · [대조](../assets/integration_11117_11128_20261229/images/native/row-ending-above-thin-band/review_003.png) | 80.91 → 99.72% [최저 3쪽](../assets/integration_11117_11128_20261229/images/wasm/row-ending-above-thin-band/overlay_003.png) · [대조](../assets/integration_11117_11128_20261229/images/wasm/row-ending-above-thin-band/review_003.png) |
| [row-split-in-empty-band](../../../samples/issue11019/row-split-in-empty-band.hwp) · [PDF](../../../pdf/issue11019/row-split-in-empty-band-2020.pdf) | 5 → 5 | 81.71 → 100.00% [최저 1쪽](../assets/integration_11117_11128_20261229/images/native/row-split-in-empty-band/overlay_001.png) · [대조](../assets/integration_11117_11128_20261229/images/native/row-split-in-empty-band/review_001.png) | 82.79 → 100.00% [최저 1쪽](../assets/integration_11117_11128_20261229/images/wasm/row-split-in-empty-band/overlay_001.png) · [대조](../assets/integration_11117_11128_20261229/images/wasm/row-split-in-empty-band/review_001.png) |
| [rows-with-unequal-widths](../../../samples/issue11019/rows-with-unequal-widths.hwp) · [PDF](../../../pdf/issue11019/rows-with-unequal-widths-2020.pdf) | 3 → 3 | 95.53 → 99.98% [최저 3쪽](../assets/integration_11117_11128_20261229/images/native/rows-with-unequal-widths/overlay_003.png) · [대조](../assets/integration_11117_11128_20261229/images/native/rows-with-unequal-widths/review_003.png) | 95.48 → 99.97% [최저 3쪽](../assets/integration_11117_11128_20261229/images/wasm/rows-with-unequal-widths/overlay_003.png) · [대조](../assets/integration_11117_11128_20261229/images/wasm/rows-with-unequal-widths/review_003.png) |
| [text-after-continued-table](../../../samples/issue11019/text-after-continued-table.hwp) · [PDF](../../../pdf/issue11019/text-after-continued-table-2020.pdf) | 4 → 3 | 66.78 → 99.71% [최저 2쪽](../assets/integration_11117_11128_20261229/images/native/text-after-continued-table/overlay_002.png) · [대조](../assets/integration_11117_11128_20261229/images/native/text-after-continued-table/review_002.png) | 66.78 → 99.71% [최저 2쪽](../assets/integration_11117_11128_20261229/images/wasm/text-after-continued-table/overlay_002.png) · [대조](../assets/integration_11117_11128_20261229/images/wasm/text-after-continued-table/review_002.png) |
| [text-between-picture-bands](../../../samples/issue11019/text-between-picture-bands.hwp) · [PDF](../../../pdf/issue11019/text-between-picture-bands-2020.pdf) | 9 → 9 | 95.98 → 99.24% [최저 3쪽](../assets/integration_11117_11128_20261229/images/native/text-between-picture-bands/overlay_003.png) · [대조](../assets/integration_11117_11128_20261229/images/native/text-between-picture-bands/review_003.png) | 95.60 → 99.25% [최저 3쪽](../assets/integration_11117_11128_20261229/images/wasm/text-between-picture-bands/overlay_003.png) · [대조](../assets/integration_11117_11128_20261229/images/wasm/text-between-picture-bands/review_003.png) |

## 시각 증적과 남은 차이

[검토 그림별 측정값](../assets/integration_11117_11128_20261229/panels.tsv)과 [기본 CanvasKit의 그림 재생 결과](../assets/integration_11117_11128_20261229/canvaskit.md)를 함께 확인했다.

- [쪽별 결과](../assets/integration_11117_11128_20261229/claims.tsv)에서 PR 열 11125에 해당하는 88건을 비교했다. 동일 조건 devel 대비 하락 없음.
- 제출 TSV보다 낮게 나온 경로별 쪽은 12건이다. 이 중 12건에 같은 환경의 원 head 점수를 병기했다. 빈 제출란은 원본 TSV가 없는 보조 입력이다.
- 조판 원칙 준수 검토에서는 문서명이나 특정 쪽으로 분기하지 않는지, 저장 위치와 글꼴·도형 속성을 기준으로 처리하는지 확인했다. 로컬 글꼴 허용 시 Studio의 실제 렌더러와 대체 경로는 [별도 기록](../assets/integration_11117_11128_20261229/studio.json)에 구분했다.

- [구조·기호 후보](../assets/integration_11117_11128_20261229/structure.tsv)는 대표 화면 22건 중 0건이다. 대표 쪽에서 추가로 지적된 구조·기호 후보는 없었다.

## Merge 후 contributor PR comment 계획

[Visual Sweep 게시 기준](../../manual/verification/visual_sweep_guide.md#github-merge-comment)에 따라 위 표와 [그림별 수치](../assets/integration_11117_11128_20261229/panels.tsv)의 PR 11125 행을 사용한다. 쪽별로 Native와 WASM의 raw 실루엣, 픽셀 일치율, 시각 정확도 근사값, 98% 미만 건수와 육안 확인 결과를 함께 설명한다. 병합 뒤 아래 주소에서 같은 이름의 review와 overlay가 보이는지 확인한다.

`https://raw.githubusercontent.com/edwardkim/rhwp/606626851756b4d3aac897d85ec118608d93315c/mydocs/pr/assets/integration_11117_11128_20261229/images/<backend>/<document>/overlay_<NNN>.png`

존댓말로 작성한 결과를 `--body-file`로 게시하고 API에서 원문과 이미지 주소를 재조회한 뒤 종료한다.
