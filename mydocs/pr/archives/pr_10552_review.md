# PR #10552 검토 — 오래된 열린 이슈 제8차 10건과 원 PR 두 건 통합

- [통합 PR #10552](https://github.com/edwardkim/rhwp/pull/10552), 기준 devel `4834687802133464f826036681cbf48dc55bcab1`.
- 최종 코드 검증 head `e5ca94106dae38f3a21526de77430cb2368d42b5` (제품 소스 `b9cd17c48a`).
- [제8차 개별 이슈 연구·검증](../assets/issues-oldest-batch08-20261220/README.md), [원인 및 메인터너 보정 기록](../assets/issues-oldest-batch08-20261220/analysis.md).
- 원 PR [#10546](pr_10546_review.md)·[#10547](pr_10547_review.md)는 각각 승인. 원 PR #10546 발표 수치보다 낮은 환경 차이는 원 head와 동일 조건 46쪽 PNG 바이트 일치·하락 0쪽으로 확인했다. 원 PR #10547은 Native/fresh WASM 100.00%, 실제 편집과 양 저장 형식 반복 재열기도 통과했다.

## 변경 내용

#8263 그림 이동 예비선·최종 적용, #8329 글상자 중첩 표, #8370 기존 그림 비트맵 교체, #8406 PDF 가져오기, #8407 자동 높이 표 여백, #8626 저장 칸 격자, #8698 병렬 그림과 표 행, #8733 종이 기준 TAC 표, #8799 편집 후 저장 쪽 원점, #8801 표 앞 접두 문단을 개선했다. [전쪽 비교와 증적](../assets/issues-oldest-batch08-20261220/final-claims.json).

본문·표·그림이 실제 조판에 영향을 주므로 정본 보호문서 48조건 총 5,264쪽을 Native/fresh WASM에서 검사했다. 공식 표시값 하락·상승·누락 0쪽. 일반 기여자 공개 글꼴 보호 8조건도 통과했다. [보호 전쪽 검증](../assets/issues-oldest-batch08-20261220/protected-validation.json) · [공개 글꼴](../assets/issues-oldest-batch08-20261220/contributor-gate.json).

## 로컬 게이트

최소 글꼴 전체 nextest 15,632건 통과, 43 skipped, 실패 0건. Native Skia 라이브러리와 CI 통합 모듈 21개 총 4,257건 통과. Rust fmt·Native/WASM/워크스페이스 Clippy·workspace 빌드·신규 샘플 보안/주입 20건 통과. 임시 suite 배정 차이로 0건 실행된 네 모듈은 최종 harness로 다시 생성해 실제 6건 모두 통과했다. Studio 3,000건 통과·2 skipped, TypeScript 및 실제 Chromium E2E 통과. 최종 fresh WASM PDF 가져오기·HWP/HWPX 재열기 7종의 원본 쪽수 일치.

#8406은 새 독립 Hancom 2024 Print 결과에서 원 9·10·35·15쪽의 모든 페이지를 98% 이상 확인했다. 추가 table-core panic 재현의 시각 잔여값과 원 PDF 자체 진단은 [개별 결과](../assets/issues-oldest-batch08-20261220/issues/8406.md)에 구체적으로 기록했다. #8799의 rHWP 편집 후 저장 문제와 한컴에서 이미 존재한 재조판 차이도 개별 기록에 보존했다.

## CI 및 최종 판정

**최종 판정 — 승인.** 원 코드 head CI 성공 34개·생략 6개·실패 0개. [CI](https://github.com/edwardkim/rhwp/actions/runs/50564945253) · [Canvas visual diff](https://github.com/edwardkim/rhwp/actions/runs/50564945203) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50564945245) · [정책](https://github.com/edwardkim/rhwp/actions/runs/50567129994) · [정확한 head 검사 목록](../assets/issues-oldest-batch08-20261220/code-ci-final.json). 검토/오늘할일 trailing commit의 fast-pass 상태까지 확인하고 병합한다.
