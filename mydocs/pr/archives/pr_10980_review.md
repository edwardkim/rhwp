# PR #10980 검토 — 좁은 표와 넓은 표를 함께 넣은 문단

## 최종 판정

**메인터너 보정 후 수용 가능**

postmelee가 혼합 표의 본문 누락과 빈 줄의 중복 점유를 보정한 통합 후보에 한해 수용한다. 검증한 코드와 입력은 `86adadace9dd`이다. [통합 PR #11070](https://github.com/edwardkim/rhwp/pull/11070)의 [코드 제출본 `7bc15a150148`의 CI](https://github.com/edwardkim/rhwp/actions/runs/52259450797)가 통과했다. 최종 문서 커밋의 검사와 병합 가능 여부를 다시 확인한다.

## 반영 범위

[turbobit의 원 PR](https://github.com/edwardkim/rhwp/pull/10980)에서 검토한 head는 `1cc2c4364a394c86958ffb4ede8bd9c4e6d5f315`이다. [통합 검토 기록](../assets/layout9-20261228/README.md)의 기준판과 후보에서 확인했다. 원 저자와 커밋 메시지를 보존했다. 체리픽과 리베이스에서 충돌은 없었다.

| 순서 | 원본 커밋 | 통합 커밋 |
| ---: | --- | --- |
| 7 | `02d7ef55dc6bd8c960582c3c7b553880a7d4fead` | `22ff89eedb9385444a4fab1e3e3a83d6cd0196bc` |
| 8 | `1cc2c4364a394c86958ffb4ede8bd9c4e6d5f315` | `4a339631bdd633b79d4741ebdf25fdc1a12b1af3` |

## 조판 원칙과 구현 검증

[이슈 #10911](https://github.com/edwardkim/rhwp/issues/10911)의 넓은 표가 독립된 줄을 차지해도 작은 표와 함께 놓인 바깥 글줄은 남아야 한다. `line_breaking`의 표 폭 소비와 `height_measurer`의 줄 소속 판정, 쪽 배치와 실제 본문 출력을 대조했다. 표의 순서·높이·개수, 뒤 문단의 위치를 바꾼 경우를 검사했다.

표를 실제 위치에 삽입하는 #10977과 함께 적용했다. #10979 직후 적용한 커밋은 주변 문맥이 달라져 문맥을 제외한 패치도 대조했다. [#10916](https://github.com/edwardkim/rhwp/issues/10916)의 자리 차지 표와 인라인 표가 함께 있을 때도 본문을 두 번 예약하지 않도록 보정했다. [경계 검증](../assets/layout9-20261228/README.md)과 [본문 대조](../assets/layout9-20261228/insert-text.tsv)를 참조한다.

[`issue_10911_mixed_inline_tables`](../../../tests/cases/issue_10911_mixed_inline_tables.rs) 7건 통과. [메인테이너 보정과 반례](../assets/layout9-20261228/README.md)는 `f4b32307ad25`, 회귀 검사는 `ee356aa0626e`에 반영했다.

| 인쇄 대조 문서 | 쪽수 | Native 최저 | fresh WASM 최저 |
| --- | ---: | ---: | ---: |
| mixed-inline-tables | 1 | 100.00% | 100.00% |

[입력·독립 Print PDF](../assets/layout9-20261228/inputs.tsv)와 [전체 페이지 값](../assets/layout9-20261228/source-pages.tsv)을 확인했다. 기준판보다 낮아진 쪽과 쪽수 불일치는 없다. 제출값보다 낮은 쪽이 없다.

표 삽입 실험에서 교육부 문서는 편집 시 7쪽, 재열기 시 6쪽이다. 기준판의 재열기 쪽수와 같고 [쪽 번호·공백을 뺀 3,095자와 그림 세 개](../assets/layout9-20261228/moe.tsv)는 보존됐다. 이 재열기 차이는 남아 있다.

## Merge 후 contributor PR comment 계획

원 head와 위 커밋 대조표를 기준으로 [통합 검토](pr_11070_review.md)의 병합 SHA, 원 저자, 보정 범위와 검증 결과를 Comment 리뷰에 남긴다.

좁은 표와 넓은 표가 섞인 문단에서 글과 표 순서를 확인했습니다. 자리 차지 표와 인라인 표가 함께 있을 때 일부 본문이 빠지거나 빈 줄이 두 번 높이를 차지해 통합 과정에서 보정했습니다. 6종의 본문 대조 24건에서 불일치가 12건에서 0건으로 줄었습니다. 이 결과는 혼합 표 사례에 한정됩니다.

독립 인쇄본과 대조한 아래 2개 출력의 [판독·겹침 이미지](../assets/layout9-20261228/closing/)를 병합 SHA에 고정한다. [전체 수치](../assets/layout9-20261228/closing.tsv)의 pixel match와 visual_accuracy_proxy_percent는 자동 일치율 보조값이다. 최종 판정에는 위 본문·개체 관계와 원본 대조를 함께 적용했다.

| 입력과 쪽 | 경로 | 픽셀 일치율(%) | 내용 픽셀 일치율(%) | 실루엣(%) |
| --- | --- | ---: | ---: | ---: |
| mixed-inline-tables 1쪽 | [native](../assets/layout9-20261228/closing/native/mixed-inline-tables-001.png) · [겹침](../assets/layout9-20261228/closing/native/mixed-inline-tables-001-overlay.png) | 98.26080 | 33.37920 | 100.00 |
| mixed-inline-tables 1쪽 | [wasm](../assets/layout9-20261228/closing/wasm/mixed-inline-tables-001.png) · [겹침](../assets/layout9-20261228/closing/wasm/mixed-inline-tables-001-overlay.png) | 98.13104 | 30.89566 | 100.00 |
