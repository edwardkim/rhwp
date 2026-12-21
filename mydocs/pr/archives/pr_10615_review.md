# [PR #10615](https://github.com/edwardkim/rhwp/pull/10615) AppKit 예제 수용 셀프 리뷰

2026-12-21 · edwardkim · [원 PR #9598 검토](pr_9598_review.md) · [앱 빌드와 사용법](../../../apps/AppKit/README.md)

## 판정과 반영 범위

코드 커밋 `3e25b5ed37e584647addbad6a7970543ac83930c`을 기준 `a0cf95476704dca723b46e99681375d154241cd1`에서 검증해 [일반 병합](https://github.com/edwardkim/rhwp/commit/6c6f1dcd56a4ed9cf5da142418af34ba8ebb76f2)했다. 부모 두 개와 트리 `c4faa5dea57a813b335562d463afff059ab1e83d`가 병합 시뮬레이션과 일치했다. 전체 48개 파일의 범위는 예제와 안내, 워크플로 및 해당 검사다. 공통 조판·렌더링·저장 구현과 Native·Swift 바인딩 구현은 기준과 같다. CI 정의 변경에 따라 검토 문서와 오늘할일은 별도로 관리한다.

## 검증

- 조합한 트리 `986d0e423df6e2361787b950f36471e3eb849f79`로 실행한 뒤 실제 제출 트리에서 달라진 경로를 대조했다. 차이는 #10614의 문서·입력·인쇄 증적과 인쇄 영수증 목록뿐이었다. 실행한 앱, 엔진, 바인딩과 빌드 절차는 같았다.
- Linux는 Swift 4건과 AppKit 23건, Apple Silicon은 Swift 4건과 AppKit 24건이 통과했다. 6쪽 HWP와 신청서 HWPX로 Mac 창 검사를 27개 수행했다. Metal 출력, 쪽 이동과 확대, 본문·중첩 셀 한글 조합과 취소·확정, 실행 취소·재실행, 저장 후 다시 열기와 종료를 확인했다. Linux와 Mac의 새 표 저장 22개 조합이 일치했다.
- 한글 조합은 AppKit 입력 메서드로 확인했다. 시스템 한국어 입력기의 후보 창, VoiceOver, 대화상자를 거치는 인쇄와 Finder 확장의 OS 활성화는 확인하지 않았다. 실제 사용 시 [수동 확인 절차](../../../apps/AppKit/README.md)를 참고한다.
- 최종 커밋에서 actionlint와 워크플로 Python 376건, Node 231건, CI 분류·정책 103건이 통과했다. [macOS 15 작업](https://github.com/edwardkim/rhwp/actions/runs/50766721147/job/156659749270)도 Swift 4건, AppKit 24건, 기본 앱과 선택형 번들, 편집·저장·복구 및 접근성 연동을 통과했다.
- [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/50766721147/job/156674705628), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50766721024), [Adapter](https://github.com/edwardkim/rhwp/actions/runs/50766721036), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/50766721048), [인쇄 영수증](https://github.com/edwardkim/rhwp/actions/runs/50766723063)을 포함해 32개 검사 성공, 6개 조건부 생략, 실패 0개였다. [초기 정책 실행](https://github.com/edwardkim/rhwp/actions/runs/50766720650)은 작업 생성 전 종료됐고, 같은 제출 커밋의 [최종 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/50771445645)가 Full 모드로 성공했다.
- 병합 뒤 [nextest 실행 시간 자료 갱신 1차 실행](https://github.com/edwardkim/rhwp/actions/runs/50771759472/job/156675935700)에서 소스 체크아웃 중 10분 제한에 도달했다. GitHub가 작업을 취소해 측정값 수집·준비·게시가 모두 생략됐다. 병합 전 검사 결과는 위와 같다.
- [같은 병합 커밋으로 재실행한 결과](https://github.com/edwardkim/rhwp/actions/runs/50771759472/job/156690864150)에서 `sourceMergeSha`가 `6c6f1dcd56a4ed9cf5da142418af34ba8ebb76f2`와 일치했다. 실행 시간 자료를 확인한 결과는 `published`이며 자료 커밋은 `8986dfde4ffafab4f32c62e1ba319d614ba548da`이다.
- 원복이 필요하면 #10615의 병합을 되돌려 앱과 전용 CI만 분리할 수 있다. #10614의 공통 수정은 유지된다.
