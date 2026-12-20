# PR #10332 리뷰 — 한양신명조 기호 슬롯의 가운뎃점 전진

## 최종 판정

**승인.** U+22C5 전진 검사와 동일 입력의 전쪽 검증을 완료했습니다.

[원 PR](https://github.com/edwardkim/rhwp/pull/10332) · [이슈 #10330](https://github.com/edwardkim/rhwp/issues/10330)

## 접수와 적용

- 작성자 `planet6897`, 원 head `668dd50769cb415bda37b55a5cd5efafaff991de`
- 통합 기준 `devel` `a3a1f0e1527ca49c14a111a7f8e70061f14a9e29`, 체리픽 전 `213f38086d7ab596837cebf33c97e4201f3872d4`, 체리픽 후 `b15cfe51fab0cc3397b986a758e563a1d645911f`
- 대상 `samples/issue10330/policy_research_review_result.hwp` 및 `pdf/issue10330/policy_research_review_result-hancom2020.pdf`. 데스크톱 한글 2020 `11.0.0.9172`의 Hancom PDF 인쇄, 5쪽, compat 2022, DPI 96.
- 시각 검증 후보 `9e825952a01db7ba7ad6f612488cf313e68009e3`, 비교 기준 `fe343f1ace828dbf96b79bd77b7d81864f515f65`, 리베이스 후 테스트 head `9935f4852205554d26598afbb4aea09adc7e5869`
- [렌더링 증적 재사용 확인](../assets/integration_10298_10330_duration/final-rebase-identity.json)
- 입력 SHA-256 `37d5bb4cc1ad0b81bb6d594676ecc40953c0b1d0e0f9c13fcabeaeb091c612f4`, PDF SHA-256 `4c79e0fc91af82d77ded7d42b469537c1598e4df28e720bc4213d7a478ba0a86`
- 원격 CI와 병합 결과는 통합 PR의 후속 기록에서 확인합니다.

## 검증

1쪽의 `작성⋅제출`에서 한컴 PDF가 U+22C5를 `Haansoft Batang`으로 인쇄하고 한글 한 글자와 같은 1em만큼 전진시킵니다. 원 PR은 한양신명조 기호 폭 표의 해당 문자만 보완합니다. `issue_10330_hanyang_dot_operator_advance`가 기호 뒤의 글자 원점을 검사합니다. 원 PR에서 누락됐던 부제 상자의 `푸른전남` 원본을 공급했습니다.

| 쪽 | Native | fresh WASM |
| ---: | ---: | ---: |
| 1 | 98.41% | 98.20% |
| 2 | 99.27% | 99.58% |
| 3 | 99.58% | 99.45% |
| 4 | 99.67% | 99.53% |
| 5 | 99.78% | 99.69% |

[Native 전쪽 TSV](../assets/integration_10298_10330_duration/policy/native/silhouette.tsv) · [fresh WASM 전쪽 TSV](../assets/integration_10298_10330_duration/policy/wasm/silhouette.tsv) · [Native 1쪽 review](../assets/integration_10298_10330_duration/policy/native/review-001.png) · [Native 1쪽 overlay](../assets/integration_10298_10330_duration/policy/native/overlay-001.png) · [fresh WASM 1쪽 review](../assets/integration_10298_10330_duration/policy/wasm/review-001.png) · [fresh WASM 1쪽 overlay](../assets/integration_10298_10330_duration/policy/wasm/overlay-001.png)

## 동일 환경의 쪽별 비교

제출 TSV와 로컬 실측은 글꼴 공급이 다릅니다. 원 PR head와 최신 devel, 통합 후보 모두 동일한 인쇄 PDF 및 원본 글꼴 공급으로 다시 산출했습니다.

| 경로 | 쪽수 | devel 최저 | 원 head 최저 | 통합 최저 | 원 head 대비 하락 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Native | 5 | 98.41% | 98.41% | 98.41% | 0 |
| fresh WASM | 5 | 98.20% | 98.20% | 98.20% | 0 |

[Native 원 head TSV](../assets/integration_10298_10330_duration/policy/native/original-same-condition.tsv) · [Native devel TSV](../assets/integration_10298_10330_duration/policy/native/devel-same-condition.tsv) · [fresh WASM 원 head TSV](../assets/integration_10298_10330_duration/policy/wasm/original-same-condition.tsv) · [fresh WASM devel TSV](../assets/integration_10298_10330_duration/policy/wasm/devel-same-condition.tsv) · [원 제출 native TSV](https://github.com/planet6897/rhwp/blob/668dd50769cb415bda37b55a5cd5efafaff991de/mydocs/pr/assets/issue_10330/native/policy_research_review_result_silhouette.tsv) · [원 제출 wasm TSV](https://github.com/planet6897/rhwp/blob/668dd50769cb415bda37b55a5cd5efafaff991de/mydocs/pr/assets/issue_10330/wasm/policy_research_review_result_silhouette.tsv) · [비교 영수증](../assets/integration_10298_10330_duration/comparison.json)

제출 당시 TSV와 단순 대조하면 Native 0쪽, WASM 3쪽이 낮게 표시됩니다. 원 head의 같은 환경 재출력에서는 위 표대로 하락이 없었습니다. 원 제출값·후보값의 쪽별 차이도 함께 보존했습니다. [원 제출값 대조](../assets/integration_10298_10330_duration/submitted-comparison.json)

1쪽의 기호와 뒤 글자의 위치를 직접 확인했습니다. 제목과 부제의 글자 윤곽, 문서 하단의 글자 간격에 기준 PDF와 미세한 차이가 남아 있습니다.

보호 자료는 [전쪽 비교](../assets/integration_10298_10330_duration/protected-validation.json)에서 확인할 수 있습니다. 로컬 중간 증적은 `output/pr-review/integration-10328-10332-20261214/public-evidence-candidate-rebased/policy/`에 산출했습니다.

최신 테스트 head에서 최소 글꼴 전체 nextest 15,191건, 실패 0건을 확인했습니다. [로컬 검증](../assets/integration_10298_10330_duration/local-validation.json) · [최종 Native·WASM 재산출 확인](../assets/integration_10298_10330_duration/refreshed-artifact-confirmation.json)

## Merge 후 contributor PR comment 계획

원 PR #10332의 검증한 head를 다시 확인한 뒤 위 결론과 전쪽 수치를 존댓말로 게시합니다. 대표 1쪽의 Native·fresh WASM review 및 overlay는 다음 병합 SHA 고정 주소로 표시합니다. 게시 전 PNG가 병합 커밋과 일치하는지 확인하고, `--body-file`로 게시한 뒤 API로 본문을 재조회합니다.

- `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10298_10330_duration/policy/native/review-001.png`
- `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10298_10330_duration/policy/native/overlay-001.png`
- `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10298_10330_duration/policy/wasm/review-001.png`
- `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10298_10330_duration/policy/wasm/overlay-001.png`
