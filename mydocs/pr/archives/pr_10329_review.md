# PR #10329 리뷰 — 한국역량체계 연구의 저장 조판 좌표

## 최종 판정

**메인터너 보정 후 승인 — #10298 해결 범위를 통합 PR에 반영.** 캡션·표·그림의 저장 위치를 보존하고, 한컴 인쇄에서 자른 큰 BMP의 출력과 글꼴 공급을 보정했습니다.

[원 PR](https://github.com/edwardkim/rhwp/pull/10329) · [이슈 #10298](https://github.com/edwardkim/rhwp/issues/10298)

## 접수와 적용

- 작성자 `planet6897`, 원 head `afc6f2ce46cf962ae27789c3d77a0f5aab03d61d`
- 통합 기준 `devel` `a3a1f0e1527ca49c14a111a7f8e70061f14a9e29`, 체리픽 전 `3a11beabbb564ade64fdd6981bc3799c34af239d`, 체리픽 후 `213f38086d7ab596837cebf33c97e4201f3872d4`
- 대상 `samples/issue10298/nqf_framework_study.hwp` 및 `pdf/issue10298/nqf_framework_study-hancom2020.pdf`. 데스크톱 한글 2020 `11.0.0.9172`의 Hancom PDF 인쇄, 120쪽, compat 2022, DPI 96.
- 시각 검증 후보 `9e825952a01db7ba7ad6f612488cf313e68009e3`, 비교 기준 `fe343f1ace828dbf96b79bd77b7d81864f515f65`, 리베이스 후 테스트 head `9935f4852205554d26598afbb4aea09adc7e5869`
- [렌더링 증적 재사용 확인](../assets/integration_10298_10330_duration/final-rebase-identity.json)
- 입력 SHA-256 `12adb0f515822d90fb2cbd7921e0570284c762a16b80a9124408efaa9d6c0b3e`, PDF SHA-256 `7bc7541b262c3460a58a73c1023a78f8948ae7f7fc254e417ba3eab4e7fbf591`
- 원격 CI와 병합 결과는 통합 PR의 후속 기록에서 확인합니다.

## 검토 및 보정

이월한 캡션 표, 쪽 중간의 빈 표 문단과 바깥 위 여백, 저장된 그림 뒤 캡션의 위치, 강한 쪽 나눔 앞의 공백 줄이 원본에서 맡은 위치를 유지하는지 확인했습니다. 원 PR의 관계형 회귀 6건은 `issue_10298_stored_table_host_axis`에 있습니다.

1쪽의 문서 원본 글꼴은 한글 `태 가는 헤드라인T`, 영문 `#태고딕`입니다. 기준 PDF Type 3의 `(NQF) ` 폭 6개가 `HCENTGT.otf`의 실제 폭과 일치했습니다. `TEHDTRHG.otf`와 함께 공급하자 WASM의 공통 공급자가 `#태고딕`에 `태고딕` 프로그램을 선택했습니다. 후보 Native·WASM 모두 100.00%입니다.

75쪽은 원본 BMP의 사진 자르기에서 차이가 집중됐습니다. 전송한 JPEG 띠 수와 클립을 독립 PDF에서 확인하고, 메인터너가 인쇄 경로의 자르기 전 원본 너비와 띠 경계를 보정했습니다. [75쪽 원인과 보정](../assets/integration_10298_10330_duration/nqf-cropped-bmp-analysis.md)

| 쪽 | Native | fresh WASM |
| ---: | ---: | ---: |
| 1 | 100.00% | 100.00% |
| 36 | 99.99% | 99.99% |
| 39 | 99.67% | 99.66% |
| 40 | 99.96% | 99.96% |
| 41 | 99.99% | 99.99% |
| 42 | 99.98% | 99.98% |
| 43 | 99.91% | 99.91% |
| 56 | 99.04% | 99.03% |
| 75 | 100.00% | 100.00% |
| 98 | 99.99% | 99.99% |
| 110 | 100.00% | 100.00% |

[Native 전쪽 TSV](../assets/integration_10298_10330_duration/nqf/native/silhouette.tsv) · [fresh WASM 전쪽 TSV](../assets/integration_10298_10330_duration/nqf/wasm/silhouette.tsv) · [39쪽 review](../assets/integration_10298_10330_duration/nqf/native/review-039.png) · [39쪽 overlay](../assets/integration_10298_10330_duration/nqf/native/overlay-039.png) · [75쪽 review](../assets/integration_10298_10330_duration/nqf/wasm/review-075.png) · [75쪽 overlay](../assets/integration_10298_10330_duration/nqf/wasm/overlay-075.png)

## 동일 환경의 쪽별 비교

제출 TSV와 로컬 실측은 글꼴 공급이 다릅니다. 원 PR head와 최신 devel, 통합 후보 모두 동일한 인쇄 PDF 및 원본 글꼴 공급으로 다시 산출했습니다.

| 경로 | 쪽수 | devel 최저 | 원 head 최저 | 통합 최저 | 원 head 대비 하락 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Native | 120 | 33.84% | 95.69% | 99.04% | 0 |
| fresh WASM | 120 | 34.59% | 95.69% | 99.03% | 0 |

[Native 원 head TSV](../assets/integration_10298_10330_duration/nqf/native/original-same-condition.tsv) · [Native devel TSV](../assets/integration_10298_10330_duration/nqf/native/devel-same-condition.tsv) · [fresh WASM 원 head TSV](../assets/integration_10298_10330_duration/nqf/wasm/original-same-condition.tsv) · [fresh WASM devel TSV](../assets/integration_10298_10330_duration/nqf/wasm/devel-same-condition.tsv) · [원 제출 native TSV](https://github.com/planet6897/rhwp/blob/afc6f2ce46cf962ae27789c3d77a0f5aab03d61d/mydocs/pr/assets/issue_10298/native/nqf_framework_study_silhouette.tsv) · [원 제출 wasm TSV](https://github.com/planet6897/rhwp/blob/afc6f2ce46cf962ae27789c3d77a0f5aab03d61d/mydocs/pr/assets/issue_10298/wasm/nqf_framework_study_silhouette.tsv) · [비교 영수증](../assets/integration_10298_10330_duration/comparison.json)

제출 당시 TSV와 단순 대조하면 Native 46쪽, WASM 57쪽이 낮게 표시됩니다. 원 head의 같은 환경 재출력에서는 위 표대로 하락이 없었습니다. 원 제출값·후보값의 쪽별 차이도 함께 보존했습니다. [원 제출값 대조](../assets/integration_10298_10330_duration/submitted-comparison.json)

리베이스에서 반영한 #10200의 공통 표 배치가 56쪽의 양의 세로 오프셋을 처리합니다. 중복 위 여백을 제거했습니다. 56쪽의 표 원점과 본문 순서, 75쪽의 그림 자르기를 대조했고 남은 차이는 기존 글자 윤곽과 간격에 분포합니다. 보조 코퍼스의 보도자료 1쪽과 K-소프트파워 8쪽은 최신 devel과 PNG 해시가 각각 같습니다.

[표 위 여백 원인](../assets/integration_10298_10330_duration/empty-host-axis-analysis.md) · [보조 코퍼스 재비교](../assets/integration_10298_10330_duration/secondary-corpus-rebased-audit.json)

메인터너 보정은 그림 인쇄 `14a0e85ad62896e5d8c2ca88e469ef3f084630e9`, 공통 표 여백 `4dd7645078d99ce57fd96f1a974effd810662d63`, 회귀의 좌표 형식 지정 `9935f4852205554d26598afbb4aea09adc7e5869`에 반영했습니다.

36·37쪽에서도 24비트 BMP가 JPEG 두 띠로 변환돼 그림 안의 RGB 표본이 달라집니다. 기준 PDF의 띠 높이와 화면에 보이는 그림 경계를 확인했습니다. 36쪽은 99.99%, 37쪽은 100.00%로 원 head와 같았고 두 그림 영역에서 기준 PDF 대비 RGB 절대오차 평균이 줄었습니다. 후보 SVG는 원본 폭 2,720px를 전송하고, 기준 PDF의 폭은 각각 1,457px와 1,308px입니다.

[36쪽 review](../assets/integration_10298_10330_duration/nqf/native/review-036.png) · [36쪽 overlay](../assets/integration_10298_10330_duration/nqf/native/overlay-036.png) · [37쪽 review](../assets/integration_10298_10330_duration/nqf/native/review-037.png) · [37쪽 overlay](../assets/integration_10298_10330_duration/nqf/native/overlay-037.png) · [띠 치수](../assets/integration_10298_10330_duration/nqf/band-dimensions-p036-p037.json) · [RGB 비교](../assets/integration_10298_10330_duration/nqf/original-rgb-deltas.json)

보호 자료는 [전쪽 비교](../assets/integration_10298_10330_duration/protected-validation.json)에서 확인할 수 있습니다. 로컬 중간 증적은 `output/pr-review/integration-10328-10332-20261214/public-evidence-candidate-rebased/nqf/`에 산출했습니다.

최신 테스트 head에서 최소 글꼴 전체 nextest 15,191건, 실패 0건을 확인했습니다. [로컬 검증](../assets/integration_10298_10330_duration/local-validation.json) · [최종 Native·WASM 재산출 확인](../assets/integration_10298_10330_duration/refreshed-artifact-confirmation.json)

## Merge 후 contributor PR comment 계획

저장 조판의 수정 위치와 원 글꼴 예외 구간, 메인터너 인쇄 보정 위치를 기준으로 아래 이미지를 배열합니다.
원 PR #10329에서 수정 위치로 명시한 36·39~43·56·97~98·110쪽, 글꼴 비교 1·75쪽,
BMP 인쇄 확인 37쪽을 포함합니다. Native와 fresh WASM의 전쪽 TSV와 같이 확인할 수 있습니다.
이미지의 raw 주소는 각 파일이 포함된 병합 SHA로 고정합니다.

| 쪽 | Native review | Native overlay | fresh WASM review | fresh WASM overlay |
| ---: | --- | --- | --- | --- |
| 1 | [review](../assets/integration_10298_10330_duration/nqf/native/review-001.png) | [overlay](../assets/integration_10298_10330_duration/nqf/native/overlay-001.png) | [review](../assets/integration_10298_10330_duration/nqf/wasm/review-001.png) | [overlay](../assets/integration_10298_10330_duration/nqf/wasm/overlay-001.png) |
| 36 | [review](../assets/integration_10298_10330_duration/nqf/native/review-036.png) | [overlay](../assets/integration_10298_10330_duration/nqf/native/overlay-036.png) | [review](../assets/integration_10298_10330_duration/nqf/wasm/review-036.png) | [overlay](../assets/integration_10298_10330_duration/nqf/wasm/overlay-036.png) |
| 37 | [review](../assets/integration_10298_10330_duration/nqf/native/review-037.png) | [overlay](../assets/integration_10298_10330_duration/nqf/native/overlay-037.png) | [review](../assets/integration_10298_10330_duration/nqf/wasm/review-037.png) | [overlay](../assets/integration_10298_10330_duration/nqf/wasm/overlay-037.png) |
| 39 | [review](../assets/integration_10298_10330_duration/nqf/native/review-039.png) | [overlay](../assets/integration_10298_10330_duration/nqf/native/overlay-039.png) | [review](../assets/integration_10298_10330_duration/nqf/wasm/review-039.png) | [overlay](../assets/integration_10298_10330_duration/nqf/wasm/overlay-039.png) |
| 40 | [review](../assets/integration_10298_10330_duration/nqf/native/review-040.png) | [overlay](../assets/integration_10298_10330_duration/nqf/native/overlay-040.png) | [review](../assets/integration_10298_10330_duration/nqf/wasm/review-040.png) | [overlay](../assets/integration_10298_10330_duration/nqf/wasm/overlay-040.png) |
| 41 | [review](../assets/integration_10298_10330_duration/nqf/native/review-041.png) | [overlay](../assets/integration_10298_10330_duration/nqf/native/overlay-041.png) | [review](../assets/integration_10298_10330_duration/nqf/wasm/review-041.png) | [overlay](../assets/integration_10298_10330_duration/nqf/wasm/overlay-041.png) |
| 42 | [review](../assets/integration_10298_10330_duration/nqf/native/review-042.png) | [overlay](../assets/integration_10298_10330_duration/nqf/native/overlay-042.png) | [review](../assets/integration_10298_10330_duration/nqf/wasm/review-042.png) | [overlay](../assets/integration_10298_10330_duration/nqf/wasm/overlay-042.png) |
| 43 | [review](../assets/integration_10298_10330_duration/nqf/native/review-043.png) | [overlay](../assets/integration_10298_10330_duration/nqf/native/overlay-043.png) | [review](../assets/integration_10298_10330_duration/nqf/wasm/review-043.png) | [overlay](../assets/integration_10298_10330_duration/nqf/wasm/overlay-043.png) |
| 56 | [review](../assets/integration_10298_10330_duration/nqf/native/review-056.png) | [overlay](../assets/integration_10298_10330_duration/nqf/native/overlay-056.png) | [review](../assets/integration_10298_10330_duration/nqf/wasm/review-056.png) | [overlay](../assets/integration_10298_10330_duration/nqf/wasm/overlay-056.png) |
| 75 | [review](../assets/integration_10298_10330_duration/nqf/native/review-075.png) | [overlay](../assets/integration_10298_10330_duration/nqf/native/overlay-075.png) | [review](../assets/integration_10298_10330_duration/nqf/wasm/review-075.png) | [overlay](../assets/integration_10298_10330_duration/nqf/wasm/overlay-075.png) |
| 97 | [review](../assets/integration_10298_10330_duration/nqf/native/review-097.png) | [overlay](../assets/integration_10298_10330_duration/nqf/native/overlay-097.png) | [review](../assets/integration_10298_10330_duration/nqf/wasm/review-097.png) | [overlay](../assets/integration_10298_10330_duration/nqf/wasm/overlay-097.png) |
| 98 | [review](../assets/integration_10298_10330_duration/nqf/native/review-098.png) | [overlay](../assets/integration_10298_10330_duration/nqf/native/overlay-098.png) | [review](../assets/integration_10298_10330_duration/nqf/wasm/review-098.png) | [overlay](../assets/integration_10298_10330_duration/nqf/wasm/overlay-098.png) |
| 110 | [review](../assets/integration_10298_10330_duration/nqf/native/review-110.png) | [overlay](../assets/integration_10298_10330_duration/nqf/native/overlay-110.png) | [review](../assets/integration_10298_10330_duration/nqf/wasm/review-110.png) | [overlay](../assets/integration_10298_10330_duration/nqf/wasm/overlay-110.png) |
