# #10031 세로 막대 차트 값축

최신 devel `f6b98eddf30265ef308cd05471065ca655442e9b`에서 공개 묶은 세로 막대 샘플의 XML을 이슈 재현 절차대로 변경했다. 점별 색은 기존 #9151 반영 뒤 정상 적용되지만, 값축에 min 0, max 500, majorUnit 100을 명시해도 눈금은 0, 166.67, 333.33, 500으로 출력된다. MCP 한컴 2020 11.0.0.9172 / Hancom PDF 1.3.0.550 인쇄본은 0, 100, 200, 300, 400, 500을 표시한다.

값축 파서는 이미 저장 단위를 읽는다. 2차원 가로 막대에서만 이를 적용하도록 한 분기를 세로 막대에도 적용하고 기존 유효성·눈금 수 한도를 유지한다. 기준 PDF와 시각 검증은 최종 후보로 진행한다.

별도 대조군에서 min/max만 지정한 경우에도 이전 코드가 166.67 단위를 강제함을 확인했다. 동일한 한컴 2020 인쇄는 자동 범위·고정 범위·명시 단위 모두 100 간격이다. 고정 범위에 저장 단위가 없으면 같은 세로 글줄 예산에 맞는 1·2·5 단위를 선택한다. 색 대조군은 기존 해결 결과를 보존하는 검증용이다.

## 점별 색 대조군의 추가 분석

기존 색상 대조군의 Native 69.34%는 점별 면색 이외의 자동 값축과 범례 차이도 포함한다. 원본 HWPX의 계열 색은 B1B8BE, 마지막 항목의 dPt 색은 063A74이다. 한컴 2020 Print에서는 항목별 범례 다섯 개가 생성되며 처음 네 키는 기본 계열 팔레트 색이다. dPt 노드만 제거한 독립 Print는 같은 값축과 단일 계열 범례를 표시한다.

데이터 크기만 조정한 독립 Print의 축은 2520~2900에서 2400~3000(200 단위), 252~290에서 240~300(20 단위), 2.52~2.9에서 2.2~3(0.2 단위), 2200~2900에서 0~4000(1000 단위)이다. 기존 큰 양수 근접 축의 5% 여유와 최소 3.3칸 조합은 첫 대조군에서 2500~3000(100 단위)을 만들었다. 큰 양수 세로축의 여유와 칸 수 계산을 보정하고 점별 색 범례 소유자를 공유 배치에서 처리하는 후보를 검사한다. 기존 #8678 및 #5447의 축 회귀 검사도 함께 실행해야 한다.

추가 후보의 전체 페이지 일치율은 아래에 기록한다.

최소 글꼴 환경에서 새 색상·값축 검사와 기존 #8678·#5447 검사 10건을 실행해 모두 통과했다. Native/fresh WASM 시각 비교는 최종 수정본에서 이어서 수행한다.


## 최종 직접 검증

제품 코드 `0002ca6849018a194b892136a215c3c28455ee46`, 기준 `f6b98eddf30265ef308cd05471065ca655442e9b`. 실제 데스크톱 한컴 Print PDF를 96 DPI raw 2px 실루엣으로 비교했다. 전쪽 비교 결과의 소수 두 자리 표시값 기준으로 98% 미달이 없다.

| 문서 | 출력 | 기준 최저 | 후보 최저 | 증적 |
| --- | --- | --- | --- | --- |
| 10031-auto | native | 99.98% | 99.98% | [TSV](final/native/10031-auto/silhouette.tsv) · [review](final/native/10031-auto/review-001.png) · [overlay](final/native/10031-auto/overlay-001.png) |
| 10031-axis | native | 77.06% | 99.98% | [TSV](final/native/10031-axis/silhouette.tsv) · [review](final/native/10031-axis/review-001.png) · [overlay](final/native/10031-axis/overlay-001.png) |
| 10031-color | native | 69.34% | 99.26% | [TSV](final/native/10031-color/silhouette.tsv) · [review](final/native/10031-color/review-001.png) · [overlay](final/native/10031-color/overlay-001.png) |
| 10031-max-only | native | 77.06% | 99.98% | [TSV](final/native/10031-max-only/silhouette.tsv) · [review](final/native/10031-max-only/review-001.png) · [overlay](final/native/10031-max-only/overlay-001.png) |
| 10031-auto | wasm | 99.99% | 99.99% | [TSV](final/wasm/10031-auto/silhouette.tsv) · [review](final/wasm/10031-auto/review-001.png) · [overlay](final/wasm/10031-auto/overlay-001.png) |
| 10031-axis | wasm | 77.05% | 99.99% | [TSV](final/wasm/10031-axis/silhouette.tsv) · [review](final/wasm/10031-axis/review-001.png) · [overlay](final/wasm/10031-axis/overlay-001.png) |
| 10031-color | wasm | 69.39% | 99.27% | [TSV](final/wasm/10031-color/silhouette.tsv) · [review](final/wasm/10031-color/review-001.png) · [overlay](final/wasm/10031-color/overlay-001.png) |
| 10031-max-only | wasm | 77.05% | 99.99% | [TSV](final/wasm/10031-max-only/silhouette.tsv) · [review](final/wasm/10031-max-only/review-001.png) · [overlay](final/wasm/10031-max-only/overlay-001.png) |
