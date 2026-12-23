# 통합 검증 결과

- 기준 devel `0f41af15295350b520873118683104e20767fc95`, 제품 head `a3546bf91ee58cf6ef2d6618824279a67af5e294`.
- Mac Chrome headless, 실제 Studio Vite. 원 PR 다섯 개는 모두 최신 head CI CLEAN과 동일 head를 재확인했다.
- #10690에서 생성한 fresh dev WASM (SHA-256 `8eba2dc3d014c964d0dd63372f1882876a269234e6a30fe80709efa3d19d6a5c`)을 재사용했다. devel과 제품 head의 Rust·WASM build 입력 변경이 없다.
- TypeScript 일반 및 CI unit 타입 검사 EXIT 0. Studio 전체 3,055건 중 3,053 PASS, 2 SKIP, 0 FAIL. production build EXIT 0. E2E manifest 247/247, git diff --check 통과.
- 원 PR 다섯 개의 E2E는 `23884bf0c928726c05b9404afba400f6a4a8f793`에서 실행했다. 이후 제품 변경은 언어 설정 확인 시 누적 toast 제거 및 해당 두 카탈로그 문구 제거뿐이다. 최종 head에서 표시 언어 E2E, 전체 npm test·타입 검사·빌드를 재실행했다.

| 대상 | 실제 Chrome E2E | 결과 |
| --- | --- | --- |
| #10695 | long-selection-visible-pages | 51 PASS, 0 FAIL |
| #10700 | toolbar-clipboard-buttons | 종료 0. 일반 붙이기·권한 거부·문서 교체 지연 응답 검사 |
| #10701 | plain-text-paste-over-selection-undo | 종료 0. 본문·표 칸·여러 줄·Undo/Redo |
| #10702 | page-border-keeps-background | 종료 0. 그림·그러데이션 배경 보존/명시적 삭제/Undo |
| #10703 | cell-block-shape-shortcuts | 종료 0. Ctrl+B·Alt+L·Alt+T 및 Undo |
| #10705 | i18n-language-issue5852 | 32 PASS, 0 FAIL. 즉시 전환, 취소, URL/auto, 상태·문서 바이트·선택·편집 이력 보존 |

[한국어 화면](issue10705-immediate-ko.png) · [영어 화면](issue10705-immediate-en.png) · [언어 E2E 로그](locale-browser.txt).
[메인터너 보정 전](clipboard-before.txt) · [보정 후](clipboard-after.txt).
