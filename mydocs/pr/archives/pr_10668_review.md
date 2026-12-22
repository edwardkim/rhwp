# PR #10668 리뷰 — fix(native): 상대 글자 크기가 0인 수식 줄의 캐럿 높이 복원 (#8701)

## 최종 판정

**승인.** 상대 크기 0의 수식 줄 캐럿 높이 복원을 실제 Native API에서 확인했다. 공통 CI 성공 후 수용한다.

공개 수식 HWPX의 5개 문단에서 캐럿 높이가 저장 글줄 높이와 일치하고 hitTest로 선택한 실제 소유자와 캐럿 좌표가 일치한다. 상대 크기 0인 원문자의 전진폭은 0이고 50% 영문 대조군은 절반 글줄 높이와 양수 전진폭을 유지한다. 정확한 의존성을 포함한 Native FFI를 Ubuntu x86_64에서 빌드하여 bwrap 최소 글꼴(저장소 공개 글꼴 5개) 환경에서 원 PR의 공개 API 테스트를 통과했다.

Mac FFI 빌드는 성공했으나 macOS 27.3 dyld가 Mach-O 심볼 문자열 풀의 8-byte 정렬을 거절했다. 동일 제품 SHA의 Linux FFI 계약 검사를 사용했다. [검증 기록](../assets/issues-oldest-batch21-20261223/10668/native-caret-validation.json).

## 접수와 적용 범위

[원 PR #10668](https://github.com/edwardkim/rhwp/pull/10668), seo-rii, 원 head `e81ab249c687be2b499dc2616367f742d5a20aa9`. 기준 devel `05615001a3d4bd24b3fab6f28410cd028850627c`. 원 저자의 커밋을 순서대로 충돌 없이 적용했다. 최종 통합 제품 SHA `d62de3650feb17665c3a0b93ce4d9656017f2ee5`.

[공통 보호 검증](../assets/issues-oldest-batch21-20261223/protected-validation.json).

## 리뷰 중 원 head 갱신

기여자 후속 커밋 `71515d794cbc8ad9945fda79d0ec11a7ff4c5f4a`을 포함했다. 본문의 글줄 높이 계산을 머리말·꼬리말, 각주·미주, 회전 글상자 캐럿 및 hit-test에 확장했다. 변경은 편집 좌표 조회에 한정되며 기존 렌더링 증적은 재사용했다. 최신 Ubuntu 최소 글꼴 환경에서 추가 집중 회귀 1건 및 전체 회귀 15,910건(실패 0, SKIP 43)을 통과했다. 검증 결과는 [갱신 head 검증](../assets/issues-oldest-batch21-20261223/source-head-update-validation.json)에 기록한다.

## Merge 후 contributor PR comment 계획

[통합 PR #10673](https://github.com/edwardkim/rhwp/pull/10673), 병합 SHA `9c0c76ff4864dd0030b2510c521905598521af0d` 및 [통합 리뷰](pr_10673_review.md)의 실제 최종 CI를 연결한다. 승인·최신 원 head `71515d794cbc8ad9945fda79d0ec11a7ff4c5f4a`, 공개 HWPX Native FFI 5문단, 크기 0 머리말·꼬리말·각주·미주·회전 글상자 추가 회귀를 기록한다. [Native FFI 증적](../assets/issues-oldest-batch21-20261223/10668/native-caret-validation.json), [최신 전체·집중 검증](../assets/issues-oldest-batch21-20261223/source-head-update-validation.json)을 연결한다. 캐럿 좌표와 hit-test 계약이 판정 근거다. 원 기여 코드는 추가 메인터너 제품 보정 없이 수용했다. 지정 리뷰어가 Comment 리뷰 제출 후 대기 리뷰 요청이 빈 상태임을 확인하고 원 PR을 종료한다.
