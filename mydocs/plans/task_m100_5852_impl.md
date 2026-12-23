# #5852 Studio 표시 언어 및 신규 UI 번역 계약

2026-12-23 · [#5852](https://github.com/edwardkim/rhwp/issues/5852)

## 원인 및 개선 범위

- 기준 `upstream/devel`은 `44ca27a941c2c864b3744ca65fbc48c113aa1ced`이며 작업 브랜치는 `task/5852-studio-i18n-completion`이다.
- 기존 한국어·영어 카탈로그에는 각각 2,342개 키가 있었지만 브라우저 언어를 기본으로 사용하지 않았고, 표시 언어를 선택할 제품 UI가 없었다. 영어 화면에서도 하이퍼링크 연결 대상 및 PDF 가져오기 등의 표시 문자열이 한국어인 것을 Chrome에서 확인했다.
- URL, 저장된 사용자 선택, 브라우저 언어, 한국어 순으로 언어를 결정한다. 환경 설정 일반 탭과 메뉴 막대의 언어 버튼에서 자동·한국어·영어를 선택하고 다음 실행부터 적용한다. 현재 편집 상태를 유지한다.
- 대화상자, 비교·이력, 파일 처리, 복구, 접근성 및 상태·오류 표시에서 남은 문자열을 양쪽 카탈로그에 연결했다. 카탈로그별 키 2,750개가 일치하며 자리표시자 및 메뉴의 정적 번역 계약을 자동 검사한다. 문서 값과 내부 식별자는 유지한다.
- `AGENTS.md`, `CLAUDE.md`, `CONTRIBUTING.md` 및 Studio i18n README에 신규 UI의 한국어·영어 동시 추가와 실제 양 언어 검증을 명시했다.

## 로컬 검증 결과

| 검사 | 결과 |
| --- | --- |
| Studio CI unit 타입 검사 | 통과 |
| Studio 전체 단위·통합 JS 테스트 | 3,050 통과, 2 건너뜀, 0 실패 |
| Studio 생산용 번들 | 통과 |
| Chrome 언어 선택 E2E | 13개 통과. 자동 감지·명시적 설정·URL 우선순위·다음 실행 적용·동일 문서 쪽수 및 HWP 저장 바이트·하이퍼링크·PDF 가져오기 확인 |
| Chrome 한·영 반응형 UI | 1,584개 통과, 0 실패 |
| E2E manifest | tracked 242개, 등록 242개 |

로컬 개발 서버는 Vite의 `@wasm` 별칭이 가리키는 기존 `pkg/rhwp_bg.wasm`을 사용했다. 최종 브라우저 검증 시 SHA-256은 `5ca03c080565448acb375f2f5f06b5f3b5e30f9ff169187ac954afece6b4b311`이다. Rust 소스 수정은 없으며 새 WASM 빌드, Firefox, Windows 및 Linux의 브라우저 검증, 모든 UI 동작의 수동 전수 검사는 이 로컬 기록의 범위에 포함되지 않는다.

실행 로그는 `output/pr-review/issue5852-audit-20261223/`의 `unit-final.log`, `tsc-unit-final.log`, `build-final.log`, `language-e2e.log`, `responsive-locales.log`에 있다. 브라우저 보고서는 `output/e2e/i18n-language-issue5852-report.html` 및 `output/e2e/responsive-locales-report.html`이다.
