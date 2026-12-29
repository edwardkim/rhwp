# PR #11128 검토 — 보도자료 연락처 아래 로고

## 최종 판정

**승인.** [통합 PR #11142](https://github.com/edwardkim/rhwp/pull/11142)의 `a29f1c0539611a7a7c74bf53cab747a3328a5404`에서 [CI](https://github.com/edwardkim/rhwp/actions/runs/52514687371)와 필수 상태 검사를 통과해 devel에 반영했다. [병합 커밋 `606626851756b4d3aac897d85ec118608d93315c`](https://github.com/edwardkim/rhwp/commit/606626851756b4d3aac897d85ec118608d93315c) · [통합 검토](pr_11142_review.md)

## 접수 정보

| 번호 | 작성자 | 대상 | 원 PR의 파일 수 | 최종 로컬 검증 시 원 PR 상태 |
| --- | --- | --- | ---: | --- |
| [#11128](https://github.com/edwardkim/rhwp/pull/11128) | planet6897 | devel | 205 | CLEAN |

- PR 상태는 2026-12-29의 참고값이다. #11124·#11125는 원 PR에 충돌이 있어 선행 변경을 분리한 통합본에서 해결했다. #11133을 반영한 통합본의 병합 시뮬레이션은 충돌이 없었다.

- [원 PR #11128](https://github.com/edwardkim/rhwp/pull/11128) · planet6897 · 대상 `devel` · 검토자 jangster77
- 착수 시 일반 PR, 리뷰 요청 없음. 담당 지정 후 가져온 원 head `6b3017bca8e62ac547d9ecfc4370a6abdfe06baf`에서 2개 커밋을 적용했다. [대응표](../assets/integration_11117_11128_20261229/picked.tsv)의 마지막 적용 지점은 `4b7adcac779a5deb6bbd583c862e109f0396e9eb`이다.
- 기준 `00760157ba0ecaeef5ccdbd3857438ebd6e03cfe` · 통합 검증 코드 `56ff248701d05bdbc2c2b958cfc1c25feb8d7bfc`
- 관련 항목 [문서 112](https://github.com/planet6897/rhwp-issue-docs/issues/112) [문서 142](https://github.com/planet6897/rhwp-issue-docs/issues/142) [문서 204](https://github.com/planet6897/rhwp-issue-docs/issues/204) [문서 255](https://github.com/planet6897/rhwp-issue-docs/issues/255) [문서 257](https://github.com/planet6897/rhwp-issue-docs/issues/257) [문서 263](https://github.com/planet6897/rhwp-issue-docs/issues/263)

## 변경과 검토 범위

담당자 표 아래 로고 글상자의 단락 기준점과 그림 순서를 확인했다. 로고 개수, 표 아래인지 여부, 인쇄 좌표 ±2px를 검사한다. 문서 112는 #11117이 해결하므로 같은 규칙을 두 번 적용하지 않는다.

## 메인터너 보정과 의존 관계

공통 선행 커밋은 한 번만 적용했다. 기여자가 분리한 다섯 문서의 배치 처리와 여섯 문서의 검사 조건을 유지했다. 4f5097c341에서는 측정값을 유지하면서 줄 끝만 통일했다. [분리 근거와 재현](../assets/integration_11117_11128_20261229/dependencies.md)

## 공통 조판 원칙

| 검토 항목 | 판정 | 확인 근거 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 충족 | 원 PR head를 고정한 뒤 해당 범위를 새로 빌드했다. 통합본의 원격 CI 성공을 확인했다. |
| 기존 이슈·해결 PR의 선행 분석 | 충족 | 위 관련 항목과 적용 SHA를 대조했다. [선행 변경 분리](../assets/integration_11117_11128_20261229/dependencies.md)와 기준판의 출력을 검토했다. |
| 구현 근거와 일반성 | 충족 | 연락처 아래 그림의 기준점과 표 끝의 상대 좌표를 비교한다. |
| 측정·배치 일관성 | 충족 | 인쇄본과 같은 쪽수에서 두 경로의 위치와 폭을 대조했다. 경고와 남은 차이는 아래에 기록한다. |
| 리베이스 반영 PR의 기능 보존 | 충족 | #11133을 병합한 뒤 [전쪽 픽셀](../assets/integration_11117_11128_20261229/claims-integration-check.tsv)과 [보호문서](../assets/integration_11117_11128_20261229/protected-integration-check.tsv)를 비교했다. |
| 최종 출력 소비 계약 | 충족 | Native Skia와 WASM Canvas2D의 PNG를 검사하고 Studio의 요청·실제 경로를 구분했다. CanvasKit의 미지원 경로는 전환 결과로 남겼다. |
| 분할·이어받기 계약 | 비해당 | 원 기여는 분할 상태를 수정하지 않는다. |
| 줄 소속과 점유 높이 | 충족 | 행 경계와 첫 글줄 또는 그림의 기준점을 인쇄본과 비교했다. |
| 사례와 증거의 독립성 | 충족 | 원 입력과 독립된 한컴 인쇄본을 사용하고 원 PR의 TSV를 같은 글꼴 조건의 실측과 대조했다. |
| 기준값 변경 | 충족 | 공식 보호값을 낮추지 않았다. 새 입력의 검사 항목과 기존 하한을 구분했다. |
| 회귀 추가·변경의 선행 조건 | 충족 | 기준판과 후보의 차이를 확인하고 `docs112_press_release_logo_box` 관련 회귀와 전체 검사를 실행했다. |
| 90% 통과 후 확대 판독 | 충족 | [주장별 그림과 측정값](../assets/integration_11117_11128_20261229/panels.tsv)에서 낮은 쪽과 경계를 따로 확인했다. |
| 주장과 검증 범위 | 충족 | 위 변경에 해당하는 6종의 전쪽을 두 경로로 비교했다. |

검증 입력 커밋 확인 결과는 **충족**이다. 아래 입력과 인쇄본의 SHA-256이 원 PR head와 통합 코드에 있는 파일과 일치했다. 전쪽에서 누락과 90% 미만은 모두 0건이다.

## 검증 입력과 결과

`docs112_press_release_logo_box`와 통합 회귀를 [공통 검증 기록](../assets/integration_11117_11128_20261229/README.md)에서 확인할 수 있다. 입력·인쇄본과 공급 조건의 해시는 [문서별 기록](../assets/integration_11117_11128_20261229/claims.json)에 적었다. 데스크톱 한글 2020 Hancom PDF 인쇄본을 사용했다. Native와 새 WASM Canvas2D에서 96dpi로 문서별 전쪽을 검사했다.

| 입력과 인쇄본 | 쪽수 변화 | Native 최저 | WASM 최저 |
| --- | ---: | --- | --- |
| [edcf_youth_supporters](../../../samples/docs112/edcf_youth_supporters.hwpx) · [PDF](../../../pdf/docs112/edcf_youth_supporters-2020.pdf) | 2 → 2 | 70.42 → 100.00% [최저 1쪽](../assets/integration_11117_11128_20261229/images/native/edcf_youth_supporters/overlay_001.png) · [대조](../assets/integration_11117_11128_20261229/images/native/edcf_youth_supporters/review_001.png) | 70.46 → 100.00% [최저 1쪽](../assets/integration_11117_11128_20261229/images/wasm/edcf_youth_supporters/overlay_001.png) · [대조](../assets/integration_11117_11128_20261229/images/wasm/edcf_youth_supporters/review_001.png) |
| [environmental_health_salus](../../../samples/docs112/environmental_health_salus.hwpx) · [PDF](../../../pdf/docs112/environmental_health_salus-2020.pdf) | 4 → 4 | 77.94 → 100.00% [최저 1쪽](../assets/integration_11117_11128_20261229/images/native/environmental_health_salus/overlay_001.png) · [대조](../assets/integration_11117_11128_20261229/images/native/environmental_health_salus/review_001.png) | 78.01 → 99.93% [최저 3쪽](../assets/integration_11117_11128_20261229/images/wasm/environmental_health_salus/overlay_003.png) · [대조](../assets/integration_11117_11128_20261229/images/wasm/environmental_health_salus/review_003.png) |
| [maritime_busan_event](../../../samples/docs112/maritime_busan_event.hwpx) · [PDF](../../../pdf/docs112/maritime_busan_event-2020.pdf) | 3 → 3 | 80.04 → 99.97% [최저 1쪽](../assets/integration_11117_11128_20261229/images/native/maritime_busan_event/overlay_001.png) · [대조](../assets/integration_11117_11128_20261229/images/native/maritime_busan_event/review_001.png) | 80.22 → 99.92% [최저 1쪽](../assets/integration_11117_11128_20261229/images/wasm/maritime_busan_event/overlay_001.png) · [대조](../assets/integration_11117_11128_20261229/images/wasm/maritime_busan_event/review_001.png) |
| [property_tax_july](../../../samples/docs112/property_tax_july.hwpx) · [PDF](../../../pdf/docs112/property_tax_july-2020.pdf) | 2 → 2 | 83.39 → 100.00% [최저 1쪽](../assets/integration_11117_11128_20261229/images/native/property_tax_july/overlay_001.png) · [대조](../assets/integration_11117_11128_20261229/images/native/property_tax_july/review_001.png) | 83.61 → 100.00% [최저 1쪽](../assets/integration_11117_11128_20261229/images/wasm/property_tax_july/overlay_001.png) · [대조](../assets/integration_11117_11128_20261229/images/wasm/property_tax_july/review_001.png) |
| [saemangeum_plan](../../../samples/docs112/saemangeum_plan.hwp) · [PDF](../../../pdf/docs112/saemangeum_plan-2020.pdf) | 2 → 2 | 46.13 → 99.99% [최저 1쪽](../assets/integration_11117_11128_20261229/images/native/saemangeum_plan/overlay_001.png) · [대조](../assets/integration_11117_11128_20261229/images/native/saemangeum_plan/review_001.png) | 46.56 → 99.99% [최저 1쪽](../assets/integration_11117_11128_20261229/images/wasm/saemangeum_plan/overlay_001.png) · [대조](../assets/integration_11117_11128_20261229/images/wasm/saemangeum_plan/review_001.png) |
| [short_form_report](../../../samples/docs112/short_form_report.hwpx) · [PDF](../../../pdf/docs112/short_form_report-2020.pdf) | 11 → 11 | 75.29 → 99.01% [최저 8쪽](../assets/integration_11117_11128_20261229/images/native/short_form_report/overlay_008.png) · [대조](../assets/integration_11117_11128_20261229/images/native/short_form_report/review_008.png) | 75.26 → 99.01% [최저 8쪽](../assets/integration_11117_11128_20261229/images/wasm/short_form_report/overlay_008.png) · [대조](../assets/integration_11117_11128_20261229/images/wasm/short_form_report/review_008.png) |

## 시각 증적과 남은 차이

[검토 그림별 측정값](../assets/integration_11117_11128_20261229/panels.tsv)과 [기본 CanvasKit의 그림 재생 결과](../assets/integration_11117_11128_20261229/canvaskit.md)를 함께 확인했다.

- [쪽별 결과](../assets/integration_11117_11128_20261229/claims.tsv)에서 PR 열 11128에 해당하는 48건을 비교했다. 동일 조건 devel 대비 하락 없음.
- 제출 TSV보다 낮게 나온 경로별 쪽은 4건이다. 이 중 4건에 같은 환경의 원 head 점수를 병기했다. 빈 제출란은 원본 TSV가 없는 보조 입력이다.
- 조판 원칙 준수 검토에서는 문서명이나 특정 쪽으로 분기하지 않는지, 저장 위치와 글꼴·도형 속성을 기준으로 처리하는지 확인했다. 로컬 글꼴 허용 시 Studio의 실제 렌더러와 대체 경로는 [별도 기록](../assets/integration_11117_11128_20261229/studio.json)에 구분했다.

- [구조·기호 후보](../assets/integration_11117_11128_20261229/structure.tsv)는 대표 화면 12건 중 2건이다. 환경보건 2쪽에서 줄 순서 경고가 남지만 원 PR과 픽셀이 같았다. 연락처 표 아래 로고 위치는 인쇄본에 맞는다.

## Merge 후 contributor PR comment 계획

[Visual Sweep 게시 기준](../../manual/verification/visual_sweep_guide.md#github-merge-comment)에 따라 위 표와 [그림별 수치](../assets/integration_11117_11128_20261229/panels.tsv)의 PR 11128 행을 사용한다. 쪽별로 Native와 WASM의 raw 실루엣, 픽셀 일치율, 시각 정확도 근사값, 98% 미만 건수와 육안 확인 결과를 함께 설명한다. 병합 뒤 아래 주소에서 같은 이름의 review와 overlay가 보이는지 확인한다.

`https://raw.githubusercontent.com/edwardkim/rhwp/606626851756b4d3aac897d85ec118608d93315c/mydocs/pr/assets/integration_11117_11128_20261229/images/<backend>/<document>/overlay_<NNN>.png`

존댓말로 작성한 결과를 `--body-file`로 게시하고 API에서 원문과 이미지 주소를 재조회한 뒤 종료한다.
