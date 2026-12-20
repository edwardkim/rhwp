# 네이티브 worker의 저장과 PDF

ABI v1의 `capabilities`에서 `workerBackgroundSave`, `workerBackgroundPdf`,
`workerSearchTextPage`를 각각 검사한다. 필드가 없거나 false이면 해당 동작에는
기존 명령을 사용한다. 복구 사본은 별도 `exportRecoverySnapshot` 지원 여부를
확인한다. Rust에서 `NativeRuntimeCommand`나 `NativeRuntimeOutput`을 완전히
열거하는 소비자는 새 명령과 응답의 분기를 추가해야 한다.

## 요청과 수신

`workerSubmit`에 전달할 command 예시다. 문서 ID, revision, fontGeneration은
열려 있는 문서에서, PDF의 쪽 수는 확정된 상태에서 얻는다. 첫 쪽 번호는 0이다.

```json
{"op":"prepareSaveBackground","target":{"documentId":1,"revision":2},"format":"hwp","maxOutputBytes":4194304}
```

```json
{"op":"exportPdfBackground","target":{"documentId":1,"revision":2},"fontGeneration":0,"firstPage":0,"pageCount":33,"maxOutputBytes":8388608}
```

- 요청이 문서 소유 스레드에 도착하면 대상 리비전을 확인하고 필요한 조판을 마친다.
  저장용 문서 또는 PDF의 지정 쪽과 링크를 준비한 뒤에 보조 스레드가 실행된다.
  준비 중에는 소유 스레드를 사용한다. 그 뒤에는 입력과 렌더가 먼저 완료될 수 있다.
  모든 완료 응답을 `requestId`로 구분한다.
- 수신 전까지 보조 작업은 한 건이다. 추가 보조 작업과 동기 저장 준비는
  `queueFull`로 거절될 수 있다. 입력도 함께 처리하려면 남는 요청 수와 바이트가
  필요하다. `maxOutputBytes`는 저장 1바이트에서 128 MiB까지,
  PDF는 1바이트에서 32 MiB까지 지정한다. PDF 입력 추정량 한도는 128 MiB다.
  전체 메모리에는 문서, 저장 사본, 직렬화 중간 버퍼, 글꼴, Skia 등의 비용도 든다.
- `workerPoll`의 `progressRequestId`는 선택 필드다. 지정하면 응답의
  `progress`는 null 또는 요청 ID와 진행량을 담은 객체다. 저장은 사본 준비 및
  직렬화의 `completedSteps`와 `totalSteps`를 사용한다. PDF는
  `completedPages`와 `totalPages`를 사용한다. 마지막 값만 신호로 쓰지 않는다.
  `completion`이 성공해야 버퍼를 읽고 한 번 해제한다.
- `workerCancel`은 이미 진행 중인 직렬화 호출을 강제로 중단하지 않는다.
  취소가 이기면 저장 토큰을 발행하지 않는다. 문서 교체 시 옛 문서의 내보내기
  응답을 새 문서에 적용하지 않는다. `preparedSave`의 손실 보고서를 확인하고
  파일을 안전하게 쓴 뒤에만 `acknowledgeSave`를 호출한다. 그사이 추가한 편집은
  계속 dirty 상태다. 사용자 취소 또는 기록 실패 시 `cancelSave`를 호출한다.

## 저장 이력을 유지하는 복구 사본

`exportRecoverySnapshot`이 참일 때만 다음 명령을 보낸다.

```json
{"op":"exportRecoverySnapshot","target":{"documentId":1,"revision":2},"format":"hwpx"}
```

- `format`은 `hwp` 또는 `hwpx`다. 저장된 캐럿 정보를 사용한다.
  진행 중인 IME 조합은 먼저 확정하거나 취소한다. 요청한 리비전과 현재
  리비전이 다르면 다시 입력 상태를 확인한다.
- 소유 스레드에서 직렬화하며 응답을 받을 때까지 128 MiB를 예약한다.
  보조 저장 등 다른 요청이 바이트 예산을 점유하고 있으면 해당 응답을
  받은 뒤에 요청한다. 취소가 완료보다 빠르면 결과를 폐기한다.
- 성공한 `recoverySnapshot`에서 `target`, `format`, `byteLength`와
  `report`를 확인한다. 복구가 필요한 내용에 손실이 있으면 이전 복구본을
  유지한다. `buffer`는 요청을 보낸 스레드에서 한 번 해제한다.
- 이 명령은 사용자 저장 토큰을 발행하거나 교체하지 않는다. 기존 토큰은
  원래 저장 요청에서 승인하거나 취소한다. 복구할 때 `workerOpenRecovery`로
  바이트를 열면 미저장 문서가 된다.

## 검색 결과를 나누어 받기

```json
{"op":"searchTextPage","target":{"documentId":1,"revision":2},"offset":128,"request":{"query":"가","caseSensitive":true,"maxMatches":128}}
```

같은 리비전에서 이전 응답의 `matches` 개수만큼 offset을 늘린다. 읽기 전용
결과도 포함한다. `truncated`가 false이거나 빈 결과를 받으면 멈춘다. 접근성
조회 범위·텍스트 상한 때문에 빈 결과에서도 truncated가 true일 수 있다.
문서가 바뀌면 첫 결과부터 다시 조회한다. `replaceAllMatches`는 기존처럼
불완전한 결과의 전체 치환을 거부한다.

`capabilities.maxReplaceAllMatches`가 있으면 `replaceAllMatches`에만 그 값
(현재 1,024)까지 `request.maxMatches`를 지정할 수 있다. 필드가 없는 라이브러리와
일반 검색 및 쪽별 조회는 128이 상한이다. 호출자가 정한 전체 매치 수에는
읽기 전용 결과도 포함된다. 작업 도중 일부 결과만 치환하지 않는다.

실제로 바뀌는 범위가 128건을 넘으면 한 단으로 된 본문 한 문단의 짧은 치환이나
셀 안에서만 이루어지는 치환이어야 한다. 묶어 처리할 수 없거나 삽입 합계가
256KiB를 넘으면 `limitExceeded`를 반환한다. 같은 요청을 여러 쪽으로 나누어
다시 실행하면 주소와 리비전이 달라질 수 있다.

```json
{"op":"replaceAllMatches","target":{"documentId":1,"revision":2},"request":{"query":"가","caseSensitive":true,"maxMatches":1024},"text":"나"}
```

```sh
python3 -B bindings/Native/tests/native_background_contract.py --library "$so"
```
