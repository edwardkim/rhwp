# #8127 law 세션 확인과 Studio 진입

Issue: #8127

[이슈와 착수 기록](https://github.com/edwardkim/rhwp/issues/8127)에 따르면 기존 law 세션 쿠키와 `GET /v1/me`를 사용한다. 10월 21일 착수 이후 진행 PR이 확인되지 않아 [인계 댓글](https://github.com/edwardkim/rhwp/issues/8127#issuecomment-8037864961)을 남겼다. `9d2e46f571`의 Studio 개발 서버를 브라우저로 열면 `index.html`에서 `/src/main.ts`가 직접 요청된다. 편집기와 WASM 초기화 전 세션을 검사할 경계가 없다. 공개 Studio, 데스크톱과 확장 프로그램의 독립 실행 경로도 확인했다.

law 연동을 명시한 Studio 빌드에만 세션 확인을 적용한다. 원본과 로그인 경로는 배포 설정에서 받는다. 허용한 Studio 원본에만 돌아오고 리다이렉트는 한 번으로 제한한다. [Fetch 자격 증명 규칙](https://developer.mozilla.org/en-US/docs/Web/API/Fetch_API/Using_Fetch)에 맞춰 쿠키를 포함하고 응답을 캐시하지 않는다. 로그인 복귀, 재시도, 오류 응답과 기존 공개 진입을 브라우저에서 검사한다. law 저장소의 서버·로그인 구현 및 운영 설정은 현재 작업 공간에 없으므로 실제 응답 구조와 CORS, 회원·사무원·TOTP 연동은 실서버 검증 범위로 남는다.
