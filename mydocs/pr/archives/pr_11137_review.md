# PR #11137 검토 — 여러 쪽에 걸친 표의 끝 조각과 뒤 문단

## 최종 판정

**메인터너 보정 후 수용 가능 — #11122 해결 범위의 로컬 검증 완료.**

끝 조각의 아랫선을 복구하고 다음 문단에 문자가 있으면 그 높이를 빌리지 않게 했다. 원 PR 검토 판정과 통합 PR의 원격 CI는 별도로 확인한다.

## 접수 정보

| 항목 | 확인한 내용 |
| --- | --- |
| 원 PR·작성자 | [#11137](https://github.com/edwardkim/rhwp/pull/11137) · planet6897 · 대상 devel. [#11117](https://github.com/edwardkim/rhwp/pull/11117) 기여 이력이 있다. |
| 원 변경 | `61eb762bc342798ad39dec29cc2dc9d4987badc9` → `46db7a08971ee9cbe73f6efe30896199e1bb5155`, 1커밋 14파일, +239/−0 |
| 접수 상태 | 일반 PR, MERGEABLE. 리뷰어 미지정에서 jangster77 지정. [원 PR CI](https://github.com/edwardkim/rhwp/actions/runs/52491524467)에서 Lint와 Native Skia 성공. |
| 통합 적용 | 기준 `7acbe9e8bfa7bffbaae3a022d18a38016ab0e3b1`, 체리픽 `f7c0036784f14b468b706fd5c9e421314a4c5f50` |
| 메인터너 보정 | jangster77, `fe2629c46cebf872f3ab57b1a6d4f0dd6039d38b` |
| 관련 이슈 | [#11122](https://github.com/edwardkim/rhwp/issues/11122) 종료 대상 |

## 변경과 보정 사유

[연금자산의 효율적 관리 방안](../../../samples/issue11122/pension_press.hwp)은 2행 표가 여섯 쪽에 걸쳐 있다.
첫 조각과 마지막 조각을 제외한 높이 298944 HU가 가운데 네 조각의 높이 74736 HU와 정확히 맞는다.
이때 마지막 글줄만으로 끝 조각을 닫으면 아래 여백 2224 HU가 사라져 뒤 표도 약 29px 위로 올라간다.
원 PR은 마지막 조각이 내용보다 작아지지 않고 지면에 들어갈 때 뒤 빈 문단의 저장 위치를 이용해
조각 높이와 마지막 행 배치를 함께 맞춘다.

원 PR은 뒤 문단에 글이 있으면 이 계산을 적용하지 않는다고 설명했으나 코드에서는 뒤 문단의 개체만 확인했다.
[분석](../../tech/investigations/integration_11130_11146_20261229/11137.md)에서 원본의 줄 위치를 그대로 두고
뒤 문단에 한 글자만 넣자 마지막 줄 아래에 31.77px가 남았다. 글이 있는 문단의 시작점을 표의 종료 표식으로
사용했기 때문이다. 메인터너가 이 경우를 제외하고 [회귀](../../../tests/cases/issue_11122_paged_table_closing_frame.rs)를 추가했다.

## 검증 입력과 결과

브라우저에서 문서 로드 함수를 바로 호출하면 휴먼명조를 쓰는 제목의 굵은 글자 전진폭이 21.013px로 측정됐다. 이 도구는 일반 편집기의 문서별 글꼴 준비를 실행하지 않았다. 같은 브라우저에서 파일 선택으로 열면 글꼴을 자동으로 준비하고 전진폭이 20px로 복원된다. [별도 인쇄 검사 6건](../assets/integration_11130_11146_20261229/studio-images/pension.tsv)은 Canvas2D와 CanvasKit 두 모드 모두 2쪽 99.96%, 6쪽 100.00%였다. 이 차이를 줄이기 위한 제품 코드 변경은 없었다.

- 독립 회귀에서 보정 전은 원본과 뒤 문단 위치를 ±1500 HU 움직인 대조 2건이 통과하고 글자를 넣은 대조 1건은 실패했다.
  보정 후 세 경우 모두 통과했다. 저장 위치가 우연히 일치하더라도 뒤 글을 밀어내지 않는지 검사한다.
- [한컴 2020 인쇄본](../../../pdf/issue11122/pension_press-2020.pdf)은 `pdfinfo` 기준 Hwp 2020 11.0.0.9172, Hancom PDF 1.3.0.550, 6쪽이다.
  Visual Sweep 96 DPI, `--compat 2022`에서 기준판 `7acbe9e8bf`와 체리픽 직후 `7f5733bd4d`를 같은 공급 글꼴로 대조했다.

| 출력 | 6쪽 raw 실루엣 | 체리픽 직후 전쪽 최저 | 원 PR 제출 TSV |
| --- | ---: | ---: | --- |
| Native | 77.76 → 100.00% | 5쪽 99.36% | [전쪽 최저 99.35%](../assets/issue_11122/native/pension_press_silhouette.tsv) |
| fresh WASM | 77.87 → 100.00% | 5쪽 99.37% | [전쪽 최저 99.37%](../assets/issue_11122/wasm/pension_press_silhouette.tsv) |

두 경로의 1~5쪽은 같은 환경 기준판과 점수가 같다. 제출 TSV 대비 WASM 1쪽만 99.95 → 99.91%로 낮다.
아래 동일 환경 재검증에서 1쪽을 따로 확인했다.

## 통합 검증

기준판 `7acbe9e8bf`와 통합 후보 `f03abe846985e78789bd5e01d53982329dcc611f`를 비교했다. [검사별 결과](../assets/integration_11130_11146_20261229/README.md)에서 실제 실행한 경로와 범위를 확인할 수 있다.

[쪽별 결과](../assets/integration_11130_11146_20261229/claims.tsv) · [원본과 한컴 인쇄본, 글꼴 공급 해시](../assets/integration_11130_11146_20261229/inputs.json) · [검토 그림 목록](../assets/integration_11130_11146_20261229/panels.tsv) · [보호문서 대조](../assets/integration_11130_11146_20261229/protected.tsv)

| 경로 | 쪽수 | 최저 일치율 | 확인 쪽 | 통합 기준 | 통합 후보 | 그림 |
| --- | ---: | --- | ---: | ---: | ---: | --- |
| [Native Skia](../assets/integration_11130_11146_20261229/images/native/pension_press/silhouette.tsv) | 6 | 5쪽 99.36% | 6 | 77.76% | 100.00% | [나란히](../assets/integration_11130_11146_20261229/images/native/pension_press/review_006.png) · [겹쳐서](../assets/integration_11130_11146_20261229/images/native/pension_press/overlay_006.png) |
| [fresh WASM Canvas2D](../assets/integration_11130_11146_20261229/images/wasm/pension_press/silhouette.tsv) | 6 | 5쪽 99.37% | 6 | 77.87% | 100.00% | [나란히](../assets/integration_11130_11146_20261229/images/wasm/pension_press/review_006.png) · [겹쳐서](../assets/integration_11130_11146_20261229/images/wasm/pension_press/overlay_006.png) |

### 기여자 제출값보다 낮은 쪽

같은 입력·인쇄본·글꼴·조판 세대로 원 PR과 후보를 각각 빌드했다. 원 PR의 제출값과 이 환경의 측정값을 구분해 기록했다.

| 경로 | 쪽 | 제출 | 같은 환경 원 PR | 후보 | 원 PR과 픽셀 동일 |
| --- | ---: | ---: | ---: | ---: | --- |
| wasm | 1 | 99.95 | 99.91 | 99.91 | 예 |

## 공통 조판 원칙

| 검토 항목 | 판정 | 근거 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 충족 | 일반 PR. 위 head와 접수 이력 및 [통합 검증 기록](../assets/integration_11130_11146_20261229/README.md)을 대조했다. |
| 기존 이슈·해결 PR의 선행 분석 | 충족 | [선행 변경과 반례](../../tech/investigations/integration_11130_11146_20261229/11137.md) |
| 구현 근거와 일반성 | 충족 | 저장된 빈 종료 문단의 위치만 사용한다. 글자가 있거나 두 좌표의 간격이 맞지 않으면 늘리지 않는다. |
| 측정·배치 일관성 | 충족 | 마지막 표 조각의 바깥선과 저장된 종료 지점을 대조했다. |
| 리베이스 반영 PR의 기능 보존 | 비해당 | 이 변경은 해당 경로를 수정하지 않는다. |
| 최종 출력 소비 계약 | 충족 | [실행 경로](../assets/integration_11130_11146_20261229/studio.json)와 아래 출력별 검증을 분리했다. |
| 분할·이어받기 계약 | 충족 | 1~5쪽을 보존하고 끝 조각이 종료 표식까지 오는지 확인했다. |
| 줄 소속과 점유 높이 | 충족 | 마지막 표 조각의 바깥선과 저장된 종료 지점을 대조했다. |
| 사례와 증거의 독립성 | 충족 | [입력 해시](../assets/integration_11130_11146_20261229/inputs.json)와 한컴 인쇄본을 사용했다. |
| 기준값 변경 | 비해당 | 공식 하한과 허용치를 유지했다. |
| 회귀 추가·변경의 선행 조건 | 충족 | 위 기준판의 실패와 대조한 검사 묶음은 `issue_11122_paged_table_closing_frame`다. |
| 90% 통과 후 확대 판독 | 충족 | 6쪽의 마지막 조각과 1~5쪽의 정상 대조군을 확인했다. |
| 주장과 검증 범위 | 충족 | 끝 조각의 아랫선을 복구하고 다음 문단에 문자가 있으면 그 높이를 빌리지 않게 했다. |

## 병합 후 처리

원 head 추가 변경을 확인하고 원 PR과 #11122에 6쪽의 전후 검토 그림, 쪽별 측정표와 글자가 있는 뒤 문단의 반례를 설명한다.
원 PR의 끝 조각 높이 개선과 메인터너가 추가한 적용 제외 조건을 구분한다.

## Merge 후 contributor PR comment 계획

[Visual Sweep 게시 기준](../../manual/verification/visual_sweep_guide.md#github-merge-comment)에 따라 pension_press 5쪽, pension_press 6쪽을 대상으로 Native·fresh WASM의 [쪽별 값](../assets/integration_11130_11146_20261229/claims.tsv)과 [원본 검토 그림 및 수치](../assets/integration_11130_11146_20261229/panel-metrics.tsv)를 제시한다. 이 문서의 원 PR 성과와 보정 여부를 먼저 설명한다. 통합 PR, 병합 SHA, CI와 함께 실루엣·픽셀 일치율·시각 정확도 근사값, 98% 미만 쪽수와 육안 판정을 적는다.

병합 SHA로 고정한 review와 overlay의 바이트와 표시를 확인한다. 지정 리뷰어가 원 PR에 Comment 리뷰로 게시하고 API와 화면에서 본문과 이미지를 다시 확인한다.

## 통합 PR 검사

[통합 PR #11159](https://github.com/edwardkim/rhwp/pull/11159)의 [코드와 검토 기록](https://github.com/edwardkim/rhwp/commit/bbcba8899502151888f206b2edb948b90fc955b5)에서 성공 35건, 건너뜀 7건, 중립 0건을 확인했다. [CI 실행 범위 판정](https://github.com/edwardkim/rhwp/actions/runs/52574326233)도 성공했다. [전체 검토 기록](pr_11159_review.md)에 개별 실행과 병합 후 처리 범위를 기록했다.
