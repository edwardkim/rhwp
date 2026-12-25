# PR #10817 검토 — fix(layout): 글자처럼 취급한 표가 든 줄도 양쪽 맞춤한다 (#10814)

## 최종 판정

**메인터너 보정 후 승인** 원 head `a03893547a80cc52838f430cca6289cc43c6f47d`와 최초 통합 검증 코드 `0ea7474847f139aba9ab5eb4295aedbf98a7e65b`를 구분했다. 병합 전 조건은 통합 CI 통과와 원 PR head 일치다.

## 접수와 적용

| 원 PR | 작성자 | 원 기준 | 변경 규모 | 접수 시 병합 상태 |
| --- | --- | --- | --- | --- |
| [#10817](https://github.com/edwardkim/rhwp/pull/10817) | turbobit | `1426961dae8170a432b3dfe3b4db5450a903c392` | 18파일 +312 −28 | MERGEABLE |

통합 기준 `dd02c9d02b92115294c81d1a57dc735cced24d2e`에서 검토자 jangster77 배정을 확인한 뒤 적용했다. 작성자와 원 커밋을 대조했다.

- `65df4385aa0a` → `9b7a96e012b2`
- `a03893547a80` → `9e4ede4822e4`

## 수정 내용과 검증

글자처럼 취급한 표가 있는 줄의 가용 폭에서 표와 양쪽 여백을 빼고, 남은 폭만 본문 공백에 배분한다. 표와 글자 사이 공백과 줄 끝 공백을 구분한다. [보정 근거](../../working/task_m100_10814_stage1.md)에 표시한 호환 세대와 표 경계 차이를 대조했다. 중첩 표를 바로 펼칠 때 부모 캡션이 사라지는 경우도 확인했다.

한컴 인쇄본을 기준으로 96dpi에서 Native와 WASM을 측정했다. 대표 표본과 기존 표본을 구분했다. 원 PR에 전쪽 TSV가 없는 사례는 본문에서 직접 제시한 쪽을 따로 점검한다.

휴먼명조 TrueType을 공급한 표 문단은 렌더링 사본에서만 줄을 갱신한다. 아동정책 19·30쪽은 잘린 그림의 인쇄 시작점과 마스크를 대조했다. 불투명 표본이 사라져 흰 사각형이 남는 반례는 전쪽 평균과 분리해 [Native 출력 검사](../../../tests/cases/native_output_device_surface.rs)로 확인했다.

화학제품 연구 보고서의 [저장 제품](../../../samples/issue6782/MANIFEST.json)은 한컴 2010이다. 한컴 2020으로 다시 인쇄한 정상 원본을 전쪽 판정에 사용했다. 파일명이 같은 저장소 최상위의 과거 인쇄본과 경로·해시를 구분한다. 한컴 2024 인쇄본은 F13 객체가 /HCI로 끝나며 Encoding과 DescendantFonts가 없다. 2020 인쇄본은 /HCI#20Poppy로 연결되며 두 인쇄본의 서술자 이름은 /INPILL+Gulim이다. 글꼴 이름만으로 실제 사용 서체를 단정하지 않았다.

[이전 Native 진단](../assets/oldest-batch36-20261225/10817/chemical-font-diagnosis.json)은 `39a5c6a04c62a4956e392a12b0af5d68133b072c`에서 측정했다. 2024 원본의 결과는 19쪽 71.89%, 20쪽 61.07%, 21쪽 78.03%, 91쪽 96.51%였다. 같은 PDF 내부의 글꼴 참조를 메모리에서 다시 연결한 실험과 이 과거 측정은 공식 판정에서 제외했다. [현재 인쇄본별 결과](../assets/oldest-batch36-20261225/10817/print-generations.json)에서 2024 원본은 원 PR이 제시한 95쪽만 별도 확인했으며 전체 문서가 통과했다고 판정하지 않았다.

[native 쪽별 대조](../assets/oldest-batch36-20261225/10817/raw-verified-native.tsv) · [2020 판정 PDF](../../../pdf/issue10814/1480000-201900042-chemical-product-labeling-study-2020.pdf) 103쪽 최저 99.40% · [2024 진단 PDF](../../../pdf/issue10814/1480000-201900042-chemical-product-labeling-study-2024.pdf) [95쪽 TSV](../assets/oldest-batch36-20261225/10817/native/1480000-201900042-chemical-product-labeling-study-2024/candidate.tsv) 100.00%.

아동정책 native 2024 19쪽 95.76% → 99.99% · [나란히 보기](../assets/oldest-batch36-20261225/10817/native/child_policy_top_caption_charts-2024/review_019.png) · [겹쳐 보기](../assets/oldest-batch36-20261225/10817/native/child_policy_top_caption_charts-2024/overlay_019.png)

아동정책 native 2024 30쪽 97.96% → 99.98% · [나란히 보기](../assets/oldest-batch36-20261225/10817/native/child_policy_top_caption_charts-2024/review_030.png) · [겹쳐 보기](../assets/oldest-batch36-20261225/10817/native/child_policy_top_caption_charts-2024/overlay_030.png)

[wasm 쪽별 대조](../assets/oldest-batch36-20261225/10817/raw-verified-wasm.tsv) · [2020 판정 PDF](../../../pdf/issue10814/1480000-201900042-chemical-product-labeling-study-2020.pdf) 103쪽 최저 98.61% · [2024 진단 PDF](../../../pdf/issue10814/1480000-201900042-chemical-product-labeling-study-2024.pdf) [95쪽 TSV](../assets/oldest-batch36-20261225/10817/wasm/1480000-201900042-chemical-product-labeling-study-2024/candidate.tsv) 100.00%.

아동정책 wasm 2024 19쪽 95.76% → 99.99% · [나란히 보기](../assets/oldest-batch36-20261225/10817/wasm/child_policy_top_caption_charts-2024/review_019.png) · [겹쳐 보기](../assets/oldest-batch36-20261225/10817/wasm/child_policy_top_caption_charts-2024/overlay_019.png)

아동정책 wasm 2024 30쪽 97.96% → 99.98% · [나란히 보기](../assets/oldest-batch36-20261225/10817/wasm/child_policy_top_caption_charts-2024/review_030.png) · [겹쳐 보기](../assets/oldest-batch36-20261225/10817/wasm/child_policy_top_caption_charts-2024/overlay_030.png)

| 문서 | 경로 | 쪽수 | 최저 raw | 98% 미만 쪽 | 원 PR 대비 하락 | 기준판 대비 하락 |
| --- | --- | ---: | ---: | --- | --- | --- |
| 1480000-201900042-chemical-product-labeling-study | native | 103 | 99.40% | 없음 | 없음 | 없음 |
| 156562368_inline_tac_table_line_advance | native | 12 | 99.06% | 없음 | 없음 | 없음 |
| 156745974_tac_object_line_spacing | native | 13 | 99.68% | 없음 | 없음 | 없음 |
| chemical-labeling | native | 103 | 99.65% | 없음 | 없음 | 없음 |
| child_policy_top_caption_charts | native | 34 | 99.35% | 없음 | 없음 | 없음 |
| inline-table-row-width | native | 1 | 100.00% | 없음 | 없음 | 없음 |
| justified-inline-table-row | native | 1 | 100.00% | 없음 | 없음 | 없음 |
| s28-linehead-X7_body_narrow_long | native | 1 | 100.00% | 없음 | 없음 | 없음 |
| tac-case-002 | native | 1 | 100.00% | 없음 | 없음 | 없음 |
| tac-case-003 | native | 1 | 100.00% | 없음 | 없음 | 없음 |
| tac-case-004 | native | 1 | 100.00% | 없음 | 없음 | 없음 |
| tac-case-005 | native | 1 | 100.00% | 없음 | 없음 | 없음 |
| 1480000-201900042-chemical-product-labeling-study | wasm | 103 | 98.61% | 없음 | 없음 | 없음 |
| 156562368_inline_tac_table_line_advance | wasm | 12 | 99.05% | 없음 | 없음 | 없음 |
| 156745974_tac_object_line_spacing | wasm | 13 | 99.76% | 없음 | 없음 | 없음 |
| chemical-labeling | wasm | 103 | 98.61% | 없음 | 없음 | 없음 |
| child_policy_top_caption_charts | wasm | 34 | 99.30% | 없음 | 없음 | 없음 |
| inline-table-row-width | wasm | 1 | 100.00% | 없음 | 없음 | 없음 |
| justified-inline-table-row | wasm | 1 | 100.00% | 없음 | 없음 | 없음 |
| s28-linehead-X7_body_narrow_long | wasm | 1 | 100.00% | 없음 | 없음 | 없음 |
| tac-case-002 | wasm | 1 | 100.00% | 없음 | 없음 | 없음 |
| tac-case-003 | wasm | 1 | 100.00% | 없음 | 없음 | 없음 |
| tac-case-004 | wasm | 1 | 100.00% | 없음 | 없음 | 없음 |
| tac-case-005 | wasm | 1 | 100.00% | 없음 | 없음 | 없음 |
| 156562368_inline_tac_table_line_advance-2020.pdf | native | 12 | 99.93% | 없음 | 개별 대조표 참조 | 없음 |
| child_policy_top_caption_charts-2024.pdf | native | 34 | 99.16% | 없음 | 개별 대조표 참조 | 없음 |
| 156562368_inline_tac_table_line_advance-2020.pdf | wasm | 12 | 99.92% | 없음 | 개별 대조표 참조 | 없음 |
| child_policy_top_caption_charts-2024.pdf | wasm | 34 | 99.17% | 없음 | 개별 대조표 참조 | 없음 |


## 메인터너 보정 근거

표가 포함된 문단의 줄 경계와 그림·캡션 위치가 인쇄 세대와 실제 공급 글꼴에 따라 달라졌다. 저장 원본을 유지하고 출력 시점의 폭 계산과 그림 전송을 보정했다.

- [분석 `3b41c3a7c9`](https://github.com/edwardkim/rhwp/commit/3b41c3a7c91ce5efbaa05e19373c98a26f339a9e) → [보정 `051d4262dd`](https://github.com/edwardkim/rhwp/commit/051d4262dd301ae2ad6a2fd75f0b49409658e9ce) 보정: #10814 인라인 표의 줄 경계와 중첩 표의 캡션·기호 전진 보존
- [분석 `701d8fc98a`](https://github.com/edwardkim/rhwp/commit/701d8fc98ab86457f72d63df065fd534a5cff5f0) → [보정 `a27fc0bf41`](https://github.com/edwardkim/rhwp/commit/a27fc0bf41a7ffbbc5656aef095096362e35f43a) 보정: #10814 한글 호환 세대 전환 시 인라인 표 문단의 줄 경계 갱신
- [분석 `80b2e951fc`](https://github.com/edwardkim/rhwp/commit/80b2e951fcc8acce544e44ae099d5ceb1b311aef) → [보정 `e15b5263f4`](https://github.com/edwardkim/rhwp/commit/e15b5263f4687e2a1008bb820ed6432a7dc5cbf6) 보정: #10814 한글 2024 인쇄에서도 큰 원본 JPEG를 띠 단위로 전송
- [분석 `7278328e4d`](https://github.com/edwardkim/rhwp/commit/7278328e4d18eb3fc5dc922d3ecda2b38292b4b1) → [보정 `0a46c3a08f`](https://github.com/edwardkim/rhwp/commit/0a46c3a08fe8aebf124c5fc5b1fd3ea964caaa8c) 보정: #10814 휴먼명조 굵기 혼용 본문의 저장 줄 경계 유지
- [분석 `13dbeaf1fa`](https://github.com/edwardkim/rhwp/commit/13dbeaf1fa5fc2bbce92b3fc5d26f2e28920308f) → [보정 `b6a523c33e`](https://github.com/edwardkim/rhwp/commit/b6a523c33e148aea6c27ace00f93e35896eee7a1) 보정: #10817 셀 그림과 출처를 한 문단에 둔 경우 캡션 띠의 저장 위치 유지
- [분석 `cb549e0bc8`](https://github.com/edwardkim/rhwp/commit/cb549e0bc8cbf8f4e864258b0d6ca48085223716) → [보정 `39a5c6a04c`](https://github.com/edwardkim/rhwp/commit/39a5c6a04c62a4956e392a12b0af5d68133b072c) 보정: 한컴 2020의 굵은 대시와 명시된 한컴바탕 글머리표 전진 및 잉크 반영
- [분석 `eec3c709c9`](https://github.com/edwardkim/rhwp/commit/eec3c709c94aa677d2b9cc3bfa29469d7ba95a3c) → [보정 `dc00456a15`](https://github.com/edwardkim/rhwp/commit/dc00456a1547fa6e8cf59a2fcd10f9f0704f1845) 보정: #10817 휴먼명조 교체 시 표 문단 줄을 갱신하고 작은 PNG의 인쇄 마스크 보존
- [분석 `31e54c591a`](https://github.com/edwardkim/rhwp/commit/31e54c591a16d9fc7767b9fd075e35ffd8afe844) → [보정 `6f594292f1`](https://github.com/edwardkim/rhwp/commit/6f594292f1fd7f52a67014fbf09fb4d0b755bfdb) 보정: #10817 작은 그림의 연속 마스크를 출력 해상도까지 유지
- [분석 `dc361c6128`](https://github.com/edwardkim/rhwp/commit/dc361c6128c47b88d3e7c52501923b5d959317a5) → [보정 `0ea7474847`](https://github.com/edwardkim/rhwp/commit/0ea7474847f139aba9ab5eb4295aedbf98a7e65b) 보정: #8483 저장된 개요 폭 비교에서 현재 한컴바탕 공급을 분리

[native 본 대조표](../assets/oldest-batch36-20261225/10817/native/pages.json) 272쪽, 최저 99.06%.

[wasm 본 대조표](../assets/oldest-batch36-20261225/10817/wasm/pages.json) 272쪽, 최저 98.61%.

[추가 세대별 인쇄 대조](../assets/oldest-batch36-20261225/10817/print-generations.json)에서 화학제품 보고서 2024년판은 95쪽만 진단했다.


[적용 커밋](../assets/oldest-batch36-20261225/cherry-pick.json) · [실행 요약](../assets/oldest-batch36-20261225/local-validation.json) · [빌드 해시](../assets/oldest-batch36-20261225/builds.json) · [검증 입력](../assets/oldest-batch36-20261225/inputs.json)

## 검증 입력과 판정 범위

본문의 인라인 표가 점유한 폭, 줄 나눔과 중첩 표 캡션을 검사했다.  통합 후보의 별도 도형 줄 보정은 [#10790 분석](../../working/task_m100_10790_stage2.md)에서 다룬다.

**검증 입력 커밋 확인 — 충족**. 검증에 사용한 문서의 경로·출처·SHA-256을 [입력 대조표](../assets/oldest-batch36-20261225/inputs.json)에 기록했다. 실제 파일과 `git show 1f5eab5dee0e177b134220b25730a0a861625bc0:<path>`의 바이트를 대조했다. 동일 바이트의 저장본은 한 경로를 공유한다. Mac에서 빌드한 Native·fresh WASM과 최소 글꼴 격리 회귀를 구분했다. [검증 명령과 결과](../assets/oldest-batch36-20261225/local-validation.json)에 집중 236건 및 전체 16127건 통과와 제외 43건을 기록했다.

## 조판 원칙 준수 검토

| 검토 항목 | 판정 | 근거 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 충족 | 통합 후보 `0ea7474847f139aba9ab5eb4295aedbf98a7e65b`, 기준 `dd02c9d02b92115294c81d1a57dc735cced24d2e`. [검사 결과](../assets/oldest-batch36-20261225/local-validation.json)와 [호스트 Native·fresh WASM 빌드](../assets/oldest-batch36-20261225/builds.json)를 대조했다. 통합 PR 제출 전 단계이며 원격 CI는 별도 확인한다. |
| 기존 이슈·해결 PR의 선행 분석 | 충족 | 이슈 #10814와 보정 전 분석 `3b41c3a7c9`, `701d8fc98a`, `80b2e951fc`, `7278328e4d`, `13dbeaf1fa`, `cb549e0bc8`, `eec3c709c9`, `31e54c591a`, `dc361c6128`을 위 원 커밋·보정 설명과 대조했다. |
| 구현 근거와 일반성 | 충족 | 인라인 표의 점유 폭과 공백 분배 기준을 구분했다. 인쇄 마스크는 불투명 표본 누락을 별도 검사했다. |
| 측정·배치 일관성 | 충족 | 본문 글꼴 전진과 표 폭을 줄 구성에 반영하고 원본에 저장한 줄과 렌더링 사본을 구분했다. |
| 리베이스 반영 PR의 기능 보존 | 충족 | [기준판 변경과 이전 검증 범위](../assets/oldest-batch36-20261225/base-update.json)를 기록했다. 최종 후보에서 쪽별 출력을 확인했다. |
| 최종 출력 소비 계약 | 충족 | [native 272쪽 최저 99.06%](../assets/oldest-batch36-20261225/10817/native/pages.json) · [wasm 272쪽 최저 98.61%](../assets/oldest-batch36-20261225/10817/wasm/pages.json)에서 Native와 fresh WASM의 인쇄 결과를 구분했다. |
| 분할·이어받기 계약 | 비해당 | 인라인 표 문단의 줄 경계 및 그림 인쇄가 대상이다. 분할 표 조각의 독립 이월 규칙은 변경하지 않았다. |
| 줄 소속과 점유 높이 | 충족 | 표 폭을 제외한 본문 공간, 그림과 출처가 있는 셀의 저장 줄·캡션을 대조했다. |
| 사례와 증거의 독립성 | 충족 | 인쇄 세대별 실제 문서와 불투명 표본의 합성 회귀를 구분했다. 손상된 2024 화학 문서는 95쪽만 별도 대조했다. |
| 기준값 변경 | 비해당 | 이번 판정을 위해 기존 보호 하한을 완화하지 않았다. [공식값과 현재값](../assets/oldest-batch36-20261225/protected-bands.tsv) |
| 회귀 추가·변경의 선행 조건 | 충족 | 전쪽 판정 표본의 두 경로 최저값과 원 PR 수치를 대조했다. 독립 한컴 인쇄 자료와 합성 계약 검사를 구분했다. |
| 90% 통과 후 확대 판독 | 충족 | 아동정책 19·30쪽 그림의 원본과 동일 좌표에서 흰 구멍을 검사했다. 인라인 표 줄바꿈과 캡션 차이는 별도 표에서 비교했다. |
| 주장과 검증 범위 | 충족 | [원 PR·적용 커밋](../assets/oldest-batch36-20261225/cherry-pick.json)과 위 쪽별 실측으로 범위를 한정한다. |

## 통합 중 발생한 #8483의 쪽 경계 회귀

기호에 쓸 글꼴을 지정한 `39a5c6a04c`에서 저장 당시 기호 폭을 계산할 때에도 같은 글꼴을 다시 지정해, 두 폭의 차이가 사라졌다. 그 결과 92쪽 마지막 글자 ‘관’이 93쪽으로 넘어갔다. `0ea7474847`은 저장 당시 폭을 비교하는 복제본에서만 새 글꼴 지정을 해제한다. 한컴 2024 PDF처럼 92쪽은 ‘행정정보화의 관’으로 끝나고 93쪽은 ‘점 및 연계효과’로 시작한다. 두 쪽의 텍스트를 합친 결과도 원문과 일치했다.

#10451과 같이 `--print-bmp-full-color`를 적용해 세 빌드의 116쪽을 대조했다. 보정 전 71·80·91·93쪽이 98% 미만이었다. 기준 → 보정 전 → 최종 최저값은 [Native](../assets/oldest-batch36-20261225/10817/outline-8483/native/comparison.tsv) 98.15% → 95.42% → 98.21%, [WASM](../assets/oldest-batch36-20261225/10817/outline-8483/wasm/comparison.tsv) 98.14% → 95.38% → 98.20%다. 93쪽은 각각 97.64% → 99.92%, 97.60% → 99.93%로 회복했다. 이 검사는 통합 중의 회귀 방지를 다룬다.

`dc00456a15` Native에서 누락된 아동정책 19·30쪽 세 영역 851·936·1406픽셀을 최종 후보의 [Native](../assets/oldest-batch36-20261225/10817/crop-coverage-native.json)와 [WASM](../assets/oldest-batch36-20261225/10817/crop-coverage-wasm.json)에서 같은 영역별로 확인했다. 두 경로 모두 흰색으로 남은 픽셀은 0개였다. 별도 합성 검사에서 불투명한 표본 (50, 110)이 빠지는 반례도 확인했다.

## #10854 CI에서 확인한 편람 바탕쪽 인쇄 보정

[첫 CI](https://github.com/edwardkim/rhwp/actions/runs/51805450739/job/160158317773)에서 편람 HWPX 140쪽의 원본 그림 네 개가 그리기 명령 12개로 전달됐다. 한컴 2024 인쇄에서 큰 본문 그림에 쓰는 분할 처리가 바탕쪽 JPEG에도 적용돼 첫 그림 한 장이 아홉 조각이 됐다. [기준 PDF와 원인 분석](../../working/task_m100_10814_master_jpeg.md)을 바탕으로 `98c2bbd5265079526bf6f8769fd5e1ef85eec23a`에서 바탕쪽 레이어가 지정된 JPEG를 한 장으로 유지했다.

- 기존 Canvas 검사의 기대값을 유지했다. 수정 후 그림별 명령 수는 1·1·1·1개, 로그인 영역 미일치 픽셀은 양방향 모두 0개였다. 본문 5·12쪽의 JPEG는 기존 3·9개 분할 검사를 통과했다.
- [최종 빌드 및 비교 기록](../assets/oldest-batch36-20261225/master-validation.json)에서 Native와 fresh WASM 각각 328쪽 및 #8483 116쪽의 RHWP·PDF PNG를 기존 증적과 대조했다. 파일별로 일치했다. [보호문서 전쪽](../assets/oldest-batch36-20261225/protected-bands.tsv)도 다시 측정했다. 편람 HWP·HWPX 140쪽은 양쪽 모두 100.00%다.
- #10855를 반영한 `af2b32b48c1c597a985a5c6146e204f218627fcf`에서 렌더러와 검증 입력이 그대로임을 확인했다. 전체 회귀 16,127건과 Studio 단위 검사 3,081건이 통과했다.

## Merge 후 contributor PR comment 계획

원 head와 병합 SHA, 검증한 범위와 한계를 `gh pr review 10817 --comment --body-file`로 전달하고 요청 정리와 종료를 확인한다.

합성 문서 1쪽과 기존 영향 18쪽에서 표의 수평 위치와 줄 경계를 비교했다. 아동정책 27·28쪽의 하락을 해소했고 19·30쪽의 작은 그림이 비지 않았다. 화학제품 연구 보고서는 한컴 2020 전쪽으로 판정하며, 2024는 글꼴 참조가 손상돼 95쪽 진단으로만 표시한다. 병합 커밋과 CI를 연결하고 게시 뒤 API로 본문·원 head 및 리뷰 요청 해소를 확인한다.

[시각 검증 지침](../../manual/verification/visual_sweep_guide.md#github-merge-comment)에 따라 병합 뒤 아래 파일을 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/oldest-batch36-20261225/`에 연결한다. 저장소와 응답의 SHA-256을 대조하고 게시 뒤 이미지 표시를 확인한다. 임시 대조 경로는 `output/pr-review/oldest-batch36-20261225/expanded/combined/integrated15/` 및 `output/pr-review/oldest-batch36-20261225/combined/print-audit/final15/`다.

### native 대조 22건

98% 미만 후보 0건. [쪽별 PNG 해시와 지표](../assets/oldest-batch36-20261225/10817/native/source-panels.json). 픽셀 일치율과 내용 보조값은 실루엣 판정과 구분한다.

| 입력 | 쪽 | raw % | 픽셀 % | 내용 보조 % | 비교 그림 |
| --- | ---: | ---: | ---: | ---: | --- |
| 1480000-201900042-chemical-product-labeling-study | 95 | 100.00 | 96.96251 | 65.93398 | [review](../assets/oldest-batch36-20261225/10817/native/1480000-201900042-chemical-product-labeling-study/review_095.png) · [overlay](../assets/oldest-batch36-20261225/10817/native/1480000-201900042-chemical-product-labeling-study/overlay_095.png) |
| 1480000-201900042-chemical-product-labeling-study-2024 | 95 | 100.00 | 96.96251 | 65.93398 | [review](../assets/oldest-batch36-20261225/10817/native/1480000-201900042-chemical-product-labeling-study-2024/review_095.png) · [overlay](../assets/oldest-batch36-20261225/10817/native/1480000-201900042-chemical-product-labeling-study-2024/overlay_095.png) |
| 156562368_inline_tac_table_line_advance | 5 | 99.98 | 96.51396 | 77.07621 | [review](../assets/oldest-batch36-20261225/10817/native/156562368_inline_tac_table_line_advance/review_005.png) · [overlay](../assets/oldest-batch36-20261225/10817/native/156562368_inline_tac_table_line_advance/overlay_005.png) |
| 156562368_inline_tac_table_line_advance | 6 | 99.06 | 92.87560 | 38.93219 | [review](../assets/oldest-batch36-20261225/10817/native/156562368_inline_tac_table_line_advance/review_006.png) · [overlay](../assets/oldest-batch36-20261225/10817/native/156562368_inline_tac_table_line_advance/overlay_006.png) |
| 156562368_inline_tac_table_line_advance | 7 | 99.98 | 96.18686 | 83.09538 | [review](../assets/oldest-batch36-20261225/10817/native/156562368_inline_tac_table_line_advance/review_007.png) · [overlay](../assets/oldest-batch36-20261225/10817/native/156562368_inline_tac_table_line_advance/overlay_007.png) |
| 156562368_inline_tac_table_line_advance | 8 | 99.94 | 95.19761 | 72.62133 | [review](../assets/oldest-batch36-20261225/10817/native/156562368_inline_tac_table_line_advance/review_008.png) · [overlay](../assets/oldest-batch36-20261225/10817/native/156562368_inline_tac_table_line_advance/overlay_008.png) |
| 156562368_inline_tac_table_line_advance | 9 | 99.36 | 92.40213 | 36.57574 | [review](../assets/oldest-batch36-20261225/10817/native/156562368_inline_tac_table_line_advance/review_009.png) · [overlay](../assets/oldest-batch36-20261225/10817/native/156562368_inline_tac_table_line_advance/overlay_009.png) |
| 156562368_inline_tac_table_line_advance | 10 | 99.98 | 96.23648 | 71.80009 | [review](../assets/oldest-batch36-20261225/10817/native/156562368_inline_tac_table_line_advance/review_010.png) · [overlay](../assets/oldest-batch36-20261225/10817/native/156562368_inline_tac_table_line_advance/overlay_010.png) |
| 156562368_inline_tac_table_line_advance | 11 | 99.58 | 93.91425 | 49.07431 | [review](../assets/oldest-batch36-20261225/10817/native/156562368_inline_tac_table_line_advance/review_011.png) · [overlay](../assets/oldest-batch36-20261225/10817/native/156562368_inline_tac_table_line_advance/overlay_011.png) |
| 156745974_tac_object_line_spacing | 7 | 99.68 | 93.11267 | 43.22003 | [review](../assets/oldest-batch36-20261225/10817/native/156745974_tac_object_line_spacing/review_007.png) · [overlay](../assets/oldest-batch36-20261225/10817/native/156745974_tac_object_line_spacing/overlay_007.png) |
| chemical-labeling | 95 | 100.00 | 96.96251 | 65.93398 | [review](../assets/oldest-batch36-20261225/10817/native/chemical-labeling/review_095.png) · [overlay](../assets/oldest-batch36-20261225/10817/native/chemical-labeling/overlay_095.png) |
| child_policy_top_caption_charts | 27 | 99.95 | 93.61499 | 37.01821 | [review](../assets/oldest-batch36-20261225/10817/native/child_policy_top_caption_charts/review_027.png) · [overlay](../assets/oldest-batch36-20261225/10817/native/child_policy_top_caption_charts/overlay_027.png) |
| child_policy_top_caption_charts | 28 | 99.94 | 93.33931 | 35.49797 | [review](../assets/oldest-batch36-20261225/10817/native/child_policy_top_caption_charts/review_028.png) · [overlay](../assets/oldest-batch36-20261225/10817/native/child_policy_top_caption_charts/overlay_028.png) |
| child_policy_top_caption_charts-2024 | 27 | 99.92 | 93.54865 | 36.49392 | [review](../assets/oldest-batch36-20261225/10817/native/child_policy_top_caption_charts-2024/review_027.png) · [overlay](../assets/oldest-batch36-20261225/10817/native/child_policy_top_caption_charts-2024/overlay_027.png) |
| child_policy_top_caption_charts-2024 | 28 | 99.86 | 93.09157 | 33.73494 | [review](../assets/oldest-batch36-20261225/10817/native/child_policy_top_caption_charts-2024/review_028.png) · [overlay](../assets/oldest-batch36-20261225/10817/native/child_policy_top_caption_charts-2024/overlay_028.png) |
| inline-table-row-width | 1 | 100.00 | 96.79728 | 39.21602 | [review](../assets/oldest-batch36-20261225/10817/native/inline-table-row-width/review_001.png) · [overlay](../assets/oldest-batch36-20261225/10817/native/inline-table-row-width/overlay_001.png) |
| justified-inline-table-row | 1 | 100.00 | 97.68933 | 47.95591 | [review](../assets/oldest-batch36-20261225/10817/native/justified-inline-table-row/review_001.png) · [overlay](../assets/oldest-batch36-20261225/10817/native/justified-inline-table-row/overlay_001.png) |
| s28-linehead-X7_body_narrow_long | 1 | 100.00 | 99.15307 | 45.60202 | [review](../assets/oldest-batch36-20261225/10817/native/s28-linehead-X7_body_narrow_long/review_001.png) · [overlay](../assets/oldest-batch36-20261225/10817/native/s28-linehead-X7_body_narrow_long/overlay_001.png) |
| tac-case-002 | 1 | 100.00 | 99.70287 | 40.83594 | [review](../assets/oldest-batch36-20261225/10817/native/tac-case-002/review_001.png) · [overlay](../assets/oldest-batch36-20261225/10817/native/tac-case-002/overlay_001.png) |
| tac-case-003 | 1 | 100.00 | 99.74261 | 46.68682 | [review](../assets/oldest-batch36-20261225/10817/native/tac-case-003/review_001.png) · [overlay](../assets/oldest-batch36-20261225/10817/native/tac-case-003/overlay_001.png) |
| tac-case-004 | 1 | 100.00 | 99.71870 | 42.60192 | [review](../assets/oldest-batch36-20261225/10817/native/tac-case-004/review_001.png) · [overlay](../assets/oldest-batch36-20261225/10817/native/tac-case-004/overlay_001.png) |
| tac-case-005 | 1 | 100.00 | 99.70130 | 42.20243 | [review](../assets/oldest-batch36-20261225/10817/native/tac-case-005/review_001.png) · [overlay](../assets/oldest-batch36-20261225/10817/native/tac-case-005/overlay_001.png) |

추가 인쇄에서 확인한 줄·그림 보정과 #8483 경계도 함께 안내한다.

156562368_inline_tac_table_line_advance-2020 [6쪽 비교](../assets/oldest-batch36-20261225/10817/native/156562368_inline_tac_table_line_advance-2020/review_006.png) [중첩](../assets/oldest-batch36-20261225/10817/native/156562368_inline_tac_table_line_advance-2020/overlay_006.png) · [8쪽 비교](../assets/oldest-batch36-20261225/10817/native/156562368_inline_tac_table_line_advance-2020/review_008.png) [중첩](../assets/oldest-batch36-20261225/10817/native/156562368_inline_tac_table_line_advance-2020/overlay_008.png) · [9쪽 비교](../assets/oldest-batch36-20261225/10817/native/156562368_inline_tac_table_line_advance-2020/review_009.png) [중첩](../assets/oldest-batch36-20261225/10817/native/156562368_inline_tac_table_line_advance-2020/overlay_009.png) · [10쪽 비교](../assets/oldest-batch36-20261225/10817/native/156562368_inline_tac_table_line_advance-2020/review_010.png) [중첩](../assets/oldest-batch36-20261225/10817/native/156562368_inline_tac_table_line_advance-2020/overlay_010.png) · [11쪽 비교](../assets/oldest-batch36-20261225/10817/native/156562368_inline_tac_table_line_advance-2020/review_011.png) [중첩](../assets/oldest-batch36-20261225/10817/native/156562368_inline_tac_table_line_advance-2020/overlay_011.png)

child_policy_top_caption_charts-2024 [19쪽 비교](../assets/oldest-batch36-20261225/10817/native/child_policy_top_caption_charts-2024/review_019.png) [중첩](../assets/oldest-batch36-20261225/10817/native/child_policy_top_caption_charts-2024/overlay_019.png) · [30쪽 비교](../assets/oldest-batch36-20261225/10817/native/child_policy_top_caption_charts-2024/review_030.png) [중첩](../assets/oldest-batch36-20261225/10817/native/child_policy_top_caption_charts-2024/overlay_030.png)

#8483 [71쪽 전](../assets/oldest-batch36-20261225/10817/outline-8483/native/before-overlay_071.png) [후](../assets/oldest-batch36-20261225/10817/outline-8483/native/after-overlay_071.png) · [80쪽 전](../assets/oldest-batch36-20261225/10817/outline-8483/native/before-overlay_080.png) [후](../assets/oldest-batch36-20261225/10817/outline-8483/native/after-overlay_080.png) · [91쪽 전](../assets/oldest-batch36-20261225/10817/outline-8483/native/before-overlay_091.png) [후](../assets/oldest-batch36-20261225/10817/outline-8483/native/after-overlay_091.png) · [92쪽 전](../assets/oldest-batch36-20261225/10817/outline-8483/native/before-overlay_092.png) [후](../assets/oldest-batch36-20261225/10817/outline-8483/native/after-overlay_092.png) · [93쪽 전](../assets/oldest-batch36-20261225/10817/outline-8483/native/before-overlay_093.png) [후](../assets/oldest-batch36-20261225/10817/outline-8483/native/after-overlay_093.png)

### wasm 대조 22건

98% 미만 후보 0건. [쪽별 PNG 해시와 지표](../assets/oldest-batch36-20261225/10817/wasm/source-panels.json). 픽셀 일치율과 내용 보조값은 실루엣 판정과 구분한다.

| 입력 | 쪽 | raw % | 픽셀 % | 내용 보조 % | 비교 그림 |
| --- | ---: | ---: | ---: | ---: | --- |
| 1480000-201900042-chemical-product-labeling-study | 95 | 100.00 | 94.88151 | 47.41206 | [review](../assets/oldest-batch36-20261225/10817/wasm/1480000-201900042-chemical-product-labeling-study/review_095.png) · [overlay](../assets/oldest-batch36-20261225/10817/wasm/1480000-201900042-chemical-product-labeling-study/overlay_095.png) |
| 1480000-201900042-chemical-product-labeling-study-2024 | 95 | 100.00 | 95.21354 | 48.92498 | [review](../assets/oldest-batch36-20261225/10817/wasm/1480000-201900042-chemical-product-labeling-study-2024/review_095.png) · [overlay](../assets/oldest-batch36-20261225/10817/wasm/1480000-201900042-chemical-product-labeling-study-2024/overlay_095.png) |
| 156562368_inline_tac_table_line_advance | 5 | 99.98 | 96.35793 | 76.22272 | [review](../assets/oldest-batch36-20261225/10817/wasm/156562368_inline_tac_table_line_advance/review_005.png) · [overlay](../assets/oldest-batch36-20261225/10817/wasm/156562368_inline_tac_table_line_advance/overlay_005.png) |
| 156562368_inline_tac_table_line_advance | 6 | 99.05 | 93.24715 | 42.21593 | [review](../assets/oldest-batch36-20261225/10817/wasm/156562368_inline_tac_table_line_advance/review_006.png) · [overlay](../assets/oldest-batch36-20261225/10817/wasm/156562368_inline_tac_table_line_advance/overlay_006.png) |
| 156562368_inline_tac_table_line_advance | 7 | 99.98 | 96.12849 | 82.86850 | [review](../assets/oldest-batch36-20261225/10817/wasm/156562368_inline_tac_table_line_advance/review_007.png) · [overlay](../assets/oldest-batch36-20261225/10817/wasm/156562368_inline_tac_table_line_advance/overlay_007.png) |
| 156562368_inline_tac_table_line_advance | 8 | 99.96 | 95.34892 | 73.55050 | [review](../assets/oldest-batch36-20261225/10817/wasm/156562368_inline_tac_table_line_advance/review_008.png) · [overlay](../assets/oldest-batch36-20261225/10817/wasm/156562368_inline_tac_table_line_advance/overlay_008.png) |
| 156562368_inline_tac_table_line_advance | 9 | 99.41 | 92.63213 | 38.93174 | [review](../assets/oldest-batch36-20261225/10817/wasm/156562368_inline_tac_table_line_advance/review_009.png) · [overlay](../assets/oldest-batch36-20261225/10817/wasm/156562368_inline_tac_table_line_advance/overlay_009.png) |
| 156562368_inline_tac_table_line_advance | 10 | 99.97 | 96.62453 | 74.67599 | [review](../assets/oldest-batch36-20261225/10817/wasm/156562368_inline_tac_table_line_advance/review_010.png) · [overlay](../assets/oldest-batch36-20261225/10817/wasm/156562368_inline_tac_table_line_advance/overlay_010.png) |
| 156562368_inline_tac_table_line_advance | 11 | 99.59 | 94.29321 | 52.00332 | [review](../assets/oldest-batch36-20261225/10817/wasm/156562368_inline_tac_table_line_advance/review_011.png) · [overlay](../assets/oldest-batch36-20261225/10817/wasm/156562368_inline_tac_table_line_advance/overlay_011.png) |
| 156745974_tac_object_line_spacing | 7 | 99.76 | 93.44269 | 46.14654 | [review](../assets/oldest-batch36-20261225/10817/wasm/156745974_tac_object_line_spacing/review_007.png) · [overlay](../assets/oldest-batch36-20261225/10817/wasm/156745974_tac_object_line_spacing/overlay_007.png) |
| chemical-labeling | 95 | 100.00 | 94.88151 | 47.41206 | [review](../assets/oldest-batch36-20261225/10817/wasm/chemical-labeling/review_095.png) · [overlay](../assets/oldest-batch36-20261225/10817/wasm/chemical-labeling/overlay_095.png) |
| child_policy_top_caption_charts | 27 | 99.94 | 93.62049 | 37.47057 | [review](../assets/oldest-batch36-20261225/10817/wasm/child_policy_top_caption_charts/review_027.png) · [overlay](../assets/oldest-batch36-20261225/10817/wasm/child_policy_top_caption_charts/overlay_027.png) |
| child_policy_top_caption_charts | 28 | 99.94 | 93.37523 | 36.13807 | [review](../assets/oldest-batch36-20261225/10817/wasm/child_policy_top_caption_charts/review_028.png) · [overlay](../assets/oldest-batch36-20261225/10817/wasm/child_policy_top_caption_charts/overlay_028.png) |
| child_policy_top_caption_charts-2024 | 27 | 99.91 | 93.60074 | 37.17601 | [review](../assets/oldest-batch36-20261225/10817/wasm/child_policy_top_caption_charts-2024/review_027.png) · [overlay](../assets/oldest-batch36-20261225/10817/wasm/child_policy_top_caption_charts-2024/overlay_027.png) |
| child_policy_top_caption_charts-2024 | 28 | 99.84 | 93.14769 | 34.27612 | [review](../assets/oldest-batch36-20261225/10817/wasm/child_policy_top_caption_charts-2024/review_028.png) · [overlay](../assets/oldest-batch36-20261225/10817/wasm/child_policy_top_caption_charts-2024/overlay_028.png) |
| inline-table-row-width | 1 | 100.00 | 96.79515 | 39.18591 | [review](../assets/oldest-batch36-20261225/10817/wasm/inline-table-row-width/review_001.png) · [overlay](../assets/oldest-batch36-20261225/10817/wasm/inline-table-row-width/overlay_001.png) |
| justified-inline-table-row | 1 | 100.00 | 97.68922 | 47.95338 | [review](../assets/oldest-batch36-20261225/10817/wasm/justified-inline-table-row/review_001.png) · [overlay](../assets/oldest-batch36-20261225/10817/wasm/justified-inline-table-row/overlay_001.png) |
| s28-linehead-X7_body_narrow_long | 1 | 100.00 | 99.15262 | 45.58103 | [review](../assets/oldest-batch36-20261225/10817/wasm/s28-linehead-X7_body_narrow_long/review_001.png) · [overlay](../assets/oldest-batch36-20261225/10817/wasm/s28-linehead-X7_body_narrow_long/overlay_001.png) |
| tac-case-002 | 1 | 100.00 | 99.70220 | 40.79447 | [review](../assets/oldest-batch36-20261225/10817/wasm/tac-case-002/review_001.png) · [overlay](../assets/oldest-batch36-20261225/10817/wasm/tac-case-002/overlay_001.png) |
| tac-case-003 | 1 | 100.00 | 99.73969 | 46.13240 | [review](../assets/oldest-batch36-20261225/10817/wasm/tac-case-003/review_001.png) · [overlay](../assets/oldest-batch36-20261225/10817/wasm/tac-case-003/overlay_001.png) |
| tac-case-004 | 1 | 100.00 | 99.71747 | 42.36318 | [review](../assets/oldest-batch36-20261225/10817/wasm/tac-case-004/review_001.png) · [overlay](../assets/oldest-batch36-20261225/10817/wasm/tac-case-004/overlay_001.png) |
| tac-case-005 | 1 | 100.00 | 99.69984 | 41.94529 | [review](../assets/oldest-batch36-20261225/10817/wasm/tac-case-005/review_001.png) · [overlay](../assets/oldest-batch36-20261225/10817/wasm/tac-case-005/overlay_001.png) |

추가 인쇄에서 확인한 줄·그림 보정과 #8483 경계도 함께 안내한다.

156562368_inline_tac_table_line_advance-2020 [6쪽 비교](../assets/oldest-batch36-20261225/10817/wasm/156562368_inline_tac_table_line_advance-2020/review_006.png) [중첩](../assets/oldest-batch36-20261225/10817/wasm/156562368_inline_tac_table_line_advance-2020/overlay_006.png) · [8쪽 비교](../assets/oldest-batch36-20261225/10817/wasm/156562368_inline_tac_table_line_advance-2020/review_008.png) [중첩](../assets/oldest-batch36-20261225/10817/wasm/156562368_inline_tac_table_line_advance-2020/overlay_008.png) · [9쪽 비교](../assets/oldest-batch36-20261225/10817/wasm/156562368_inline_tac_table_line_advance-2020/review_009.png) [중첩](../assets/oldest-batch36-20261225/10817/wasm/156562368_inline_tac_table_line_advance-2020/overlay_009.png) · [10쪽 비교](../assets/oldest-batch36-20261225/10817/wasm/156562368_inline_tac_table_line_advance-2020/review_010.png) [중첩](../assets/oldest-batch36-20261225/10817/wasm/156562368_inline_tac_table_line_advance-2020/overlay_010.png) · [11쪽 비교](../assets/oldest-batch36-20261225/10817/wasm/156562368_inline_tac_table_line_advance-2020/review_011.png) [중첩](../assets/oldest-batch36-20261225/10817/wasm/156562368_inline_tac_table_line_advance-2020/overlay_011.png)

child_policy_top_caption_charts-2024 [19쪽 비교](../assets/oldest-batch36-20261225/10817/wasm/child_policy_top_caption_charts-2024/review_019.png) [중첩](../assets/oldest-batch36-20261225/10817/wasm/child_policy_top_caption_charts-2024/overlay_019.png) · [30쪽 비교](../assets/oldest-batch36-20261225/10817/wasm/child_policy_top_caption_charts-2024/review_030.png) [중첩](../assets/oldest-batch36-20261225/10817/wasm/child_policy_top_caption_charts-2024/overlay_030.png)

#8483 [71쪽 전](../assets/oldest-batch36-20261225/10817/outline-8483/wasm/before-overlay_071.png) [후](../assets/oldest-batch36-20261225/10817/outline-8483/wasm/after-overlay_071.png) · [80쪽 전](../assets/oldest-batch36-20261225/10817/outline-8483/wasm/before-overlay_080.png) [후](../assets/oldest-batch36-20261225/10817/outline-8483/wasm/after-overlay_080.png) · [91쪽 전](../assets/oldest-batch36-20261225/10817/outline-8483/wasm/before-overlay_091.png) [후](../assets/oldest-batch36-20261225/10817/outline-8483/wasm/after-overlay_091.png) · [92쪽 전](../assets/oldest-batch36-20261225/10817/outline-8483/wasm/before-overlay_092.png) [후](../assets/oldest-batch36-20261225/10817/outline-8483/wasm/after-overlay_092.png) · [93쪽 전](../assets/oldest-batch36-20261225/10817/outline-8483/wasm/before-overlay_093.png) [후](../assets/oldest-batch36-20261225/10817/outline-8483/wasm/after-overlay_093.png)
