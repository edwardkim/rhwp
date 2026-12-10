# 치유농업 시행계획 28쪽 요약 표의 아래 괘선

농촌진흥청의 2023년 시행계획 28쪽에서 ‘3-2 거버넌스 구축’ 아래 요약 표가 작은 초기 셀 높이로 그려졌다. 원본은 절대 높이 4552 HU인 인라인 1×1 표이며, 마지막 저장 줄의 끝 3420 HU와 실효 상하 안 여백 1132 HU가 표 개체 높이에 정확히 닿는다. 한컴 2020 인쇄본에서 점선 위·아래의 높이는 60.573 px였다. RHWP에서 56.7 px였던 같은 외곽선은 수정판에서 60.7 px가 됐고 다음 본문까지의 거리는 87.0 px를 유지했다. [공식 원본과 한컴 Print](../government-render-fixtures-batch-2/rda-care-farming-plan-2023/README.md)

| 조건 | 기존 | 수정 |
| --- | ---: | ---: |
| Native Skia 28쪽 | 97.09% | 99.22% |
| fresh WASM 28쪽 | 97.33% | 99.57% |

비교 기준은 96 DPI, 2 px raw 실루엣이다. 기준 실행은 devel 3e53eba9f0a, 수정 실행은 a2b3f55 기반 99cbb95f8aa다. 수정 후 Native 820픽셀과 WASM 428픽셀의 잔여 차이 모두가 글자 영역 안에 있었다. 33쪽 원형 연산자 증상은 별도 기록이며 이번 실행의 일치율은 Native 93.21%, WASM 93.46%였다. [전쪽 변화](before-after.tsv) · [Native 전쪽 TSV](native.tsv) · [WASM 전쪽 TSV](wasm.tsv) · [제품과 입력 SHA](visual-evidence.json)

- [Native 대표 대조](native-review-028.png) · [Native 오버레이](native-overlay-028.png)
- [WASM 대표 대조](wasm-review-028.png) · [WASM 오버레이](wasm-overlay-028.png)
- 새 회귀는 표지 3행과 28쪽의 요약 상자·후속 본문을 보호한다. 저장 줄이 중간에 다시 시작하는 합성 대조를 추가해 열린 행의 내용 측정 경로를 검사한다. 별도 Sample2 원본의 19·20쪽에서 기존 1×1 표의 글 소속을 집중 검사로 확인했다. 행정업무운영 편람 383쪽은 최저 99.97%로 통과하고 공통 보호 4문서는 Native·WASM 모두 통과했다. [편람 전쪽 TSV](handbook-native.tsv) · [공통 보호 결과](visual-evidence.json)
