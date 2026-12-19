# 이슈 #7989 검토 — F5 1단계 Shift 방향키 범위 확장

## 신고 및 재현

[원 이슈 #7989](https://github.com/edwardkim/rhwp/issues/7989)

실제 Studio에서 F5 한 번 뒤 Shift+Right가 선택 범위를 한 칸 옆으로 옮겼다.

## 보정

1단계에서도 기존 2단계의 앵커 유지 및 focus 확장 경로를 사용하도록 했다.

## 회귀 검사

`issue-7989-7990-cell-selection-enter-format.test.mjs`

## 최종 검증

**신고 재현 및 수정 검증 통과**. 통합 병합 후 종료 대상이다.

[실제 Chrome 검증](../studio-guide/7989-7990-headless-assertions.txt): 1단계 한 칸, Shift+Right 두 칸, 후속 확장 세 칸의 최초 anchor를 보존했다.


공통 회귀: 최소 글꼴 release-test 15,605/15,605 통과, 실패 0, 43 skipped. [공통 공개 웹폰트 검증](../contributor-gate.json).
