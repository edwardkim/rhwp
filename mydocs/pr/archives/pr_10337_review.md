# PR #10337 Archive A~E 호출과 릴리스 증적 검사

[PR #10337](https://github.com/edwardkim/rhwp/pull/10337)의 head `3f05400f8c41728d00595679917090588e205bdf`를 작업지시자 승인에 따라 [작성자가 직접 검토](https://github.com/edwardkim/rhwp/pull/10337#pullrequestreview-6334738355)했다. 검토 요청과 보류 의견은 없었다. [전체 CI](https://github.com/edwardkim/rhwp/actions/runs/49327482748)와 [정책 검사](https://github.com/edwardkim/rhwp/actions/runs/49333907189) 통과 후 일반 권한으로 [devel에 병합](https://github.com/edwardkim/rhwp/commit/a3a1f0e1527ca49c14a111a7f8e70061f14a9e29)했다. 병합 SHA는 `a3a1f0e1527ca49c14a111a7f8e70061f14a9e29`이고 #10334와 #10336을 함께 적용한 시뮬레이션 트리 `6f3490c42f42`와 일치했다.

## 원인과 수정

[이전 수동 검사](https://github.com/edwardkim/rhwp/actions/runs/49316519110/job/151748240759)는 B~E에서 실제 작업과 건수 집계의 역할을 바꾼 뒤에도 이름으로 호출 대상을 추론했다. #10271과 #10331의 통합 구조에서 B의 첫 단언이 실패하는 것을 재현했다. A는 빌더와 인라인 집계를 사용한다. B~E는 테스트 작업이 빌더를 호출하고 빌드 이름의 작업이 건수를 검증한다.

두 재사용 워크플로 각각의 릴리스 증적에 사전 판정·최종 집계 및 다섯 그룹의 실행·건수 검증 10개를 모두 요구한다. 작업별 이름, 호출, 그룹과 건수 출처를 일반 PR과 수동 검사에서 함께 확인한다. 제품·조판 코드와 실행 권한은 유지했다.

## 검증

- 정상 증적 2건을 수용하고 필수 작업별 누락·생략·실패 72건을 거부했다. 로컬 릴리스 검사 Python 159개, Node 416개와 229개가 통과했다. 일반 워크플로 검사 Python 360개와 Node 229개, 시간 자료 및 재사용 검사 380개, actionlint가 통과했다. 명령 사이 중복이 있다.
- [통합 후 릴리스 검사](https://github.com/edwardkim/rhwp/actions/runs/49334378216/job/151812309570)는 #10334와 #10336이 추가한 검사까지 포함해 Python 160개와 Node 456개·229개를 통과했다.
- 병합 시 자동 자료 게시가 생성되지 않았다. [별도 자료 수집](https://github.com/edwardkim/rhwp/actions/runs/49335454433/job/151815954729)은 병합 커밋에 연결된 PR을 조회했을 때 결과가 없어 `not-one-merged-devel-pr`로 게시를 생략했다. 병합 이벤트, 두 부모와 트리는 직접 확인했다. 이후 devel이 전진해 해당 SHA로 재시도하지 않았다. 후속 기록 제출 시 [39de0c7a465e의 게시 로그](https://github.com/edwardkim/rhwp/actions/runs/49559544748/job/152595167739)에서 `published=true`와 자료 커밋 `2e0abbe5ec4b49f0bca71957add4f59146f8f7f1`을 확인했다. 다음 커밋 `c4163d30933b`의 세 파일은 모두 게시 대상에서 제외된 문서다.

## 통합 후 일반 회귀

[devel 회귀](https://github.com/edwardkim/rhwp/actions/runs/49334378216)는 Rust 캐시 생성을 끄고 한 번 실행했다. [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/49334378216/job/151833882792)에서 A~E의 예상·실행 건수가 모두 14,989개였다. 프런트엔드와 Native Skia도 통과했다. 별도 [WASM Build](https://github.com/edwardkim/rhwp/actions/runs/49334378216/job/151812026202)가 30분 제한으로 취소돼 전체 결과는 `cancelled`다. 성공 19개, 조건부 생략 3개, 취소 1개다.

[이전 수동 실행](https://github.com/edwardkim/rhwp/actions/runs/49316519110/job/151747930957)과 비교하면 체크아웃은 270초에서 337초, 디스크 정리는 63초에서 132초, 빌드 시작부터 최적화 진입은 약 779초에서 916초로 늘었다. 현재 캐시는 정확히 적중했다. `wasm-opt`가 약 396초 실행된 시점에 작업이 취소됐다. 세 PR 모두 이 작업의 정의를 변경하지 않았다. 두 실행 사이에 제품 변경도 포함돼 원인을 단일 변경으로 확정할 수 없다.
