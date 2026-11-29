# PR #9579 검토

[원 PR #9579](https://github.com/edwardkim/rhwp/pull/9579)의 SwiftUI 조건부 컴파일, SwiftPM 테스트 입력 경로와 Linux 실행 절차를 확인했습니다.

- 원 head `d53182284f8d132ae98625c1d804ea3e607bf49b`, 기준 `6d2a458f8f4e74d69978fde4a9c4d29b1723af56`, 체리픽 및 검증 코드 `b4e6c7e6c9c449951d3cc0a8704e770525d7e616`
- Ubuntu 26.04 x86_64에서 Swift 6.3.3으로 검증했습니다. 이 Swift 배포본에 필요한 Ubuntu 24.04의 libxml2·ICU를 검증 디렉터리에 풀어 연결했습니다. [Swift 공식 배포](https://www.swift.org/install/linux/ubuntu/24_04/)
- 기준 코드는 `no such module 'SwiftUI'`에서 실패했고, 후보는 Native Skia 라이브러리를 연결해 SwiftPM 테스트 4건이 통과했습니다. 첫 쪽 텍스트 읽기와 텍스트 내보내기를 각각 검증했습니다.
- 사용한 `samples/basic/KTX.hwp`의 SHA-256 `6c1a027d67b33c03f469b56548b4c7d6bca36b1c1190c7cc5eac88e35c403cf1`는 해당 Git blob과 일치했습니다. Native Skia 라이브러리 SHA-256은 `b4b2256a446562651ce73f5fe090b0f8abe9868bc01c41de8e2c6cfbbe0367d4`입니다.
