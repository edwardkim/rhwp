# 플랫폼 앱 PR 검토 범위

[PR #9598의 postmelee 코멘트](https://github.com/edwardkim/rhwp/pull/9598#issuecomment-7284532751)는 공용 Swift 바인딩과 렌더링을 rhwp에서 발전시키고, macOS 입력과 Finder 연동은 다운스트림 알한글에서 함께 검증하자는 제안입니다. 알한글의 Quick Look·썸네일은 Swift와 C ABI를 사용하고, 현재 공개 버전의 앱 편집 화면은 WKWebView에서 Studio를 실행합니다. #9598의 AppKit 편집기는 Swift Native 바인딩으로 Skia를 직접 호출합니다.

고정한 `upstream/devel`과 대조한 결과 #9598 커밋 중 12개는 이미 반영된 패치이거나 기준의 조상입니다. 나머지 29개는 앱·문서·PDF 범위입니다. 이번 통합의 `apps/` 변경은 0개입니다. 앱의 위치와 관리 범위 논의는 #9598에 남기고, 독립 검증이 가능한 공용 Swift·Native·Skia 변경은 각 원 PR의 주장대로 검토합니다.

#9580과 #9599도 별도 앱 범위에서 계속 논의합니다. Draft #9795는 검토 대상에서 제외했습니다.
