# PR #9626 자체 검토 — 독립 한컴 Print 증거와 쪽수 기준 통합

**검토 의견은 승인이다.** devel `8db4993c06f2d2bb3dcce10a487dad40057462c5` 위의 통합 코드 `d2cc39d0550d72b6ca83246b6bb3e3fc5dd54b52`를 검토했다. 기록을 포함한 최종 head의 검사와 작업지시자 승인을 확인한 뒤 병합한다.

## 통합한 원 PR

| 원 PR과 head | 연결 이슈 |
|---|---|
| [#9589](https://github.com/edwardkim/rhwp/pull/9589) `9e806ac5` | #9588 |
| [#9595](https://github.com/edwardkim/rhwp/pull/9595) `f3cedb80` | #9594 |
| [#9601](https://github.com/edwardkim/rhwp/pull/9601) `a03b5f8b` | #9600 |
| [#9603](https://github.com/edwardkim/rhwp/pull/9603) `7ff66227` | #9602 |
| [#9605](https://github.com/edwardkim/rhwp/pull/9605) `99f32ad7` | #9604 |
| [#9607](https://github.com/edwardkim/rhwp/pull/9607) `80bc07dc` | #9606 |
| [#9609](https://github.com/edwardkim/rhwp/pull/9609) `c2789d98` | #9608 |
| [#9611](https://github.com/edwardkim/rhwp/pull/9611) `a8e539f2` | #9610 |
| [#9614](https://github.com/edwardkim/rhwp/pull/9614) `804ce9a2` | #9613 |

아홉 head가 통합 코드의 조상이고 원 PR 고유의 파일 바이트가 그대로 포함됐다. 오늘할일 충돌을 해결할 때 devel의 기존 기록과 아홉 원 PR 행을 모두 보존했다. 공통 색인·쪽수 등록표·기준 TSV는 각 원 PR의 추가분과 대조했다. 이미 공개된 세 영수증의 색인 행을 추가하고 [기여 가이드](../../../CONTRIBUTING.md)에 검증 명령을 연결했다. 전체 SHA와 이슈 연결은 [통합 PR 본문](https://github.com/edwardkim/rhwp/pull/9626)에 기록했다.

## 확인한 검사

- `python3 tools/oracle_public/verify_print_receipt_index.py --repo-root .`에서 [색인](../../../tools/oracle_public/print_receipt_index.json)의 원장 10개와 기록 197행을 확인했다. 신규 영수증 원장 여섯 개에 대해 기존 감사기의 원본·PDF 바이트와 독립 Print 근거 검사를 실행했다. 서로 다른 원본 50개와 대응 PDF의 해시가 모두 일치했고 PDFium으로 셌을 때 합계 128쪽이었다. 새 Print나 렌더링 점수는 산출하지 않았다.
- [명시 등록표](../../../tests/fixtures/oracle_page_count_verified_references.json) 111개의 원본·PDF 경로 쌍을 현행 해시와 대조했다. 위첨자·어울림 표 꼬리 회귀의 독립 Print PDF는 각각 3쪽과 1쪽이었다. 두 원본의 실제 증거 경로와 [기준 TSV](../../../tests/fixtures/oracle_page_count_baseline.tsv)의 `3/3`·`1/1` 행이 통합 tree에 있고 기존 TSV 행은 그대로 남았다.
- Python 3.14에서 oracle_public 138건과 PDF 선택·등록 검사 18건이 통과했다. 통합 코드의 공백과 변경 문서의 상대 링크도 검사했다.
- 정확한 통합 코드에서 GitHub 검사 33개가 통과했고 5개가 정책에 따라 생략됐다. [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46316606228/job/141523694611) · [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/46316606184) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/46316606214) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/46316606148) · [Proptest](https://github.com/edwardkim/rhwp/actions/runs/46316606187) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46319397583)
