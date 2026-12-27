# PR #10902 검토 — 구역 마지막 어울림 그림의 쪽 소속

## 최종 판정

**승인**. 구역 끝의 어울림 그림도 줄이 단 너비를 차지하는 경우 다음 쪽으로 넘긴다. 그림 옆에 글줄이 남는 문서는 기존 배치를 보존했다.

원 head `0abfbcf48d1b0322974e90ee16e7774123a49b54`를 고정했다. 기준 `ca070aaf74`에서 통합했고 제품 코드는 `6096e6082f93aadc783a1d126e02be64b4176329`로 검증했다. [통합 검증과 재사용 범위](../assets/integration_10879_10902_20261227/README.md)에서 1차 후보 `522adfc95f`의 측정과 구분했다. 원격 통합 CI와 병합은 이 문서 작성 이후에 확인한다.

## 접수 정보

| 접수 항목 | 확인값 |
| --- | --- |
| PR · 기여자 · 대상 | [#10902](https://github.com/edwardkim/rhwp/pull/10902) · planet6897 · devel |
| 원 head · 적용 직후 | `0abfbcf48d1b0322974e90ee16e7774123a49b54` · `07637ab5d86bd213465e16729cd17fa8b4e2375c` |
| 변경 규모 | 1커밋, 15파일, +128/−20 |
| 접수 당시 | jangster77, 일반 PR, MERGEABLE, [CI](https://github.com/edwardkim/rhwp/pull/10902/checks) 성공 30 · 생략 8 · 중립 1 |

[원 PR #10902](https://github.com/edwardkim/rhwp/pull/10902)는 planet6897이 제출했고 jangster77이 검토했다. [기여자 문서 이슈 #89](https://github.com/planet6897/rhwp-issue-docs/issues/89)를 참조한다. 원 head는 `0abfbcf48d1b0322974e90ee16e7774123a49b54`이며 접수 당시 devel과 병합 가능했다. [원 PR 검사](https://github.com/edwardkim/rhwp/pull/10902/checks)는 성공 31개, 생략 8개, 중립 1개였다. 고정 devel `ca070aaf74a2d591e860f52517308f9d2e35627d`에서 시작한 통합 브랜치에 한 커밋을 체리픽했고 적용 직후는 `07637ab5d86bd213465e16729cd17fa8b4e2375c`이다.

## 변경과 검토 범위

구역의 마지막 문단은 뒤에 오는 문단이 없어, 다음 저장 줄의 시작점으로 현재 줄 높이를 확인할 수 없었다. 이때 어울림 그림을 가리키는 공백 줄 높이가 0으로 접혀 마지막 그림이 3쪽에 남았다.

[줄 높이 계산](../../../src/renderer/inline_flow/stored_host.rs)과 [구역의 줄 배치](../../../src/renderer/typeset/section/flow.rs)는 뒤 문단이 없을 때도 저장된 줄이 단의 왼쪽에서 시작하고, 폭이 단 폭보다 좁은 차이가 10 HU 이내이며, 줄 높이와 간격의 합이 양수일 때만 그 줄의 공간을 확보한다. 그림 옆의 좁은 줄을 같은 방식으로 처리하면 한셀 OLE 문서가 달라지므로 이 조건을 검토했다.

## 검증 입력과 결과

[원본 HWP](../../../samples/fullpage-square-picture-host/final-host-line.hwp)의 SHA-256은 `5ebd02f1cc177a4df09f345b2559b206aa6993771ff2964f5733395b91cca2a3`이다. [독립 Print](../../../pdf/fullpage-square-picture-host/final-host-line.pdf)는 한컴 2024 `13.0.0.564` / Hancom PDF `1.3.0.404`, 네 쪽, SHA-256 `45f59d1d610c684b9551d57f77f9fa53106b11c2b40f985832de5c27368e2cb2`이다. `scripts/visual_sweep.py`의 `--compat 2024`, 96 DPI, raw 실루엣 표시값으로 비교한다.

| 경로 | 1쪽 | 2쪽 | 3쪽 | 4쪽 |
| --- | ---: | ---: | ---: | ---: |
| [원 PR 제출 Native](../assets/fullpage-square-picture-host/native.tsv) | 99.99% | 100.00% | 100.00% | 99.99% |
| [원 PR 제출 fresh WASM](../assets/fullpage-square-picture-host/wasm.tsv) | 99.91% | 99.66% | 100.00% | 99.99% |
| 고정 devel Native | 99.99% | 100.00% | 19.68% | 누락 |
| 고정 devel WASM | 99.99% | 99.99% | 19.68% | 누락 |
| 첫 누적본 `3d6da7db1e` Native | 99.99% | 100.00% | 100.00% | 99.99% |

## 시각 증적과 남은 차이

첫 누적본 Native의 3쪽에는 문단 30의 이행내역 그림 한 개, 4쪽에는 문단 34의 향후계획 그림 한 개가 있었다. 직접 판독에서 이행내역 합계와 향후계획의 마지막 환산점수까지 확인했다. [회귀](../../../tests/cases/square_picture_final_host_line_page_break.rs)는 쪽수와 함께 3쪽 그림의 소속, 마지막 그림의 3쪽 잔류 여부와 4쪽의 단독 배치를 검사한다.

기여자는 초기 구현에서 한셀 OLE 그림 옆의 줄까지 21.3px를 점유해 선택·PDF 회귀 3건이 실패한 뒤 폭 조건을 보강했다고 기록했다. 또 원 환경에서 전체 회귀 216건이 기준과 후보 양쪽에서 실패했다고 보고했다. 이 수치는 제출 환경의 기록이며 통합 검토에서는 별도로 실행한 결과를 사용한다.

## 전쪽 비교

[전쪽 수치](../assets/integration_10879_10902_20261227/pages.tsv) · [공급 파일](../assets/integration_10879_10902_20261227/font-files.tsv) · [측정 경로와 해시](../assets/integration_10879_10902_20261227/provenance.tsv)

| 입력 | 경로 | 쪽수 | devel 최저 | 후보 최저 | 최저 쪽 | 98% 미만 | 제출표보다 낮은 행 | devel보다 낮은 행 |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| square | native | 4 | 19.68 | 99.99 | 1 | 0 | 0 | 0 |
| square | wasm | 4 | 19.68 | 99.99 | 1 | 0 | 0 | 0 |

### 대표 판독

이행내역과 향후계획 그림이 겹치지 않고 인쇄본과 같은 쪽에 한 번씩 나타난다.

- native 4쪽 [겹침](../assets/integration_10879_10902_20261227/figures/candidate/native/square/overlay_004.png) · [나란히 보기](../assets/integration_10879_10902_20261227/figures/candidate/native/square/review_004.png)
- wasm 4쪽 [겹침](../assets/integration_10879_10902_20261227/figures/candidate/wasm/square/overlay_004.png) · [나란히 보기](../assets/integration_10879_10902_20261227/figures/candidate/wasm/square/review_004.png)
[대조군](../assets/integration_10879_10902_20261227/controls.tsv)에서 한셀 OLE 1쪽과 행 나눔 7쪽을 확인했다. 어울림 그림과 옆줄의 조건을 분리했고 조판 회귀와 두 경로의 인쇄 결과를 함께 확인했다.
## 조판 원칙 준수 검토

| 검토 항목 | 판정 | 근거 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 충족 | 고정한 12건의 원 head·검토 시점 상태와 [통합 검증](../assets/integration_10879_10902_20261227/README.md)을 구분했다. |
| 기존 이슈·해결 PR의 선행 분석 | 충족 | 마지막 어울림 그림을 담은 줄의 제출 전 상태와 ca070aaf74의 증상을 구분해 대조했다. |
| 구현 근거와 일반성 | 충족 | 그림 옆의 좁은 줄과 본문 너비를 차지하는 구역 끝의 저장 줄을 구분한다. |
| 측정·배치 일관성 | 충족 | 저장 줄이 그림 옆의 회피 줄이면 앞의 간격을 추가하지 않는다. |
| 리베이스 반영 PR의 기능 보존 | 충족 | #10901을 포함한 고정 devel 위에서 셀 첫 문단의 시작 원점과 위쪽 캡션을 모두 유지했다. |
| 최종 출력 소비 계약 | 충족 | Native Skia와 웹 WASM Canvas에서 동일 인쇄 기준으로 대조했다. 저장 줄이 그림 옆의 회피 줄이면 앞의 간격을 추가하지 않는다. |
| 분할·이어받기 계약 | 충족 | 마지막 줄이 차지한 공간과 3·4쪽의 그림 소속을 함께 확인했다. |
| 줄 소속과 점유 높이 | 충족 | 저장 줄이 그림 옆의 회피 줄이면 앞의 간격을 추가하지 않는다. |
| 사례와 증거의 독립성 | 충족 | [입력과 독립 Print의 해시](../assets/integration_10879_10902_20261227/documents.tsv)를 검증하고 기존 코드의 출력과 대조했다. |
| 기준값 변경 | 비해당 | 원 PR과 이 검토에서 해당 비교 기준을 낮추지 않았다. |
| 회귀 추가·변경의 선행 조건 | 충족 | 실물 회귀 경계의 두 경로 실측 및 문서별 입력을 위 표와 [증적](../assets/integration_10879_10902_20261227/README.md)에 남겼다. |
| 90% 통과 후 확대 판독 | 충족 | 이행내역과 향후계획 그림이 겹치지 않고 인쇄본과 같은 쪽에 한 번씩 나타난다. |
| 주장과 검증 범위 | 충족 | 주장한 범위와 추가 대조군의 결과를 분리했다. 제출표와 다른 행은 동일 조건 원 head의 [직접 대조](../assets/integration_10879_10902_20261227/direct-summary.tsv)에 연결했다. |

## Merge 후 contributor PR comment 계획

3쪽과 4쪽의 그림 소속, 옆줄 반례, 최종 회귀 결과와 병합 SHA로 고정한 전쪽 TSV·대표 이미지 및 CI 링크를 기여자에게 안내한다.

planet6897님께 원 기여의 효과와 최종 검증 결과를 설명하고, 병합 SHA·통합 PR·실제 CI 결과와 이 검토 문서를 연결한다. [원본·인쇄본](../assets/integration_10879_10902_20261227/documents.tsv)과 [이미지 해시](../assets/integration_10879_10902_20261227/images.tsv)를 대조해 Native·WASM의 다음 쪽을 병합 SHA의 review·overlay 쌍으로 첨부한다. square 3·4쪽.
