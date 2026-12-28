# PR #10977 검토 — 표 삽입과 뒤쪽 서식·개체 순서

## 최종 판정

**메인터너 보정 후 수용 가능**

postmelee가 혼합 표의 본문 누락과 빈 줄의 중복 점유를 보정한 통합 후보에 한해 수용한다. 검증한 코드와 입력은 `86adadace9dd`이다. [통합 PR #11070](https://github.com/edwardkim/rhwp/pull/11070)의 [코드 제출본 `7bc15a150148`의 CI](https://github.com/edwardkim/rhwp/actions/runs/52259450797)가 통과했다. 최종 문서 커밋의 검사와 병합 가능 여부를 다시 확인한다.

## 반영 범위

[turbobit의 원 PR](https://github.com/edwardkim/rhwp/pull/10977)에서 검토한 head는 `e88ea87df639a46c2533b5c5ba9903c3bb81c3c1`이다. [통합 검토 기록](../assets/layout9-20261228/README.md)의 기준판과 후보에서 확인했다. 원 저자와 커밋 메시지를 보존했다. 체리픽과 리베이스에서 충돌은 없었다.

| 순서 | 원본 커밋 | 통합 커밋 |
| ---: | --- | --- |
| 1 | `aea6677ca68db28825eea9d3b365b13679de576a` | `3e44e86bb261014a6952a7858a2f0d061b31f30e` |
| 2 | `e88ea87df639a46c2533b5c5ba9903c3bb81c3c1` | `a89d3ef05152cdd6f9362b0967163447d303cc1a` |

## 조판 원칙과 구현 검증

[이슈 #10908](https://github.com/edwardkim/rhwp/issues/10908)의 `createTableEx` 경로를 검토했다. `control_insert_index`가 삽입 순서를 정하고 `shift_for_inline_control_insert`가 UTF-16 글자 위치와 서식·범위·누름틀을 함께 옮긴다. 표 뒤의 굵은 글자, 표와 수식의 순서, 누름틀 값이 편집 직후와 두 형식의 재열기에서 유지되는지 확인했다. 쪽 나눔에는 #10980의 혼합 표 처리도 필요하다.

인라인 표와 따로 자리를 차지하는 표가 한 문단에 있으면 글줄을 누락했다. #10980과 함께 보정했다. [22개 표 삽입 사례](../assets/layout9-20261228/insert-pages.tsv)는 기여자가 보고한 한글 2024 인쇄 쪽수와 대조했다. [실물 본문 검사](../assets/layout9-20261228/insert-text.tsv)는 모델과 바깥 글줄을 분리한다.

[`issue_10908_inline_table_insert_coords`](../../../tests/cases/issue_10908_inline_table_insert_coords.rs) 4건 통과. [메인테이너 보정과 반례](../assets/layout9-20261228/README.md)는 `f4b32307ad25`, 회귀 검사는 `ee356aa0626e`에 반영했다.

| 인쇄 대조 문서 | 쪽수 | Native 최저 | fresh WASM 최저 |
| --- | ---: | ---: | ---: |
| inline-table-insert | 1 | 100.00% | 100.00% |

[입력·독립 Print PDF](../assets/layout9-20261228/inputs.tsv)와 [전체 페이지 값](../assets/layout9-20261228/source-pages.tsv)을 확인했다. 기준판보다 낮아진 쪽과 쪽수 불일치는 없다. 제출값보다 낮은 쪽이 없다.

표 삽입 실험에서 교육부 문서는 편집 시 7쪽, 재열기 시 6쪽이다. 기준판의 재열기 쪽수와 같고 [쪽 번호·공백을 뺀 3,095자와 그림 세 개](../assets/layout9-20261228/moe.tsv)는 보존됐다. 이 재열기 차이는 남아 있다.

## Merge 후 contributor PR comment 계획

원 head와 위 커밋 대조표를 기준으로 [통합 검토](pr_11070_review.md)의 병합 SHA, 원 저자, 보정 범위와 검증 결과를 Comment 리뷰에 남긴다.

표 뒤의 글자 서식과 누름틀 값, 수식 순서를 보존했습니다. 혼합 표 문단에서 사라지던 본문과 저장 후 두 쪽이 세 쪽으로 늘던 두 사례는 통합 과정에서 보정했습니다. 추가 표 삽입 22건의 편집 쪽수는 모두 한글과 같고 재열기는 21건이 일치합니다. 교육부 문서의 재열기는 기존과 같은 6쪽으로, 편집 화면 7쪽과 다릅니다. 쪽 번호와 공백을 제외한 3,095자와 그림 3개는 보존됐습니다.

독립 인쇄본과 대조한 아래 2개 출력의 [판독·겹침 이미지](../assets/layout9-20261228/closing/)를 병합 SHA에 고정한다. [전체 수치](../assets/layout9-20261228/closing.tsv)의 pixel match와 visual_accuracy_proxy_percent는 자동 일치율 보조값이다. 최종 판정에는 위 본문·개체 관계와 원본 대조를 함께 적용했다.

| 입력과 쪽 | 경로 | 픽셀 일치율(%) | 내용 픽셀 일치율(%) | 실루엣(%) |
| --- | --- | ---: | ---: | ---: |
| inline-table-insert 1쪽 | [native](../assets/layout9-20261228/closing/native/inline-table-insert-001.png) · [겹침](../assets/layout9-20261228/closing/native/inline-table-insert-001-overlay.png) | 99.14510 | 36.67055 | 100.00 |
| inline-table-insert 1쪽 | [wasm](../assets/layout9-20261228/closing/wasm/inline-table-insert-001.png) · [겹침](../assets/layout9-20261228/closing/wasm/inline-table-insert-001-overlay.png) | 99.03970 | 32.26445 | 100.00 |
