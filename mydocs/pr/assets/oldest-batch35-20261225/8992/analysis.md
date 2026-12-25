# [#8992](https://github.com/edwardkim/rhwp/issues/8992) 누름틀 줄 삭제

[선행 분석](../../../../working/task_m100_8992_stage3.md) · 분석 커밋 `200bff556d` · 수정 커밋 `f8fa7142ff`

누름틀이 있는 줄에서 DeleteLine을 실행하면 채운 누름틀과 빈 누름틀 모두 false를 반환하고 커서와 저장 바이트가 유지된다. Windows COM 등록은 한글 2020이다.

2022 COM 대조, 표 안의 쪽 이동과 누름틀 경계 이동 등은 남았다.

[재현 기록과 원본 해시](../issue-proof.json) · [입력과 대표 이미지 해시](../inputs.json)
