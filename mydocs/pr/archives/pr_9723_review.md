# PR #9723 자체 검토 — 종료된 Print 작업의 원본·PDF 경로 색인

## 최종 판정

**승인.** 동일 행의 경로 쌍과 두 해시를 성공한 PDF 작업에 연결하고, 기존 색인 소비 결과를 보존한다. 문서 기록을 포함한 최종 head의 필수 검사를 병합 전에 확인한다.

## 검토 범위

| 항목 | 기록 |
| --- | --- |
| 이슈·PR | [#9592](https://github.com/edwardkim/rhwp/issues/9592) · [PR #9723](https://github.com/edwardkim/rhwp/pull/9723) |
| 작성자·검토자 | postmelee, collaborator 자체 검토 |
| base·코드 head | `6594d497baac892e4fe727cacc7dc3da37dd1039` · `7965ea095f7cc8eeeb431a5acded7120f1c90dd8` |
| 코드 CI | [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46679291991/job/142780148555) · [영수증 색인](https://github.com/edwardkim/rhwp/actions/runs/46679292966/job/142755850001) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46686095173) 통과. 성공 33건·정책상 생략 5건. 지정 reviewer와 보정 요청 없음. |

## 입력과 실행 결과

[색인](../../../tools/oracle_public/print_receipt_index.json)에 추가한 원문 4개의 SHA-256을 커밋 바이트와 대조했다. 다음 기록에 원본·PDF 경로, 두 해시와 작업별 인쇄 결과가 있다.

| 원문 | 작업 수 |
| --- | ---: |
| [2026년 11월 17일 합동 검토 원장](../assets/open_prs_20261117/reference-pdfs.json) | 2 |
| [2026년 10월 26일 통합 검토 원장](../../working/assets/review_integration_20261026/hancom_print_inputs.json) | 10 |
| [텍스트 상자 각주 출력](../assets/issue8856/stage15-svg-note-locators/mcp-textbox-print.json) | 1 |
| [옛 문자 영역 출력](../../../tests/fixtures/issue1949/legacy-character-plane.print.json) | 1 |

14개 PDF의 실제 SHA-256·바이트 수·215쪽이 기록과 일치했다. 전처리 없음 9건은 현재 원본의 해시도 일치했다. `scripts_disabled` 5건 중 3건은 현재 원본 해시가 달랐다. #9710의 실제 `classify`에 14경로의 현재 바이트를 주었을 때 원본 교체 3건, 개별 인쇄 조건 검토 11건을 반환했다.

- `python3 -m unittest discover -s tools/oracle_public`에서 143건이 통과했다. 새 검사는 성공한 작업의 ID, 상대 경로 쌍, 모호한 필드나 목록, 중복 ID·경로, 실패 상태 또는 PDF 이외 결과를 다룬다.
- `python3 tools/oracle_public/verify_print_receipt_index.py --repo-root .`에서 15개 원장·213행을 확인했다. 이전 11개 원장·199행은 base와 후보의 `read_index` 반환값이 동일했다.
- [기존 공개 소비자](https://github.com/postmelee/rhwp-fidelity-dashboard/blob/d40939e67f91888e7c6144add1392fb6a1c60b44/scripts/indexed_print.py)에서 새 형식을 포함한 원장 전체를 읽었다. 기본 356경로에서 추가 수집한 97경로의 입력 해시·PDF 해시·쪽수·프로필이 base와 일치했다. [453경로 실행](https://github.com/postmelee/rhwp-fidelity-dashboard/actions/runs/46563717043)의 영수증 스냅샷도 그대로 재현했다.

## 조판 원칙과 시각 검증 적용 범위

이 변경은 보존된 인쇄 기록의 탐색과 연결을 다룬다. 조판 계산, 출력 백엔드, 회귀 fixture 및 기준값 변경은 비해당이다. 시각 충실도는 각 문서의 별도 실측 기록에서 확인한다.
