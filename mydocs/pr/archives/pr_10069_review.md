# PR #10069 검토 — 정부 기관 공개 HWPX 7건 회귀 수록과 표 제목 기준선

## 최종 판정

**메인터너 보정 후 승인 — 치유농업 표 제목 기준선과 같은 환경의 전쪽 검증 완료.**

## 접수 정보

| 항목 | 확인값 |
| --- | --- |
| PR·작성자·base | [#10069](https://github.com/edwardkim/rhwp/pull/10069) · seo-rii · `devel` |
| 원 PR head | `4814e7b2e4dd1341939a31965f457559f38efd5b` |
| 제출 증적 생성 코드 | `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e` |
| 같은 환경에 고정한 devel | `4b1fd7c080c90345c9d8de64bc00a434eb50f53c` |
| 메인터너 보정과 렌더러 재측정 | `aff1bd75091aeafc91b7952a9f30e031abfc51a7` |
| 관계형 회귀 | [위쪽 정렬 표 제목 기준선](../../../tests/cases/stored_top_aligned_cell_baseline.rs) |

## 원 PR의 변경

공개 HWPX 7건과 독립 데스크톱 한컴 2020 `Hancom PDF` Print 기준을 추가한다.
한컴 2020 `11.0.0.9172`, `Hancom PDF 1.3.0.550`으로 기록된 1-up 출력 99쪽을 입력과
대조했다. 원 PR의 기관별 출처·글꼴 환경 기록·Print 영수증을 수록한 디렉터리를 연결했다.
[입력과 출처](../assets/government-render-fixtures-batch-2) ·
[입력·PDF 해시와 측정값](../assets/integration_20261208_gtk_canvas_ci/10069/comparison.json)

## 메인터너 보정

치유농업 시행계획 34쪽 표의 제8·9번 제목이 Print보다 3.53px·3.65px 위에 있었다.
원 PR 증적 생성 코드, 고정 devel, 보정 전 후보에서 같은 Mac과 같은 공급 조건으로 재출력한 원시 PNG가
99쪽 모두 일치해 통합 전부터 존재한 차이임을 확인했다.
해당 위쪽 정렬 셀에는 저장 정렬점 0이 있고, 맑은 고딕 굵은체의 원본 어센트를 적용할 때
글자 기준선의 차이가 0.31px·0.20px로 줄었다.
정상 저장 기준선이 있는 인접 줄도 회귀 검사로 보호한다.
[원인과 범위](../assets/integration_20261208_gtk_canvas_ci/10069/p034-baseline-cause.md) ·
[기준선 실측값](../assets/integration_20261208_gtk_canvas_ci/10069/baselines.json)

## 같은 환경의 전쪽 비교

원 PR 증적 생성 코드·devel·최종 후보를 같은 Mac에서 동일 입력·Print PDF·compat 2022·
96 DPI로 대조했다. WASM에 문서가 사용하는 글꼴 후보를 동일하게 공급한 fresh 빌드를 사용했다.

| 경로 | 전체 | 원 PR 제출표보다 낮은 쪽 | 같은 Mac에서 재출력한 원 PR·devel보다 낮은 쪽 | 같은 조건의 PNG 일치 | 34쪽 보정 전 → 보정 후 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Native | 99 | 6 | 0 | 98 | 99.11% → 99.99% |
| fresh WASM | 99 | 17 | 0 | 98 | 99.15% → 99.99% |

제출표와 다른 값은 원 PR 렌더러도 같은 Mac에서 재현했다. 보정 후 바뀐 34쪽의 픽셀은
두 제목에 집중됐다. 앞뒤 33·35쪽은 양쪽 출력의 PNG가 각각 보정 전과 같다.
전쪽 최저값은 33쪽의 Native 93.87%, WASM 93.83%다. 이 쪽의 표 안 글머리·글자 간격 차이는
원 PR·devel의 동일 출력에 남아 있다. 34쪽의 보정과 그 쪽의 회귀 자격은 별도로 판정했다.
[Native 전쪽 TSV](../assets/integration_20261208_gtk_canvas_ci/10069/native-comparison.tsv) ·
[fresh WASM 전쪽 TSV](../assets/integration_20261208_gtk_canvas_ci/10069/wasm-comparison.tsv)

| 판독 쪽 | 경로 | Raw | 한컴 PDF PNG | Review | Overlay |
| --- | --- | --- | --- | --- | --- |
| 34쪽 | Native | [Raw PNG](../assets/integration_20261208_gtk_canvas_ci/10069/native/pages/rda-care-farming-plan-2023/rhwp_034.png) | [PDF PNG](../assets/integration_20261208_gtk_canvas_ci/10069/native/pages/rda-care-farming-plan-2023/pdf_034.png) | [review](../assets/integration_20261208_gtk_canvas_ci/10069/native/pages/rda-care-farming-plan-2023/review_034.png) | [overlay](../assets/integration_20261208_gtk_canvas_ci/10069/native/pages/rda-care-farming-plan-2023/overlay_034.png) |
| 34쪽 | fresh WASM | [Raw PNG](../assets/integration_20261208_gtk_canvas_ci/10069/wasm/pages/rda-care-farming-plan-2023/rhwp_034.png) | [PDF PNG](../assets/integration_20261208_gtk_canvas_ci/10069/wasm/pages/rda-care-farming-plan-2023/pdf_034.png) | [review](../assets/integration_20261208_gtk_canvas_ci/10069/wasm/pages/rda-care-farming-plan-2023/review_034.png) | [overlay](../assets/integration_20261208_gtk_canvas_ci/10069/wasm/pages/rda-care-farming-plan-2023/overlay_034.png) |

## 통합 회귀와 보호 검증

- 최소 글꼴 환경 전체 회귀 14,817건 통과, 0건 실패, 45건 건너뜀.
- 정본 보호 24개 문서 Native·fresh WASM 5,264쪽에서 하락·누락 0쪽.
- [기여자 공통 보호 검사](../assets/integration_20261208_gtk_canvas_ci/10069/contributor-gate.json) 8건 통과.
- [정본 검증 전쪽 TSV](../assets/integration_20261208_gtk_canvas_ci/protected/protected-candidate.tsv)와
  [검증 조건](../assets/integration_20261208_gtk_canvas_ci/protected/protected-validation.json)을 보존했다.

## Merge 후 contributor PR comment 계획

정부 기관 공개 원본과 한컴 2020의 Hancom PDF Print 기준을 등록해 주셔서 감사합니다.
같은 Mac에서 원 증적 생성 코드와 최신 devel을 포함해 Native·fresh WASM으로 각각 99쪽을 비교했습니다.
치유농업 시행계획 34쪽의 8·9번 제목은 원본 글꼴 어센트로 기준선을 맞춰 양쪽 모두 99.99%가 됐습니다.
다른 98쪽의 PNG는 각각 같은 환경에서 출력한 원 PR과 일치했습니다.
원 제출표, 같은 환경에서 재출력한 표, 보정 후 표는 모두 확인할 수 있도록 함께 보존했습니다.
병합 커밋의 34쪽 review와 overlay를 첨부합니다.

## 병합 후 원 PR의 시각 증적

동일 환경의 최종 전쪽 산출물에서 7개 문서의 Native·fresh WASM 대표 쪽을 확인했다.
[쪽별 RAW·PDF 해시와 review·overlay 목록](../assets/integration_20261208_gtk_canvas_ci/10069/comment-evidence.json)을 사용해 종료 리뷰를 게시한다.
