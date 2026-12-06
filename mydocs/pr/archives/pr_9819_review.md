# PR #9819 리뷰 — 도형 순위 일괄 적용

## 최종 판정

**승인.** 범위를 넘는 주소·순위와 잘못된 JSON 항목을 검사한 뒤 유효한 목록만 적용한다. 병합은 최신 제출 커밋과 필수 CI 상태를 다시 확인한 뒤 작업지시자 승인에 따라 진행한다.

## 접수 정보

- 원 PR은 turbobit의 [#9819](https://github.com/edwardkim/rhwp/pull/9819)이며 연결 이슈는 [#9765](https://github.com/edwardkim/rhwp/issues/9765)다. edwardkim 지정은 API에서 다시 확인했다.
- 접수는 메인테이너 일반 경로와 접수·로컬 검증·다수 PR 사전 분류 절차를 적용했다. 선택표와 각 절차, 검토 문서 형식을 확인했다.
- 원 head는 `3f2230e5de64c226bdcdc98f328316ca1e31052d`다. 기준 `a4837e45c2dc7b7455d46aaee3d66e6431ef298f`와 `git merge-tree --write-tree`를 실행한 결과는 `af92e8253aeea05e02cc61b8cf90e2295021cdd3`이다. 충돌과 diff 공백 오류가 없다.

## 검증 근거

- 기존 Studio 명령이 보내는 객체 목록의 `ppi`, `ci`, `z`를 각각 `u32`, `u32`, `i32`로 파싱한다. 모든 주소가 실제 도형인지 확인하고 나서 순위를 쓴다. 유효한 순위 계산, 도형 컨트롤 소속과 재조판 호출은 기존 동작을 따른다. 조판 원칙 검토는 저장 형식이나 배치 규칙 변경에 비해당한다.
- Linux에서 bwrap으로 개인 글꼴을 가리고 저장소 기본 글꼴과 DejaVu만 노출해 집중 회귀 9건을 실행했다. 범위 밖 요청과 배열 위치 인수의 거절, 원본 저장 바이트, 정상 경계값, 빈 요청 및 실행 취소·재실행을 확인했다. 회귀 파일과 실제 문서 입력은 검토 커밋의 파일을 사용했다.
- 원 head의 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/47191245866)와 [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/47196399125)가 성공했다. [CodeQL](https://github.com/edwardkim/rhwp/runs/144570326239)은 기준 브랜치의 분석 구성 3개가 누락됐다는 neutral 결과다. 현재 devel 분기 보호에서 Required로 확인한 것은 Build & Test다.
- 원 head의 Full CI와 현재 base 병합 트리를 확인해 동일 전체 Rust 회귀를 로컬에서 반복하지 않았다. 제품 수정과 별도 시각 기준 변경은 없다.

## 병합과 후속 처리

- 검토한 head에서 edwardkim의 [승인 리뷰](https://github.com/edwardkim/rhwp/pull/9819#pullrequestreview-6182451010)를 게시했다. 일반 병합 커밋은 [`69b614a3fb`](https://github.com/edwardkim/rhwp/commit/69b614a3fb8c66fc7b72cb2a4ebe0407aa1e085d)다.
- [실행 시간 메타데이터 갱신](https://github.com/edwardkim/rhwp/actions/runs/47256280216)이 성공했다. 연결 이슈 [#9765](https://github.com/edwardkim/rhwp/issues/9765)는 완료로 닫혔다.
