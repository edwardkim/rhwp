# PR #10879 검토 — 이어 온 쪽 번호와 각주 줄 넘김

## 최종 판정

**메인터너 보정 후 수용 가능**. 앞 구역의 번호와 각주 경계를 바로잡았다. 독일 자료의 첫 두 쪽에서 그림이 잘린 원인까지 추적해 WMF가 저장했던 좌표계와 비트맵 범위를 복원했다.

보정 커밋은 `62bc65ffcf`이다.

원 head `2c8c9b4c0a45c6e8bbfaed5f30c1b5c6f145f38d`를 고정했다. 기준 `ca070aaf74`에서 통합했고 제품 코드는 `6096e6082f93aadc783a1d126e02be64b4176329`로 검증했다. [통합 검증과 재사용 범위](../assets/integration_10879_10902_20261227/README.md)에서 1차 후보 `522adfc95f`의 측정과 구분했다. 원격 통합 CI와 병합은 이 문서 작성 이후에 확인한다.

## 접수 정보

| 접수 항목 | 확인값 |
| --- | --- |
| PR · 기여자 · 대상 | [#10879](https://github.com/edwardkim/rhwp/pull/10879) · planet6897 · devel |
| 원 head · 적용 직후 | `2c8c9b4c0a45c6e8bbfaed5f30c1b5c6f145f38d` · `79eb289d228bb7f4e604b532d5922acb5cafb102` |
| 변경 규모 | 4커밋, 48파일, +1691/−18 |
| 접수 당시 | jangster77, 일반 PR, MERGEABLE, [CI](https://github.com/edwardkim/rhwp/pull/10879/checks) 성공 31 · 생략 9 · 중립 1 |

[원 PR #10879](https://github.com/edwardkim/rhwp/pull/10879)은 planet6897이 제출했고 jangster77이 검토했다. [기여자 문서 이슈 #1262](https://github.com/planet6897/rhwp-issue-docs/issues/1262)를 참조한다. 원 head는 `2c8c9b4c0a45c6e8bbfaed5f30c1b5c6f145f38d`이며 접수 당시 devel과 병합 가능했다. [원 PR 검사](https://github.com/edwardkim/rhwp/pull/10879/checks)는 성공 32개, 생략 9개, 중립 1개였다. 고정 devel `ca070aaf74a2d591e860f52517308f9d2e35627d`에 원 커밋 4개를 순서대로 적용했다. 적용 직후는 `79eb289d228bb7f4e604b532d5922acb5cafb102`이다.

## 변경과 검토 범위

앞 구역 마지막 쪽 번호가 222이면 다음 번호 223은 이미 홀수다. 구역 내부에서 홀짝을 먼저 판정하고 앞 번호를 더하면 224까지 건너뛴다. 이어 온 번호의 홀짝을 검사해 번호와 머리말을 함께 결정하고, 명시적으로 새 번호를 시작하면 이전 구역의 이월을 중단한다. 각주 줄이 남은 높이를 13 HU 넘겨도 앞 쪽에 남던 문제에는 각주 자체 줄 판정의 허용량을 0.5px에서 0.05px로 좁혔다. 일반 조각의 맞춤 허용량은 0.5px로 유지한다.

[회귀](../../../tests/cases/docs_1262_carried_page_parity.rs)는 쪽 번호 8곳, 홀수·짝수 머리말 6곳, 각주 43의 끝과 각주 44의 시작·끝·중복을 검사한다. 원 PR은 표본의 실제 U+200B 여섯 곳을 문서 단위로 보안 허용 목록에 추가했다. 제출자가 기재한 전체 nextest 16,145건은 이전 빌드 기록이므로 최종 통합 검증과 구분한다.

## 검증 입력과 결과

96 DPI, 한컴 2020 `11.0.0.9172` / Hancom PDF `1.3.0.550`, `--compat 2022`, 두 자리 raw 실루엣을 대조한다. 두 입력은 각각 264쪽이다.

| 입력 | SHA-256 |
| --- | --- |
| [경찰청 성평등 정책 기본계획 연구](../../../samples/docs1262/police_gender_equality_plan.hwp) | `61c8d42467bcb9a62ec54659e7189115f360cabb50eb703535ff0a86243d933c` |
| [위 문서의 Print](../../../pdf/docs1262/police_gender_equality_plan-2020.pdf) | `e1bb0312f4e74a3ecca606e1631bc64195c82db6e021d198e61ba13b6634808d` |
| [독일의 법령체계와 입법심사기준 한컴 재저장본](../../../tests/fixtures/issue_4680/german-legislative-system-hancom-2020.hwp) | `84bcec55e53692a935dafec0ff509f878b278c9f833e59a3f4c9be1a444444b6` |
| [재저장본을 직접 인쇄한 PDF](../../../pdf/integration_10879_10902_20261227/german-legislative-system-hancom-2020-2020.pdf) | `c0c2bc28b55eae5afe5290a73b62f57da69473b556041f77ec58eed8dfffedfe` |

경찰청 보고서 원 제출 [Native](../assets/issue_1262_carried_page_parity/pol-native-fixed.tsv)·[fresh WASM](../assets/issue_1262_carried_page_parity/pol-wasm-fixed.tsv)은 218쪽에서 모두 최저 99.23%였다. 이슈에 언급된 300쪽은 같은 원본과 현재 독립 인쇄본에서 재현되지 않았다. 독일 문서의 제출 [Native](../assets/issue_1262_carried_page_parity/ger-native-fixed.tsv)·[fresh WASM](../assets/issue_1262_carried_page_parity/ger-wasm-fixed.tsv)은 46~50쪽만 있다. 기존 PDF는 HWP3에서 출력되어 대상 재저장본과 연결되는 한컴 2020 Print를 새로 만들었다. 원 제출값과 직접 재현값은 출력 출처별로 구분했다.

## 시각 증적과 남은 차이

첫 누적본 `3d6da7db1ed08de2e99be0ec0af61a4fd4b8f456`의 Native 확대 판독에서 경찰청 문서 107쪽에는 각주 43의 끝이 남고 108쪽에 각주 44가 시작했다. 107·108·243·244·247·262쪽 모두 100.00%였다. 독일 문서의 각주 이월도 48쪽에서 81.63%에서 100.00%로 개선됐다. 46~50쪽은 순서대로 100.00·100.00·100.00·99.91·99.99%이며 원 제출 Native보다 낮은 쪽은 없었다.

경찰청 문서 214·219쪽의 인용문에 한컴 Print는 Haansoft Batang을 썼다. WASM의 기본 대체 과정에서 한겨레결체의 글자 폭까지 바뀌어 같은 기준 코드에서 각각 94.33·94.29%에 그쳤다. 검증 글꼴 환경에 Print가 사용한 글꼴을 연결하고 문서의 글자 폭을 유지하자 기준 Native와 WASM 모두 두 쪽이 100.00%가 됐다. 독일 문서는 중복된 같은 계열의 글꼴 후보들을 정리해 WASM의 윤곽선 등록 한도 안에서 검증했다.

## 전쪽 비교

[전쪽 수치](../assets/integration_10879_10902_20261227/pages.tsv) · [공급 파일](../assets/integration_10879_10902_20261227/font-files.tsv) · [측정 경로와 해시](../assets/integration_10879_10902_20261227/provenance.tsv)

| 입력 | 경로 | 쪽수 | devel 최저 | 후보 최저 | 최저 쪽 | 98% 미만 | 제출표보다 낮은 행 | devel보다 낮은 행 |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| pol | native | 264 | 78.57 | 99.75 | 20 | 0 | 5 | 0 |
| pol | wasm | 264 | 76.75 | 99.72 | 20 | 0 | 4 | 0 |
| ger | native | 264 | 49.58 | 98.47 | 254 | 0 | 0 | 0 |
| ger | wasm | 264 | 49.67 | 98.47 | 254 | 0 | 0 | 0 |

[제출표와의 차이](../assets/integration_10879_10902_20261227/vs-pr.tsv)를 한 쪽씩 분리했다. [같은 조건의 원 head와 재비교한 표](../assets/integration_10879_10902_20261227/direct.tsv)에는 출력과 기준 PDF 래스터의 SHA-256도 담았다. [대표 차이와 판독](../assets/integration_10879_10902_20261227/drops/README.md)을 함께 확인한다.

### 대표 판독

독일 자료 첫 그림의 창 복원과 254쪽 참고문헌의 잔여 자간 차이를 구분했다.

- native 107쪽 [겹침](../assets/integration_10879_10902_20261227/figures/candidate/native/pol/overlay_107.png) · [나란히 보기](../assets/integration_10879_10902_20261227/figures/candidate/native/pol/review_107.png)
- wasm 107쪽 [겹침](../assets/integration_10879_10902_20261227/figures/candidate/wasm/pol/overlay_107.png) · [나란히 보기](../assets/integration_10879_10902_20261227/figures/candidate/wasm/pol/review_107.png)
경찰청 문서의 43번 각주 끝은 107쪽에 남고 44번은 참조만 107쪽에 남으며 세 줄 모두 108쪽으로 이어진다. 독일 자료는 2022 출처의 인쇄본을 분리하고 원본과 대응하는 한글 2020 인쇄본으로 대조했다. [각주와 쪽 번호 판독](../assets/integration_10879_10902_20261227/structure/README.md)에서 보조본과 경계를 구분했다.
## 조판 원칙 준수 검토

| 검토 항목 | 판정 | 근거 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 충족 | 고정한 12건의 원 head·검토 시점 상태와 [통합 검증](../assets/integration_10879_10902_20261227/README.md)을 구분했다. |
| 기존 이슈·해결 PR의 선행 분석 | 충족 | 구역 번호 이월과 각주 줄의 제출 전 상태와 ca070aaf74의 증상을 구분해 대조했다. |
| 구현 근거와 일반성 | 충족 | 앞 구역의 마지막 번호를 더한 뒤 홀짝을 판정하고 각주 줄에만 저장 높이 허용 오차를 적용했다. |
| 측정·배치 일관성 | 충족 | 실제 번호와 머리말을 쪽 트리에서 확인하고, 44번 참조와 본문을 따로 대조했다. |
| 리베이스 반영 PR의 기능 보존 | 충족 | #10901을 포함한 고정 devel 위에서 셀 첫 문단의 시작 원점과 위쪽 캡션을 모두 유지했다. |
| 최종 출력 소비 계약 | 충족 | Native Skia와 웹 WASM Canvas에서 동일 인쇄 기준으로 대조했다. 실제 번호와 머리말을 쪽 트리에서 확인하고, 44번 참조와 본문을 따로 대조했다. |
| 분할·이어받기 계약 | 충족 | 경찰청 107쪽의 43번, 독일 47~49쪽에서 67·71번의 끝 글자 소속을 인쇄본과 확인했다. |
| 줄 소속과 점유 높이 | 충족 | 본문 호출은 앞쪽에 남기고 마지막 각주 줄만 남은 높이와 비교했다. |
| 사례와 증거의 독립성 | 충족 | [입력과 독립 Print의 해시](../assets/integration_10879_10902_20261227/documents.tsv)를 검증하고 기존 코드의 출력과 대조했다. |
| 기준값 변경 | 비해당 | 원 PR과 이 검토에서 해당 비교 기준을 낮추지 않았다. |
| 회귀 추가·변경의 선행 조건 | 충족 | 실물 회귀 경계의 두 경로 실측 및 문서별 입력을 위 표와 [증적](../assets/integration_10879_10902_20261227/README.md)에 남겼다. |
| 90% 통과 후 확대 판독 | 충족 | 독일 자료 첫 그림의 창 복원과 254쪽 참고문헌의 잔여 자간 차이를 구분했다. |
| 주장과 검증 범위 | 충족 | 주장한 범위와 추가 대조군의 결과를 분리했다. 제출표와 다른 행은 동일 조건 원 head의 [직접 대조](../assets/integration_10879_10902_20261227/direct-summary.tsv)에 연결했다. |

## Merge 후 contributor PR comment 계획

쪽 번호와 각주 회귀 결과, 실제 인쇄 입력의 차이, 메인터너 보정 범위, 남은 차이와 최종 CI·병합 SHA로 고정한 비교표 및 대표 이미지를 기여자에게 안내한다.

planet6897님께 원 기여의 효과와 최종 검증 결과를 설명하고, 병합 SHA·통합 PR·실제 CI 결과와 이 검토 문서를 연결한다. [원본·인쇄본](../assets/integration_10879_10902_20261227/documents.tsv)과 [이미지 해시](../assets/integration_10879_10902_20261227/images.tsv)를 대조해 Native·WASM의 다음 쪽을 병합 SHA의 review·overlay 쌍으로 첨부한다. pol 107·108·243·244쪽, ger 1·48쪽.
