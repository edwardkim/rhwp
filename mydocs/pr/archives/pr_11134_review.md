# PR #11134 리뷰 — 가로 반전 사각형 안의 머리말 읽기 방향

## 최종 판정

**승인**

가로로 뒤집힌 머리말 안의 글자를 읽는 방향과 본문 대조군을 확인했다. 원 PR 검토 판정과 통합 PR의 원격 CI는 별도로 확인한다.

## 접수 정보

| 항목 | 확인한 내용 |
| --- | --- |
| PR·작성자 | [#11134](https://github.com/edwardkim/rhwp/pull/11134) · seo-rii · devel. 기존 기여 이력이 있다. |
| 원 PR 검증 기준·제품 코드 | `61eb762bc342798ad39dec29cc2dc9d4987badc9` → `faf156e1069118e5a81ce9eee0ee5d752e83bfb2` |
| 원 head·규모 | `ab2c48bae2191f1c3354d1ca26d95fe5f457ba9e` · 2커밋 17파일, +364/−18 |
| 체리픽 순서 | `572a589fcc6d` → `911a86e7748d` |
| 접수와 이슈 | 일반 PR, MERGEABLE, 리뷰어 미지정 후 jangster77 지정. 원 PR은 [#11110](https://github.com/edwardkim/rhwp/issues/11110) 종료를 요청했다. |

[원 PR CI](https://github.com/edwardkim/rhwp/actions/runs/52478880655)에서 Native Skia가 성공했다. 접수 후 재조회한 원 head에 실패한 작업은 없었다. 통합 PR의 CI와 병합 조건은 별도 확인한다.

## 변경과 검토 범위

한국노동연구원 ‘2022년 전국노동조합 조직현황 분석’에서 기여자는 HWP·HWPX 8·10쪽의 오른쪽 머리말이 거울상으로 나오고 9쪽은 정상이라고 보고했다. 기여자는 수정 후 8·10쪽에서 글자가 읽히며 HWP 34쪽의 렌더 트리 해시가 그대로라고 확인했다. 통합 검토에서는 같은 변환을 넣은 공개 1쪽을 사용했다. 원보고서 34쪽은 독립 재실행하지 않았다.

가로 반전된 사각형의 좌표계가 자식 글상자에도 적용돼 글자까지 뒤집혔다. 원 변경은 공통 판정 `text_box_counter_transform`으로 일반 가로 글자만 들어 있는 글상자를 찾고, 보존형 페인트와 SVG 양쪽에서 글상자·클립에 반대 변환을 적용한다. 테두리와 그림의 원래 변환을 유지하고 회전·기울기·세로 반전·세로쓰기·복합 자식을 제외한다. 이 범위가 좁고 본문 대조군도 유지돼 원 변경을 채택할 근거가 있다. 별도 제품 코드 보정은 하지 않았다.

- `export-pdf --backend direct --compat 2022 --profile print`의 1쪽을 96 DPI로 열고 `pdftotext` 결과를 대조했다. 기준판의 거울상은 `321 REDAEH THGIR`로 추출됐다. C1·C2에서 `RIGHT HEADER 123`으로 돌아왔고 `BODY LTR CONTROL`은 세 실행 모두 그대로였다.
- `export-svg`의 해당 사각형에서 `matrix(-1 -0 -0 1 1226.32 0)`이 기준판에는 한 번, C1·C2에는 두 번 나타났다. C1의 Native·WASM과 직접 PDF를 한컴 인쇄와 나란히 확인했다. 오른쪽 머리말이 왼쪽에서 오른쪽으로 읽히고 왼쪽 본문은 같은 줄에 남았다.
- 기여자가 제시한 [CanvasKit software 기준](../assets/issue_11110/canvaskit/baseline-p001.png)과 [후보](../assets/issue_11110/canvaskit/candidate-p001.png)는 원 PR의 별도 증거다. 통합 후보의 [실제 Studio 실행 기록](../assets/integration_11130_11146_20261229/studio.json)에 요청 및 실제 사용한 경로를 구분했다.

## 전쪽 시각 검증

- [canonical-header-plain.hwpx](../../../mydocs/pr/assets/issue_11110/canonical-header-plain.hwpx) SHA-256 `1feafb9f86bf9bb918b7a6a125316dcd75371057c78b51c98d89889f6b4eb84f`
- [canonical-header-plain-2020.pdf](../../../mydocs/pr/assets/issue_11110/canonical-header-plain-2020.pdf) SHA-256 `fc22a6ccd33129f9cb60a25cb8c0d60b56a41730b3db7ffd15d97edddbcb751a`
- 위 두 파일은 검토 트리에 포함됐다. [원 PR의 비교 기록](../assets/issue_11110/comparison.json)과 파일 해시를 대조했다. PDF는 `pdfinfo` 기준 Hwp 2020 11.0.0.9172, Hancom PDF 1.3.0.550, 1쪽이다.
- Print, 조판 세대 2022, 96 DPI, 2px 이웃의 raw 실루엣(%)을 썼다. 각 쪽은 같은 번호끼리 대응한다. 쪽별 JSON에서 raw 열을 두 자리로 기록했다. 같은 Mac에서 글꼴 30개를 지정하고 `scripts/visual_sweep.py --file-target canonical-header-plain <HWPX> <PDF> --compat 2022 --dpi 96 --page-workers 2 --embed-fonts=full`에 Native의 `--rhwp-bin`, WASM의 `--wasm-pkg`를 버전별로 고정했다. WASM은 로컬 `--no-opt` 빌드다.
- 통합 기준은 `7acbe9e8bfa7bffbaae3a022d18a38016ab0e3b1`, C1은 원 PR들을 체리픽한 `7f5733bd4d931564ec60ea7857ce62196c42d9e3`의 제품 코드다. C2는 C1에 후속 수정을 포함한 중간 빌드다. 빌드 시작 시 Rust 변경분의 SHA-256은 `8257163a3ab6aab7a341a14e46ee81c4d3feda2b5dddb1ceb8ba3e1fc7fb1352`다.

| 원 PR 1쪽 증거 | 제출 TSV | 나란히 보기 | 겹쳐 보기 |
| --- | --- | --- | --- |
| Native | [전쪽](../assets/issue_11110/native/silhouette.tsv) | [review](../assets/issue_11110/native/p001-review.png) | [overlay](../assets/issue_11110/native/p001-overlay.png) |
| WASM | [전쪽](../assets/issue_11110/wasm/silhouette.tsv) | [review](../assets/issue_11110/wasm/p001-review.png) | [overlay](../assets/issue_11110/wasm/p001-overlay.png) |

## 통합 검증

기준판 `7acbe9e8bf`와 통합 후보 `f03abe846985e78789bd5e01d53982329dcc611f`를 비교했다. [검사별 결과](../assets/integration_11130_11146_20261229/README.md)에서 실제 실행한 경로와 범위를 확인할 수 있다.

[쪽별 결과](../assets/integration_11130_11146_20261229/claims.tsv) · [원본과 한컴 인쇄본, 글꼴 공급 해시](../assets/integration_11130_11146_20261229/inputs.json) · [검토 그림 목록](../assets/integration_11130_11146_20261229/panels.tsv) · [보호문서 대조](../assets/integration_11130_11146_20261229/protected.tsv)

| 경로 | 쪽수 | 최저 일치율 | 확인 쪽 | 통합 기준 | 통합 후보 | 그림 |
| --- | ---: | --- | ---: | ---: | ---: | --- |
| [Native Skia](../assets/integration_11130_11146_20261229/images/native/canonical-header-plain/silhouette.tsv) | 1 | 1쪽 100.00% | 1 | 57.70% | 100.00% | [나란히](../assets/integration_11130_11146_20261229/images/native/canonical-header-plain/review_001.png) · [겹쳐서](../assets/integration_11130_11146_20261229/images/native/canonical-header-plain/overlay_001.png) |
| [fresh WASM Canvas2D](../assets/integration_11130_11146_20261229/images/wasm/canonical-header-plain/silhouette.tsv) | 1 | 1쪽 100.00% | 1 | 57.65% | 100.00% | [나란히](../assets/integration_11130_11146_20261229/images/wasm/canonical-header-plain/review_001.png) · [겹쳐서](../assets/integration_11130_11146_20261229/images/wasm/canonical-header-plain/overlay_001.png) |

## 공통 조판 원칙

| 검토 항목 | 판정 | 근거 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 충족 | 일반 PR. 위 head와 접수 이력 및 [통합 검증 기록](../assets/integration_11130_11146_20261229/README.md)을 대조했다. |
| 기존 이슈·해결 PR의 선행 분석 | 충족 | 위 접수 정보의 원 PR, 관련 이슈, 기준판·후보 관찰을 대조했다. |
| 구현 근거와 일반성 | 충족 | 텍스트만 있는 단순 수평 글상자에서만 좌표계를 되돌려 원래의 도형 반전을 보존한다. |
| 측정·배치 일관성 | 충족 | 텍스트와 클립에 같은 변환을 적용한다. 직접 PDF의 글자 추출과 SVG 행렬로 확인했다. |
| 리베이스 반영 PR의 기능 보존 | 비해당 | 이 변경은 해당 경로를 수정하지 않는다. |
| 최종 출력 소비 계약 | 충족 | [실행 경로](../assets/integration_11130_11146_20261229/studio.json)와 아래 출력별 검증을 분리했다. |
| 분할·이어받기 계약 | 비해당 | 이 변경은 해당 경로를 수정하지 않는다. |
| 줄 소속과 점유 높이 | 비해당 | 이 변경은 해당 경로를 수정하지 않는다. |
| 사례와 증거의 독립성 | 충족 | [입력 해시](../assets/integration_11130_11146_20261229/inputs.json)와 한컴 인쇄본을 사용했다. |
| 기준값 변경 | 비해당 | 공식 하한과 허용치를 유지했다. |
| 회귀 추가·변경의 선행 조건 | 충족 | 위 기준판의 실패와 대조한 검사 묶음은 `header_paper_shape_frame_origin`다. |
| 90% 통과 후 확대 판독 | 충족 | 오른쪽 머리말의 글자 순서, 본문 방향과 그림 반전을 구별했다. |
| 주장과 검증 범위 | 충족 | 가로로 뒤집힌 머리말 안의 글자를 읽는 방향과 본문 대조군을 확인했다. |

## 범위와 병합 후 처리

최종 `header_paper_shape_frame_origin` 회귀에서 머리말 읽기 방향과 그림 반전 유지를 확인했다. 혼합 자식·세로쓰기·회전 사각형으로 해결 범위를 확장하지 않는다.

병합 후 원 head에 추가 변경이 없는지 확인하고 기여자에게 병합 커밋, CI, 같은 커밋에 고정한 비교표와 review·overlay를 연결해 확인한 범위와 남은 차이를 설명한다. 원 PR과 #11110의 종료 여부는 각각 확인한다.

## Merge 후 contributor PR comment 계획

[Visual Sweep 게시 기준](../../manual/verification/visual_sweep_guide.md#github-merge-comment)에 따라 canonical-header-plain 1쪽을 대상으로 Native·fresh WASM의 [쪽별 값](../assets/integration_11130_11146_20261229/claims.tsv)과 [원본 검토 그림 및 수치](../assets/integration_11130_11146_20261229/panel-metrics.tsv)를 제시한다. 이 문서의 원 PR 성과와 보정 여부를 먼저 설명한다. 통합 PR, 병합 SHA, CI와 함께 실루엣·픽셀 일치율·시각 정확도 근사값, 98% 미만 쪽수와 육안 판정을 적는다.

병합 SHA로 고정한 review와 overlay의 바이트와 표시를 확인한다. 지정 리뷰어가 원 PR에 Comment 리뷰로 게시하고 API와 화면에서 본문과 이미지를 다시 확인한다.

## 통합 PR 검사

[통합 PR #11159](https://github.com/edwardkim/rhwp/pull/11159)의 [코드와 검토 기록](https://github.com/edwardkim/rhwp/commit/bbcba8899502151888f206b2edb948b90fc955b5)에서 성공 35건, 건너뜀 7건, 중립 0건을 확인했다. [CI 실행 범위 판정](https://github.com/edwardkim/rhwp/actions/runs/52574326233)도 성공했다. [전체 검토 기록](pr_11159_review.md)에 개별 실행과 병합 후 처리 범위를 기록했다.
