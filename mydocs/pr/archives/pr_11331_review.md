# PR #11331 셀프 리뷰 — Render Diff의 WASM 중복 빌드 방지

2027-01-03 KST · 작성·검토 postmelee · [원 PR](https://github.com/edwardkim/rhwp/pull/11331) · 관련 이슈 #9911, #10712

## 판정과 검토 범위

검토 판정은 승인이다. 같은 PR의 프런트엔드에서 이미 만드는 최적화 WASM을 기다리는 시간을 조정한다.
[작업 계획](../../plans/task_m100_9911_render_wasm_wait.md)과 실제 실행을 대조했다.
렌더러·조판·기준 이미지·판정 하한은 그대로다. 실행 정의 변경이므로 후속 기록은 옵션 2를 적용했다.

- 기존 12분 제한을 넘겨 기다리는 경우를 빌드 진행, 빌드 성공 후 업로드 대기, 업로드 진행으로 한정했다.
  작업 제한 45분에서 경과 시간과 복구·검사용 20분을 빼고, API 조회·전송·검증에도 남은 시간을 적용한다.
- PR·합성 SHA·생산 실행과 시도 번호, 제품 키와 해시 대조를 유지한다. 생산 실패·검증 실패·대기 만료 시
  자체 빌드하며 이 빌드의 실패도 전파한다. Chromium 준비를 앞당겼지만 설치된 Chrome을 쓰는 글꼴·보호 문서 검사는 유지한다.
- 복구 빌드가 늦으면 남겨 둔 20분이 부족할 수 있다. 이때도 시각 검사를 생략해 성공 처리하지 않는다.

## 검증과 관측

- 로컬에서 actionlint, YAML과 셸 구문 23개, 변경 문서 링크, Render Diff·캐시 32건, Canvas 20건,
  워크플로 계약 Node 240건과 Python 383건을 확인했다. 추가 실행 중 시간 제한에 걸린
  #8267과 #8272 두 스키마 검사는 해당 파일을 따로 실행해 17건 모두 통과했다.
- [최종 CI](https://github.com/edwardkim/rhwp/actions/runs/53283351146)는 정책 판정 포함 성공 35건, 조건부 생략 8건이다.
  [Canvas](https://github.com/edwardkim/rhwp/actions/runs/53283351110/job/165011110331)는 공유 제품을 확인해
  10분 38초에 WASM 준비를 마쳤다. 이 실행은 기존 제한 안에도 들어온다.
- [#11319](https://github.com/edwardkim/rhwp/actions/runs/53133760952/job/164535955458)는 12분 1초 대기 후
  14분 31초 동안 다시 빌드했다. [#11331 첫 실행](https://github.com/edwardkim/rhwp/actions/runs/53150349324/job/164587967551)은
  13분 41초에 공유 제품 검증을 마쳤다. 전체 검사 시간 차이 38분 38초 → 27분 45초에는 다른 빌드와 러너 차이도 포함된다.
- 2027-01-02 UTC의 다른 브랜치 15개에서 8분 이상 걸린 Render Diff와 같은 SHA의 CI가 첫 시도에 함께 성공한 경우를 확인했다.
  공유 비대상 9건, 제한 안에 공유 3건, 만료 후 재빌드 3건이었다.
  [12분 9초](https://github.com/edwardkim/rhwp/actions/runs/53284677962/job/165015318361),
  [13분 39초](https://github.com/edwardkim/rhwp/actions/runs/53298122655/job/165057721083),
  [14분 51초](https://github.com/edwardkim/rhwp/actions/runs/53280820377/job/165003032305)에 업로드된 세 경우에
  Render Diff가 다른 워크플로보다 각각 6분 35초, 8분 51초, 9분 24초 늦게 끝났다. 이는 관측한 대기 시간이다.
  준비 순서만 옮겨도 첫 사례는 12분 안에 들어올 수 있다. 이 표본으로 전체 PR의 평균 단축률을 추정하지 않는다.

## 병합과 실행 시간 자료

- 검증한 [코드 커밋](https://github.com/edwardkim/rhwp/commit/57a60b8811c07731c3659e3b072cda37f3762a0b) `57a60b8811c07731c3659e3b072cda37f3762a0b`
- [병합 커밋](https://github.com/edwardkim/rhwp/commit/0df263c03b1239d88169d224ad822d9c3bf4be19) `0df263c03b1239d88169d224ad822d9c3bf4be19`
- 병합 커밋의 두 번째 부모와 검증한 코드 커밋이 일치한다. 부모 두 개로 다시 계산한 병합 트리와 실제 트리가 같았다.
- [nextest 실행 시간 자료](https://github.com/edwardkim/rhwp/actions/runs/53321614378)의 `sourceMergeSha`가 병합 커밋과 일치하고
  `published=true`로 [게시 커밋](https://github.com/edwardkim/rhwp/commit/6e626218b6c1e9d103c27fb379cf5934678e283c) `6e626218b6c1e9d103c27fb379cf5934678e283c`을 확인했다.

## Merge 후 contributor PR comment 계획

[원 PR](https://github.com/edwardkim/rhwp/pull/11331)과 이미 닫힌 관련 이슈에 병합 커밋, 검증 결과, 이 검토 문서를 연결한다.
공유 성공과 기존 대기 만료 사례를 구분하고, 실행별 시간 차이를 보장된 단축 폭으로 제시하지 않는다.
조판 원칙 준수 검토 결과, 제품의 줄 구성·배치·출력 변경이 없어 새 시각 비교 자료는 해당하지 않는다.
