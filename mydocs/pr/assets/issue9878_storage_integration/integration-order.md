# 통합 커밋 순서 리베이스

- 기준 upstream/devel `66fe7df61fe5d8a78235577ca5cc6102c2281787`.
- 리베이스 전 `1324e3f6a2a1de1f2411e1cafda7f3c4f1bd918b`, 리베이스 후 `b454cc204a2313ddbf70f38b4df6a2c14e763137`.
- 전후 Git tree `d13f0e991b48763effae769e633ec57ccb9ae7cf`가 같고 `git diff --exit-code`가 통과했다.
- #9880·#9881·#9883·#9885·#9886의 원 PR 커밋을 먼저 적용했다. #9882는 devel에 이미 병합돼 있다.
- 마지막 바탕쪽 보정에서 `src/document_core/commands/bin_data_prune.rs`가 충돌했다. HWP 바탕쪽의 원본 순번을 유지하면서 HWPX 차트 저장 ID의 중복 제거와 참조 조회도 보존했다.

최종 메인터너 커밋은 적용 순서대로 아래와 같다.

- `c9f3f04096685821973faf4de57659483bfcdabc` 수정: 배포용 HWPX의 XML 루트 속성으로 분류 (#8561)
- `6f41a209ea0226a6a19482f21504f4b9c66384a0` 테스트: 배포용 HWPX 반례의 오류 진단 정리
- `b454cc204a2313ddbf70f38b4df6a2c14e763137` 수정: HWP 저장 시 바탕쪽 그림 참조와 원본 순번 보존 (#9878)
