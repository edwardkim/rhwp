# 규제영향분석서 대조군 Native 중간 검증

2026-12-20 KST, 기준 Mac 바이너리와 최신 통합 Native Skia 바이너리의 글꼴 공급 경로·입력·PDF·호환 세대(2022)·96 DPI를 맞추고 전쪽을 비교했다. 73498은 56쪽, 82846은 독립 PDF와 같은 20쪽이다. 두 문서 모두 기준과 통합 후보의 페이지별 PNG SHA-256이 76쪽 전부 같고 TSV도 동일하다.

- 73498은 최저 99.13%, 원 PR보다 하락한 쪽 18개(최대 0.14%p)이며 2쪽은 상승했다.
- 82846은 최저 98.79%, 원 PR보다 하락한 쪽 7개다.

원 PR 제출 환경과 이 Mac의 점수 차이는 최신 devel과 통합 후보 사이에 생긴 출력 회귀가 아님을 실제 PNG로 확인했다. 원 PR head를 같은 Mac 글꼴 조건으로 재빌드해 대조하는 절차가 남아 있다. [PNG 동일성 확인](native-base-page-identity.json) · [원 PR 점수 대조](native-controls-source-comparison.json).

[73498 28쪽 review](native/73498/review_028.png) · [overlay](native/73498/overlay_028.png)
[82846 4쪽 review](native/82846/review_004.png) · [overlay](native/82846/overlay_004.png)
