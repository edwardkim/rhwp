# #7281 Mac 줄·칸 삭제 단축키 안내 검증

제보자가 요청한 표시 수정에 맞춰 일반 Mac 키보드의 forward delete 조합을 `⌥+fn+Delete`로 표시한다. [원인](cause.md).

실제 macOS Chrome headless Studio에서 3×3 표를 만든 뒤 칸을 우클릭했다. Mac 모드와 Windows/Linux 모드의 메뉴 표시는 각각 `⌥+fn+Delete`와 `Alt+Delete`로 확인했다. Mac 모드에서 Alt를 누르고 브라우저 Delete 키를 전달했을 때 실제 줄/칸 지우기 다이얼로그가 열렸다.

- [Mac 메뉴](mac-context-menu.png)
- [Windows/Linux 표시](other-context-menu.png)
- [실제 키 입력 후 대화상자](mac-forward-delete-dialog.png)

TypeScript `tsc --noEmit` 통과. Studio 전체 테스트 2,984 PASS, 0 FAIL, 2 skip. 브라우저의 Delete 이벤트 발동 조건을 유지하고 메뉴 안내를 수정했다.
