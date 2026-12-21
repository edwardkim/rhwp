# PR #10617 리뷰 — 위촉 동의서의 저장 TAC 소유 줄 배치

## 최종 판정

**메인터너 보정 후 수용 가능 — 위촉 동의서의 저장 TAC 소유 줄 및 공식 기준 PDF 검증 완료.** 원 PR의 코드 변경을 수용하며 2022 인쇄본을 공식 한컴 2024 Print로 보완했다.

로컬 필수 검증 완료. 통합 PR 원격 최신 head CI·mergeability 확인 후 병합한다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR·작성자·base | [#10617](https://github.com/edwardkim/rhwp/pull/10617) / planet6897 / devel |
| 원 head | `ccafb592260bfcd51c896e68539bd093ef991812` |
| 통합 기준 | `2e6d839302f6eb1502a0c7c8dacbc25c6276256e` |
| reviewer | jangster77 |

## 변경 및 검토 범위

세종시 위촉 동의서 1쪽의 위 간격 852 HU 반영 및 소유 줄 좌표. 원 PR의 2022 Print는 당시 주장 재현 자료로 활용한다.

데스크톱 한컴 2024 Hancom PDF Print를 공식 대조용으로 재산출하고 `pdf/docs462/consent-2024.pdf`로 보존했다.

## Native·fresh WASM 전쪽 검증

| 문서·출력 | 쪽수 | 최저 raw 실루엣 | 증적 |
| --- | ---: | ---: | --- |
| consent-2024 · Native | 1 | 98.56% | [TSV](../assets/issues-oldest-batch14-20261221/pr10617/final/native/consent-2024/silhouette.tsv) · [review 1쪽](../assets/issues-oldest-batch14-20261221/pr10617/final/native/consent-2024/review-001.png) · [overlay 1쪽](../assets/issues-oldest-batch14-20261221/pr10617/final/native/consent-2024/overlay-001.png) |
| consent-2024 · fresh WASM | 1 | 98.56% | [TSV](../assets/issues-oldest-batch14-20261221/pr10617/final/wasm/consent-2024/silhouette.tsv) · [review 1쪽](../assets/issues-oldest-batch14-20261221/pr10617/final/wasm/consent-2024/review-001.png) · [overlay 1쪽](../assets/issues-oldest-batch14-20261221/pr10617/final/wasm/consent-2024/overlay-001.png) |
| consent-source · Native | 1 | 99.94% | [TSV](../assets/issues-oldest-batch14-20261221/pr10617/final/native/consent-source/silhouette.tsv) · [review 1쪽](../assets/issues-oldest-batch14-20261221/pr10617/final/native/consent-source/review-001.png) · [overlay 1쪽](../assets/issues-oldest-batch14-20261221/pr10617/final/native/consent-source/overlay-001.png) |
| consent-source · fresh WASM | 1 | 99.94% | [TSV](../assets/issues-oldest-batch14-20261221/pr10617/final/wasm/consent-source/silhouette.tsv) · [review 1쪽](../assets/issues-oldest-batch14-20261221/pr10617/final/wasm/consent-source/review-001.png) · [overlay 1쪽](../assets/issues-oldest-batch14-20261221/pr10617/final/wasm/consent-source/overlay-001.png) |

## 원 PR 전쪽 비교

공식 2024 인쇄본과 하단 동의문 일부 글자 폭 및 기호 경계에 차이가 남는다. 기본사항 표와 본문의 위·아래 위치, 전체 한 쪽 구성이 일치한다.

작성자 2022 Print의 WASM 99.96% 대비 최종 후보 99.94%가 측정되어 동일 조건의 원 head를 다시 출력했다. 원 head/후보 모두 Native와 WASM 각각 99.94%다. 공식 2024 Print는 원 head/후보 모두 Native와 WASM 각각 98.56%이며 표 좌표 및 쪽수가 유지된다. 2022 인쇄본은 작성자 주장 재현용 진단 증적으로 보존했다.

- 작성자 TSV [Native](../assets/issues-oldest-batch14-20261221/pr10617/author/native/consent-source/silhouette.tsv) · [WASM](../assets/issues-oldest-batch14-20261221/pr10617/author/wasm/consent-source/silhouette.tsv)
- 동일 환경 원 head TSV [native · consent-2024](../assets/issues-oldest-batch14-20261221/pr10617/source/native/consent-2024/silhouette.tsv)
- 동일 환경 원 head TSV [native · consent-source](../assets/issues-oldest-batch14-20261221/pr10617/source/native/consent-source/silhouette.tsv)
- 동일 환경 원 head TSV [wasm · consent-2024](../assets/issues-oldest-batch14-20261221/pr10617/source/wasm/consent-2024/silhouette.tsv)
- 동일 환경 원 head TSV [wasm · consent-source](../assets/issues-oldest-batch14-20261221/pr10617/source/wasm/consent-source/silhouette.tsv)

통합 후보 제품 SHA `4dc364405a38aa9b0a6451b8b617493c5e807e0e`. [원 PR 쪽별 비교](../assets/issues-oldest-batch14-20261221/source-claim-comparison.json), [공식 인쇄 출처](../assets/issues-oldest-batch14-20261221/pdf-provenance.json), [글꼴 공급](../assets/issues-oldest-batch14-20261221/claim-font-supply.json), [보호 검증](../assets/issues-oldest-batch14-20261221/protected-validation.json), [원 PR 최종 CI](../assets/issues-oldest-batch14-20261221/source-ci.json). 최소 환경 전체 회귀에서 영향받은 5건의 기존 기대 표현을 보강해 해당 3개 suite 1,269건 모두 재통과했고, 보호문서 총 5,264쪽의 공식 표시값 하락은 0쪽이다. Native Skia 라이브러리 4,037건 및 CI 통합 21개 모듈 220건도 통과했다.

원 PR의 조판 경계, 문단과 표 소유, 내용·쪽수 및 글꼴 선택은 원 head와 후보에서 확인했다. [최종 로컬 검증](../assets/issues-oldest-batch14-20261221/validation.json)에서 release build, release lib 3,980건, Clippy, doc test 8건, Studio 3,004건, TypeScript 및 fresh WASM 모두 통과했다.

로컬 검증 경로 `output/pr-review/issues-oldest-batch14-20261221/final-native-claims` 및 `final-wasm-claims`; #10619의 글꼴 공급 보정 결과는 `aggregate-font-retry-native`, `aggregate-font-retry-wasm`에 보존했다. 커밋 증적은 위 TSV와 같은 폴더의 review·overlay다.

## Merge 후 contributor PR comment 계획

최종 통합 merge SHA와 통과 CI URL을 확인하고 [Visual Sweep 정본](https://github.com/edwardkim/rhwp/blob/devel/mydocs/manual/verification/visual_sweep_guide.md#github-merge-comment)의 방식으로 게시한다. 위 전쪽 결과와 원 head 동등성을 한국어 존댓말로 설명하고, 위에 기록한 잔여 차이 및 실제 판정값도 함께 명시한다. 아래 각 페이지의 Native/fresh WASM 증적을 최종 merge SHA로 고정한다.


전체 1쪽을 각 backend에서 직접 확인했다. 대표 증적은 다음과 같다.

- native 1쪽 review · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/issues-oldest-batch14-20261221/pr10617/final/native/consent-2024/review-001.png`
- native 1쪽 overlay · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/issues-oldest-batch14-20261221/pr10617/final/native/consent-2024/overlay-001.png`
- wasm 1쪽 review · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/issues-oldest-batch14-20261221/pr10617/final/wasm/consent-2024/review-001.png`
- wasm 1쪽 overlay · `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/issues-oldest-batch14-20261221/pr10617/final/wasm/consent-2024/overlay-001.png`

최종 merge 이후 해당 파일의 raw HTTP 응답·해시와 devel 반영을 확인한 뒤 `gh pr comment --body-file`로 게시하고, 댓글의 API 본문과 표시된 이미지를 재조회한다. 원 PR 리뷰 요청을 정리하고 종료 상태를 확인한다.
