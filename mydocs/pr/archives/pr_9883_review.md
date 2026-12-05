# PR #9883 리뷰 — WASM 셀 편집 옵션 주소 검사

## 최종 판정

승인. 공개 WASM 옵션 경계와 실제 브라우저의 두 저장 형식·두 번 재열기를 확인했다.

최종 통합 코드 `b454cc204a2313ddbf70f38b4df6a2c14e763137`를 검증했다. 필수 원격 CI를 확인한 뒤 병합한다.

## 접수와 체리픽

- [원 PR #9883](https://github.com/edwardkim/rhwp/pull/9883) · turbobit · 원 head `db1c0de7b2aae49831ebd8dba77d74c82a6f4794`
- `0f36e973e9 → 565b3039ab`, `3fcf99dd31 → 57c08a82c6`, `db1c0de7b2 → 3082e8e010`. 충돌 없이 적용했다.
- 관련 계약은 [#1413](https://github.com/edwardkim/rhwp/issues/1413)의 옵션 객체 API다. 표 계산·양식의 기존 검증은 [#9683](https://github.com/edwardkim/rhwp/pull/9683)과 [#9772](https://github.com/edwardkim/rhwp/pull/9772)에 있다.

## 주장과 실제 실행

| 경계 | 검증 근거 |
| --- | --- |
| 필수 주소와 셀 편집 | HWP·HWPX로 연 2×3 표에서 실제 JS 바인딩으로 누락·형식·범위 오류가 반환되는지 확인했다. 비정상 호출 뒤 저장 바이트가 동일했다. |
| 16비트 범위와 선택 옵션 | 병합·분할의 경계와 선택 옵션 생략, 누름틀 상태·거절 반환 형식을 확인했다. |
| 정상 편집과 재저장 | Chromium의 Studio `WasmBridge`에서 둘째 칸을 편집했다. 두 형식에서 저장·다시 열기를 두 번 거쳐 첫 칸과 둘째 칸 값을 확인했다. |

실제 브라우저에서 받은 `rhwp_bg.wasm`의 SHA-256을 최종 빌드와 비교했다. 조판·렌더링 코드 변경은 없다. [브라우저 검증 영수증](../assets/issue9878_storage_integration/browser-contracts.json)

[정책·회귀·입력 검증 영수증](../assets/issue9878_storage_integration/validation.json)

## Merge 후 contributor PR comment 계획

실제 HWP·HWPX 재열기와 경계 검사, 두 번 재저장 뒤 셀 값 유지, 원 head와 통합 PR을 남긴다.
