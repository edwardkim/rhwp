# PR #9872 리뷰 — Native HWP 저장에서 머리말·꼬리말 필드 보존

## 최종 판정

**승인.**

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR | [#9872](https://github.com/edwardkim/rhwp/pull/9872) · `ArcSolver` |
| 원 head | `d82012e3f64c6928e45c043a699b3ca33003801e` |
| 정책 기준 `upstream/devel` | `60db1898c7edc668ffb3e906aa0657ce1714709e` |
| 검증 후보 코드 | `ab77244498d15a70736c2fd4c7a876ea043e1a9c` |
| 관련 이슈 | #9871 |
| 원 PR 검토 담당 | `jangster77` |

### 누적 체리픽

| 원 commit | 통합 적용 commit |
| --- | --- |
| `390050fa731469152529ba4432d90277027e3c22` | `72367097918def2f6e4529831b7f7420d59fe9a8` |
| `d82012e3f64c6928e45c043a699b3ca33003801e` | `6ce9b60acd6fc9319fd64facc5023a3bbb670fd3` |

## 변경과 검토 범위

- Native 직렬화와 adapter 저장에서 쪽 번호·파일 이름 필드가 같은 재열기 결과를 만드는지 확인합니다.
- 수정 전 devel에서 저장한 HWP를 열어 Native 편집·재저장·재열기를 확인합니다.
## 편집·반복 저장

이전 devel `60db1898c7`의 WASM 어댑터로 머리말 쪽 번호와 파일 이름이 든 HWP를 저장했습니다.
통합 후보 Native CLI의 `convert --verify --verify-pages`로 연속 두 번 저장했고, 각 저장본의
IR과 쪽수가 일치했습니다. SVG에서 처음부터 다시 연 마지막 저장본까지 `1`과 `보고서.hwp`의 표시를 확인했습니다.

공식 v0.9.0 macOS arm64 배포 파일은 배포 SHA-256 목록을 대조하고 실행했습니다.
v0.9.0으로 저장한 HWP를 새 WASM으로 열어 본문 앞에 글을 넣은 뒤 HWP로 두 번 저장하고 다시 열었습니다.
본문 편집과 머리말의 `1`·`보고서.hwp`가 함께 보존됐습니다.

머리말 동적 파일명은 한컴 MCP의 스크립트 제거 임시 경로로 치환됩니다. 이 파일명까지 포함한
인쇄 점수는 Native 직렬화 방식의 정확도를 판정하는 데 사용하지 않습니다. 같은 입력의
필드 컨트롤, 표시 문자열, 쪽수, 그리고 Native와 어댑터 저장의 IR·바이트 보존을 확인합니다.

## 검증 증적

[두 번 저장한 헤더 필드](../assets/integration_9146_20261205/9872/header-roundtrip.json) · [공식 이전 버전에서 저장한 문서의 재열기](../assets/integration_9146_20261205/9876/legacy-v090-roundtrip.json)

Native CLI 저장 경로에서 머리말·꼬리말 필드의 디스크 표현과 재열기 표시를 비교했습니다. 필드 삽입·조판 자체는 기존 경로를 유지합니다. 관련 이슈 #9871의 Native HWP 저장 범위를 확인했습니다.

## Merge 후 contributor PR comment 계획

통합 PR과 이 개별 검토를 연결하고, 병합 SHA에 고정한 아래 증적을 원 PR의 Comment 리뷰에 표시합니다.
데스크톱 한컴 2020 또는 2024의 Hancom PDF Print와 96dpi로 대조한 raw 실루엣 표시값을 적습니다.

Native 저장 전후의 필드·IR·쪽수와 두 번 재열기에서 확인한 표시 문자열을 결과에 남깁니다.
이 PR의 Native 직렬화 경로 검증은 위 구조·실제 재저장 증거를 사용합니다.
