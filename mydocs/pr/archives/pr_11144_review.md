# PR #11144 리뷰 — 글자 겹치기 첫 글자의 HWP 왕복 보존

## 최종 판정

**승인**

안쪽 글자 자체가 네모인 경우에도 HWP로 반복 저장할 때 문자가 보존됐다. 원 PR 검토 판정과 통합 PR의 원격 CI는 별도로 확인한다.

## 접수 정보

| 항목 | 확인한 내용 |
| --- | --- |
| PR·작성자 | [#11144](https://github.com/edwardkim/rhwp/pull/11144) · seo-rii · devel. 기존 기여 이력이 있다. |
| 원 PR 검증 기준·제품 코드 | `00760157ba0ecaeef5ccdbd3857438ebd6e03cfe` → `9cdffc15431cea76fe4f676933be68a0993e4162` |
| 원 head·규모 | `330a72be839f7729c3f991bd89a9fda5e0f3ab86` · 3커밋 40파일, +770/−9 |
| 체리픽 순서 | `99dd1cd6412f` → `2bd335f7c2a4` → `865a2368d19b` |
| 접수와 이슈 | 일반 PR, MERGEABLE, 리뷰어 미지정 후 jangster77 지정. 원 PR은 [#11111](https://github.com/edwardkim/rhwp/issues/11111) 종료를 요청했다. |

[원 PR CI](https://github.com/edwardkim/rhwp/actions/runs/52512436842)에서 Native Skia가 성공했다. 접수 후 재조회한 원 head에 실패한 작업은 없었다. 통합 PR의 CI와 병합 조건은 별도 확인한다.

## 변경과 검토 범위

사각 테두리 안에 문자 `□1`을 넣으면 한컴의 HWP 저장 배열은 `[□, □, 1]`이다. 첫 번째 네모는 테두리 표지이고 두 번째가 사용자가 입력한 글자다. 기존 코드는 두 값이 같을 때 저장 표지를 생략했고 다시 읽는 쪽이 첫 글자를 표지로 소비했다. 두 네모는 화면에서 겹치므로 일치율 100%로 이 손실을 발견할 수 없다.

원 변경은 HWPX·편집 API의 안쪽 내용 앞에 표지를 붙이고 렌더러가 HWP 원문 배열(`hwp_wire_chars`)에서만 실제 표지를 건너뛰도록 했다. 원문 HWP의 이중 삽입과 HWPX의 첫 글자 탈락을 함께 피한다. 기여자는 한컴 저장본 테두리 13종을 대조했다. 통합 검토에서는 다음 다섯 경로를 독립 실행했다. 원 변경에 별도 제품 코드 보정은 하지 않았다.

| 입력 | 기준판에서 HWP 저장 후 | C1·C2에서 HWP 두 번 저장 후 |
| --- | --- | --- |
| 공개 `square-one.hwpx` | `1` | `□1` |
| Native CLI `convert`로 먼저 만든 HWP | `1` | `□1` |
| 같은 문서의 앞에 `◯1` 삽입 | `1`, `1` | `◯1`, `□1` |
| 같은 문서의 앞에 `□1` 삽입 | `1`, `1` | `□1`, `□1` |
| 일반 숫자 `1`을 앞에 삽입 | `1`, `1` | `1`, `□1` |

WASM `getComposeControl`로 열기 직후와 HWPX → HWP → HWP → HWPX 각 저장·재열기 직후의 안쪽 문자를 읽었다. 최종 `Contents/section0.xml`의 `composeText`도 같은 결과였다. C1의 Native·WASM 및 한컴 인쇄에서 A와 B 사이 네모와 숫자 1이 한 자리에 겹쳐 보이고 본문 배치는 유지됐다.

## 전쪽 시각 검증

- [square-one.hwpx](../../../mydocs/pr/assets/issue_11111/square-one.hwpx) SHA-256 `f2a88a3424f4e31e250322047024e49759704ea70dcd121f0883c266004f9785`
- [square-one-2020.pdf](../../../mydocs/pr/assets/issue_11111/square-one-2020.pdf) SHA-256 `45ef2de18a0700d98dc74955b0d8a1732479e35269f343a27c3aea0e344984a0`
- 위 두 파일은 검토 트리에 포함됐다. [원 PR의 비교 기록](../assets/issue_11111/comparison.json)과 파일 해시를 대조했다. PDF는 `pdfinfo` 기준 Hwp 2020 11.0.0.9172, Hancom PDF 1.3.0.550, 1쪽이다.
- Print, 조판 세대 2022, 96 DPI, 2px 이웃의 raw 실루엣(%)을 썼다. 각 쪽은 같은 번호끼리 대응한다. 쪽별 JSON에서 raw 열을 두 자리로 기록했다. 같은 Mac에서 글꼴 30개를 지정하고 `scripts/visual_sweep.py --file-target square-one <HWPX> <PDF> --compat 2022 --dpi 96 --page-workers 2 --embed-fonts=full`에 Native의 `--rhwp-bin`, WASM의 `--wasm-pkg`를 버전별로 고정했다. WASM은 로컬 `--no-opt` 빌드다.
- 통합 기준은 `7acbe9e8bfa7bffbaae3a022d18a38016ab0e3b1`, C1은 원 PR들을 체리픽한 `7f5733bd4d931564ec60ea7857ce62196c42d9e3`의 제품 코드다. C2는 C1에 후속 수정을 포함한 중간 빌드다. 빌드 시작 시 Rust 변경분의 SHA-256은 `8257163a3ab6aab7a341a14e46ee81c4d3feda2b5dddb1ceb8ba3e1fc7fb1352`다.

| 원 PR 1쪽 증거 | 제출 TSV | 나란히 보기 | 겹쳐 보기 |
| --- | --- | --- | --- |
| Native | [전쪽](../assets/issue_11111/native/silhouette.tsv) | [review](../assets/issue_11111/native/p001-review.png) | [overlay](../assets/issue_11111/native/p001-overlay.png) |
| WASM | [전쪽](../assets/issue_11111/wasm/silhouette.tsv) | [review](../assets/issue_11111/wasm/p001-review.png) | [overlay](../assets/issue_11111/wasm/p001-overlay.png) |

## 통합 검증

기준판 `7acbe9e8bf`와 통합 후보 `f03abe846985e78789bd5e01d53982329dcc611f`를 비교했다. [검사별 결과](../assets/integration_11130_11146_20261229/README.md)에서 실제 실행한 경로와 범위를 확인할 수 있다.

[쪽별 결과](../assets/integration_11130_11146_20261229/claims.tsv) · [원본과 한컴 인쇄본, 글꼴 공급 해시](../assets/integration_11130_11146_20261229/inputs.json) · [검토 그림 목록](../assets/integration_11130_11146_20261229/panels.tsv) · [보호문서 대조](../assets/integration_11130_11146_20261229/protected.tsv)

| 경로 | 쪽수 | 최저 일치율 | 확인 쪽 | 통합 기준 | 통합 후보 | 그림 |
| --- | ---: | --- | ---: | ---: | ---: | --- |
| [Native Skia](../assets/integration_11130_11146_20261229/images/native/square-one/silhouette.tsv) | 1 | 1쪽 100.00% | 1 | 100.00% | 100.00% | [나란히](../assets/integration_11130_11146_20261229/images/native/square-one/review_001.png) · [겹쳐서](../assets/integration_11130_11146_20261229/images/native/square-one/overlay_001.png) |
| [fresh WASM Canvas2D](../assets/integration_11130_11146_20261229/images/wasm/square-one/silhouette.tsv) | 1 | 1쪽 100.00% | 1 | 100.00% | 100.00% | [나란히](../assets/integration_11130_11146_20261229/images/wasm/square-one/review_001.png) · [겹쳐서](../assets/integration_11130_11146_20261229/images/wasm/square-one/overlay_001.png) |

## 공통 조판 원칙

| 검토 항목 | 판정 | 근거 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 충족 | 일반 PR. 위 head와 접수 이력 및 [통합 검증 기록](../assets/integration_11130_11146_20261229/README.md)을 대조했다. |
| 기존 이슈·해결 PR의 선행 분석 | 충족 | 위 접수 정보의 원 PR, 관련 이슈, 기준판·후보 관찰을 대조했다. |
| 구현 근거와 일반성 | 충족 | 원문 글자 배열에서 겹침용 표지만 건너뛰고 편집 API가 받은 첫 글자를 유지한다. |
| 측정·배치 일관성 | 충족 | 렌더 트리의 겹친 글자와 HWPX 내부 문자열을 각각 검사했다. |
| 리베이스 반영 PR의 기능 보존 | 비해당 | 이 변경은 해당 경로를 수정하지 않는다. |
| 최종 출력 소비 계약 | 충족 | [실행 경로](../assets/integration_11130_11146_20261229/studio.json)와 아래 출력별 검증을 분리했다. |
| 분할·이어받기 계약 | 비해당 | 이 변경은 해당 경로를 수정하지 않는다. |
| 줄 소속과 점유 높이 | 비해당 | 이 변경은 해당 경로를 수정하지 않는다. |
| 사례와 증거의 독립성 | 충족 | [입력 해시](../assets/integration_11130_11146_20261229/inputs.json)와 한컴 인쇄본을 사용했다. |
| 기준값 변경 | 비해당 | 공식 하한과 허용치를 유지했다. |
| 회귀 추가·변경의 선행 조건 | 충족 | 위 기준판의 실패와 대조한 검사 묶음은 `compose_controls_insert`다. |
| 90% 통과 후 확대 판독 | 충족 | 겹친 모양이 같아 보이는 경우에도 안쪽 문자와 XML의 값을 읽었다. |
| 주장과 검증 범위 | 충족 | 안쪽 글자 자체가 네모인 경우에도 HWP로 반복 저장할 때 문자가 보존됐다. |

## 범위와 병합 후 처리

통합 후보에서도 `compose_controls_insert::char_overlap_keeps_a_literal_leading_border_glyph`와 실제 재열기를 함께 확인했다. 기여자가 공개한 [편람](../assets/issue_11111/protection/handbook/silhouette.tsv)과 공통 검사만으로 통합본의 보호 판정을 대신하지 않는다.

병합 후 원 head에 추가 변경이 없는지 확인하고 기여자에게 병합 커밋, CI, 같은 커밋에 고정한 비교표와 review·overlay를 연결해 확인한 범위와 남은 차이를 설명한다. 원 PR과 #11111의 종료 여부는 각각 확인한다.

## Merge 후 contributor PR comment 계획

[Visual Sweep 게시 기준](../../manual/verification/visual_sweep_guide.md#github-merge-comment)에 따라 square-one 1쪽을 대상으로 Native·fresh WASM의 [쪽별 값](../assets/integration_11130_11146_20261229/claims.tsv)과 [원본 검토 그림 및 수치](../assets/integration_11130_11146_20261229/panel-metrics.tsv)를 제시한다. 이 문서의 원 PR 성과와 보정 여부를 먼저 설명한다. 통합 PR, 병합 SHA, CI와 함께 실루엣·픽셀 일치율·시각 정확도 근사값, 98% 미만 쪽수와 육안 판정을 적는다.

병합 SHA로 고정한 review와 overlay의 바이트와 표시를 확인한다. 지정 리뷰어가 원 PR에 Comment 리뷰로 게시하고 API와 화면에서 본문과 이미지를 다시 확인한다.

## 통합 PR 검사

[통합 PR #11159](https://github.com/edwardkim/rhwp/pull/11159)의 [코드와 검토 기록](https://github.com/edwardkim/rhwp/commit/bbcba8899502151888f206b2edb948b90fc955b5)에서 성공 35건, 건너뜀 7건, 중립 0건을 확인했다. [CI 실행 범위 판정](https://github.com/edwardkim/rhwp/actions/runs/52574326233)도 성공했다. [전체 검토 기록](pr_11159_review.md)에 개별 실행과 병합 후 처리 범위를 기록했다.
