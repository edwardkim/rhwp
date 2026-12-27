# PR #10935 검토 — Studio에서 그림이 섞인 단어의 이동과 삭제

## 최종 판정

**승인** — [통합 PR #10981](https://github.com/edwardkim/rhwp/pull/10981)에 반영한 범위다.

메인테이너 보정을 포함했다. [8건 통합 검토](../assets/layout8-20261227/README.md)의 6번째 변경이다. [코드 후보 검사와 병합 조건](pr_10981_review.md)을 적용한다.

## 원본과 적용 순서

[anthem82의 원 PR](https://github.com/edwardkim/rhwp/pull/10935)에서 검토한 head는 `aa73318c9793e9b9d2cc1bed19dd0620bb2aa842`이다. 기여자 변경을 충돌 없이 반영했다. 별도 선행 PR에 의존하지 않는다. [변경 비교](../assets/layout8-20261227/patches.tsv)와 누적 후보 `99e960f6ee2ebf8d3b2fd3f713925b3a9d2241c2`에서 적용 결과를 확인했다.

| 순서 | 원본 커밋 | 통합 커밋 |
| ---: | --- | --- |
| 10 | `aa73318c9793e9b9d2cc1bed19dd0620bb2aa842` | `6f66beffc76fb7bea6cbe08ce0b5d5c445b6620b` |

## 동작과 반례

[#10934](https://github.com/edwardkim/rhwp/issues/10934)의 본문과 표 칸에서 글자처럼 취급한 그림 한 개를 한 자리로 센다. 그림을 건너는 이동과 양방향 단어 삭제에서 같은 문단 위치를 사용한다.

**메인테이너 보정** 전에는 그림 다음에 이모지와 공백이 오면 다음 단어인 ‘다음’의 첫 글자까지 지웠다. 문자열을 `Array.from`으로 순회해 엔진의 유니코드 스칼라 오프셋과 맞췄다. [실제 WASM 검사](../../../rhwp-studio/tests/support/word-move-inline-wasm.runner.mjs)에서 본문·칸·중첩 칸을 확인했다.

[브라우저 검사](../../../rhwp-studio/e2e/word-move-inline-objects.test.mjs)에 이모지 반례를 더한 로컬 실행으로 Chrome에서 본문·표 칸의 이동과 삭제를 검증했다. 플랫폼 선택을 바꿔 일반 키 설정은 Ctrl, Mac 단어 이동은 Option으로 확인했다. Mac 표 칸의 Option+Delete는 행·열 삭제 명령이어서 단어 삭제에는 Ctrl+Delete를 사용했다. 물리 기기별 OS 검사를 의미하지 않는다.

## 후속 확인

통합 PR 병합 뒤 원 PR에 반영 범위와 검증 결과를 알리고 종료 여부를 확인한다.
