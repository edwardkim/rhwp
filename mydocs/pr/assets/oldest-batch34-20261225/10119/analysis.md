# [#10119](https://github.com/edwardkim/rhwp/issues/10119) 그림 삽입과 표 칸의 배치 변경

## 원인과 수정

CLI와 MCP에 그림의 본문 배치와 글자처럼 취급 옵션을 연결하고 표 칸의 그림 속성 변경도 지원한다.

[선행 분석](../../../../../mydocs/working/task_m100_10119_stage1.md) · 분석 커밋 `e32d8941bb` · 수정 커밋 `ab3b32558f`

## 검증

본문과 표 칸의 삽입·변경, 저장과 재열기 및 충돌하는 옵션의 거부를 확인했다.

[재현 경로](../../../../../tests/cases/issue_9020_picture_shape_cli.rs) · [입력과 SHA-256](../inputs.json)
