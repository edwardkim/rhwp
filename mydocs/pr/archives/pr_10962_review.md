# PR #10962 리뷰 — 그림 재사용과 Skia·직접 PDF의 대체 글꼴 및 수식 배치

## 최종 판정

**메인터너 보정 후 수용 가능 — 그림 재사용과 대체 글꼴·수식의 로컬 검증 완료.** 직접 PDF의 그림 원본과 표시 영역을 구분하고, 그림 잘림과 수식 글리프의 획을 보완했습니다.

통합 PR의 원격 CI와 병합 결과는 별도로 기록합니다.

## 접수 정보

| 항목 | 기록 |
| --- | --- |
| 원 PR·작성자·대상 | [#10962](https://github.com/edwardkim/rhwp/pull/10962) · @seo-rii · devel · 일반 PR |
| 검토 head의 원 PR 규모 | 84커밋 · 변경 파일 234개 · +15,311 / −1,414줄 |
| 원격 기록 | 2027-01-01 00:02:08 KST · OPEN · 병합 상태 `dirty` · 리뷰어 @jangster77 |
| 원 PR의 당시 검사 | 성공 1 · 건너뜀 36 · 실패 0 |
| 원 base → 검토 head | [`4eecc36cee`](https://github.com/edwardkim/rhwp/commit/4eecc36ceed86f334394ce93e0a0e1eeb6eeecc6) → [`e26eda68e1`](https://github.com/edwardkim/rhwp/commit/e26eda68e1930917fa501b187793d520164653e4) |
| 누적 체리픽 직후 | 11건 중 3번째 · [`dde19aeaca`](https://github.com/edwardkim/rhwp/commit/dde19aeaca4193601b26589f8394989608fe83ff) |
| 비교 기준 devel | [`43babb2e50`](https://github.com/edwardkim/rhwp/commit/43babb2e501b1eccf084cdfd49b014925fb36baa) |
| 제품 보정 → 회귀·입력 추가 | [`a41f53562a`](https://github.com/edwardkim/rhwp/commit/a41f53562a7feb8d7c42f528d42a88f3d1be908f) → [`d726da6ad8`](https://github.com/edwardkim/rhwp/commit/d726da6ad8c780cd4dc954d932379546e9041f8c) |
| 통합 검증 대상 | [`433d1be0f7`](https://github.com/edwardkim/rhwp/commit/433d1be0f729e59726faaa54cb5aa686b4f6418a) · 회귀 [`93681000e5`](https://github.com/edwardkim/rhwp/commit/93681000e53e1a7d37466c907396353ed6e7bb0f) · Native 수식 [`cafec37dfc`](https://github.com/edwardkim/rhwp/commit/cafec37dfcc13e31e1951c28c0c5687dfd09f0fc) |
| 관련 이슈 | 참조 · [#536](https://github.com/edwardkim/rhwp/issues/536) · [#10262](https://github.com/edwardkim/rhwp/issues/10262) · [#10361](https://github.com/edwardkim/rhwp/issues/10361) · [#10386](https://github.com/edwardkim/rhwp/issues/10386) · [#9431](https://github.com/edwardkim/rhwp/issues/9431) · [#7642](https://github.com/edwardkim/rhwp/issues/7642) · [#7688](https://github.com/edwardkim/rhwp/issues/7688) · [#8480](https://github.com/edwardkim/rhwp/issues/8480) · [#10077](https://github.com/edwardkim/rhwp/issues/10077) · [#10122](https://github.com/edwardkim/rhwp/issues/10122) · 선행 PR [#9298](https://github.com/edwardkim/rhwp/pull/9298) |

<details>
<summary>체리픽 중 충돌을 조정한 21개 파일 · 기록 29건</summary>

| 경로 | 건수 |
| --- | --- |
| `src/renderer/equation/layout/source_font_symbol.rs` | 1 |
| `src/renderer/equation/logical_font_frame.rs` | 1 |
| `src/renderer/layout/text_measurement.rs` | 1 |
| `src/renderer/mod.rs` | 2 |
| `src/renderer/style_resolver/resolved.rs` | 2 |
| `tools/oracle_public/print_receipt_index.json` | 2 |
| `rhwp-studio/src/core/types.ts` | 1 |
| `src/paint/json.rs` | 1 |
| `rhwp-studio/src/view/canvaskit-renderer.ts` | 1 |
| `rhwp-studio/tests/canvaskit-local-font-preference.test.ts` | 1 |
| `src/renderer/skia/font_lookup.rs` | 1 |
| `src/renderer/equation/hancom_glyphs.rs` | 1 |
| `src/renderer/svg/pua_glyph.rs` | 1 |
| `crates/rhwp-cli/src/cli/metadata/help/public.rs` | 2 |
| `crates/rhwp-cli/src/cli/outputs/pdf.rs` | 2 |
| `mydocs/manual/cli_commands.md` | 2 |
| `src/native_host/editor.rs` | 2 |
| `src/native_host/ime_edit.rs` | 2 |
| `src/native_host/region_cache.rs` | 1 |
| `src/renderer/skia/text_replay/fonts.rs` | 1 |
| `tests/cases/issue_536_native_region_cache.rs` | 1 |

</details>

## 변경과 검토 범위

같은 사진을 여러 번 그릴 때도 쪽의 편집 상태와 잘리는 범위는 달라질 수 있습니다. 원 PR은 그림을 다시 쓸 수 있는 조건과 화면을 다시 그려야 하는 조건을 분리했습니다. 통합 검토에서는 첫 글꼴에 없는 빼기 기호가 뒤 글꼴에 있어도 쓰이지 않는 경우와 수식 안 한글의 획이 달라지는 경우를 찾아 추가로 고쳤습니다.

원본 바이트가 같은 그림의 복호 결과와 쪽별 그리기 기록의 수명을 대조했습니다. 쪽이 바뀌거나 편집된 뒤에도 장치 원점과 잘림 영역을 그대로 적용해야 합니다. 직접 PDF에서는 JPEG와 투명 PNG의 반복 삽입, 색 효과를 입힌 그림, 윤곽으로 그린 기호의 검색 문자를 구분했습니다. 수식에서는 글리프가 들어 있는 글꼴을 고르는 단계와 분수·첨자·여러 줄 수식의 위치를 정하는 단계를 나누어 검토했습니다.

## 통합 보정과 이유

관련 조정 커밋 · [`9d746173fd`](https://github.com/edwardkim/rhwp/commit/9d746173fd159761218e0dff50c012bc59ba7d75) · [`55dd7d3c13`](https://github.com/edwardkim/rhwp/commit/55dd7d3c1348c9c09e626e890cda27b130b3b167) · [`b12004b3cb`](https://github.com/edwardkim/rhwp/commit/b12004b3cbbeb83d65af6c0225e48e3c6b4c4131) · [`a41f53562a`](https://github.com/edwardkim/rhwp/commit/a41f53562a7feb8d7c42f528d42a88f3d1be908f)

`55dd7d3c13`에서 일반 문자의 글리프는 뒤에 지정된 글꼴까지 찾되, 사용자 정의 영역의 같은 코드가 다른 글꼴에서 다른 모양을 뜻할 수 있어 그대로 대체하지 않도록 했습니다. 분수 안 빼기는 글리프를 공급하지 못하면 사각형으로 그립니다. [회귀 검사](../../../tests/cases/issue_7642_equation_glyph_sources.rs)는 이때 네 꼭짓점과 개수도 확인합니다. 수식 안 한글은 본문 글꼴의 힌팅을 유지합니다.

`b12004b3cb`에서는 수식 글꼴을 따로 지정하지 않은 그리스 이탤릭 문자에 정수 좌표 표본화를 적용하고, 원본 폭을 확인한 신명 계열의 가운뎃점만 그 폭을 보존합니다. 일반 라틴 문자와 명시한 수식 글꼴에는 그리스 문자 조건을 적용하지 않습니다.

[Skia의 표본화 분기](../../../src/renderer/skia/equation_conv/glyphs.rs)는 본문용 CJK 글꼴과 원 글리프가 없는 구형 괄호를 분리합니다. 명시 글꼴이 없을 때의 수학 이탤릭 그리스 문자와 빈 삼각형은 원래 전진 폭을 유지합니다. 일반 변수의 소수점 위치를 일괄 변경하지 않습니다. [Linux 시스템 글꼴 검사](../../../tests/cases/issue_10262_system_fonts.rs)에서 가변 글꼴 기본 face와 fvar의 Bold·Title 인스턴스를 따로 확인하도록 보강했습니다. [원 PR과의 하락 원인 및 보정 전후 진단](../assets/open_20261231/print-boundary-recheck.md)

### #10962의 등호 대조군 변경

이전 후보 [`d726da6ad8`](https://github.com/edwardkim/rhwp/commit/d726da6ad8c780cd4dc954d932379546e9041f8c)에서 [구형 등호 검사](../../../tests/cases/issue_7642_equation_glyph_sources.rs)가 Mac과 Ubuntu에서 동일한 이유로 실패했습니다. 원 글꼴을 줬을 때 Print SVG의 `=` 텍스트 1개를 기대했지만 실제로는 0개였습니다. 실패한 항목은 `legacy_equals_falls_back_to_two_parallel_strokes_only_without_a_source_glyph`입니다.

`LastResort-Regular.ttf`의 넓은 문자 범위가 [일반 문자 수집 상한](../../../src/renderer/text_font_coverage.rs) 262,144개를 넘었습니다. 글꼴 등록 호출의 반환값만으로는 일반 문자 `=`의 사용 가능 여부를 보장할 수 없습니다. 원 글리프가 있는 경우를 만들려던 대조군이 그 조건을 충족하지 못했습니다.

[`9d746173fd`](https://github.com/edwardkim/rhwp/commit/9d746173fd159761218e0dff50c012bc59ba7d75)은 이 검사 파일 하나만 바꿨습니다. 등록 상한과 제품의 등호 출력, 비교 허용치는 유지했습니다. 세 경우마다 새 문서를 만들고 공급하는 글꼴은 `ttf_parser`로 `=` 글리프가 있는지 먼저 확인합니다.

| 시험 조건 | Print SVG에서 확인할 결과 |
| --- | --- |
| 글꼴 미등록 | `=` 텍스트 없이 같은 원점의 두 평행 획 |
| `RHWPExactKerningSmoke.ttf` 등록, `=` 없음 | 미등록과 같은 두 획 |
| `RHWPEquationCJKRegular.ttf` 등록, `=` 있음 | 원래 지정한 `RHWP Hancom Legacy Equation` 글꼴의 `=` 텍스트 1개, 대체 획 없음 |

획을 직접 그릴 때는 너비 0.75em, 두께 0.048em, 두 획의 높이 차 0.19em 및 닫힘을 확인합니다.

| 환경과 범위 | `d726da6ad8` | `9d746173fd` |
| --- | --- | --- |
| macOS 집중 nextest | 290/291 통과, 종료 100 | 291/291 통과, 종료 0 |
| Ubuntu Native Skia 5개 모듈 | 78/79 통과, 종료 101 | 79/79 통과, 종료 0 |

Ubuntu는 `cargo test --locked --profile release-test --features native-skia -p rhwp`에서 5개 모듈을 묶은 별도 검사 대상을 사용했습니다. 글꼴 대체 3건, 시스템 글꼴 7건, 수식 글리프 15건, 기존 글꼴 윤곽 26건, Skia 글리프 재생 28건입니다. macOS 집중 검사의 같은 수식 모듈은 6건입니다. Native Skia를 켰을 때와 포함되는 검사가 달라 두 수치를 별도로 기록합니다.

### 잘라낸 JPEG의 원본과 표시 영역

[`4b260d59e7`](https://github.com/edwardkim/rhwp/commit/4b260d59e7388b45824efc02530c1c171449ea4a)에서 EXIF 방향을 반영하는 JPEG의 원본 보존과 보이는 범위를 따로 검사합니다. 압축 원본의 폭 480과 표시 폭 160을 구분하고, 출력 위치와 잘림 경계를 함께 확인합니다.

## 검증 입력과 결과

[통합 검증과 재사용 범위](../assets/open_20261231/README.md) · [쪽별 결과](../assets/open_20261231/pages.tsv) · [원 PR 동일 조건 대조](../assets/open_20261231/originals.tsv) · [확대 판독 자료](../assets/open_20261231/details.tsv)

관련 보정 커밋은 [`55dd7d3c13`](https://github.com/edwardkim/rhwp/commit/55dd7d3c1348c9c09e626e890cda27b130b3b167) · [`a41f53562a`](https://github.com/edwardkim/rhwp/commit/a41f53562a7feb8d7c42f528d42a88f3d1be908f) · [`4b260d59e7`](https://github.com/edwardkim/rhwp/commit/4b260d59e7388b45824efc02530c1c171449ea4a) · [`cafec37dfc`](https://github.com/edwardkim/rhwp/commit/cafec37dfcc13e31e1951c28c0c5687dfd09f0fc)입니다.

Native 수식 프라임의 위치 보정은 [`cafec37dfc`](https://github.com/edwardkim/rhwp/commit/cafec37dfcc13e31e1951c28c0c5687dfd09f0fc)에 따로 기록했습니다.

아래 표의 원 PR 열은 제출 당시의 기록입니다. 동일 조건으로 원 PR을 재실행한 48행은 제출표보다 낮았던 후보 5행을 포함합니다. 같은 조건에서 원 PR보다 낮은 결과는 없었습니다.

9pt D01의 미분 기호는 한컴바탕을 사용하지만 수학 기호입니다. 본문 힌팅으로 아래쪽이 두꺼워진 것을 확인해 수식의 소수점 위치를 보존했습니다. [보정 전후](../assets/open_20261231/native-retest.tsv)를 확인했습니다. slots Native는 devel 99.47%에서 99.39%로 바뀌었습니다. 원 PR과 동일 조건으로 대조한 값은 [별도 표](../assets/open_20261231/originals.tsv)에 기록했습니다. 기존 획을 바꾸는 임의의 위치 보정은 적용하지 않았습니다.

### 전쪽 실루엣 비교

2px 이웃 raw 실루엣 일치율을 소수 둘째 자리까지 비교했다. 변화는 후보에서 같은 문서·출력 경로·쪽의 비교값을 뺀 값이다. 개선·동일·하락은 대조 가능한 쪽만 센다. 누락이 있는 전쪽 최저와 미달 수는 ‘미확인’으로 적고 확인 쪽수와 전체 쪽수를 병기했다.

| 구분 | 경로 | 문서 | 쪽 | 기준 최저 | 원 PR 최저 | 후보 최저 | 기준 대비 개선 / 동일 / 하락 | 원 PR 대비 개선 / 동일 / 하락 | 후보 98% 미만 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 원 PR | Native | 12 | 24 | 61.14% | 96.22% | 98.18% | 5 / 18 / 1 | 19 / 3 / 2 | 0 |
| 원 PR | WASM | 12 | 24 | 60.86% | 94.81% | 98.11% | 5 / 19 / 0 | 17 / 4 / 3 | 0 |

<details>
<summary>문서별 최저와 비교 가능한 쪽의 변화</summary>

| 구분 | 경로 | 입력 | 쪽 | 기준 최저 | 원 PR 최저 | 후보 최저 | 기준 대비 개선 / 동일 / 하락 | 원 PR 대비 개선 / 동일 / 하락 | 후보 98% 미만 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 원 PR | Native | apec-summary | 1 | 99.71% | 99.52% | 99.71% | 0 / 1 / 0 | 1 / 0 / 0 | 0 |
| 원 PR | WASM | apec-summary | 1 | 99.71% | 99.52% | 99.71% | 0 / 1 / 0 | 1 / 0 / 0 | 0 |
| 원 PR | Native | kmcc-meeting-34-2026 | 3 | 99.64% | 98.84% | 99.64% | 0 / 3 / 0 | 3 / 0 / 0 | 0 |
| 원 PR | WASM | kmcc-meeting-34-2026 | 3 | 99.62% | 98.65% | 99.62% | 0 / 3 / 0 | 3 / 0 / 0 | 0 |
| 원 PR | Native | nas-apiary-recovery-2025 | 5 | 99.16% | 99.15% | 99.16% | 0 / 5 / 0 | 4 / 1 / 0 | 0 |
| 원 PR | WASM | nas-apiary-recovery-2025 | 5 | 99.11% | 99.11% | 99.11% | 0 / 5 / 0 | 3 / 2 / 0 | 0 |
| 원 PR | Native | nias-dairy-farm-visit-2025 | 3 | 98.63% | 99.43% | 98.63% | 0 / 3 / 0 | 1 / 1 / 1 | 0 |
| 원 PR | WASM | nias-dairy-farm-visit-2025 | 3 | 98.63% | 99.47% | 98.63% | 0 / 3 / 0 | 1 / 1 / 1 | 0 |
| 원 PR | Native | nias-flood-response-2025 | 3 | 97.82% | 99.09% | 99.60% | 1 / 2 / 0 | 3 / 0 / 0 | 0 |
| 원 PR | WASM | nias-flood-response-2025 | 3 | 97.64% | 99.01% | 99.40% | 1 / 2 / 0 | 3 / 0 / 0 | 0 |
| 원 PR | Native | nics-young-farmers-2026 | 3 | 96.31% | 98.89% | 99.63% | 1 / 2 / 0 | 2 / 1 / 0 | 0 |
| 원 PR | WASM | nics-young-farmers-2026 | 3 | 96.19% | 98.85% | 99.50% | 1 / 2 / 0 | 2 / 1 / 0 | 0 |
| 원 PR | Native | pile-delimiter-controls-18pt | 1 | 61.14% | 98.26% | 98.18% | 1 / 0 / 0 | 0 / 0 / 1 | 0 |
| 원 PR | WASM | pile-delimiter-controls-18pt | 1 | 60.86% | 98.32% | 98.28% | 1 / 0 / 0 | 0 / 0 / 1 | 0 |
| 원 PR | Native | pile-delimiter-controls-9pt | 1 | 84.16% | 99.15% | 99.43% | 1 / 0 / 0 | 1 / 0 / 0 | 0 |
| 원 PR | WASM | pile-delimiter-controls-9pt | 1 | 84.07% | 99.09% | 99.37% | 1 / 0 / 0 | 1 / 0 / 0 | 0 |
| 원 PR | Native | regional-bullets-source-host | 1 | 96.39% | 99.96% | 100.00% | 1 / 0 / 0 | 1 / 0 / 0 | 0 |
| 원 PR | WASM | regional-bullets-source-host | 1 | 96.45% | 99.96% | 100.00% | 1 / 0 / 0 | 1 / 0 / 0 | 0 |
| 원 PR | Native | school-software-law | 1 | 100.00% | 99.95% | 100.00% | 0 / 1 / 0 | 1 / 0 / 0 | 0 |
| 원 PR | WASM | school-software-law | 1 | 99.74% | 99.96% | 99.74% | 0 / 1 / 0 | 0 / 0 / 1 | 0 |
| 원 PR | Native | commands | 1 | 99.83% | 97.89% | 99.83% | 0 / 1 / 0 | 1 / 0 / 0 | 0 |
| 원 PR | WASM | commands | 1 | 98.85% | 96.74% | 98.85% | 0 / 1 / 0 | 1 / 0 / 0 | 0 |
| 원 PR | Native | slots | 1 | 99.47% | 96.22% | 99.39% | 0 / 0 / 1 | 1 / 0 / 0 | 0 |
| 원 PR | WASM | slots | 1 | 98.11% | 94.81% | 98.11% | 0 / 1 / 0 | 1 / 0 / 0 | 0 |

</details>

<details>
<summary>하락 또는 후보 98% 미만인 쪽 (6건)</summary>

| 입력 | 경로 | 쪽 | 기준 | 원 PR | 후보 | 기준 대비 | 원 PR 대비 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| nias-dairy-farm-visit-2025 | Native | 3 | 98.63% | 99.43% | 98.63% | +0.00%p | -0.80%p |
| nias-dairy-farm-visit-2025 | WASM | 3 | 98.63% | 99.47% | 98.63% | +0.00%p | -0.84%p |
| pile-delimiter-controls-18pt | Native | 1 | 61.14% | 98.26% | 98.18% | +37.04%p | -0.08%p |
| pile-delimiter-controls-18pt | WASM | 1 | 60.86% | 98.32% | 98.28% | +37.42%p | -0.04%p |
| school-software-law | WASM | 1 | 99.74% | 99.96% | 99.74% | +0.00%p | -0.22%p |
| slots | Native | 1 | 99.47% | 96.22% | 99.39% | -0.08%p | +3.17%p |

</details>


### 출력 대조 조건

쪽수가 다른 자료는 기준 대비 증감에서 제외하고 후보와 인쇄본을 직접 대조합니다. 기여자의 원 제출값과 같은 조건으로 다시 실행한 원 PR의 값은 나눠 기록합니다.

Native Skia와 새로 빌드한 WASM Canvas2D는 입력·인쇄본·글꼴·도구 및 실제 렌더러를 고정해 전쪽을 대조합니다. 사용한 한컴 2020·2024 데스크톱 Hancom PDF Print의 제품·빌드·인쇄 기록을 대응시켰습니다. 2022 호환 조판 옵션은 PDF 출력 버전과 무관합니다. 초기 WASM에는 이전 차트 라이브러리가 섞여 최종 증거에서 제외합니다.

<details>
<summary>원 제출표 12종 · 경로당 24쪽</summary>

원 제출 TSV에 있는 최저 표시값과 해당 쪽입니다. 같은 최저값이 여러 번 나오면 처음 나온 쪽을 적었습니다. 새 통합 후보의 점수는 별도입니다.

| 문서 | 쪽수 | 제출 Native 최저 | 제출 WASM 최저 |
| --- | --- | --- | --- |
| apec-summary | 1 | [99.52% · 1쪽](https://github.com/seo-rii/rhwp/blob/abbca0f3386789632f99f944e51c0445553efc0d/mydocs/pr/assets/issue_536/review-20261228/recheck/compare.tsv) | [99.52% · 1쪽](https://github.com/seo-rii/rhwp/blob/abbca0f3386789632f99f944e51c0445553efc0d/mydocs/pr/assets/issue_536/review-20261228/recheck/compare.tsv) |
| commands | 1 | [97.89% · 1쪽](https://github.com/seo-rii/rhwp/blob/dd020ffd05695113e6a36ca6643767858f42bedd/mydocs/pr/assets/issue_536/review-20261228-followup/oldeq/commands-after-native.tsv) | [96.74% · 1쪽](https://github.com/seo-rii/rhwp/blob/dd020ffd05695113e6a36ca6643767858f42bedd/mydocs/pr/assets/issue_536/review-20261228-followup/oldeq/commands-after-wasm.tsv) |
| kmcc-meeting-34-2026 | 3 | [98.84% · 3쪽](https://github.com/seo-rii/rhwp/blob/abbca0f3386789632f99f944e51c0445553efc0d/mydocs/pr/assets/issue_536/review-20261228/recheck/compare.tsv) | [98.65% · 2쪽](https://github.com/seo-rii/rhwp/blob/abbca0f3386789632f99f944e51c0445553efc0d/mydocs/pr/assets/issue_536/review-20261228/recheck/compare.tsv) |
| nas-apiary-recovery-2025 | 5 | [99.15% · 3쪽](https://github.com/seo-rii/rhwp/blob/abbca0f3386789632f99f944e51c0445553efc0d/mydocs/pr/assets/issue_536/review-20261228/recheck/compare.tsv) | [99.11% · 3쪽](https://github.com/seo-rii/rhwp/blob/abbca0f3386789632f99f944e51c0445553efc0d/mydocs/pr/assets/issue_536/review-20261228/recheck/compare.tsv) |
| nias-dairy-farm-visit-2025 | 3 | [99.43% · 3쪽](https://github.com/seo-rii/rhwp/blob/abbca0f3386789632f99f944e51c0445553efc0d/mydocs/pr/assets/issue_536/review-20261228/recheck/compare.tsv) | [99.47% · 3쪽](https://github.com/seo-rii/rhwp/blob/abbca0f3386789632f99f944e51c0445553efc0d/mydocs/pr/assets/issue_536/review-20261228/recheck/compare.tsv) |
| nias-flood-response-2025 | 3 | [99.09% · 3쪽](https://github.com/seo-rii/rhwp/blob/abbca0f3386789632f99f944e51c0445553efc0d/mydocs/pr/assets/issue_536/review-20261228/recheck/compare.tsv) | [99.01% · 3쪽](https://github.com/seo-rii/rhwp/blob/abbca0f3386789632f99f944e51c0445553efc0d/mydocs/pr/assets/issue_536/review-20261228/recheck/compare.tsv) |
| nics-young-farmers-2026 | 3 | [98.89% · 3쪽](https://github.com/seo-rii/rhwp/blob/abbca0f3386789632f99f944e51c0445553efc0d/mydocs/pr/assets/issue_536/review-20261228/recheck/compare.tsv) | [98.85% · 3쪽](https://github.com/seo-rii/rhwp/blob/abbca0f3386789632f99f944e51c0445553efc0d/mydocs/pr/assets/issue_536/review-20261228/recheck/compare.tsv) |
| pile-delimiter-controls-18pt | 1 | [98.26% · 1쪽](https://github.com/seo-rii/rhwp/blob/abbca0f3386789632f99f944e51c0445553efc0d/mydocs/pr/assets/issue_536/review-20261228/recheck/compare.tsv) | [98.32% · 1쪽](https://github.com/seo-rii/rhwp/blob/abbca0f3386789632f99f944e51c0445553efc0d/mydocs/pr/assets/issue_536/review-20261228/recheck/compare.tsv) |
| pile-delimiter-controls-9pt | 1 | [99.15% · 1쪽](https://github.com/seo-rii/rhwp/blob/abbca0f3386789632f99f944e51c0445553efc0d/mydocs/pr/assets/issue_536/review-20261228/recheck/compare.tsv) | [99.09% · 1쪽](https://github.com/seo-rii/rhwp/blob/abbca0f3386789632f99f944e51c0445553efc0d/mydocs/pr/assets/issue_536/review-20261228/recheck/compare.tsv) |
| regional-bullets-source-host | 1 | [99.96% · 1쪽](https://github.com/seo-rii/rhwp/blob/abbca0f3386789632f99f944e51c0445553efc0d/mydocs/pr/assets/issue_536/review-20261228/recheck/compare.tsv) | [99.96% · 1쪽](https://github.com/seo-rii/rhwp/blob/abbca0f3386789632f99f944e51c0445553efc0d/mydocs/pr/assets/issue_536/review-20261228/recheck/compare.tsv) |
| school-software-law | 1 | [99.95% · 1쪽](https://github.com/seo-rii/rhwp/blob/abbca0f3386789632f99f944e51c0445553efc0d/mydocs/pr/assets/issue_536/review-20261228/recheck/compare.tsv) | [99.96% · 1쪽](https://github.com/seo-rii/rhwp/blob/abbca0f3386789632f99f944e51c0445553efc0d/mydocs/pr/assets/issue_536/review-20261228/recheck/compare.tsv) |
| slots | 1 | [96.22% · 1쪽](https://github.com/seo-rii/rhwp/blob/dd020ffd05695113e6a36ca6643767858f42bedd/mydocs/pr/assets/issue_536/review-20261228-followup/oldeq/slots-after-native.tsv) | [94.81% · 1쪽](https://github.com/seo-rii/rhwp/blob/dd020ffd05695113e6a36ca6643767858f42bedd/mydocs/pr/assets/issue_536/review-20261228-followup/oldeq/slots-after-wasm.tsv) |

</details>

<details>
<summary>대조 입력과 인쇄본 28개 파일 · SHA-256 및 검토 커밋 대조</summary>

측정 목록의 SHA-256 및 Git 객체를 대조했습니다. ‘포함’은 해당 파일과 검토 커밋의 Git 객체가 같다는 뜻입니다. 출력 결과는 별도입니다.

| 대상 | 저장소 경로 | SHA-256 | 검토 커밋 |
| --- | --- | --- | --- |
| apec-summary | [`tests/fixtures/institution-rendering/apec-summary.hwpx`](../../../tests/fixtures/institution-rendering/apec-summary.hwpx) | `0bd36504146225feb59f372524ec50912ad953ab3296a743d19b16c66e4fec81` | 포함 |
| apec-summary | [`pdf/institution-rendering/apec-summary-hwpx-2020.pdf`](../../../pdf/institution-rendering/apec-summary-hwpx-2020.pdf) | `5420c23f0f1dd65763c15bf64922c811af944f7a86b3623746479071b4091872` | 포함 |
| commands | [`mydocs/pr/assets/issue_10077/legacy-hy/legacy-hy-commands.hwpx`](../../../mydocs/pr/assets/issue_10077/legacy-hy/legacy-hy-commands.hwpx) | `ea04b9d3105e97fc1cbe1e9b961e27ed227052836cb0d04ddde6db5d6a7d9163` | 포함 |
| commands | [`mydocs/pr/assets/issue_10077/legacy-hy/legacy-hy-commands-2020.pdf`](../../../mydocs/pr/assets/issue_10077/legacy-hy/legacy-hy-commands-2020.pdf) | `b0792582e5a48b009966ca4c8c1b2f1bffce7a359ac2aa08359e8514eaa27f7f` | 포함 |
| kmcc-meeting-34-2026 | [`tests/fixtures/institution-rendering/kmcc-meeting-34-2026.hwpx`](../../../tests/fixtures/institution-rendering/kmcc-meeting-34-2026.hwpx) | `64e16a8e59dc3f7fe4a72653a8163ad6fbaf197bccad9134a37a434dedcbb711` | 포함 |
| kmcc-meeting-34-2026 | [`pdf/institution-rendering/kmcc-meeting-34-2026-hwpx-2020.pdf`](../../../pdf/institution-rendering/kmcc-meeting-34-2026-hwpx-2020.pdf) | `b2c7a8ec984fc07c9443d9c49476a8ac6c22d940fdbf0985f02fddf88a8697f4` | 포함 |
| nas-apiary-recovery-2025 | [`tests/fixtures/institution-rendering/nas-apiary-recovery-2025.hwpx`](../../../tests/fixtures/institution-rendering/nas-apiary-recovery-2025.hwpx) | `bbc3bdbbb89c4e27ee898bf8947d6a1d4241583d658d90c674e0991b0c3fbcd7` | 포함 |
| nas-apiary-recovery-2025 | [`pdf/institution-rendering/nas-apiary-recovery-2025-hwpx-2020.pdf`](../../../pdf/institution-rendering/nas-apiary-recovery-2025-hwpx-2020.pdf) | `7f44789423881240c16e78ba144fd73b3c326d14d727346ada2b9f703ba97ffb` | 포함 |
| nias-dairy-farm-visit-2025 | [`tests/fixtures/institution-rendering/nias-dairy-farm-visit-2025.hwpx`](../../../tests/fixtures/institution-rendering/nias-dairy-farm-visit-2025.hwpx) | `eae9f771e6408450f0629dc51e7769ba57e2ce6b19683b8fd7c7d32439bb6ab8` | 포함 |
| nias-dairy-farm-visit-2025 | [`pdf/institution-rendering/nias-dairy-farm-visit-2025-hwpx-2020.pdf`](../../../pdf/institution-rendering/nias-dairy-farm-visit-2025-hwpx-2020.pdf) | `e6e64e2de6af520303bda3f6eabc39900c9e27623ac671036a5f7e177b31bd92` | 포함 |
| nias-flood-response-2025 | [`tests/fixtures/institution-rendering/nias-flood-response-2025.hwpx`](../../../tests/fixtures/institution-rendering/nias-flood-response-2025.hwpx) | `d07eaf983807f4159fe98bd0a9d26fd3be235c04d64543cd30069a6347541142` | 포함 |
| nias-flood-response-2025 | [`pdf/institution-rendering/nias-flood-response-2025-hwpx-2020.pdf`](../../../pdf/institution-rendering/nias-flood-response-2025-hwpx-2020.pdf) | `ff26fc1bb23eff630628bd90db8964754cd1b1ddcd050e5517156082223d38f7` | 포함 |
| nics-young-farmers-2026 | [`tests/fixtures/institution-rendering/nics-young-farmers-2026.hwpx`](../../../tests/fixtures/institution-rendering/nics-young-farmers-2026.hwpx) | `a23f38f0ae4b78d7d639ac2fd67e433fad55281cccd8cac14c6a5a41dc7592de` | 포함 |
| nics-young-farmers-2026 | [`pdf/institution-rendering/nics-young-farmers-2026-hwpx-2020.pdf`](../../../pdf/institution-rendering/nics-young-farmers-2026-hwpx-2020.pdf) | `25424f6248b1f903d2ba53e83e527c78463a16dd9739c9a9c2611fb6bade689c` | 포함 |
| pile-delimiter-controls-18pt | [`tests/fixtures/issue7642/pile-delimiter-controls-18pt.hwpx`](../../../tests/fixtures/issue7642/pile-delimiter-controls-18pt.hwpx) | `e222d0ec74dc7988f5c4d71c26b8e99f402934255cbbf847d3cc29f68f554cc3` | 포함 |
| pile-delimiter-controls-18pt | [`pdf/issue7642-equation-print/pile-delimiter-controls-18pt-2024.pdf`](../../../pdf/issue7642-equation-print/pile-delimiter-controls-18pt-2024.pdf) | `89fb2104d8d6dc16bdbaa3a3513d8e2e4db6522cd199899d5565d4c8ad949c3b` | 포함 |
| pile-delimiter-controls-9pt | [`tests/fixtures/issue7642/pile-delimiter-controls-9pt.hwpx`](../../../tests/fixtures/issue7642/pile-delimiter-controls-9pt.hwpx) | `ab24bba0017e5c3189b813f58705ce8c4059e914d3351de01aa355aec14f317d` | 포함 |
| pile-delimiter-controls-9pt | [`pdf/issue7642-equation-print/pile-delimiter-controls-9pt-2024.pdf`](../../../pdf/issue7642-equation-print/pile-delimiter-controls-9pt-2024.pdf) | `4ca2bc4b41f92af8300859ae448cdbbf12eef31ad9e5d1c7c3f90363f2df700e` | 포함 |
| regional-bullets-source-host | [`tests/fixtures/institution-rendering/regional-bullets-source-host.hwpx`](../../../tests/fixtures/institution-rendering/regional-bullets-source-host.hwpx) | `e3c774a09805a0501c6a44b60ec81e2cbab8455ae31e72ff4672394cdf0c0917` | 포함 |
| regional-bullets-source-host | [`pdf/institution-rendering/regional-bullets-source-host-hwpx-2020.pdf`](../../../pdf/institution-rendering/regional-bullets-source-host-hwpx-2020.pdf) | `c0a3aff39dd55002718e5863cee9143e7b796fd12320a4dc1b51b6d06dae6e00` | 포함 |
| school-software-law | [`tests/fixtures/institution-rendering/school-software-law.hwpx`](../../../tests/fixtures/institution-rendering/school-software-law.hwpx) | `0f1777b1c926274e77b6bb1667b3bc33d758b4611c276272f381fd2101122a3e` | 포함 |
| school-software-law | [`pdf/institution-rendering/school-software-law-hwpx-2020.pdf`](../../../pdf/institution-rendering/school-software-law-hwpx-2020.pdf) | `f3ad61b48546d7c91709bac7af7d3135b5588c578351de54627a451d4456617f` | 포함 |
| slots | [`mydocs/pr/assets/issue_10077/legacy-hy/legacy-hy-slots.hwpx`](../../../mydocs/pr/assets/issue_10077/legacy-hy/legacy-hy-slots.hwpx) | `de4575ebbaf949e5d5fb766fc240e031de331396ef2ca3247e21a53afd92d0bc` | 포함 |
| slots | [`mydocs/pr/assets/issue_10077/legacy-hy/legacy-hy-slots-2020.pdf`](../../../mydocs/pr/assets/issue_10077/legacy-hy/legacy-hy-slots-2020.pdf) | `4c21a87e515ac39c10526b3205d4d83c6ac61112443307316bef44613b119ee5` | 포함 |
| 보조 #2809 | [`samples/issues/2809/jubo_20260104.hwp`](../../../samples/issues/2809/jubo_20260104.hwp) | `3fb2e25a8bd57ec8f2c8b2754613e3e69ace831d441a63f601f6dbea8e79d3ac` | 포함 |
| 보조 #2809 | [`pdf/issue-2809-jubo_20260104-2020.pdf`](../../../pdf/issue-2809-jubo_20260104-2020.pdf) | `70adb2d6ad924280395d0585866f768c41088668018538e22b96304865114831` | 포함 |
| 보조 #8480 | [`samples/issue8480/prism-1351000-202000035.hwp`](../../../samples/issue8480/prism-1351000-202000035.hwp) | `2ca30e89d48a9cc93d5d4422d05ab459219cf6ef4153fc220f979183ba0508d0` | 포함 |
| 보조 #8480 | [`pdf/issue8480/prism-1351000-202000035-2024.pdf`](../../../pdf/issue8480/prism-1351000-202000035-2024.pdf) | `bbe9e1f7f5f084e65fcb38f735cf15cd0cb7995678ec2fcaee64bc5d993498ed` | 포함 |

</details>


## 조판 원칙 준수 검토

| 검토 항목 | 검토 후보에서 검토 근거 | 판정 |
|---|---|---|
| 제출 전 로컬 검증과 PR 상태 | 원 PR 상태·고정 SHA, 로컬 명령·환경·종료 코드 | 충족 |
| 기존 이슈·해결 PR의 선행 분석 | #7642·#11193·#8480·#2809 | 충족 |
| 구현 근거와 일반성 | 그림 캐시와 힌팅 적용 경계, 직립·기울임 대조 | 충족 |
| 측정·배치 일관성 | 글꼴 슬롯·advance와 실제 글리프 | 충족 |
| 리베이스 반영 PR의 기능 보존 | 새 기준판과 후보의 기능·출력 및 반영 PR별 영향 | 충족 |
| 최종 출력 소비 계약 | Native Skia·직접 PDF·WASM과 Linux 전용 분기 | 충족 |
| 분할·이어받기 계약 | 수식 프레임 변경이 분할에 주는 영향 여부 | 충족 |
| 줄 소속과 점유 높이 | 한글·수식 기준선과 기호 원점 | 충족 |
| 사례와 증거의 독립성 | 등호 3조건과 원 글꼴 공급·미공급, 17쪽 보조 대조 | 충족 |
| 기준값 변경 | baseline·golden·허용치 diff 또는 변경 없음 | 충족 |
| 회귀 추가·변경의 선행 조건 | 검사 추가 전 양 경로 측정과 판독, 수정 전 실패·수정 후 통과 | 충족 |
| 90% 통과 후 확대 판독 | 빼기 윤곽·β·PILE, 농업 198쪽과 스포츠 34·47·51쪽 | 충족 |
| 주장과 검증 범위 | 원 주장별 직접 근거, 남은 차이와 제외 범위 | 충족 |

## 시각 증적과 남은 차이

| 문서 | 경로 | 쪽 | 후보 | 대조 |
|---|---|---:|---:|---|
| slots | native | 1 | 99.39% | [나란히](../assets/open_20261231/10962/slots-native-001-review.png) · [겹침](../assets/open_20261231/10962/slots-native-001-overlay.png) |
| pile-delimiter-controls-9pt | native | 1 | 99.43% | [나란히](../assets/open_20261231/10962/pile-delimiter-controls-9pt-native-001-review.png) · [겹침](../assets/open_20261231/10962/pile-delimiter-controls-9pt-native-001-overlay.png) |
| pile-delimiter-controls-18pt | native | 1 | 98.18% | [나란히](../assets/open_20261231/10962/pile-delimiter-controls-18pt-native-001-review.png) · [겹침](../assets/open_20261231/10962/pile-delimiter-controls-18pt-native-001-overlay.png) |
| nias-dairy-farm-visit-2025 | native | 3 | 98.63% | [나란히](../assets/open_20261231/10962/nias-dairy-farm-visit-2025-native-003-review.png) · [겹침](../assets/open_20261231/10962/nias-dairy-farm-visit-2025-native-003-overlay.png) |
| slots | wasm | 1 | 98.11% | [나란히](../assets/open_20261231/10962/slots-wasm-001-review.png) · [겹침](../assets/open_20261231/10962/slots-wasm-001-overlay.png) |
| commands | wasm | 1 | 98.85% | [나란히](../assets/open_20261231/10962/commands-wasm-001-review.png) · [겹침](../assets/open_20261231/10962/commands-wasm-001-overlay.png) |
| pile-delimiter-controls-9pt | wasm | 1 | 99.37% | [나란히](../assets/open_20261231/10962/pile-delimiter-controls-9pt-wasm-001-review.png) · [겹침](../assets/open_20261231/10962/pile-delimiter-controls-9pt-wasm-001-overlay.png) |
| pile-delimiter-controls-18pt | wasm | 1 | 98.28% | [나란히](../assets/open_20261231/10962/pile-delimiter-controls-18pt-wasm-001-review.png) · [겹침](../assets/open_20261231/10962/pile-delimiter-controls-18pt-wasm-001-overlay.png) |
| school-software-law | wasm | 1 | 99.74% | [나란히](../assets/open_20261231/10962/school-software-law-wasm-001-review.png) · [겹침](../assets/open_20261231/10962/school-software-law-wasm-001-overlay.png) |
| nias-dairy-farm-visit-2025 | wasm | 3 | 98.63% | [나란히](../assets/open_20261231/10962/nias-dairy-farm-visit-2025-wasm-003-review.png) · [겹침](../assets/open_20261231/10962/nias-dairy-farm-visit-2025-wasm-003-overlay.png) |

### 검토한 항목과 판정 기준

- JPEG·투명 PNG의 반복, 색 효과, 쪽 전환과 편집 뒤 원점·잘림, 직접 PDF의 검색 문자와 출력 그림을 확인합니다. Linux Fontconfig와 macOS Skia 결과를 구분합니다.
- U+2212 글리프가 있을 때와 없을 때, 사설 코드, β, 농업직업교육 198쪽, PILE 9pt·18pt, `slots`의 공백·기호를 확대합니다. 글리프 수에 더해 닫힌 빼기 획과 전진 폭을 확인합니다.
- 별도 입력 #8480의 33쪽 차트와 45쪽 표, 주보 1~4쪽의 가운뎃점과 점선을 확인합니다. 제출 17쪽과 전 129쪽, 본 집계 12종 24쪽은 별도 표로 연결합니다.

- PDFium 96dpi, 2px 이웃 raw 실루엣의 두 자리 표시값을 기준으로 쪽별·경로별 98.00% 이상을 확인합니다. 원 PR보다 낮은 쪽은 차이의 크기와 관계없이 전후 값·원인·보정 내역과 다시 측정한 근거를 남깁니다. devel보다 2%p 넘게 하락한 쪽도 별도 표시합니다.

- 통합 담당자가 [정본 보호 기준](../../manual/verification/visual_verification_governance.md)과 후보를 쪽·경로별로 비교하고 미확인 입력과 하락 여부를 기록합니다. 점수와 별개로 실제 누락이나 잘못된 배치가 남았는지 확인합니다.

## Merge 후 contributor PR comment 계획

병합하면 검토한 원 head에 한국어 존댓말로 정식 COMMENT 리뷰를 남깁니다. 통합 PR, 병합 SHA와 CI URL, 보정 사유와 검사 결과, Visual Sweep 표와 병합 SHA로 고정한 이미지 및 남은 차이를 연결합니다. 게시 후 API로 본문과 표시 상태를 확인하고 개인·팀 리뷰 요청과 원 PR 상태를 정리합니다. 참조한 이슈는 일괄 종료하지 않습니다.

> 반복 그림을 다시 쓰는 조건과 직접 PDF에서 문자를 찾을 수 있는 조건을 구분해 주셔서 감사합니다. 첫 글꼴에 빼기 기호가 없고 다음 글꼴에만 있는 경우를 재현해, 사용할 수 있는 글리프를 먼저 찾도록 보완했습니다. 기호를 직접 그리는 경우에도 윤곽이 빠지면 검사에서 잡히도록 했습니다. 수식 속 한글과 그리스 이탤릭의 획도 구분했습니다. 등호 검사에 쓰던 글꼴이 문자 수집 상한을 넘어, 미등록·등호 없음·등호 있음 세 가지를 독립적으로 확인하도록 대조군을 바꿨습니다. 주보는 제출해 주신 첫 쪽에서 범위를 넓혀 살펴보다가 2쪽의 가운뎃점 간격 차이를 발견해 원본 글꼴의 폭을 유지하도록 고쳤습니다.

위 표의 문서, 경로, 쪽 및 수치와 일치하는 이미지 쌍을 병합 커밋에 고정해 연결합니다. 대표 비교는 slots 1쪽, pile-delimiter-controls-9pt 1쪽, pile-delimiter-controls-18pt 1쪽, nias-dairy-farm-visit-2025 3쪽, commands 1쪽, school-software-law 1쪽입니다.

작은 프라임의 보정은 [`cafec37dfc`](https://github.com/edwardkim/rhwp/commit/cafec37dfcc13e31e1951c28c0c5687dfd09f0fc)에 포함했습니다.
