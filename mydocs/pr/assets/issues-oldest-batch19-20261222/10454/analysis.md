# #10454 Windows CLI 애플리케이션 제어 안내

제보는 v0.9.2 ZIP 체크섬 검증 후 Windows의 실행 차단을 보고하고, 코드 서명 계획 또는 README 사용 안내를 요청했다. 최신 공식 릴리스 v0.9.3 Windows ZIP을 다운로드해 릴리스의 SHA256SUMS.txt와 일치함을 확인했다. 내부 `rhwp/rhwp.exe`의 PE32+ Optional Header에서 Certificate Table의 파일 오프셋과 크기가 모두 0이다. [실제 릴리스 확인](release-signature.json). 현재 실행 파일에는 내장 Authenticode 서명이 없다.

README 한국어·영어에서 ZIP 무결성, 실행 파일 서명 상태, 조직의 App Control 정책 허용 절차와 Smart App Control 공식 안내를 설명한다. 브라우저 사용이 허용될 경우 온라인 데모를 대안으로 제시한다. 공식 공급 경로의 상태는 확인했으나 제보자의 Windows 11 정책 구성 및 서명 인증서 발행 계획은 확인할 수 없으므로 임의 정책 수정과 서명 적용은 하지 않는다. 이슈의 두 번째 요청인 사용 방법 안내에 대응한다.

참고: [Microsoft Smart App Control](https://support.microsoft.com/en-us/windows/security/threat-malware-protection/smart-app-control-frequently-asked-questions), [App Control 허용 규칙](https://learn.microsoft.com/en-us/windows/security/application-security/application-control/app-control-for-business/design/select-types-of-rules-to-create).
