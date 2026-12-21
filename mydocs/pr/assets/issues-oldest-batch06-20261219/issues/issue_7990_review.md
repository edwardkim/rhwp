# 이슈 #7990 검토 — Enter 뒤 대기 밑줄 서식

## 신고 및 재현

[원 이슈 #7990](https://github.com/edwardkim/rhwp/issues/7990)

밑줄을 켜고 글자를 쓴 뒤 끄고 Enter를 누르면 새 빈 문단과 새 글자에 다시 밑줄이 나타났다.

## 보정

대기 서식과 캐럿 원점을 새 빈 문단으로 옮기며 원문 꼬리 글자의 서식은 유지한다. 본문과 표 칸의 HWP/HWPX 재열기를 검증한다.

## 회귀 검사

`issue-7989-7990-cell-selection-enter-format.test.mjs`

## 최종 검증

**신고 재현 및 수정 검증 통과**. 통합 병합 후 종료 대상이다.

[실제 Chrome 검증](../studio-guide/7989-7990-headless-assertions.txt): 본문·칸에서 밑줄 끄기 뒤 Enter 및 입력, 빈 문단 서식과 HWP/HWPX 재열기 통과.


공통 회귀: 최소 글꼴 release-test 15,605/15,605 통과, 실패 0, 43 skipped. [공통 공개 웹폰트 검증](../contributor-gate.json).
