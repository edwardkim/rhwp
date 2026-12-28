# PR #10980 검토 — 좁은 표와 넓은 표를 함께 넣은 문단

## 최종 판정

**메인터너 보정 후 수용 가능**

postmelee가 혼합 표의 본문 누락과 빈 줄의 중복 점유를 보정한 통합 후보에 한해 수용한다. 검증한 코드와 입력은 `4698b2c191ca`이다. 통합 PR의 최신 CI 통과와 충돌 여부, 작업지시자의 병합 승인을 확인한 뒤 병합한다.

## 반영 범위

[turbobit의 원 PR](https://github.com/edwardkim/rhwp/pull/10980)에서 검토한 head는 `1cc2c4364a394c86958ffb4ede8bd9c4e6d5f315`이다. [통합 검토 기록](../assets/layout9-20261228/README.md)의 기준판과 후보에서 확인했다. 원 저자와 커밋 메시지를 보존했다. 체리픽과 리베이스에서 충돌은 없었다.

| 순서 | 원본 커밋 | 통합 커밋 |
| ---: | --- | --- |
| 7 | `02d7ef55dc6bd8c960582c3c7b553880a7d4fead` | `9ac0db6cd7a1497cd6d59af7e7ba0343ba312a38` |
| 8 | `1cc2c4364a394c86958ffb4ede8bd9c4e6d5f315` | `ad1a151e185096beb19f094c993edf9d1512bdb2` |

## 조판 원칙과 구현 검증

[이슈 #10911](https://github.com/edwardkim/rhwp/issues/10911)의 넓은 표가 독립된 줄을 차지해도 작은 표와 함께 놓인 바깥 글줄은 남아야 한다. `line_breaking`의 표 폭 소비와 `height_measurer`의 줄 소속 판정, 쪽 배치와 실제 본문 출력을 대조했다. 표의 순서·높이·개수, 뒤 문단의 위치를 바꾼 경우를 검사했다.

표를 실제 위치에 삽입하는 #10977과 함께 적용했다. #10979 직후 적용한 커밋은 주변 문맥이 달라져 문맥을 제외한 패치도 대조했다. [#10916](https://github.com/edwardkim/rhwp/issues/10916)의 자리 차지 표와 인라인 표가 함께 있을 때도 본문을 두 번 예약하지 않도록 보정했다. [경계 검증](../assets/layout9-20261228/README.md)과 [본문 대조](../assets/layout9-20261228/insert-text.tsv)를 참조한다.

[`issue_10911_mixed_inline_tables`](../../../tests/cases/issue_10911_mixed_inline_tables.rs) 7건 통과. [메인테이너 보정과 반례](../assets/layout9-20261228/README.md)는 `458868c50aea`, 회귀 검사는 `9b51d7fa29af`에 반영했다.

| 인쇄 대조 문서 | 쪽수 | Native 최저 | fresh WASM 최저 |
| --- | ---: | ---: | ---: |
| mixed-inline-tables | 1 | 100.00% | 100.00% |

[입력·독립 Print PDF](../assets/layout9-20261228/inputs.tsv)와 [전체 페이지 값](../assets/layout9-20261228/source-pages.tsv)을 확인했다. 기준판보다 낮아진 쪽과 쪽수 불일치는 없다. 제출값보다 낮은 쪽이 없다.

표 삽입 실험에서 교육부 문서는 편집 시 7쪽, 재열기 시 6쪽이다. 기준판의 재열기 쪽수와 같고 [쪽 번호·공백을 뺀 3,095자와 그림 세 개](../assets/layout9-20261228/moe.tsv)는 보존됐다. 이 재열기 차이는 남아 있다.
