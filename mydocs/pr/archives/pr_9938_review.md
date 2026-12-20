# PR #9938 검토 — Direct PDF 원뿔형 채움의 벡터 출력

## 최종 판정

**메인터너 보정 후 수용 가능** — Direct PDF 원뿔형 채움의 색상 보존 범위 로컬 검증 완료.

## 접수 정보

- 원 PR [#9938](https://github.com/edwardkim/rhwp/pull/9938), seo-rii, `devel`, 원 head `dcad28a8026ce8e28b3d5ac0507e75ff2d728331`
- 원 기여 체리픽 최종 `d8d31496b3e6e1855b75136b9723fbf3c257d2cc`, 검토 후보 `a30f253552a672f3636ba2175fa358de1ae96658`
- 적용 기준 `dba57115b5b7254568ffc24204db9a90e586e28d`, 지정 리뷰어 `jangster77`, [#8701](https://github.com/edwardkim/rhwp/issues/8701) 참조

## 변경과 검토 범위

실측한 각도 0°, 두 색·50단계·중점 50의 원뿔형 채움을 Direct PDF 사전 검사에서 허용한다. 검증되지 않은 회전이나 색상 단계의 허용 조건을 유지한다. 후보는 실제 6쪽에서 모두 통과하며 PDF의 ShadingType 1·FunctionType 4 벡터 셰이딩을 확인했다.

## 메인터너 보정

원 PR의 Direct PDF 실루엣은 3쪽 96.88%, 5쪽 96.60%였다. Skia가 Type 4 색상 상수를 소수 네 자리로 기록할 때 값이 8비트 구간 아래로 내려가 일부 옅은 띠가 한 단계 어두워졌다. 예를 들어 세 번째 쪽의 R=232는 `.9098`로 기록되면 255를 곱하고 버리는 PDF 경로에서 231이 된다. Direct PDF 원뿔형 채움에서만 원래 8비트 구간의 첫 표현값을 기록하도록 보정했다. 이 띠의 RGB 보존을 실제 PDF 셰이딩 회귀에서 검사한다.

## 검증 입력과 결과

기준은 기존 [원본 HWPX](../../../tests/fixtures/gradient/conical-center-contract.hwpx)와 [한컴 2020 Hancom PDF 인쇄본](../../../pdf/issue536/conical-center-contract-2020.pdf)이다. 원 PR과 같은 독립 PDF를 사용했다. 최종 Direct PDF는 **6쪽 모두 100.00%**였다. Native는 최저 **99.98%**이고 여섯 쪽의 기준과 후보가 일치했다. fresh WASM도 기준과 6쪽 PNG가 같고 최저 99.98%였다. Direct PDF에서 중심을 제외한 66점의 RGB가 모두 일치했다. 중심의 최대 채널 차이는 13으로 원 PR의 범위 안에 있다.

- [원 PR의 Direct TSV](../assets/issue8701-direct-pdf-conical/silhouette.tsv)
- [후보 Direct PDF 전쪽 TSV](../assets/integration_9930_editing_render_20261206/9938-conical/direct/silhouette.tsv)
- [3쪽 review](../assets/integration_9930_editing_render_20261206/9938-conical/direct/review-003.png) · [3쪽 overlay](../assets/integration_9930_editing_render_20261206/9938-conical/direct/overlay-003.png)
- [5쪽 review](../assets/integration_9930_editing_render_20261206/9938-conical/direct/review-005.png) · [5쪽 overlay](../assets/integration_9930_editing_render_20261206/9938-conical/direct/overlay-005.png)

[통합 검증·보호문서 집계](../assets/integration_9930_editing_render_20261206/README.md)

## Merge 후 contributor PR comment 계획

원뿔형 벡터 PDF를 열어 준 원 기여와 Type 4 상수 정밀도 보정의 이유를 안내한다. 3·5쪽의 실제 Direct PDF PNG·한컴 Print PNG·review·overlay 및 6쪽 TSV를 병합 SHA로 고정해 첨부한다.
