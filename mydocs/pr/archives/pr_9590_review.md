# PR #9590 조판 회귀 3건 검토

[PR #9590](https://github.com/edwardkim/rhwp/pull/9590)의 코드 head `ede91d465392defe03b3e809fe383361bd72e5d8`를
`devel` `da166daca6031c7ee6f3f939cdb61bcbd504d7fd` 기준으로 검토했습니다. 리베이스 전후 작업 커밋
11개의 패치가 같았고 변경된 기준 파일은 한컴 Print 영수증 색인과 문서였습니다.

## 결함과 검증 범위

| 이슈 | 수정한 동작 | 96 DPI 한컴 Print 대조 |
| --- | --- | --- |
| [#8266](https://github.com/edwardkim/rhwp/issues/8266) | 저장 줄이 없는 인라인 도형·글상자의 배치와 높이 계산이 같은 프레임을 사용합니다. 이동 전후에 앞뒤 본문의 순서와 개체 포함 관계를 확인했습니다. | 이동 전후 각 1쪽 Native·WASM 모두 100.00%. [전쪽 TSV와 비교 PNG](../assets/issue_8266/layout-regression) |
| [#8598](https://github.com/edwardkim/rhwp/issues/8598) | 31~32쪽 일정표 이어받기와 33쪽 후속 제목 간격을 보존합니다. 24쪽 Print는 저장 차트 데이터가 일치할 때 저장 인쇄 이미지를 사용합니다. | 24·31~33쪽 양쪽 100.00%. 전체 35쪽 최저 Native 99.23%·WASM 99.29%. [전쪽 TSV와 비교 PNG](../assets/issue_8598/layout-regression) |
| [#8236](https://github.com/edwardkim/rhwp/issues/8236) | 어울림 표의 저장 세로 오프셋을 측정·배치에 적용하고 옆 본문의 저장 줄을 유지합니다. 원본 그림을 보존한 문서와 아래 여백을 바꾼 두 문서에서 표와 본문의 소속·순서·겹침을 검사했습니다. | 원본 17쪽 최저 Native 98.34%·WASM 98.43%. 대조군 17·18쪽 최저 Native 99.12%·WASM 99.13%. [전쪽 TSV와 비교 PNG](../assets/issue_8236/layout-regression) |

- 최신 비교 기준 제품 `b43863b445a6500b2ce4d4d3db386e41586606a4`와
  후보 제품 `c8778a2e9fa8c1b6b6c2291560d39407f0dd87f3`을 동일 원본과 독립 한컴 Print에
  대조했습니다. 각 backend 89쪽 중 35쪽이 개선됐고 하락은 0쪽이었습니다. 이후 리베이스에서
  렌더링 소스·fixture·글꼴·검증 입력을 대조했고 비교 출력 178개의 픽셀이 같았습니다.
- 후보의 집중 Rust 검증은 75건을 통과했습니다. 행정업무운영 편람 HWPX Native 383쪽은 최저
  99.97%였고 공개 글꼴 공통 보호 검사 8개 조합을 통과했습니다. 이전 제품 `1cca3d69a8`의
  Nextest는 14,326건을 통과했습니다. 작업 지시에 따라 리베이스 후 진행하던 추가 전체 Rust 및
  정본 보호 재실행을 중단했습니다.
- #8236의 과거 스텁 최소본에 있는 332바이트 JPEG 11개의 디코딩 실패는 보존된 원본 그림과
  구분했습니다. 회귀는 실제 그림을 포함한 원본과 같은 원본에 여백만 바꾼 대조군으로 복원했습니다.

## 제출 코드의 GitHub Actions

- [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46235207954/job/141266239422),
  [Native Skia](https://github.com/edwardkim/rhwp/actions/runs/46235207954/job/141259697583),
  [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/46235207843),
  [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/46235207798) 성공.
- [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/46235207886),
  [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/46235207899),
  [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/46235207799),
  [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46237397356) 성공.

## 병합 후 이슈 코멘트

기록 커밋의 필수 검사가 통과하면 병합합니다. 세 이슈에 병합 커밋으로 고정한 전쪽 TSV와 비교
PNG를 게시하고 종료합니다. 비교 PNG는 #8266 이동 전후 1쪽, #8598의 24·31~33쪽,
#8236의 7·15쪽을 사용합니다. [GitHub 병합 코멘트의 시각 자료 지침](../../manual/verification/visual_sweep_guide.md#github-merge-comment)
