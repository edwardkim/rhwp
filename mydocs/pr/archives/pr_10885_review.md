# PR #10885 검토 — 근무상황부의 본표와 쪽 아래 표 배치

## 최종 판정

**승인**. 같은 문단의 본표와 쪽 아래 표가 한 줄 높이를 중복 소비하지 않는다. 독립된 표의 높이 처리도 보존했다.

원 head `d34d2e3d0bd826b403bfa41a108477b39486b0c4`를 고정했다. 기준 `ca070aaf74`에서 통합했고 제품 코드는 `6096e6082f93aadc783a1d126e02be64b4176329`로 검증했다. [통합 검증과 재사용 범위](../assets/integration_10879_10902_20261227/README.md)에서 1차 후보 `522adfc95f`의 측정과 구분했다. 원격 통합 CI와 병합은 이 문서 작성 이후에 확인한다.

## 접수 정보

| 접수 항목 | 확인값 |
| --- | --- |
| PR · 기여자 · 대상 | [#10885](https://github.com/edwardkim/rhwp/pull/10885) · planet6897 · devel |
| 원 head · 적용 직후 | `d34d2e3d0bd826b403bfa41a108477b39486b0c4` · `7d6a440614698aa1f2f9e10eca6e2266498c91ef` |
| 변경 규모 | 1커밋, 9파일, +89/−1 |
| 접수 당시 | jangster77, 일반 PR, MERGEABLE, [CI](https://github.com/edwardkim/rhwp/pull/10885/checks) 성공 30 · 생략 8 · 중립 1 |

[원 PR #10885](https://github.com/edwardkim/rhwp/pull/10885)은 planet6897이 제출했고 jangster77이 검토했다. [이슈 #10880](https://github.com/edwardkim/rhwp/issues/10880)의 해결 대상이다. 원 head는 `d34d2e3d0bd826b403bfa41a108477b39486b0c4`이며 접수 당시 devel과 병합 가능했다. [원 PR 검사](https://github.com/edwardkim/rhwp/pull/10885/checks)는 성공 31개, 생략 8개, 중립 1개였다. 고정 devel `ca070aaf74a2d591e860f52517308f9d2e35627d`에서 시작한 통합 브랜치에 한 커밋을 체리픽했고 적용 직후는 `7d6a440614698aa1f2f9e10eca6e2266498c91ef`이다.

## 변경과 검토 범위

근무상황부 1쪽 문단 7에는 글자처럼 취급하는 29행 본표와 쪽 아래에 정렬한 1행 표가 함께 있다. 조판은 두 표를 구분했지만 그리기 단계에서는 아래 표가 속한 둘째 줄의 높이까지 본표 앞에서 먼저 소비했다. 그 결과 본표 전체가 한 줄, 약 20.5px 아래로 밀렸다.

[배치 경로](../../../src/renderer/layout.rs)는 같은 문단에 표가 하나이고 해당 줄이 뒤에서 별도로 처리되지 않는 경우에만 쪽 기준 표의 줄 높이를 더한다. 표 뒤에서 같은 간격을 한 번 더 더하지 않도록 기존 간격 소비 표시는 유지한다. [회귀](../../../tests/cases/issue_10880_page_band_sole_table.rs)는 두 쪽 유지, 문단 7의 두 표, 본표 위끝과 아래 표와의 비겹침을 함께 확인한다.

## 검증 입력과 결과

[근무상황부 HWPX](../../../samples/issue10880/work_status_register.hwpx)는 SHA-256 `b184aa93d4ceb0872c31e809ff6e4191872911d68b28af593caa4e8a8f4ba099`이다. [독립 Print](../../../pdf/issue10880/work_status_register-2020.pdf)는 한컴 2020 `11.0.0.9172` / Hancom PDF `1.3.0.550`, 두 쪽, SHA-256 `9ed35558368228bcc88299c9de08a3b39ea08624768bbfec498674a0f1ee7656`이다. `scripts/visual_sweep.py`의 `--compat 2022`, 96 DPI, raw 실루엣 표시값으로 비교한다.

| 경로 | 1쪽 | 2쪽 |
| --- | ---: | ---: |
| [원 PR 기준 Native](../assets/issue_10880/work_status_register_devel_native_silhouette.tsv) | 41.57% | 100.00% |
| [원 PR 제출 Native](../assets/issue_10880/work_status_register_native_silhouette.tsv) | 100.00% | 100.00% |
| [원 PR 제출 fresh WASM](../assets/issue_10880/work_status_register_wasm_silhouette.tsv) | 100.00% | 100.00% |
| 고정 devel Native | 41.61% | 100.00% |
| 고정 devel WASM | 41.62% | 100.00% |
| 첫 누적본 `3d6da7db1e` Native | 100.00% | 100.00% |

## 시각 증적과 남은 차이

첫 누적본 Native에서 본표 위끝은 저장 줄 위치와 바깥 여백의 합인 17,601 HU에 해당하는 234.7px였다. 726.2px 높이의 본표가 960.9px에서 끝나고 아래쪽 1행 표는 995.7px에서 시작했다. 1쪽 오버레이에서 결재란 아래 본표의 시작선과 마지막 일련번호 27의 아래 선까지 대조했다. 29행은 머리 두 행을 포함한 수다. 원 PR의 직접 비교에서 두 출력 경로가 모두 100.00%였고 좌표 검사와 두 표의 선후 관계 검사를 함께 둔다.

## 전쪽 비교

[전쪽 수치](../assets/integration_10879_10902_20261227/pages.tsv) · [공급 파일](../assets/integration_10879_10902_20261227/font-files.tsv) · [측정 경로와 해시](../assets/integration_10879_10902_20261227/provenance.tsv)

| 입력 | 경로 | 쪽수 | devel 최저 | 후보 최저 | 최저 쪽 | 98% 미만 | 제출표보다 낮은 행 | devel보다 낮은 행 |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| work | native | 2 | 41.61 | 100.00 | 1 | 0 | 0 | 0 |
| work | wasm | 2 | 41.62 | 100.00 | 1 | 0 | 0 | 0 |

### 대표 판독

본표 29행과 아래 1행 표의 경계가 맞고 인쇄본과 같은 두 쪽을 유지한다.

- native 1쪽 [겹침](../assets/integration_10879_10902_20261227/figures/candidate/native/work/overlay_001.png) · [나란히 보기](../assets/integration_10879_10902_20261227/figures/candidate/native/work/review_001.png)
- wasm 1쪽 [겹침](../assets/integration_10879_10902_20261227/figures/candidate/wasm/work/overlay_001.png) · [나란히 보기](../assets/integration_10879_10902_20261227/figures/candidate/wasm/work/review_001.png)
근무상황부 두 쪽의 본표와 띠 표를 확인했다. 단독 배치 대조군은 [별도 비교표](../assets/integration_10879_10902_20261227/controls.tsv)의 1172 6·10·14쪽과 해당 회귀에서 확인했다. 동일 줄을 한 번 더 소비하는 현상은 없었다.
## 조판 원칙 준수 검토

| 검토 항목 | 판정 | 근거 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 충족 | 고정한 12건의 원 head·검토 시점 상태와 [통합 검증](../assets/integration_10879_10902_20261227/README.md)을 구분했다. |
| 기존 이슈·해결 PR의 선행 분석 | 충족 | 근무상황부의 위쪽 본표의 제출 전 상태와 ca070aaf74의 증상을 구분해 대조했다. |
| 구현 근거와 일반성 | 충족 | 위치를 별도로 정한 표의 줄 전진을 같은 문단의 다른 표에서 먼저 소비하지 않는다. |
| 측정·배치 일관성 | 충족 | 문단 7의 두 표를 순서대로 찾아 본표 첫 선과 끝선, 뒤 표의 위끝을 확인했다. |
| 리베이스 반영 PR의 기능 보존 | 충족 | #10901을 포함한 고정 devel 위에서 셀 첫 문단의 시작 원점과 위쪽 캡션을 모두 유지했다. |
| 최종 출력 소비 계약 | 충족 | Native Skia와 웹 WASM Canvas에서 동일 인쇄 기준으로 대조했다. 문단 7의 두 표를 순서대로 찾아 본표 첫 선과 끝선, 뒤 표의 위끝을 확인했다. |
| 분할·이어받기 계약 | 비해당 | 한 쪽 안 두 표의 위치 문제이며 쪼개지는 행은 없다. |
| 줄 소속과 점유 높이 | 충족 | 문단 7의 두 표를 순서대로 찾아 본표 첫 선과 끝선, 뒤 표의 위끝을 확인했다. |
| 사례와 증거의 독립성 | 충족 | [입력과 독립 Print의 해시](../assets/integration_10879_10902_20261227/documents.tsv)를 검증하고 기존 코드의 출력과 대조했다. |
| 기준값 변경 | 비해당 | 원 PR과 이 검토에서 해당 비교 기준을 낮추지 않았다. |
| 회귀 추가·변경의 선행 조건 | 충족 | 실물 회귀 경계의 두 경로 실측 및 문서별 입력을 위 표와 [증적](../assets/integration_10879_10902_20261227/README.md)에 남겼다. |
| 90% 통과 후 확대 판독 | 충족 | 본표 29행과 아래 1행 표의 경계가 맞고 인쇄본과 같은 두 쪽을 유지한다. |
| 주장과 검증 범위 | 충족 | 주장한 범위와 추가 대조군의 결과를 분리했다. 제출표와 다른 행은 동일 조건 원 head의 [직접 대조](../assets/integration_10879_10902_20261227/direct-summary.tsv)에 연결했다. |

## Merge 후 contributor PR comment 계획

본표가 제자리로 올라온 근거, 단독 표 대조 결과, 병합 SHA 및 CI와 같은 SHA로 고정한 두 쪽 비교표·대표 이미지를 원 PR과 관련 이슈에 안내한다.

planet6897님께 원 기여의 효과와 최종 검증 결과를 설명하고, 병합 SHA·통합 PR·실제 CI 결과와 이 검토 문서를 연결한다. [원본·인쇄본](../assets/integration_10879_10902_20261227/documents.tsv)과 [이미지 해시](../assets/integration_10879_10902_20261227/images.tsv)를 대조해 Native·WASM의 다음 쪽을 병합 SHA의 review·overlay 쌍으로 첨부한다. work 1·2쪽.
