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

## PR 제출 검증 (2026-12-23)

PR 준비 과정에서 전용 Cargo target `target/issue5852-pr-review`로 fresh dev WASM을 생성했다.
빌드 당시 코드 기준 `a2bc4be49806e01bfcf355fcbfd6d131f2411a9c`이며 이후 WASM 입력에는 변경이 없다.
최종 Studio 코드 `b2ec750cb70d3681c435ab263f55f63cb699eb69`까지 한·영 언어 선택 항목의 폭 보정을 포함했다.

- `CARGO_TARGET_DIR=target/issue5852-pr-review scripts/wasm-pack-locked.sh --target web --out-dir pkg --dev` 통과 (1분 52초). `pkg/rhwp_bg.wasm`의 SHA-256은 `8eba2dc3d014c964d0dd63372f1882876a269234e6a30fe80709efa3d19d6a5c`이고, Vite의 실제 WASM HTTP 응답과 일치한다. Chrome 네트워크 로그에서 `pkg/rhwp.js` 및 `pkg/rhwp_bg.wasm` 응답과 WASM 초기화 성공을 확인했다.
- TypeScript·Studio 전체 테스트 3,050 통과·2 건너뜀·0 실패·production bundle·WASM bindings 및 editor embed 7건 통과.
- Chrome `npm run e2e:i18n-language` 15건, 한·영 반응형 1,584건, 공통 대화상자 viewport 66개 조합 통과. 병렬 Vite 기동 중 초기화 제한에 걸린 검사는 단일 준비된 Vite 서버에서 순차 실행하여 성공했다. 언어 선택 폭 미달은 화면을 확인해 수정하고 최종 E2E에서 한국어와 영어 모두 전체 옵션명이 표시됨을 확인했다.
- 최신 devel 기준 후보 병합 시뮬레이션 통과. 본인 열린 PR 0건.
- 증적: [영어 환경 설정](../pr/assets/issue_5852/language-en.png), [한국어 환경 설정](../pr/assets/issue_5852/language-ko.png), [영어 하이퍼링크](../pr/assets/issue_5852/hyperlink-en.png), [영어 PDF 가져오기](../pr/assets/issue_5852/pdf-import-en.png).
- 로그: `output/pr-review/issue5852-audit-20261223/wasm-pr-build.log`, `pr-unit-final.log`, `pr-tsc-final.log`, `pr-production-final.log`, `pr-language-final.log`, `pr-responsive-final.log`, `pr-dialog-viewport-final.log`, `pr-bindings.log` 및 `dev-wasm-browser-diagnosis.log`.
