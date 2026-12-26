# PR #10832 검토 — 표 칸 오른쪽 정렬과 공개 글꼴의 기호 대체

[원 PR](https://github.com/edwardkim/rhwp/pull/10832)의 작성자는 jwgo이며 검토한 head는 `af6f3650c5263789632fb4b4cac68de1aa1ba73e`이다.
[조판 11건 통합](../assets/layout11-20261226/README.md)의 1번째 PR이다. 기여자의 커밋을 충돌 없이 적용했다.
별도 선행 PR을 요구하는 변경은 확인되지 않았다. 겹치는 조판 경로는 전체 적용 뒤 `6bdb7cfe106b`에서 검증했다.

| 적용 순서 | 원 커밋 | 통합 커밋 |
| ---: | --- | --- |
| 1 | `af6f3650c5263789632fb4b4cac68de1aa1ba73e` | `2a7ddde606bdd4b1b4d21af5576b37f4029eb568` |

## 동작과 반례

18·28쪽의 오른쪽 정렬 칸에서 끝의 전각 공백을 뺀 가시 폭을 사용한다. 밑줄과 취소선이 있는 공백, 개체가 섞인 줄, 마지막이 아닌 줄은 기존 규칙을 유지한다.

[추가 요청](https://github.com/edwardkim/rhwp/pull/10832#issuecomment-8084224263)에 따라 `6bdb7cfe106b`에서 `native_webfonts.rs`와 `visual_sweep_native_webfonts.py`를 함께 보정했다. #10536 이후 U+FF65는 기호 슬롯으로 간다. #8565에서 도입한 KoPub돋움체 Light용 공개 대체는 한글 슬롯에만 적용돼 편람 258쪽의 제목이 99.99%에 그쳤다. 같은 파일 목록에서 기호 슬롯도 Noto Sans KR ExtraLight를 먼저 선택하도록 하니 100.00%가 됐다. 영문 슬롯은 유지했다. 모의 공급 검사는 보정 전에 실패하고 보정 뒤 관련 19건이 통과했다. 기본 `--handbook-gate`에서 383쪽 최저 99.97%, 하락 0쪽이다. 제출 표본 32쪽은 인쇄본 2024, 호환 세대 2022로 구분하고 HY헤드라인M을 공급했다.

[회귀 검사](../../../tests/cases/right_aligned_cell_ideographic_tail.rs)와 [원 PR의 대표 이미지](../assets/right-aligned-ideographic-tail/labor-p018-native-review.png)를 함께 대조했다.

## 인쇄본 대조

독립 한컴 Print와 96 DPI에서 비교했다. 표의 최저값은 각 경로의 전쪽 실루엣 일치율(%)이다.
제출값 미달은 기여자가 제출한 값과 직접 비교한 쪽 수이며 재측정은 이 Mac에서 원 head를 다시 실행한 쪽 수다.

| 문서·인쇄 연도 | 경로 | 쪽 수 | 후보 최저 | 제출값 미달 | 재측정 | 재측정 대비 하락 |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| 10832-2024 | native | 32 | 99.34 | 9 | 32 | 0 |
| 10832-2024 | wasm | 32 | 99.32 | 9 | 32 | 0 |

제출값보다 낮았던 18쪽을 포함해 64쪽을 같은 입력·PDF·호환 세대·글꼴 공급으로 대조했다. 원 head와 후보의 PNG 해시와 표시값이 모두 일치했다. 제출 환경과의 차이는 이 통합에서 새로 생긴 하락으로 집계하지 않았다.

[제출 편람과의 대조](../assets/layout11-20261226/handbook.tsv)에서도 Native 383쪽에 하락이 없었다.

[페이지별 제출값·재측정값·후보와 해시](../assets/layout11-20261226/source-pages.tsv)에서 `pr`이 `10832`인 행을 확인할 수 있다. [공통 검증과 판정](../assets/layout11-20261226/README.md)에 따라 통합 PR에 포함한다.

## Merge 후 contributor PR comment 계획

통합 PR 병합 뒤 원 PR #10832에 기여자의 head와 병합 SHA, CI, [대표 이미지](../assets/right-aligned-ideographic-tail/labor-p018-native-review.png)와 위 전쪽 결과를 연결한다. 메인테이너 보정과 남은 차이를 구분해 설명하고 리뷰 요청과 원 PR의 종료 상태를 확인한다.
