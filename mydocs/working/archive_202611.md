# 2026년 11월까지의 작업 문서 보관 결과

2026년 12월 25일 · [이슈 #10806](https://github.com/edwardkim/rhwp/issues/10806) · [대상 선정과 재현 방법](../plans/archive_202611.md)

최초 기준 `ff5b9c38c8449916b8a9e60c723f536a2de2f7c0`의 작업 폴더 바로 아래에 있던 Markdown 2,110개 중
1,856개를 각 폴더의 `archives/`로 옮겼다. 11월까지 작성된 보관 대상 중 원래 위치에 남은 문서는 없다.
12월에 같은 경로를 다시 사용한 [#5447 실측 보고서](../report/task_m100_5447_report.md)는 유지했다.

최초 기준의 12월 기록 254개에 [PR #10805](https://github.com/edwardkim/rhwp/pull/10805)의 작업 기록 8개와 이번 계획 및 결과 2개를 더해 2차 검증 시점에는 264개가 남았다.

| 폴더 | 최초 기준 | 보관 | 기존 12월 기록 | 추가 기록 | 정리 후 |
| --- | ---: | ---: | ---: | ---: | ---: |
| [orders](../orders/archives/) | 124 | 99 | 25 | 0 | 25 |
| [plans](../plans/archives/) | 347 | 277 | 70 | 1 | 71 |
| [pr](../pr/archives/) | 37 | 34 | 3 | 0 | 3 |
| [report](../report/archives/) | 130 | 98 | 32 | 0 | 32 |
| [working](archives/) | 1,472 | 1,348 | 124 | 9 | 133 |
| 합계 | 2,110 | 1,856 | 254 | 10 | 264 |

## 두 단계의 변경 범위

| 단계 | 커밋 | 이동 | 링크 수정 횟수 | 이름 변경 인식 | 추가·삭제 분리 |
| --- | --- | ---: | ---: | ---: | ---: |
| 첫 네 폴더 및 외부 문서와 연결된 기록 등 | `eb5d3e8a0b` | 1,035 | 4,921 | 1,543 | 2,578 |
| 나머지 10월과 11월 작업 기록 | `1740b5c3f4` | 821 | 1,543 | 998 | 1,819 |

위 수치는 문서 이동 커밋만 집계한 값이다. 계획서와 검토 기록, 이 보고서는 제외했다. 각 커밋과 직전 커밋을 `git diff --name-status -M`과 `git diff --name-only --no-renames`로 비교했다.
두 단계에서 출발지와 목적지가 각각 이동한 링크는 두 번 수정될 수 있다. 최종 링크 문자열이 바뀐 곳은
6,362개다. 이동한 문서 중 960개는 원본과 바이트가 같고, 나머지 896개에는 링크 수정이 있다.

## 같은 이름의 보관본

바이트가 같은 중복은 없었다. 다음 7건은 기존 파일을 그대로 두고 새 경로를 부여했다.
기존 경로는 표 왼쪽의 파일명을 `mydocs/pr/`에 붙인 경로다. 두 열의 링크는 각각 기존 보관본과
이번에 옮긴 문서를 가리킨다. 해시는 링크 수정 전 기준 커밋의 SHA-256이다.

| 기존 보관본 | 이번 보관본 | 기존 보관본 해시 | 이동 전 원본 해시 |
| --- | --- | --- | --- |
| [pr_7487_review.md](../pr/archives/pr_7487_review.md) | [pr_7487_review_archived_20261002_3b3809a.md](../pr/archives/pr_7487_review_archived_20261002_3b3809a.md) | `7057c942586c8cfbf1bd935e9c436c010aab68dd55241d9cb58f199246232c7e` | `3b3809a02b900ad6720c54fe23a036eb437e4e20856ee77a69725ce2404615b9` |
| [pr_7504_review.md](../pr/archives/pr_7504_review.md) | [pr_7504_review_archived_20261002_ebd50ed.md](../pr/archives/pr_7504_review_archived_20261002_ebd50ed.md) | `1415289f841c504ae31adb1c1be175ccd41dd0286898832ffe62e1e48fb84044` | `ebd50ed31095e83477b681a687aa78bd44ea9e0aac5807c0760b9d669e448163` |
| [pr_7661_review.md](../pr/archives/pr_7661_review.md) | [pr_7661_review_archived_20261015_e4bba9e.md](../pr/archives/pr_7661_review_archived_20261015_e4bba9e.md) | `88c0212d77ea943dc86e546ec97dbd41cff33a14a354e6152dd659d0fba9675f` | `e4bba9ee1d4d7f8ff9a46c8aef3c9e1846bbce6edbd006237a278dd1f2b485f2` |
| [pr_8224_review.md](../pr/archives/pr_8224_review.md) | [pr_8224_review_archived_20261031_687fb21.md](../pr/archives/pr_8224_review_archived_20261031_687fb21.md) | `050c2f649396a188bd562a6d844dbb11a5d5e4ecd6807b55af613b0776e435c9` | `687fb2183fd3ab099f0ea61c559a174904712c03afd026904e6202503e0e2892` |
| [pr_8233_review.md](../pr/archives/pr_8233_review.md) | [pr_8233_review_archived_20261031_9b27162.md](../pr/archives/pr_8233_review_archived_20261031_9b27162.md) | `4d9a41a7a7b4b9118e94a982d70a31f133ba4c3647fdd13d2325e9096d5a7d46` | `9b27162c1c212b0297eebe5e1ce09334700198f1d12df770d27d372a003e8196` |
| [pr_9071_review.md](../pr/archives/pr_9071_review.md) | [pr_9071_review_archived_20261115_0862cf1.md](../pr/archives/pr_9071_review_archived_20261115_0862cf1.md) | `b7bd697cc4ee494ba19102fa87e3b383989858c36edbf10b9a70acdd3bd7d376` | `0862cf1a8342b62749c0a2f9fe723f836ddd5202ec8bf48df07d2c6c86b3b5cb` |
| [pr_9072_review.md](../pr/archives/pr_9072_review.md) | [pr_9072_review_archived_20261115_12925b3.md](../pr/archives/pr_9072_review_archived_20261115_12925b3.md) | `90cac01117a9dd1b7215a560c46983d4c3c521a1ddeaf6e367c83bfaa6fd79b9` | `12925b3ec19bb4872fbbcb45b6416154051b47a03ecec4c92c770c5a922727aa` |

## 검증

- [1차 PR #10808](https://github.com/edwardkim/rhwp/pull/10808)의 [검토 기록](../pr/archives/pr_10808_review.md)을 확인했다. 2차 브랜치 `task/10806-mydocs-archive-working`은 1차 병합 커밋 `21f92cef6e77e52b01a8c954b99f1cacadea78d1`에서 시작했다.
- 2차 이동 직전 Markdown 20,064개의 내부 링크 83,187개를 대조했다. 기존 오류 753개를 포함한 모든 링크의 대상과 유효 여부가 유지됐다. 1차 보관 자료, 추가된 12월 기록 8개와 2차 보관본을 원래 선정 목록과 대조했다.

- 최초 기준 커밋의 Markdown 20,041개에서 내부 링크 82,877개를 추출했다. 출발 문서와 대상의 이동을 반영해 행 번호, 대상 경로, 질의 문자열, 앵커, 유효 여부를 두 단계에서 대조했다. 유효 82,124개와 기존 오류 753개 모두 같은 대상을 가리킨다. 새로 끊긴 링크는 없다.
- 기본 검사 `python3 scripts/check_markdown_links.py`는 장기 문서 등 692개를 검사했다. #8902의 `focused-nextest.log` 링크 오류 1건이 남았다. `python3 scripts/check_document_metadata.py`도 기존 오류 100건이 남았다. 두 명령의 종료 코드는 각각 1이며 각 단계의 출력은 해당 이동 전과 바이트 단위로 같다.
- 정해진 경로를 읽는 검사와 분할 조립 경로를 조사했다. [v0.8.6 기여자 검사](../../scripts/tests/test_release_record_contributors.py)가 [보관된 릴리스 기록](archives/task_m100_6584_release_notes.md)을 읽도록 수정했다. 과거 실행 기록과 이동 문서 자체의 기존 메타데이터는 보존했다.
- 기여자 기록과 감사, Markdown 링크 검사 도구의 단위 테스트 20건 및 `git diff --check`가 통과했다. 제품 코드, 기준 PDF, 렌더링 자료와 워크플로는 변경하지 않았다.
