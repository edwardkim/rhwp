# PR #9551 검토

**판정 — 승인.** 검토 대상은 로컬 CLI 프로세스 제어와 명시적인 선택 교체입니다.

[원 PR 및 검증 주장](https://github.com/edwardkim/rhwp/pull/9551) · [통합 검증 기록](../assets/issue8701-winui-native-remaining/README.md)

- 원 PR head `15e1a8f06a7954006bda11537e8957ebc69479d3`
- 기준 devel `6d2a458f8f4e74d69978fde4a9c4d29b1723af56`
- 통합 검증 코드 `bc72f1fb3fd11cdea8009758dd4ff162fbef0ffc`
- 접수 상태 Ready

## 체리픽과 선행 변경

| 순서 | 원 커밋 | 적용 커밋 | 원본 결합 결과 |
| --- | --- | --- | --- |
| 92 | `15e1a8f06a7954006bda11537e8957ebc69479d3` | `35501c8b2defb9ffe9a61fa5e5a9d5ca2f59847a` | — |

## 실제 검증

- Windows 관리 코드에서 로컬 에이전트 프로세스 전송 및 선택 교체 계약을 확인했습니다. [증적](../assets/issue8701-winui-native-remaining/windows-verification.json)

통합 PR의 최신 head에서 필수 CI를 확인한 뒤 병합을 진행합니다.
