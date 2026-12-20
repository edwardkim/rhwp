# 오래된 열린 이슈 제8차 통합 검토

기준 devel `4834687802133464f826036681cbf48dc55bcab1`. 오래된 공개 이슈의 최신 devel 재현을 확인한 뒤 10건의 제품 수정과 별도 기여자 PR 두 건을 한 브랜치에서 통합했다. 이미 해결된 이슈의 검증·종료는 10건에 산입하지 않았다.

| 이슈 | 보정 및 전쪽 검증 |
| --- | --- |
| [#8263 그림 이동 미리보기](issues/8263.md) | 실제 Chrome 드래그 중 문서 변경 6→0회, 놓기 1회. Esc·Undo/Redo·반복 저장 |
| [#8329 글상자 중첩 표](issues/8329.md) | 2쪽 89.16→100.00%, Native/WASM 전쪽 최저 99.99% |
| [#8370 기존 그림 교체](issues/8370.md) | CLI/MCP 본문 및 표 칸의 비트맵만 교체, 틀·형식·반복 저장 |
| [#8406 PDF 가져오기](issues/8406.md) | 9·10·35쪽 원본 쪽 구성, 위치와 원 프로그램 family 복구 |
| [#8407 자동 높이 표 여백](issues/8407.md) | 5종 Native/WASM 100.00% |
| [#8626 저장 칸 격자](issues/8626.md) | Native 99.83% 이상, WASM 99.82% 이상 |
| [#8698 글과 나란한 그림 행](issues/8698.md) | 두 재현본 Native/WASM 100.00% |
| [#8733 종이 기준 TAC 표](issues/8733.md) | 원본 HWP 100.00%, HWPX Native 99.34%·WASM 99.42% |
| [#8799 저장 후 쪽 재분할](issues/8799.md) | 실제 편집 3→재열기 4쪽 결함, 보정 후 양 형식 3→3쪽과 모든 표시 run 유지 |
| [#8801 표 앞 접두 문단](issues/8801.md) | 4종 Native/WASM 99.99% 이상 |

## 기여자 PR 개별 검토

- [#10546 높은 개체 뒤 TAC 순서](../../archives/pr_10546_review.md). 원 PR head `3700291251770112a9f6bc58c85e1f94ec22ec05`.
- [#10547 중첩 1×1 셀 테두리](../../archives/pr_10547_review.md). 원 PR head `47cc0ff9f1094f556ca67384b1c68e2ab76cc929`.

[원인 및 메인터너 보정 기록](analysis.md) · [HWP/HWPX 주장 전쪽 수치와 대표 PNG](final-claims.json) · [원인별 래칫 등록 기록](corpus-registration.json).

## 검증 조건

- Windows 데스크톱 한컴 2020/2024의 `Hancom PDF` 독립 인쇄본 및 Native Skia/fresh WASM print 프로필, 96dpi. 이전에 등록된 동일 원본·기준 PDF는 재사용했다.
- 정본 보호 Native/WASM 각 2,632쪽, 총 48조건 5,264쪽. 모든 페이지 공식 표시값 유지. [정본 전쪽 비교](protected-validation.json).
- 기여자 공통 공개 글꼴 보호 8조건 통과. [측정값](contributor-gate.json).
- 최종 소스 `b9cd17c48a` 최소 글꼴 전체 nextest 15,632건 통과·0 실패·43 skipped. Native Skia 라이브러리 및 CI 통합 21개 모듈 4,257건 통과. [Skia 검사](skia-final-results.json). 로컬 suite 자동 배정과 생성 harness가 달라 0건 선택된 네 모듈은 최종 소스의 suite 재생성 뒤 실제 6건을 실행하여 모두 통과했다.
- Rust fmt·Native/WASM Clippy·workspace all-targets Clippy·workspace 빌드, 신규 샘플 20종 대상 보안/주입 검사 20건 통과.
- 최종 Native 실행 파일 재산출 95쪽 PNG 및 TSV가 이전 검증과 완전히 동일했다. [동일성](final-native-refresh-results.json).
- 최종 fresh WASM의 실제 Chromium PDF 가져오기 7종 및 HWP/HWPX 반복 저장 쪽수 통과. [결과](8406-browser-pdf-import.json). #8406의 세 원 서식 및 언어 기출 무표기본, 독립 Print 전쪽 [결과](8406/results.json).
- Studio 전체 Node 테스트 3,000 통과·2 skipped, TypeScript 검사 및 실제 조판/편집 E2E 통과. 원 PR #10546은 동일 Mac 원 head와 후보의 두 문서 Native/WASM 46쪽 전체 PNG 동일, 공식 표시값 하락 0쪽이다. [동일 환경 대조](10546-same-mac/comparison.json).
