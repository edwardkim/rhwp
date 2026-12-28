# PR #10977 검토 — 표 삽입과 뒤쪽 서식·개체 순서

## 최종 판정

**메인터너 보정 후 수용 가능**

postmelee가 혼합 표의 본문 누락과 빈 줄의 중복 점유를 보정한 통합 후보에 한해 수용한다. 검증한 코드와 입력은 `86adadace9dd`이다. 통합 PR의 최신 CI 통과와 충돌 여부, 작업지시자의 병합 승인을 확인한 뒤 병합한다.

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
