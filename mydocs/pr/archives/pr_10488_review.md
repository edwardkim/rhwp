# PR #10488 리뷰 — fix(조판): 한글 2024에서 여러 줄 수식의 저장 폭과 표 앞줄 보존 (#8481)

## 최종 판정

**승인 — 원 PR의 해결 범위 로컬 검증 완료.**

## 접수 정보

- 원 PR [#10488](https://github.com/edwardkim/rhwp/pull/10488), @planet6897, devel, reviewer jangster77.
- 원 head `a65456067d5166141666f405c78c279bf1fbd9ff`. 기준 devel `86920b7ac43a241b458f7e28ed1918a5f7d51b8d`. 통합 렌더러 빌드 `a0f4d057589ef417c1a04108672a6f0d4440414c`.
- 관련 이슈 Refs #8481, 부분 해결.
- 원 커밋 → 누적 적용 커밋:
  - `b9f305fa307908a3c320e597f5a7d238c9c92e50` → `1e38d83801365094077b00f54c2df4e325699d2e`
  - `13ac928fe63df0543f03b76ac907c025df84ab8c` → `547666564ec76f96611e40f590c93e6ec57e96e6`
  - `a65456067d5166141666f405c78c279bf1fbd9ff` → `fd3b3927ae080ae203838ffdd7cd05cc2cc93a8d`

## 변경과 검토 범위

여러 줄 구형 수식의 저장 폭, 호환 세대 재측정 및 병합표 행을 확정하는 인라인 그림의 저장 줄을 보존한다.

## 검증 입력과 결과

재해병사 85쪽의 PDF 실제 프로그램이 HBATANG.TTF인 결측 기호를 공급하고 Native 최저 98.78%를 확보했다. 대학 진로 38쪽의 원본 BMP와 PDF JPEG의 픽셀 차이를 독립 검증했다. 5종 983쪽의 원 PR head와 최종 후보 전쪽 Native·fresh WASM PNG가 모두 일치했다.

- 회귀 모듈 `원 PR 수식·저장 행 관련 회귀`. 전체 최소 글꼴 nextest 및 Native Skia 검사 통과.
- [체리픽 증거](../assets/integration-9685-open-prs/cherry-pick.json).
- [결측 기호 공급 확인](../assets/integration-9685-open-prs/report628-print-font-cause.md).
- [대학 진로 38쪽 이미지 판독](../assets/integration-9685-open-prs/university-career-p38-image-cause.md).

### 전쪽 시각 검증

| 입력 | 쪽수 | 후보 Native 최저 | 후보 fresh WASM 최저 | 원 head 동일 조건 |
| --- | ---: | ---: | ---: | --- |
| [628](../assets/integration-9685-open-prs/claims/10488/628/verification.json) | 195 | 98.78% | 98.92% | 동일 PNG 390쪽, 하락 0 |
| [572](../assets/integration-9685-open-prs/claims/10488/572/verification.json) | 173 | 95.15% | 95.17% | 동일 PNG 346쪽, 하락 0 |
| [664](../assets/integration-9685-open-prs/claims/10488/664/verification.json) | 145 | 99.68% | 99.67% | 동일 PNG 290쪽, 하락 0 |
| [813](../assets/integration-9685-open-prs/claims/10488/813/verification.json) | 431 | 98.07% | 98.02% | 동일 PNG 862쪽, 하락 0 |
| [10189](../assets/integration-9685-open-prs/claims/10488/10189/verification.json) | 39 | 98.22% | 98.23% | 동일 PNG 78쪽, 하락 0 |

[동일 조건 원 head 비교](../assets/integration-9685-open-prs/original-head-comparison.json) · [후보·입력 및 글꼴 공급 증적](../assets/integration-9685-open-prs/claims/).


**native 124쪽**

![review](../assets/integration-9685-open-prs/claims/10488/628/native/review-124.png)
![overlay](../assets/integration-9685-open-prs/claims/10488/628/native/overlay-124.png)

[raw](../assets/integration-9685-open-prs/claims/10488/628/native/raw-124.png) · [한컴 PDF PNG](../assets/integration-9685-open-prs/claims/10488/628/native/pdf-124.png) · [전쪽 TSV](../assets/integration-9685-open-prs/claims/10488/628/native/candidate.tsv)

**wasm 124쪽**

![review](../assets/integration-9685-open-prs/claims/10488/628/wasm/review-124.png)
![overlay](../assets/integration-9685-open-prs/claims/10488/628/wasm/overlay-124.png)

[raw](../assets/integration-9685-open-prs/claims/10488/628/wasm/raw-124.png) · [한컴 PDF PNG](../assets/integration-9685-open-prs/claims/10488/628/wasm/pdf-124.png) · [전쪽 TSV](../assets/integration-9685-open-prs/claims/10488/628/wasm/candidate.tsv)

대학 진로 38쪽 raw Native 95.15%, WASM 95.17%는 HWP의 BMP와 기준 PDF JPEG의 인쇄 픽셀 차이로 확인했다. Native의 색상 경계 진단 100.00%는 원래 raw 판정을 대체하지 않는다. 두 경로의 원 head와 후보 PNG가 동일하다.

## 공통 검사

- `Summary [ 486.893s] 15500 tests run: 15500 passed (1 slow), 43 skipped`. Native Skia, fmt, root/WASM/workspace Clippy, workspace build 및 검사 수집 계약 통과.
- 조판 영향 통합 후보의 정본 보호 Native·fresh WASM 24종씩 총 5,264쪽 하락 0, 기여자 공통 8건 통과. 새 샘플 16종의 별도 보안 검사도 통과.
- 원래 시각 검증 후 추가된 #10494 공개 Rust API 보정 세 제품 파일은 표 크기 편집 경로에 한정된다. 기존 렌더 출력 및 보호문서 증적을 재사용하며 `d4e543a0cb` 보정 후 전체 회귀를 다시 실행했다.
- GitHub CI 및 병합은 통합 PR에서 확인한다.

[최종 로컬 검사 기록](../assets/integration-9685-open-prs/final-local-validation.json)
