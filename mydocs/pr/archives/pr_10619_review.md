# PR #10619 리뷰 — 반복 제목 행의 첫 쪽 이월

## 최종 판정

**승인.** 원 PR의 주장 범위와 동일 환경의 최종 통합 후보를 확인했다.

로컬 필수 검증 완료. 통합 PR 원격 최신 head CI·mergeability 확인 후 병합한다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자·base | [#10619](https://github.com/edwardkim/rhwp/pull/10619) / planet6897 / devel |
| 원 head | `56adf81604e1aafea110f5f9ecc354373ef5bbf9` |
| 통합 기준 | `2e6d839302f6eb1502a0c7c8dacbc25c6276256e` |
| reviewer | jangster77 |

## 변경 및 검토 범위

골재채취 능력평가 결과표 4쪽. 표지에 제목 조각이 남지 않고 2~4쪽 전체 제목 행이 반복되어야 한다.

일반·강제 분할의 공통 이월 조건과 저장 조각 높이를 검토한다.

## Native·fresh WASM 전쪽 검증

| 문서·출력 | 쪽수 | 최저 raw 실루엣 | 증적 |
| --- | ---: | ---: | --- |
| aggregate-capacity · Native | 4 | 98.36% | [TSV](../assets/issues-oldest-batch14-20261221/pr10619/final/native/aggregate-capacity/silhouette.tsv) · [review 1쪽](../assets/issues-oldest-batch14-20261221/pr10619/final/native/aggregate-capacity/review-001.png) · [overlay 1쪽](../assets/issues-oldest-batch14-20261221/pr10619/final/native/aggregate-capacity/overlay-001.png) |
| aggregate-capacity · fresh WASM | 4 | 98.33% | [TSV](../assets/issues-oldest-batch14-20261221/pr10619/final/wasm/aggregate-capacity/silhouette.tsv) · [review 1쪽](../assets/issues-oldest-batch14-20261221/pr10619/final/wasm/aggregate-capacity/review-001.png) · [overlay 1쪽](../assets/issues-oldest-batch14-20261221/pr10619/final/wasm/aggregate-capacity/overlay-001.png) |

## 원 PR 전쪽 비교

최저인 1쪽에서는 표지의 글자 그림자·하단 색상 띠와 로고에 미세 차이가 남는다. 표지에 제목 행이 남지 않고 원 head/후보의 WASM PNG 4장 모두 바이트 동일하다.

Native 작성자 전쪽 98.27·99.22·99.21·98.59%보다 최종 후보 전쪽이 각각 높다. WASM 최초 측정에서 휴먼엑스포, HY그래픽M, HY울릉도B 공급 누락이 확인되어 실제 설치 프로그램을 추가한 조건으로 전체 4쪽을 다시 출력했다. 같은 글꼴·PDF·DPI에서 원 head를 fresh WASM으로 다시 빌드했다. 4쪽 raw 일치율 98.33·99.25·99.24·98.64%가 후보와 모두 동일하다. 작성자와의 차이는 글꼴 공급 및 측정 환경 차이이며 통합으로 인한 하락은 없다.

- 작성자 TSV [Native](../assets/issues-oldest-batch14-20261221/pr10619/author/native/aggregate-capacity/silhouette.tsv) · [WASM](../assets/issues-oldest-batch14-20261221/pr10619/author/wasm/aggregate-capacity/silhouette.tsv)
- [동일 환경 원 head WASM TSV](../assets/issues-oldest-batch14-20261221/pr10619/source/wasm/aggregate-capacity/silhouette.tsv)
- [실제 공급 프로그램](../assets/issues-oldest-batch14-20261221/pr10619/aggregate-font-supply.json)

통합 후보 제품 SHA `4dc364405a38aa9b0a6451b8b617493c5e807e0e`. [원 PR 쪽별 비교](../assets/issues-oldest-batch14-20261221/source-claim-comparison.json), [공식 인쇄 출처](../assets/issues-oldest-batch14-20261221/pdf-provenance.json), [글꼴 공급](../assets/issues-oldest-batch14-20261221/claim-font-supply.json), [보호 검증](../assets/issues-oldest-batch14-20261221/protected-validation.json), [원 PR 최종 CI](../assets/issues-oldest-batch14-20261221/source-ci.json). 최소 환경 전체 회귀에서 영향받은 5건의 기존 기대 표현을 보강해 해당 3개 suite 1,269건 모두 재통과했고, 보호문서 총 5,264쪽의 공식 표시값 하락은 0쪽이다. Native Skia 라이브러리 4,037건 및 CI 통합 21개 모듈 220건도 통과했다.

원 PR의 조판 경계, 문단과 표 소유, 내용·쪽수 및 글꼴 선택은 원 head와 후보에서 확인했다. [최종 로컬 검증](../assets/issues-oldest-batch14-20261221/validation.json)에서 release build, release lib 3,980건, Clippy, doc test 8건, Studio 3,004건, TypeScript 및 fresh WASM 모두 통과했다.

로컬 검증 경로 `output/pr-review/issues-oldest-batch14-20261221/final-native-claims` 및 `final-wasm-claims`; #10619의 글꼴 공급 보정 결과는 `aggregate-font-retry-native`, `aggregate-font-retry-wasm`에 보존했다. 커밋 증적은 위 TSV와 같은 폴더의 review·overlay다.

## Merge 후 contributor PR comment 계획

최종 통합 merge SHA와 통과 CI URL을 확인하고 [Visual Sweep 정본](https://github.com/edwardkim/rhwp/blob/devel/mydocs/manual/verification/visual_sweep_guide.md#github-merge-comment)의 방식으로 게시한다. 위 전쪽 결과와 원 head 동등성을 한국어 존댓말로 설명하고, 위에 기록한 잔여 차이 및 실제 판정값도 함께 명시한다. 아래 각 페이지의 Native/fresh WASM 증적을 최종 merge SHA로 고정한다.


전체 4쪽을 각 backend에서 직접 확인했다. 대표 증적은 다음과 같다.

- native 1쪽 review · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/issues-oldest-batch14-20261221/pr10619/final/native/aggregate-capacity/review-001.png`
- native 1쪽 overlay · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/issues-oldest-batch14-20261221/pr10619/final/native/aggregate-capacity/overlay-001.png`
- native 2쪽 review · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/issues-oldest-batch14-20261221/pr10619/final/native/aggregate-capacity/review-002.png`
- native 2쪽 overlay · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/issues-oldest-batch14-20261221/pr10619/final/native/aggregate-capacity/overlay-002.png`
- native 4쪽 review · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/issues-oldest-batch14-20261221/pr10619/final/native/aggregate-capacity/review-004.png`
- native 4쪽 overlay · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/issues-oldest-batch14-20261221/pr10619/final/native/aggregate-capacity/overlay-004.png`
- wasm 1쪽 review · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/issues-oldest-batch14-20261221/pr10619/final/wasm/aggregate-capacity/review-001.png`
- wasm 1쪽 overlay · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/issues-oldest-batch14-20261221/pr10619/final/wasm/aggregate-capacity/overlay-001.png`
- wasm 2쪽 review · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/issues-oldest-batch14-20261221/pr10619/final/wasm/aggregate-capacity/review-002.png`
- wasm 2쪽 overlay · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/issues-oldest-batch14-20261221/pr10619/final/wasm/aggregate-capacity/overlay-002.png`
- wasm 4쪽 review · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/issues-oldest-batch14-20261221/pr10619/final/wasm/aggregate-capacity/review-004.png`
- wasm 4쪽 overlay · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/issues-oldest-batch14-20261221/pr10619/final/wasm/aggregate-capacity/overlay-004.png`

최종 merge 이후 해당 파일의 raw HTTP 응답·해시와 devel 반영을 확인한 뒤 `gh pr comment --body-file`로 게시하고, 댓글의 API 본문과 표시된 이미지를 재조회한다. 원 PR 리뷰 요청을 정리하고 종료 상태를 확인한다.
