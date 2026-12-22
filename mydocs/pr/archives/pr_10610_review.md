# PR #10610 리뷰 — 구형 휴먼 글꼴의 굵은 한글 줄 나눔

## 최종 판정

**승인.** 원 PR의 주장 범위와 동일 환경의 최종 통합 후보를 확인했다.

로컬 필수 검증 완료. 통합 PR 원격 최신 head CI·mergeability 확인 후 병합한다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자·base | [#10610](https://github.com/edwardkim/rhwp/pull/10610) / planet6897 / devel |
| 원 head | `4b31236e66862975967cbb13ea086387054ed132` |
| 통합 기준 | `2e6d839302f6eb1502a0c7c8dacbc25c6276256e` |
| reviewer | jangster77 |

## 변경 및 검토 범위

기술수요조사 공고문 4쪽의 장비 개발 줄, 주석 원점 및 표 셀 줄 수. 동일 Mac 공급에서 원 head Native·WASM과 체리픽 후보 8장 PNG 동일을 확인했다.

원 출처와 동일한 글꼴 조건을 검증한다.

## Native·fresh WASM 전쪽 검증

| 문서·출력 | 쪽수 | 최저 raw 실루엣 | 증적 |
| --- | ---: | ---: | --- |
| technology-survey · Native | 4 | 99.68% | [TSV](../assets/issues-oldest-batch14-20261221/pr10610/final/native/technology-survey/silhouette.tsv) · [review 2쪽](../assets/issues-oldest-batch14-20261221/pr10610/final/native/technology-survey/review-002.png) · [overlay 2쪽](../assets/issues-oldest-batch14-20261221/pr10610/final/native/technology-survey/overlay-002.png) |
| technology-survey · fresh WASM | 4 | 99.69% | [TSV](../assets/issues-oldest-batch14-20261221/pr10610/final/wasm/technology-survey/silhouette.tsv) · [review 2쪽](../assets/issues-oldest-batch14-20261221/pr10610/final/wasm/technology-survey/review-002.png) · [overlay 2쪽](../assets/issues-oldest-batch14-20261221/pr10610/final/wasm/technology-survey/overlay-002.png) |

## 원 PR 전쪽 비교

2쪽의 원형 글머리표 윤곽과 일부 글자 경계에 미세 차이가 남는다. 표의 줄 나눔과 행 배치는 인쇄본과 같고 같은 환경의 원 head PNG에서 동일하게 확인된다.

작성자 Native 2·3쪽의 99.70·99.91% 대비 후보가 99.68·99.89%로 측정되어 원 head를 동일 Mac 글꼴 공급·PDF·DPI에서 직접 재빌드했다. 원 head와 후보의 Native 4쪽 및 WASM 4쪽 PNG는 각각 바이트 동일하다. 제품 출력 하락이 없다.

- 작성자 TSV [Native](../assets/issues-oldest-batch14-20261221/pr10610/author/native/technology-survey/silhouette.tsv) · [WASM](../assets/issues-oldest-batch14-20261221/pr10610/author/wasm/technology-survey/silhouette.tsv)
- 동일 환경 원 head TSV [native · technology-survey](../assets/issues-oldest-batch14-20261221/pr10610/source/native/technology-survey/silhouette.tsv)
- 동일 환경 원 head TSV [wasm · technology-survey](../assets/issues-oldest-batch14-20261221/pr10610/source/wasm/technology-survey/silhouette.tsv)

통합 후보 제품 SHA `4dc364405a38aa9b0a6451b8b617493c5e807e0e`. [원 PR 쪽별 비교](../assets/issues-oldest-batch14-20261221/source-claim-comparison.json), [공식 인쇄 출처](../assets/issues-oldest-batch14-20261221/pdf-provenance.json), [글꼴 공급](../assets/issues-oldest-batch14-20261221/claim-font-supply.json), [보호 검증](../assets/issues-oldest-batch14-20261221/protected-validation.json), [원 PR 최종 CI](../assets/issues-oldest-batch14-20261221/source-ci.json). 최소 환경 전체 회귀에서 영향받은 5건의 기존 기대 표현을 보강해 해당 3개 suite 1,269건 모두 재통과했고, 보호문서 총 5,264쪽의 공식 표시값 하락은 0쪽이다. Native Skia 라이브러리 4,037건 및 CI 통합 21개 모듈 220건도 통과했다.

원 PR의 조판 경계, 문단과 표 소유, 내용·쪽수 및 글꼴 선택은 원 head와 후보에서 확인했다. [최종 로컬 검증](../assets/issues-oldest-batch14-20261221/validation.json)에서 release build, release lib 3,980건, Clippy, doc test 8건, Studio 3,004건, TypeScript 및 fresh WASM 모두 통과했다.

로컬 검증 경로 `output/pr-review/issues-oldest-batch14-20261221/final-native-claims` 및 `final-wasm-claims`; #10619의 글꼴 공급 보정 결과는 `aggregate-font-retry-native`, `aggregate-font-retry-wasm`에 보존했다. 커밋 증적은 위 TSV와 같은 폴더의 review·overlay다.

## Merge 후 contributor PR comment 계획

최종 통합 merge SHA와 통과 CI URL을 확인하고 [Visual Sweep 정본](https://github.com/edwardkim/rhwp/blob/devel/mydocs/manual/verification/visual_sweep_guide.md#github-merge-comment)의 방식으로 게시한다. 위 전쪽 결과와 원 head 동등성을 한국어 존댓말로 설명하고, 위에 기록한 잔여 차이 및 실제 판정값도 함께 명시한다. 아래 각 페이지의 Native/fresh WASM 증적을 최종 merge SHA로 고정한다.


전체 4쪽을 각 backend에서 직접 확인했다. 대표 증적은 다음과 같다.

- native 1쪽 review · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/issues-oldest-batch14-20261221/pr10610/final/native/technology-survey/review-001.png`
- native 1쪽 overlay · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/issues-oldest-batch14-20261221/pr10610/final/native/technology-survey/overlay-001.png`
- native 2쪽 review · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/issues-oldest-batch14-20261221/pr10610/final/native/technology-survey/review-002.png`
- native 2쪽 overlay · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/issues-oldest-batch14-20261221/pr10610/final/native/technology-survey/overlay-002.png`
- wasm 1쪽 review · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/issues-oldest-batch14-20261221/pr10610/final/wasm/technology-survey/review-001.png`
- wasm 1쪽 overlay · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/issues-oldest-batch14-20261221/pr10610/final/wasm/technology-survey/overlay-001.png`
- wasm 2쪽 review · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/issues-oldest-batch14-20261221/pr10610/final/wasm/technology-survey/review-002.png`
- wasm 2쪽 overlay · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/issues-oldest-batch14-20261221/pr10610/final/wasm/technology-survey/overlay-002.png`

최종 merge 이후 해당 파일의 raw HTTP 응답·해시와 devel 반영을 확인한 뒤 `gh pr comment --body-file`로 게시하고, 댓글의 API 본문과 표시된 이미지를 재조회한다. 원 PR 리뷰 요청을 정리하고 종료 상태를 확인한다.
