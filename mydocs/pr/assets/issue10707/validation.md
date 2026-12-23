# #10707 로컬 검증

- 기준 `2a523a47a54ff102bc9f0ea3864b661ebbb66dc8`, 제품 커밋 `80081b4f1f`.
- #10708은 원 PR CI 실패로 통합에서 제외했고 리뷰어 요청도 해제했다. 기준 대비 Rust 소스·테스트·Cargo 파일 차이가 없음을 확인했다.
- macOS의 기존 WASM을 사용해 Studio 변경을 검증했다. Rust 조판 및 렌더링 변경이 없어 보호문서 Visual Sweep과 Native 전체 회귀는 생략했다.

| 검증 | 결과 |
| --- | --- |
| `npx tsc --noEmit` 및 `npx tsc --project tsconfig.ci-unit.json --noEmit` | 성공 |
| `npm test` | 3,055건, 3,053 성공, 2 생략, 0 실패 |
| `npm run build` | 성공 |
| `npm run e2e:i18n-live-locale-audit` | Chrome 43개 검사 성공 |
| `npm run e2e:i18n-language` | Chrome 32개 검사 성공 |
| `npm run e2e:ai-panel` | Chrome 102개 검사 성공 |
| `npm run e2e:memo-ui` | Chrome 성공, 저장·재열기와 인라인 메모 편집 포함 |

영어 전환 시 명령 200개 및 메뉴 237개, 정적 번역 표식 421개(재전환 뒤 417개)를 검사했으며 한국어 UI 잔존과 오래된 번역 표식은 0개였다. 사용자가 입력한 책갈피 이름 및 메모 작성 값이 보존되는 것도 확인했다.

- [AI 및 여백 메모 화면](panels-en.png)
- [책갈피 기본 이름](bookmark-en.png)
