# PR #9894 리뷰 — HWP5 OLE 테두리 저장

## 최종 판정

**승인.** Native 집중 회귀 3건과 최신 Native CLI·fresh WASM의 편집 및 반복 저장을 확인했다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자 | [#9894](https://github.com/edwardkim/rhwp/pull/9894) · ArcSolver님 |
| 원 head | `e05e1ff47af84664bec2bf02b6fca1c9434c6872` |
| 통합 기준 | `b120fedb4f5ef4e2251215f3182517e12be47b63` |
| 체리픽 | `14f455b097`, `d90e75e811` |
| 관련 이슈 | [#9893](https://github.com/edwardkim/rhwp/issues/9893) |
| 리뷰어 | jangster77 |

## 변경과 검토 범위

OLE 테두리의 색·두께·속성을 원시 레코드 봉인에 포함한다. 새로 쓰는 레코드는 BinData ID를 UINT16으로 기록하고 그 뒤에 테두리 세 필드를 기록한다. 수정하지 않은 30바이트 레코드는 원본을 재사용한다. `#9878`의 BinData 재번호 매김도 새 레코드 작성 경로를 사용한다.

## 검증 입력과 결과

`samples/issue7406/7406_OLE__CHART.hwp`의 구역 0·문단 0·개체 2를 편집했다. 기대 색·두께·속성은 `(204, 62, 66)`이다. HWPX 경로는 같은 개체를 HWPX로 변환해 다시 열고 테두리를 편집한 뒤 HWP로 저장한다. 보존·변환 케이스를 각 두 번 저장하고 다시 열어 비교하며, CFB `BodyText/Section0`의 OLE 레코드도 별도로 읽는다.

| 검사 | 최신 devel | 통합 후보 |
| --- | --- | --- |
| HWP 편집 → HWP 2회 저장 | `(0, 0, 0)` 두 번 | Native CLI·fresh WASM 각각 `(204, 62, 66)` 두 번 |
| HWPX 편집 → HWP 2회 저장 | `(0, 0, 0)` 두 번 | Native CLI·fresh WASM 각각 `(204, 62, 66)` 두 번 |
| 미편집 HWP의 30바이트 OLE | 레코드 해시 유지 | 같은 30바이트 레코드와 SHA-256 유지 |

최신 후보 `b62a153b73`에서 테두리를 바꾼 HWP 및 HWPX→HWP 변환본의 OLE 레코드는 26바이트다. CFB에서 따로 읽은 색·두께·속성은 모두 기대값과 일치한다.

이 PR의 확인 대상은 HWP 저장 바이트와 다시 연 개체의 속성이다. 통합 브랜치의 조판 변경 검증은 해당 PR의 검토 기록과 함께 보존한다.

[Native 원시 OLE 레코드와 fresh WASM 반복 저장](../assets/pr9849_9888_9891_9892_20261205/9894/repeated-save.json)

## 적용한 원 커밋

- `f579e4f3501c9098b77d4ef2fbd34aea30409a65` → `14f455b097`
- `e05e1ff47af84664bec2bf02b6fca1c9434c6872` → `d90e75e811`

통합 후보의 구현은 `b62a153b735b2878210b9895aba8ba3483341a87`에서 검증했다. 이후 증적·보호 자료 갱신에서 저장과 렌더러 구현은 유지됐다. 통합 PR의 최신 CI는 병합 전에 확인한다.

## Merge 후 contributor PR comment 계획

OLE 테두리의 쓰기 경로를 보완해 주신 데 감사드린다. HWP와 HWPX에서 HWP로 재저장한 실제 결과, 미편집 30바이트 원본 보존 및 CFB 레코드 대조 결과를 통합 PR과 연결한다.
