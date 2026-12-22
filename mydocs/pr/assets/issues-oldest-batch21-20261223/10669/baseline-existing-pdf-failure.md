# 기존 PDF 가져오기 광범위 검사 실패

[별도 이슈 #10672](https://github.com/edwardkim/rhwp/issues/10672)로 추적한다.

기준 source `05615001a3d4bd24b3fab6f28410cd028850627c` 및 후보 source `d62de3650feb17665c3a0b93ce4d9656017f2ee5`에서 실제 `scripts/tests/pdf-import-wasm.test.mjs`를 같은 Mac Chromium으로 실행했다. 두 실행 모두 `source: fullwidth space and label have one editable paragraph owner`에서 실패했다. 비교 원본은 저장소 `samples/issue7957/resource-limit.pdf`의 43쪽(0-based 42)이다.

공개 WASM API로 같은 선택 쪽을 HWPX 저장한 결과, `Contents/header.xml`의 SHA-256 `ebfbcd69fca379f711176a21a829928e17003288968e1f91a9d29ae03e881bb1` 및 `Contents/section0.xml`의 SHA-256 `a4f6508797b114300b2bca570263b053a0d4f11c6287bf6883b83a2d70e443e1`이 양쪽에서 일치했다. 같은 현상을 기준에서도 확인했으며 기존 테스트는 보존했다.

#10669의 적용 범위는 원본 쪽과 출력 구역 메타데이터 연결이다. 공개 fresh WASM에서 반복 머리말 사례 2쪽·2구역, 혼합 용지 사례 4쪽·3구역의 정확한 대응 `[(0,0),(1,1)]`, `[(1,0),(2,0),(3,1),(4,2)]`를 확인했다. 두 입력 × HWP/HWPX 각각 3회 저장·재열기(12회) 후 본문과 쪽 수가 모두 동일하다.
