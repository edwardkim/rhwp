# PR #10832 검토 — 표 칸 오른쪽 정렬과 공개 글꼴의 기호 대체

## 최종 판정

**승인** — [통합 PR #10912](https://github.com/edwardkim/rhwp/pull/10912)에 포함한 범위다. 통합본에서 메인테이너가 보정한 범위까지 검증했다. 통합 코드 후보의 [CI](https://github.com/edwardkim/rhwp/actions/runs/52002660451/attempts/2)와 [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/52002660402/attempts/2)가 재실행에서 통과했다. [통합 검토](pr_10912_review.md)에 따라 최종 문서 커밋의 검사와 원 head를 확인한 뒤 통합본을 병합한다. 원 PR은 통합 반영 내역을 게시하고 닫는다.

## 접수 정보

[원 PR](https://github.com/edwardkim/rhwp/pull/10832)의 작성자는 jwgo이며 최초 검토 head는 `af6f3650c5263789632fb4b4cac68de1aa1ba73e`, 최종 검토 head는 `f984d1bcfd6ee05a4066870471f83a4ff359d047`이다.
[조판 11건 통합](../assets/layout11-20261226/README.md)의 1번째 PR이다. 기여자의 커밋을 충돌 없이 적용했다.
별도 선행 PR을 요구하는 변경은 확인되지 않았다. 겹치는 조판 경로는 전체 적용 뒤 `6bdb7cfe106b`에서 검증했다.

| 적용 순서 | 원 커밋 | 통합 커밋 |
| ---: | --- | --- |
| 1 | `af6f3650c5263789632fb4b4cac68de1aa1ba73e` | `2a7ddde606bdd4b1b4d21af5576b37f4029eb568` |

## 동작과 반례

18·28쪽의 오른쪽 정렬 칸에서 끝의 전각 공백을 뺀 가시 폭을 사용한다. 밑줄과 취소선이 있는 공백, 개체가 섞인 줄, 마지막이 아닌 줄은 기존 규칙을 유지한다.

[추가 요청](https://github.com/edwardkim/rhwp/pull/10832#issuecomment-8084224263)에 따라 `6bdb7cfe106b`에서 `native_webfonts.rs`와 `visual_sweep_native_webfonts.py`를 함께 보정했다. #10536 이후 U+FF65는 기호 슬롯으로 간다. #8565에서 도입한 KoPub돋움체 Light용 공개 대체는 한글 슬롯에만 적용돼 편람 258쪽의 제목이 99.99%에 그쳤다. 같은 파일 목록에서 기호 슬롯도 Noto Sans KR ExtraLight를 먼저 선택하도록 하니 100.00%가 됐다. 영문 슬롯은 유지했다. 모의 공급 검사는 보정 전에 실패하고 보정 뒤 관련 19건이 통과했다. 기본 `--handbook-gate`에서 383쪽 최저 99.97%, 하락 0쪽이다. 제출 표본 32쪽은 인쇄본 2024, 호환 세대 2022로 구분하고 HY헤드라인M을 공급했다.

[회귀 검사](../../../tests/cases/right_aligned_cell_ideographic_tail.rs)와 [원 PR의 대표 이미지](../assets/right-aligned-ideographic-tail/labor-p018-native-review.png)를 함께 대조했다.

## 원 PR의 후속 보정과 기호 모양

jwgo의 [후속 커밋](https://github.com/edwardkim/rhwp/commit/f984d1bcfd6ee05a4066870471f83a4ff359d047)과 [추가 설명](https://github.com/edwardkim/rhwp/pull/10832#issuecomment-8101042413)을 확인했다.
통합 브랜치에서 먼저 보정한 `6bdb7cfe106b`와 Python 구현은 같고 Rust 구현은 주석만 다르다.
기여자의 구현을 이중 적용하지 않고 기여자가 제출한 편람 TSV와 [비교 그림](../assets/right-aligned-ideographic-tail/handbook-symbols-pdf-before-after.png)을 반영했다.
기여자의 두 추가 검사는 원 커밋에서 가져와 통합본의 Python 모듈과 Native CLI를 대상으로 별도 실행했고 각각 통과했다. 통합 브랜치의 기존 회귀 검사를 유지하고 이 두 추가 검사는 원 커밋에 남겨 두었다.
최종 원 head를 새로 빌드해 주 문서 32쪽을 두 경로에서 다시 측정했다. 64행 모두 입력, 인쇄본, 공급 조건, 출력 PNG와 표시값이 통합본과 같았다.
[편람 대조](../assets/layout11-20261226/handbook.tsv)는 최종 제출값을 사용했으며 383쪽 전부 일치했다.

공개 글꼴로 바뀐 [49쪽의 RGB 차이 합](../assets/layout11-20261226/symbol-review.tsv)을 독립 인쇄본과 비교했다. 보정 전 `2ac35836dca8`에 비해 33쪽에서 차이가 줄고 16쪽에서 늘었다. 258쪽의 `･`와 171쪽의 낫표는 인쇄본에 가까워졌다. 99·171·172·227쪽의 `▪`는 더 작고 82쪽의 `◉` 안쪽 점은 더 크다. 기호의 형태 차이는 남지만 글자나 줄이 빠지지 않았고 실루엣 표시값 하락은 없었다. KoPub돋움체 Light에 없는 기호에 같은 굵기의 공개 고딕을 공급하는 원칙을 유지했다. 문서나 문자별 보정은 추가하지 않았다.

원 PR의 [Archive E](https://github.com/edwardkim/rhwp/actions/runs/51994980442/job/160762097914)는 테스트 시작 전 `git checkout`에서 60분을 넘겨 취소됐다. [CI 정책 검사](https://github.com/edwardkim/rhwp/actions/runs/52002271089/job/160785063858)에도 `workflow-not-success:CI:cancelled`로 기록됐다. 원 PR의 CI 성공으로 간주하지 않으며 통합 PR의 필수 검사를 별도로 확인한다.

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

[Visual Sweep 정본](https://github.com/edwardkim/rhwp/blob/devel/mydocs/manual/verification/visual_sweep_guide.md#github-merge-comment)에 따라 독립 한컴 Print와 비교한 다음 쪽을 게시한다. 쪽 번호는 출력과 인쇄 순이며 픽셀 일치율과 내용 보조값은 Native의 자동 측정값이다. 자동 검토 후보는 2/3건이다.

| 문서·인쇄 연도 | 출력/인쇄 쪽 | 실루엣 Native·WASM (%) | 픽셀 일치율 (%) | 내용 보조값 (%) | 검토 신호 |
| --- | --- | ---: | ---: | ---: | --- |
| 10832-2024 | [1/1](../assets/layout11-20261226/closing/10832-2024-native-001.png) | 99.99 · 99.91 | 98.33533 | 62.06094 | none |
| 10832-2024 | [18/18](../assets/layout11-20261226/closing/10832-2024-native-018.png) | 99.98 · 100.00 | 91.08454 | 35.76472 | line_order_overlap, column_line_band_drift |
| 10832-2024 | [28/28](../assets/layout11-20261226/closing/10832-2024-native-028.png) | 99.89 · 99.92 | 89.57736 | 39.88878 | line_order_overlap |

18·28쪽은 표 제목과 단위가 같은 높이에서 가로로 분리돼 있다. 18쪽의 표 열과 본문 줄도 인쇄본과 함께 확인했다. 실제 겹침·누락은 없으며 원 head와 PNG가 같다. [편람 기호 비교](../assets/right-aligned-ideographic-tail/handbook-symbols-pdf-before-after.png)도 함께 게시하고 공개 글꼴의 모양 차이와 별도 실행한 두 검사를 설명한다.

위 판독 결과와 남은 차이, 원 head와 반영 커밋, 병합 SHA와 [CI](https://github.com/edwardkim/rhwp/actions/runs/52002660451/attempts/2)와 [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/52002660402/attempts/2) 링크를 한국어 존댓말로 안내한다. 이미지 주소는 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/`에 위 파일의 상대 경로를 붙인다. PNG 해시를 대조하고 `gh pr review --comment --body-file`로 게시한 뒤 API 본문·화면 표시와 리뷰 요청 해소를 확인한다.
