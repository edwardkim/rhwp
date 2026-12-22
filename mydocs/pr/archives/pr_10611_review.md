# PR #10611 리뷰 — 쪽 위 다시 시작하는 글 뒤 표의 새 쪽 배치

## 최종 판정

**승인.** 원 PR의 주장 범위와 동일 환경의 최종 통합 후보를 확인했다.

로컬 필수 검증 완료. 통합 PR 원격 최신 head CI·mergeability 확인 후 병합한다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자·base | [#10611](https://github.com/edwardkim/rhwp/pull/10611) / planet6897 / devel |
| 원 head | `c8d63cca0659e359058b78beaaca8c415f71fc63` |
| 통합 기준 | `2e6d839302f6eb1502a0c7c8dacbc25c6276256e` |
| reviewer | jangster77 |

## 변경 및 검토 범위

국기법 시행령 3쪽의 표 시작 위치, 원 PR의 BMP full-color 출력 조건, IR 직렬화 정규화 6경로. 작성자 CI 수정 head를 포함한다.

원 PR과 동일한 출력 옵션 및 인쇄본으로 대조한다.

## Native·fresh WASM 전쪽 검증

| 문서·출력 | 쪽수 | 최저 raw 실루엣 | 증적 |
| --- | ---: | ---: | --- |
| flag-act-author-option · Native | 3 | 98.08% | [TSV](../assets/issues-oldest-batch14-20261221/pr10611/final/native/flag-act-author-option/silhouette.tsv) · [review 3쪽](../assets/issues-oldest-batch14-20261221/pr10611/final/native/flag-act-author-option/review-003.png) · [overlay 3쪽](../assets/issues-oldest-batch14-20261221/pr10611/final/native/flag-act-author-option/overlay-003.png) |
| flag-act-author-option · fresh WASM | 3 | 98.10% | [TSV](../assets/issues-oldest-batch14-20261221/pr10611/final/wasm/flag-act-author-option/silhouette.tsv) · [review 3쪽](../assets/issues-oldest-batch14-20261221/pr10611/final/wasm/flag-act-author-option/review-003.png) · [overlay 3쪽](../assets/issues-oldest-batch14-20261221/pr10611/final/wasm/flag-act-author-option/overlay-003.png) |

## 원 PR 전쪽 비교

최저인 3쪽의 국기 그림·스캔 이미지 경계가 raw 98.08%를 결정하며 진단용 색상 경계 보정은 99.99%다. 표와 그림의 쪽 배치는 한컴 인쇄본과 같다.

작성자 Native 3쪽의 raw 100.00·99.67·98.08%를 모두 유지한다. 작성자 WASM 2쪽 99.67% 대비 후보가 99.64%로 측정되어 동일 공급, 동일 BMP 출력 조건으로 원 head를 재빌드했다. 원 head의 WASM 전쪽 100.00·99.64·98.10%를 최종 후보가 유지한다. 색상 경계 보정 진단값과 raw 판정값을 구분했다.

- 작성자 TSV [Native](../assets/issues-oldest-batch14-20261221/pr10611/author/native/flag-act-author-option/silhouette.tsv) · [WASM](../assets/issues-oldest-batch14-20261221/pr10611/author/wasm/flag-act-author-option/silhouette.tsv)
- 동일 환경 원 head TSV [wasm · flag-act-author-option](../assets/issues-oldest-batch14-20261221/pr10611/source/wasm/flag-act-author-option/silhouette.tsv)

통합 후보 제품 SHA `4dc364405a38aa9b0a6451b8b617493c5e807e0e`. [원 PR 쪽별 비교](../assets/issues-oldest-batch14-20261221/source-claim-comparison.json), [공식 인쇄 출처](../assets/issues-oldest-batch14-20261221/pdf-provenance.json), [글꼴 공급](../assets/issues-oldest-batch14-20261221/claim-font-supply.json), [보호 검증](../assets/issues-oldest-batch14-20261221/protected-validation.json), [원 PR 최종 CI](../assets/issues-oldest-batch14-20261221/source-ci.json). 최소 환경 전체 회귀에서 영향받은 5건의 기존 기대 표현을 보강해 해당 3개 suite 1,269건 모두 재통과했고, 보호문서 총 5,264쪽의 공식 표시값 하락은 0쪽이다. Native Skia 라이브러리 4,037건 및 CI 통합 21개 모듈 220건도 통과했다.

원 PR의 조판 경계, 문단과 표 소유, 내용·쪽수 및 글꼴 선택은 원 head와 후보에서 확인했다. [최종 로컬 검증](../assets/issues-oldest-batch14-20261221/validation.json)에서 release build, release lib 3,980건, Clippy, doc test 8건, Studio 3,004건, TypeScript 및 fresh WASM 모두 통과했다.

로컬 검증 경로 `output/pr-review/issues-oldest-batch14-20261221/final-native-claims` 및 `final-wasm-claims`; #10619의 글꼴 공급 보정 결과는 `aggregate-font-retry-native`, `aggregate-font-retry-wasm`에 보존했다. 커밋 증적은 위 TSV와 같은 폴더의 review·overlay다.

## Merge 후 contributor PR comment 계획

최종 통합 merge SHA와 통과 CI URL을 확인하고 [Visual Sweep 정본](https://github.com/edwardkim/rhwp/blob/devel/mydocs/manual/verification/visual_sweep_guide.md#github-merge-comment)의 방식으로 게시한다. 위 전쪽 결과와 원 head 동등성을 한국어 존댓말로 설명하고, 위에 기록한 잔여 차이 및 실제 판정값도 함께 명시한다. 아래 각 페이지의 Native/fresh WASM 증적을 최종 merge SHA로 고정한다.


전체 3쪽을 각 backend에서 직접 확인했다. 대표 증적은 다음과 같다.

- native 3쪽 review · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/issues-oldest-batch14-20261221/pr10611/final/native/flag-act-author-option/review-003.png`
- native 3쪽 overlay · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/issues-oldest-batch14-20261221/pr10611/final/native/flag-act-author-option/overlay-003.png`
- wasm 3쪽 review · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/issues-oldest-batch14-20261221/pr10611/final/wasm/flag-act-author-option/review-003.png`
- wasm 3쪽 overlay · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/issues-oldest-batch14-20261221/pr10611/final/wasm/flag-act-author-option/overlay-003.png`

최종 merge 이후 해당 파일의 raw HTTP 응답·해시와 devel 반영을 확인한 뒤 `gh pr comment --body-file`로 게시하고, 댓글의 API 본문과 표시된 이미지를 재조회한다. 원 PR 리뷰 요청을 정리하고 종료 상태를 확인한다.
