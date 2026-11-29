# PR #9543 검토

**판정 — 승인.** 검토 대상은 본문 최상위 표 선택·크기·속성과 저장 모델 일관성입니다.

[원 PR 및 검증 주장](https://github.com/edwardkim/rhwp/pull/9543) · [통합 검증 기록](../assets/issue8701-winui-native-remaining/README.md)

- 원 PR head `793f5a12933bb8427a98b4dc3cba29a86fc6f94b`
- 기준 devel `6d2a458f8f4e74d69978fde4a9c4d29b1723af56`
- 통합 검증 코드 `bc72f1fb3fd11cdea8009758dd4ff162fbef0ffc`
- 접수 상태 Ready

## 체리픽과 선행 변경

| 순서 | 원 커밋 | 적용 커밋 | 원본 결합 결과 |
| --- | --- | --- | --- |
| 80 | `21a30f0af937ae5c4d5c303649511cb141352eef` | `ae09d9543090295337b6d77f8d19c6cf158a3b5f` | 원 merge 해소 `fcc5e2a20dd59bc2a7be7c507a50e4a6e3d9e798` |
| 81 | `793f5a12933bb8427a98b4dc3cba29a86fc6f94b` | `ae09d9543090295337b6d77f8d19c6cf158a3b5f` | 원 merge 해소 `fcc5e2a20dd59bc2a7be7c507a50e4a6e3d9e798` |

## 실제 검증

- Windows 관리 코드에서 표 식별·경계·속성, 편집 이후 오래된 선택 거부 및 실행 취소를 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)
- 별도 소유 창에서 쪽과 표 속성을 바꾼 뒤 HWPX 저장·재열기로 유지되는 것을 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)
- 공개 양식 1쪽과 중첩 표 17쪽의 Native·fresh WASM 출력 PNG가 기준과 모두 일치했습니다. 중첩 표의 전쪽 최저 실루엣 일치율은 Native 99.64%, WASM 100.00%였고 대표 세 쪽을 독립 한컴 PDF에 직접 대조했습니다. [증적](../assets/issue8701-winui-native-remaining/visual/representative-verification.json)

통합 PR의 최신 head에서 필수 CI를 확인한 뒤 병합을 진행합니다.
