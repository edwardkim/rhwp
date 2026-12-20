# PR #10459 검토 — 문서 저장 단축키 및 표 삭제 뒤 셀 선택 표시

## 최종 판정

**메인터너 보정 후 수용 가능**

- [원 PR #10459](https://github.com/edwardkim/rhwp/pull/10459) · 작성자 `qetqet910` · reviewer `jangster77`
- 원 head `bd1b4d7391f6568ff9454d01f2a7d3a34f92fb71` · 통합 기준 `33a27b227f7ef09c0f1fc8d4f860d5320bef4718` · 검증 코드 `a6dd19aed8`
- 첫 기여자 · 관련 이슈 #10457, #10458 종료 대상

## 체리픽 적용

- `25704978fc464ee05152343772938c5920ecff4e` → `de2a63f9d0625d927d506c01f7c3ee7d9ad429e8`
- `bd1b4d7391f6568ff9454d01f2a7d3a34f92fb71` → `8effa336b3323a224fb31cd52d47474ea15cf353`

## 검토 및 보정

편집기와 도구 모음의 Ctrl+S가 브라우저 HTML 저장으로 전달되는 경로를 차단하고, 줄·칸·표 삭제 후 DOM 셀 선택 표시가 삭제되도록 수정했습니다. 모달 내부 입력란에서는 Dialog capture가 전파를 끊어 기본 저장 차단이 누락되는 반례를 재현했습니다. 메인터너가 모달 저장 단축키의 기본 동작만 capture에서 차단했습니다. [보정 근거](../assets/integration_20261217_10459_10467/10459-modal-save-repair.md) · 보정 `a6dd19aed8`.

실제 Chromium Studio와 새 0.15.2 최적화 WASM에서 영문·한글·IME 조합 중 키, 포커스가 없는 상태, 글자 크기·줄 간격 입력란, 모달 입력란을 검사했습니다. 줄 간격 237 확정 뒤 저장된 바이트가 문서 export와 일치했습니다. 줄·칸·표를 실제 드래그 선택한 뒤 삭제했으며 삭제된 구조의 선택 상태와 DOM 표시가 모두 제거됐습니다. Studio 단위 테스트 2,981 passed, 2 skipped, TypeScript 통과, E2E 두 실행 성공. [실행 기록](../assets/integration_20261217_10459_10467/10459/validation.json) · [줄 삭제](../assets/integration_20261217_10459_10467/10459/table-delete-selection-2x3.png) · [칸 삭제](../assets/integration_20261217_10459_10467/10459/table-delete-selection-3x2.png) · [표 삭제](../assets/integration_20261217_10459_10467/10459/table-delete-selection-0x0.png).

Studio 동작 변경이며 별도 조판 일치율을 주장하지 않습니다. 통합 조판 검증은 [공통 검증](../assets/integration_20261217_10459_10467/README.md)에 기록합니다. 첫 기여에 감사드리며 원 기여를 포함한 최종 보정·검증 결과를 안내하고 관련 이슈에 증적을 연결할 예정입니다.

## Merge 후 contributor PR comment 계획

첫 기여에 감사드립니다. 저장 단축키의 브라우저 기본 저장 방지와 표 삭제 후 선택 표시 제거를 통합 PR에서 반영하고 검토를 완료했습니다.

**메인터너 보정 후 승인**입니다. 원 head `bd1b4d7391f6568ff9454d01f2a7d3a34f92fb71`의 기능을 적용한 뒤 모달 입력란의 capture 단계에서 Ctrl+S 기본 동작 차단이 누락되는 반례를 확인했습니다. 보정 `a6dd19aed87c4322ce67fe5c2d5e850e107abde5`에서 해당 단계의 기본 저장만 차단했습니다.

실제 Chromium Studio에서 새 최적화 WASM을 사용해 영문·한글·IME·모달 입력과 저장 바이트를 확인했습니다. 줄·칸·표 삭제 후 선택 표시도 모두 제거되었습니다. Studio 단위 검사 2,981건, 실제 E2E 2개 통과. 최종 통합 head의 Build & Test, CodeQL, Render Diff 등 필수 CI 통과 및 병합을 확인했습니다. 최소 글꼴 전체 회귀 15,440건, 보호 5,264행에서 하락·누락 0건입니다.

[개별 검토 문서](https://github.com/edwardkim/rhwp/blob/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/archives/pr_10459_review.md) · [공통 검증](https://github.com/edwardkim/rhwp/blob/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/README.md) · [통합 PR #10468](https://github.com/edwardkim/rhwp/pull/10468)

### 표 삭제 후 선택 상태
![줄 삭제 후 2×3](https://raw.githubusercontent.com/edwardkim/rhwp/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/10459/table-delete-selection-2x3.png)
![칸 삭제 후 3×2](https://raw.githubusercontent.com/edwardkim/rhwp/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/10459/table-delete-selection-3x2.png)
![표 삭제 후](https://raw.githubusercontent.com/edwardkim/rhwp/ed4073b2cd188abaa9ef87edeceb61fdfe2e246d/mydocs/pr/assets/integration_20261217_10459_10467/10459/table-delete-selection-0x0.png)

기여해 주셔서 감사합니다.
