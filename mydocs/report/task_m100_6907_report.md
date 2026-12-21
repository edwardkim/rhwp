# #6907 바탕쪽 소속 및 #7281 Mac 단축키 안내 개선 결과

기준 `7f3e46a7a559e8cb905b667dbcd7a397cfc713a7`. HWPX 바탕쪽의 명시 참조와 구역 소속을 유지하고 소속 불명의 임의 배정을 해소했다. 한컴 2024 독립 Print와 후보 Native/fresh WASM의 두 반례 전 4쪽을 비교해 모두 100.00%를 확인했다. 실제 두 번의 WASM 재저장 뒤에도 전 4쪽이 100.00%였다. [원인 및 결과](../pr/assets/issue6907/README.md).

Mac 표 줄·칸 삭제 메뉴를 `⌥+fn+Delete`로 표시하고 실제 Chrome의 대화상자 호출 및 Windows/Linux 기존 표시를 검증했다. [실제 Studio 증적](../pr/assets/issue7281-shortcut/README.md).

#7349, #7204, #7205, #7208은 최신 devel에서 원 제보 동작을 재확인했다. [라벨](../pr/assets/issue7349-label-recheck/README.md), [25쪽 표](../pr/assets/issue7204-recheck/README.md), [거대 셀](../pr/assets/issue7205-recheck/README.md), [3쪽 하단 초과](../pr/assets/issue7208-recheck/README.md).

최소 글꼴 전체 nextest 15,452 PASS, 0 FAIL, 46 skip. Studio 2,984 PASS, 0 FAIL, 2 skip. 보호문서 24종 Native/fresh WASM 5,264쪽 공식 TSV 전체 동일. 공개 웹폰트 공통 검증 8/8. [전체 보호](../pr/assets/issue6907/protected/comparison.json), [공개 공통](../pr/assets/issue6907/contributor-gate/comparison.json).

Native Skia 4,257 PASS, 0 FAIL, 12 ignored, Rust 전체 30단계 통과. [검증 기록](../pr/assets/issue6907/validation.json).
