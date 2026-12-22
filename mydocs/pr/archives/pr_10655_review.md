# PR #10655 리뷰 — 한컴 단축키와 특수 빈칸의 출처 보존

## 최종 판정

**메인터너 보정 후 수용 가능.** 검증 코드 `7760c34c69`, 패스스루 검사 분류 보완 `b9b0e156b2`의 통합 후보에서 적용 범위의 시각·기능 검증과 공통 회귀를 완료했다. 통합 [PR #10658](pr_10658_review.md)의 정확한 코드 head `b0b0e7d7eb1296b9854f97fcfa83abc33bcfb5c0` CI 성공 34·생략 7·실패 0을 확인했다. trailing head의 필수 검사를 확인한 뒤 병합한다.

## 접수 정보

- [원 PR #10655](https://github.com/edwardkim/rhwp/pull/10655), taemmini, 첫 기여. 원 head `4c7b30e823cd3b9a171bbe224b10c23060a0ab0f`, 리뷰어 `jangster77`.
- 관련 이슈 [#10654](https://github.com/edwardkim/rhwp/issues/10654). 사용자의 체리픽 포함 지시에 따라 통합한다.
- 첫 기여 workflow의 실행 경로를 검토한 뒤 승인했고 [기여자 안내 댓글](https://github.com/edwardkim/rhwp/pull/10655#issuecomment-7943434022)을 최신 상태로 수정했다.

## CI 오류 원인과 메인터너 보정

원 Frontend gate의 자동저장 회귀 1건은 러너 지연에 따라 실제 타이머가 예상 간격을 초과하는 기존 테스트의 불안정성으로 재실행에서 통과했다. 특수 빈칸 변경과 직접 관련된 제품 결함은 확인되지 않았다. 메인터너 보정은 유휴 타이머 테스트의 시각과 타이머를 결정적으로 제어하도록 수정했으며 제품 동작과 기존 검증 기준을 보존한다. [보정 이유](../assets/issues-oldest-batch19-20261222/autosave-timer-test.md).

원 PR의 [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/51016379181)는 옛 base의 workflow에서 `Check out trusted CI impact classifier` 단계가 없어 실패했다. 최신 `devel` 위에 재구성한 통합 PR에서 정책을 검증한다.

## 로컬 검증

- 실제 fresh WASM 기반 Studio E2E 특수 빈칸 50개, 한컴 2022 단축키 20개 검증 항목 통과.
- Studio 단위 테스트 3,031건 통과, 2건 skip, build 성공.
- Native 특수 빈칸 출처 보존 집중 회귀 3건 통과.
- 기존 리터럴 U+2007와 제어문 빈칸의 구별, IME 조합 및 중복 입력 방지, Undo/Redo, 편집 단축키의 선택 상태와 실제 화면 동작을 확인했다.

## 최종 후보의 브라우저 재검증

코드 `7760c34c69`의 fresh WASM으로 특수 빈칸 50항목과 한컴 2022 단축키 20항목을 다시 실행해 모두 통과했다. Studio 단위 검사 3,031건 통과, 2건 skip. 실제 브라우저에서 사용자 편집·IME·선택을 재확인했다. 조판 관련 변경은 원본의 특수 빈칸 제어 출처를 보존하며 임의의 표시 문자 치환에 의존하지 않는다. 자동저장 테스트 보정 커밋은 `0625f58a12`이다.

## 통합 순서 및 공통 검증

체리픽 SHA `d7bb780167`, `ddd4d0b2d1`, `c8a7914030`. 별도 메인터너 보정 `0625f58a12`는 기존 자동저장 유휴 경계 테스트의 결정적 시간 제어다. 공통 보호 문서 24종×2,632쪽씩 Native·fresh WASM에서 정본 하락 0쪽, 최저 98.81%·98.82%였다. [쪽별 대조](../assets/issues-oldest-batch19-20261222/protected-pages.tsv) · [전체 회귀 및 분류 재검증](../assets/issues-oldest-batch19-20261222/full-nextest-receipt.json).

## Merge 후 contributor PR comment 계획

최종 head 검증 후 판정을 갱신하고 기여자에게 첫 기여 감사와 실제 보정 사유, CI 및 검증 근거를 존댓말로 안내한다. 병합 결과를 확인한 뒤 #10654와 원 PR의 후속 상태를 정리한다.

코드·trailing CI와 결정적 타이머 보정 SHA, 실제 E2E 결과를 연결한다. 원 PR의 특수 빈칸과 단축키가 통합되어 반영된 점을 정확히 설명하고 리뷰 요청 해소 여부를 확인한 뒤 종료한다.
