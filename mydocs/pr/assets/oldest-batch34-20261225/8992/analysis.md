# [#8992](https://github.com/edwardkim/rhwp/issues/8992) HwpCtrl 표 영역 확장과 행 삭제

## 원인과 수정

선택이 없는 일반 블록 확장과 줄 전체가 선택된 상태의 행 삭제에서 기존 문서를 보호한다.

[선행 분석](../../../../../mydocs/working/task_m100_8992_stage2.md) · 분석 커밋 `e0ed8bfc3e` · 수정 커밋 `216f5d2f8f`

## 검증

두 동작의 반환값, 캐럿 위치와 저장 바이트를 확인했다. MovePage 계열 등 다른 명령은 후속 대상이다.

[재현 경로](../../../../../samples/paper-square-table-tac-host.hwpx) · [입력과 SHA-256](../inputs.json)

[기준](../8992-before.txt) · [후보](../8992-final.txt)
