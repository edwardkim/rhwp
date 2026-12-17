# PR #10463 검토 — Direct PDF와 한컴 Print 호환 세대 대조

## 최종 판정

**승인**

- [원 PR #10463](https://github.com/edwardkim/rhwp/pull/10463) · 작성자 `seo-rii` · reviewer `jangster77`
- 원 head `bd73ba396e1e93ec7abbcabfc5f238f3de69f72f` · 통합 기준 `33a27b227f7ef09c0f1fc8d4f860d5320bef4718` · 검증 코드 `a6dd19aed8`
- 관련 이슈 #10461의 편람 진단 · #536 및 작은 용지 잔여 항목은 계속 추적

## 체리픽 적용

- `b300a357da82fcea5d449d95140d266e092e50af` → `5c1731d738e72b9d6ddfe62778911d2a1fb888b5`
- `9904e3bd92a5d42478dfba45ececbec8479dccad` → `4af0fe3aa0f98ce180d8eab490ce2298c7d5225f`
- `4c1d6e286828b326a8a88698cff4d0c81af1e42d` → `4e3e743f2f108eef2367d5d6b63ff4a5e93b8935`
- `bd73ba396e1e93ec7abbcabfc5f238f3de69f72f` → `a3a61553a89939b5938cd0a7eb5f86c2d79c03c6`

## 검토 및 실제 진단

원본·독립 Print PDF SHA-256의 보호 등록 조건으로 호환 세대를 결정하고 양쪽 출력을 같은 세대로 비교하도록 구현했습니다. 실제 24쌍(2024 5쌍, 2022 19쌍)의 조건을 조회했습니다. Visual Sweep Python 292건 통과. 쪽 누락·중복·순서와 잘못된 입력 해시, 출력 경로 혼합을 거부하는 테스트를 확인했습니다.

원본 `samples/2025 행정업무운영 편람(최종).hwp`, 기준 `pdf/2025 행정업무운영 편람(최종)-hwp-kopub-2024.pdf`, 데스크톱 한컴 2024 Hancom PDF Print. 정확한 등록 해시, Print 프로필·compat 2024·96 DPI 기준으로 Direct PDF 383쪽을 실제 출력했습니다. 이전 devel과 통합 후보의 Direct PDF 파일·추출 텍스트·TSV의 SHA-256이 각각 일치하며 전체 383쪽 PNG도 동일합니다. 최저 228쪽 97.11%는 별도 Direct PDF 진단값으로, Native/fresh WASM 보호 기준을 대체하거나 갱신하지 않습니다. 원 PR의 동일 2024 세대 진단 주장을 확인했습니다. 88·145쪽은 원 제출 Linux 표시값과 Mac에서 각각 0.04·0.01%p 차이가 있으나 같은 Mac의 기준·후보 PNG 모두 일치합니다. [전쪽 대조](../assets/integration_20261217_10459_10467/10463/direct/base-candidate.json) · [원 PR 대조 결과](../assets/integration_20261217_10459_10467/10463/direct/base-vs-source.json) · [기준 TSV](../assets/integration_20261217_10459_10467/10463/direct/base.tsv) · [후보 TSV](../assets/integration_20261217_10459_10467/10463/direct/silhouette.tsv).

- 144쪽 [review](../assets/integration_20261217_10459_10467/10463/direct/review_144.png) · [overlay](../assets/integration_20261217_10459_10467/10463/direct/overlay_144.png).
- 273쪽 [review](../assets/integration_20261217_10459_10467/10463/direct/review_273.png) · [overlay](../assets/integration_20261217_10459_10467/10463/direct/overlay_273.png).

원 PR이 진단으로 확인한 작은 용지 123쪽의 남은 차이는 같은 별도 범위로 추적합니다. 제품 조판 변경은 #10467의 별도 통합 검증에 포함됩니다. [공통 결과](../assets/integration_20261217_10459_10467/README.md).

## Merge 후 contributor PR comment 계획

검토 및 통합 병합을 완료했습니다. 감사합니다.

**승인**입니다. 원 head `bd73ba396e1e93ec7abbcabfc5f238f3de69f72f`에서 입력·독립 Print PDF 해시를 기준으로 호환 세대를 결정하는 진단을 확인했습니다. 24쌍의 조건을 확인하고 Mac에서 편람 383쪽을 compat 2024로 출력한 결과 기준판과 통합 후보의 전체 PNG·PDF·텍스트·TSV가 동일했습니다. Direct PDF 228쪽의 최저값 97.11%는 별도 진단값이며 보호 Native/WASM 판정과 구분됩니다. 작은 용지 123쪽의 미해결 차이는 #536 등 별도 범위에 남습니다. #10461의 편람 세대 혼용 원인 확인을 완료했습니다.

최종 통합 head의 Build & Test, CodeQL, Render Diff 등 필수 CI 통과 및 병합을 확인했습니다. 최소 글꼴 전체 회귀 15,440건, 보호 5,264행에서 하락·누락 0건입니다.

[개별 검토 문서](https://github.com/edwardkim/rhwp/blob/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/archives/pr_10463_review.md) · [공통 검증](https://github.com/edwardkim/rhwp/blob/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/README.md) · [통합 PR #10468](https://github.com/edwardkim/rhwp/pull/10468) · [전쪽 대조](https://github.com/edwardkim/rhwp/blob/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/10463/direct/base-candidate.json) · [TSV](https://github.com/edwardkim/rhwp/blob/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/10463/direct/silhouette.tsv) · [Visual Sweep 가이드](https://github.com/edwardkim/rhwp/blob/devel/mydocs/manual/verification/visual_sweep_guide.md#github-merge-comment)

대조 자료는 데스크톱 한컴 2024 Hancom PDF Print입니다.

### 편람 144쪽 Direct PDF

![144쪽 review](https://raw.githubusercontent.com/edwardkim/rhwp/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/10463/direct/review_144.png)
![144쪽 overlay](https://raw.githubusercontent.com/edwardkim/rhwp/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/10463/direct/overlay_144.png)

### 편람 273쪽 Direct PDF

![273쪽 review](https://raw.githubusercontent.com/edwardkim/rhwp/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/10463/direct/review_273.png)
![273쪽 overlay](https://raw.githubusercontent.com/edwardkim/rhwp/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/10463/direct/overlay_273.png)
