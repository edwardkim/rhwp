# PR #9609 자체 검토 — 셀·본문·어울림 표 인쇄 기준

**검토 의견은 승인이다.** devel `fa417fbb3275912083a169f9d3facced9df16dd6` 위의 코드 후보 `637f1bb24ace9cc360bbcafce13fc6de1d429fe8`를 검토했다. [기존 회귀](../../../tests/cases/stored_nested_content_flow.rs)의 셀 정렬, 선행 줄 간격, 어울림 표 검사에 [실제 한컴 인쇄 근거](../assets/issue9608/README.md)를 추가했다.

- **원본과 독립 출력.** 셀 12개, 본문 4개, 어울림 3개에서 서로 다른 19개 원본 SHA-256과 실제 한컴 Print job을 확인했다. [영수증](../assets/issue9608/receipts.json)의 Windows 한컴 2020 11.0.0.9172, one-up method 0, 무전처리 상태와 다운로드 해시를 대조했다. PDFium에서 19개 모두 360 × 600 pt 한 쪽이었고 문구별 위치를 읽었다. 공개된 PR head의 원본 및 PDF 38개 해시도 각각 영수증과 일치했다.
- **재현과 한계.** 문서의 PDF 좌표 재현 명령을 19행에 실행했다. 96 DPI 환산 시 셀 정렬의 상대 이동 차이는 0.16px 미만이었다. 본문 간격 변경에서는 한컴의 Inside·Footer가 같은 위치를 유지하고 비교 CLI에서 8px 이동했다. 어울림 표의 Start가 Top에서 Bottom으로 이동한 거리는 한컴 68.625px, CLI 77.4px였다. 이 관측은 자료에 명시한 실행물과 상대 이동에 적용한다. 조판 기대값은 유지했다.
- **통합.** 현행 2020 출력의 영수증 판독은 [#9595](https://github.com/edwardkim/rhwp/pull/9595)에 의존한다. 해당 감사기에서 19행을 검증했다. 기본 devel 및 동시 검토 중인 후보와 사전 병합 시뮬레이션을 확인했다. 코드 후보의 [CI](https://github.com/edwardkim/rhwp/actions/runs/46254019849)는 성공했다. 병합은 이 검토 기록을 포함한 최종 head의 필수 검사와 작업지시자 승인을 따른다.
