# PR #10667 리뷰 — fix(studio): 표 안에서 한글 조합을 시작한 줄의 캐럿 위치 유지 (#3137)

## 최종 판정

**승인.** 원 PR의 조합 캐럿 재사용을 실제 HWP·HWPX에서 확인했다. 공통 CI 성공 후 수용한다.

공개 Studio 경로에서 저장·재열기한 1×1 표의 `가` 뒤를 선택하고 `ㅎ → 하 → 한` 조합 3단계를 재현했다. 각 단계의 재사용 캐럿과 공개 exact 조회의 x, y, 높이, 쪽이 일치하며 양쪽 형식 모두 재조회 0회, 최종 셀 문자열 `가한`, 캐럿 offset 2이다. 기존 Chromium IME 이동·Enter 경로와 셀 Enter 페이지 분할 E2E, Studio 단위 3035 PASS/2 SKIP/0 FAIL, TypeScript, Rust 공개 셀 조합 테스트 1건이 통과했다.

[실제 브라우저 관측](../assets/issues-oldest-batch21-20261223/10667/studio-ime-validation.json). 별도 제품 보정은 필요하지 않았다.

## 접수와 적용 범위

[원 PR #10667](https://github.com/edwardkim/rhwp/pull/10667), seo-rii, 원 head `8fbb8aaf14fab313d6454d165918f974ef614115`. 기준 devel `05615001a3d4bd24b3fab6f28410cd028850627c`. 원 저자의 커밋을 순서대로 충돌 없이 적용했다. 최종 통합 제품 SHA `d62de3650feb17665c3a0b93ce4d9656017f2ee5`.

[공통 보호 검증](../assets/issues-oldest-batch21-20261223/protected-validation.json).

## 리뷰 중 원 head 갱신

기여자 후속 커밋 `75acc8a79cc78f3a93e25bf450d39430761bb9f1`을 포함했다. 예약한 글자 모양을 적용한 뒤 이전 줄의 캐럿과 다시 그릴 범위를 폐기하는 수정이다. 최신 fresh WASM에서 HWP·HWPX 각각 빈 셀과 기존 글자 뒤에 20pt 예약 서식으로 `ㅎ → 하 → 한` 조합을 재현했다. 총 12단계에서 조합 시작과 현재 소유자의 캐럿, 전체 쪽 갱신 요청을 확인했다. 일반 조합은 두 형식 모두 재조회 0회 유지. Studio 단위 3,036 PASS/2 SKIP, TypeScript 통과. [갱신 head 검증](../assets/issues-oldest-batch21-20261223/source-head-update-validation.json).

## Merge 후 contributor PR comment 계획

[통합 PR #10673](https://github.com/edwardkim/rhwp/pull/10673), 병합 SHA `9c0c76ff4864dd0030b2510c521905598521af0d` 및 [통합 리뷰](pr_10673_review.md)의 실제 최종 CI를 연결한다. 승인·최신 원 head `75acc8a79cc78f3a93e25bf450d39430761bb9f1`, 이전 일반 조합 재조회 0회 및 새 20pt 예약 서식 실제 HWP·HWPX 12단계를 기록한다. [최신 브라우저 증적](../assets/issues-oldest-batch21-20261223/source-head-update-validation.json)과 연결한다. 원 PR의 조합 위치 계약은 실제 브라우저 좌표와 갱신 요청으로 검증했다. 원 기여 코드는 추가 메인터너 제품 보정 없이 수용했다. 지정 리뷰어가 Comment 리뷰 제출 후 대기 리뷰 요청이 빈 상태임을 확인하고 원 PR을 종료한다.
