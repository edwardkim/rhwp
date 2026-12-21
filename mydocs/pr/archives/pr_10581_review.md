# PR #10581 리뷰 — 도시농업 보도자료의 목록·분할 표 원점

## 최종 판정

**승인** — 도시농업 보도자료의 목록·쪽 경계·로고 및 정상 대조군 검증을 완료했다.

## 접수 정보

| 항목 | 내용 |
|---|---|
| 원 PR·작성자·base | [#10581](https://github.com/edwardkim/rhwp/pull/10581) · planet6897(기존 기여자) · devel `69604b1408d2ba01fb7b45e74d67055624ed8fc6` |
| 원 head·통합 제품 | `e19126739b15bb41792a1b2141237e2448074e87` · `2d5c0a40f4c089d01ba5b5df393399c813b5b37c` |
| 관련 이슈 | [문서 이슈 1188](https://github.com/planet6897/rhwp-issue-docs/issues/1188) |
| reviewer·CI | jangster77, 원 head 성공 34개·정상 생략 6개, 병합 가능 |

원 PR의 세 커밋을 12차 이슈 통합 후보에 차례로 적용했다. 충돌 없이 `5e97aa81e9`, `b22af6a917`, `2d5c0a40f4`가 반영되었다.

## 변경과 검토 범위

- 표 안 목록의 저장 원점과 가용 폭 복원. 인쇄 대체 글꼴을 사용한 줄에서 `108만여`, `196만`, `5조`가 다음 줄에 소속되는 것을 확인했다.
- 물리적 상자가 같은 저장 줄의 세로 되감김에서 문자 경계와 공백을 다시 채운다. 1쪽 끝 `교`와 2쪽 시작 `육기관`이 독립 PDF와 맞고 개체 높이와 쪽 수가 유지된다.
- 분할 표 첫 인라인 개체의 왼쪽 여백·정렬 계산에서 실제 펜 이동과 개체 크기를 구분한다. 2쪽 로고 및 하단 주소의 위치를 확인했다.
- 원 PR의 회귀 3건과 기존 정상 대조군을 보존한다. 원 PR 주장 범위에 별도 제품 보정은 필요하지 않았다.

## 검증 입력과 결과

원본 `samples/docs1188/43722.hwp`(한글 2018 저장, SHA-256 `71ec2de70de1d898b02430e5f5bf95d72ee21b2773608f89e4d7d49adc56bcb8`), 독립 PDF `pdf/docs1188/43722-2024.pdf`(SHA-256 `0716db6546c8c8bbed8a76dea2ae45f0574f6ae57789cee7c719211f4bb0bc82`, 한컴 2024 `13.0.0.564`, 데스크톱 Hancom PDF Print `1.3.0.404`, A4 2쪽)의 `pdfinfo`와 제출 해시를 확인했다. 기준 보도자료 대조군은 `samples/nars-mediation-conference/notice.hwp`, `pdf/nars-mediation-conference/notice.pdf`로 같은 Print 제품의 2쪽을 사용했다. 두 문서의 동일 환경 전쪽 비교는 96 DPI, 2024 호환, 공식 raw 실루엣 2px 이웃이다.

원 PR 제공 `43722-fonts.json`의 슬롯별 인쇄 글꼴 대체를 유지했다. Mac에 설치된 HCR Batang의 프로그램 ID만 실제 파일에 맞춰 검증 전용 [설정](../assets/issues-oldest-batch12-20261221/pr10581/mac-fonts.json)을 작성했다. 원 프로그램 다섯 종류 중 네 종류의 SHA-256이 일치하고, `HANBatang.ttf`는 Mac 설치본을 사용했다. 두 프로그램의 정확한 SHA-256과 검증 결과는 [전쪽 비교 기록](../assets/issues-oldest-batch12-20261221/pr10581/comparison.json)에 있다. 원 PR의 설정 및 글꼴 파일을 변경하지 않았다.

| 대상 | Native devel → 후보 | WASM devel → 후보 | 원 PR 후보 Native/WASM |
|---|---:|---:|---:|
| 보도자료 1쪽 | 96.48 → 99.98 | 96.52 → 99.98 | 99.98 / 99.98 |
| 보도자료 2쪽 | 97.50 → 100.00 | 97.55 → 100.00 | 100.00 / 100.00 |
| 정상 대조군 1쪽 | 100.00 → 100.00 | 99.86 → 99.86 | 99.98 / 99.98 |
| 정상 대조군 2쪽 | 99.98 → 99.98 | 99.98 → 99.98 | 99.98 / 99.98 |

원 PR 본문과 동일하거나 상승했고, 정상 대조군의 Native·WASM 2쪽씩은 이 Mac의 devel과 후보 PNG가 모두 일치했다. 원 head의 fresh WASM도 Ubuntu에서 별도 빌드하고 이 Mac의 같은 Visual Sweep·글꼴 조건에 공급했다. 원 head와 후보 본문 2쪽·대조군 2쪽의 PNG SHA-256 및 공식 표시값이 전부 같았다. 따라서 원 PR 표에 기록된 정상 대조군 WASM 1쪽 99.98%와 이 Mac의 99.86% 차이는 원 head에서도 나타나며 통합에 의한 하락이 없다. 98% 미만 0쪽, 쪽수 2쪽 일치. [원 head와 최종 후보 비교](../assets/issues-oldest-batch12-20261221/pr10581/comparison.json).

## 시각 증적과 남은 차이

[Native 전쪽](../assets/issues-oldest-batch12-20261221/pr10581/native/urban/silhouette.tsv) · [WASM 전쪽](../assets/issues-oldest-batch12-20261221/pr10581/wasm/urban/silhouette.tsv). 표지의 머리글 숫자와 글꼴 획 차이는 원 PR의 인쇄 글꼴 조건에서 이미 알려진 차이이며 줄 배치와 로고 위치를 직접 비교했다.

![Native 1쪽 review](../assets/issues-oldest-batch12-20261221/pr10581/native/urban/review-001.png)
![Native 1쪽 overlay](../assets/issues-oldest-batch12-20261221/pr10581/native/urban/overlay-001.png)
![WASM 2쪽 review](../assets/issues-oldest-batch12-20261221/pr10581/wasm/urban/review-002.png)
![WASM 2쪽 overlay](../assets/issues-oldest-batch12-20261221/pr10581/wasm/urban/overlay-002.png)

## Merge 후 contributor PR comment 계획

통합 PR의 최종 CI와 병합 SHA 확인 후 원 PR에 고정 SHA의 시각 증적·전쪽 TSV·Visual Sweep 지침을 포함한 존댓말 코멘트를 게시하고 API에서 재조회한 뒤 통합 반영에 따라 종료한다.

## 최종 통합 검증

최종 제품 `2d5c0a40f4c089d01ba5b5df393399c813b5b37c`의 파생 suite를 갱신한 최소 글꼴 전체 회귀 15,727건이 모두 통과했다(정상 생략 43건). Native Skia 4,037건 및 CI 개별 검사 220건, fmt, 일반·WASM·workspace Clippy, workspace 빌드, 문서 테스트, 신규 HWP 6종 보안 검사 6건, Studio 3,002건 및 실제 편집·저장·표지 경로를 확인했다. 정본 보호문서 Native·WASM 5,264쪽 공식값과 일치하고 직접 검증 20종 양쪽 1,202쪽에서 98% 미만이 없다. [최종 로컬 검증](../assets/issues-oldest-batch12-20261221/local-validation.json) · [직접 비교](../assets/issues-oldest-batch12-20261221/direct-validation.json) · [보호 비교](../assets/issues-oldest-batch12-20261221/protected-validation.json).
공통 보호문서 4종 양쪽 모두 100.00%를 재확인했다. [공통 문서 시각 증적](../assets/issues-oldest-batch12-20261221/pr10575/common-controls/comparison.json).
신규 회귀 세 건을 파생 `regression_suite_027`에서 실제 실행해 모두 통과했다.
