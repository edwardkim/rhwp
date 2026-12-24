# [#6757](https://github.com/edwardkim/rhwp/issues/6757) PDF 글꼴 선택과 글리프

## 원인과 수정

관측 옵션이 없던 CLI에 SVG 호환 PDF 준비·최종 관측을 추가했다. 글리프의 프로그램 해시와 face, 원문 위치를 확인한다. 공개 명령 목록과 스키마가 서로 다른 계약을 내보내던 오류도 보정했다.

[선행 분석](../../../../../mydocs/working/task_m100_6757_stage1.md) · 분석 커밋 `7686f0644b` · 수정 커밋 `92b9d73064`, `93a753110a`

## 검증

일반 출력과 최종 관측의 PDF 바이트를 비교했다. 미지원 경로와 불완전한 관측을 거절하고 준비 단계에서는 파일을 만들지 않는다.

[재현 경로](../../../../../tests/cases/issue_6757_pdf_font_observation.rs) · [입력과 SHA-256](../inputs.json)
