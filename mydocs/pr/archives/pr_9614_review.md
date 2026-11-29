# PR #9614 자체 검토 — 어울림 표 꼬리 레인 최소 재현의 쪽수 기준

**검토 의견은 승인이다.** devel `fa417fbb3275912083a169f9d3facced9df16dd6` 위의 후보 `934f0e6915204d92780f2e60a10876f0528188f7`를 검토했다. 변경 범위는 [명시 등록](../../../tests/fixtures/oracle_page_count_verified_references.json) 한 건과 [활성 쪽수 기준표](../../../tests/fixtures/oracle_page_count_baseline.tsv)의 1쪽 행이다.

- [당시 결과표](../assets/planet6897_20261004/7543-stage6/results.json)의 원본·PDF 경로와 SHA-256을 현행 두 파일에서 재계산했다. [원 리뷰](pr_7543_review.md)의 PDF 경로와 전체 해시가 같은 줄에서 job ID로 연결된다. [서비스 응답](../assets/planet6897_20261004/7543-stage6/hancom_conversion.json)의 외부·내부 job이 일치했고 Windows 한컴 2020 11.0.0.9136, one-up method 0, `input_preprocess: "none"`, 107,490바이트·1쪽을 확인했다. 이 근거는 기여자가 공개한 1쪽 HWPX에 적용한다.
- 같은 공개 원본을 v0.9.1 CLI와 devel의 재생성기로 실행했다. 등록 전에는 저장 제품 2022에 대응하는 canonical PDF가 없어 0행이었다. 등록 후에는 기존 PDF를 Git에서 추출해 바이트와 쪽수를 검사하고 정답 1쪽, rhwp 1쪽을 산출했다. [Rust 쪽수 회귀](../../../tests/cases/oracle_page_count_baseline.rs)는 이 TSV를 읽는다.
- 선택·등록의 합성 검사 17건, 제출 시 열린 다른 후보 8건과의 사전 병합을 확인했다. 코드 후보의 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46261408323)와 [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46264285405)가 통과했다. 검토 기록을 포함한 최종 head의 필수 검사와 작업지시자 승인을 확인한 뒤 병합한다.
