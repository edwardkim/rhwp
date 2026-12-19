# 오래된 열린 이슈 열 건 검토 — 5차

## 판정

**로컬 검증 승인** — 원본에서 재현한 #7625, #7634, #7636을 수정했습니다. 현행 devel에서 기존 해결이 검증된 #7632, #7637을 함께 정리합니다. #7639, #7666, #7683, #7684, #7688은 기존 이슈를 유지합니다. [원인 및 건별 판정](analysis.md).

## 원본 및 실제 동작

- #7625 — 데스크톱 한컴 2024 Hancom PDF Print 기준 2쪽 Native 96.30%→100.00%, fresh WASM 96.21%→100.00%. 양쪽 전쪽 100.00%. [Native raw](issue7625/candidate/native/raw-002.png) · [review](issue7625/candidate/native/review-002.png) · [overlay](issue7625/candidate/native/overlay-002.png) · [WASM raw](issue7625/candidate/wasm/raw-002.png) · [review](issue7625/candidate/wasm/review-002.png) · [overlay](issue7625/candidate/wasm/overlay-002.png). [실제 Studio 화면/인쇄 6개](issue7625/studio/capture-summary.json)와 [실제 PDF 출력](issue7625/actual-export/results.json).
- #7634 — 신고자가 제시한 중복 글자 모양 참조를 [기준 코드에서 재현](reproduction/7634-base-probe.txt)했으며 새 경계 검사 3건 모두 통과했습니다.
- #7636 — 한컴 2020 재저장 원본에서 실제 쪽 나눔 해제와 [HWP/HWPX 각 두 차례 저장](issue7636/7636-canonical-save.json)을 확인했습니다. 독립 한컴 2020 Hancom PDF Print 기준 Native/fresh WASM 각 100.00%. [HWP Native review](issue7636/hwp/native/review-001.png) · [overlay](issue7636/hwp/native/overlay-001.png) · [HWPX WASM review](issue7636/hwpx/wasm/review-001.png) · [overlay](issue7636/hwpx/wasm/overlay-001.png). 기존 합성 입력의 저장 줄 캐시로 인한 81.18%는 이전 경로와 후보의 같은 픽셀로 보존하고 정상 한컴 저장 원본을 별도 검증했습니다.
- #7632 — [기준](reproduction/7632-base-repeat-save.txt)과 [후보](reproduction/7632-candidate-repeat-save.txt)의 두 형식 반복 저장에서 48,000 HU 외곽 폭 보존.
- #7637 — [기준](reproduction/7637-base-nested-api.txt)과 [후보](reproduction/7637-candidate-nested-api.txt)의 실제 Studio 중첩 표 편집·저장 runner 성공.

## 회귀와 보호

- 최소 글꼴 전체 nextest 15,538건 실행, 15,537 통과/1 실패/43 생략. #1017 검사 도우미만 수정한 최종 집중 2건 통과. [독립 Print 비교](issue1017/comparison.json)에서 기존과 후보의 워터마크 raw PNG가 동일함을 확인했습니다.
- Native Skia 라이브러리 4,037건, CI 통합 21모듈 220건 통과. Studio 2,988 통과/2 생략, TypeScript와 실제 backend 검증 통과.
- 보호문서 48조건 5,264쪽 모두 기존 TSV와 바이트 단위 일치, 하락 0. 기여자 공통 8조건 통과. [전체 검증](validation.json) · [보호](protected/validation.json) · [최소 글꼴](minimal-font-isolation.json).
- fmt, Native/WASM/workspace Clippy, workspace build, doc test 8건, suite 및 unit-tier base 검사 통과.
- Mac 로컬 대체 WASM no-opt 빌드. GitHub CI의 최종 코드 head와 문서 trailing head 결과 확인 후 정식 리뷰 원장을 갱신합니다.
