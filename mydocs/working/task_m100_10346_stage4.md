# #10346 4단계 · 바인딩의 부분 열기 계약

ABI v1에서 `capabilities.workerOpenViewport`를 알리고, 기존 동기
`workerOpen`을 유지했다. `workerOpenViewport`는 문서 바이트를 바이너리로
받는다. 일반 명령의 JSON에 문서 바이트를 넣을 수 없다. 비밀번호와 입력
버퍼 모두 기존 예약 한도에 포함한다.

열기 응답의 `info.pageCount`는 `pageCountComplete`가 참일 때 전체 쪽 수다.
그 전에는 준비된 쪽만 표시한다. `info` 명령으로 진행 상태를 다시 읽고
`layoutGeneration`이 달라지면 이전 세대의 프레임을 새로 받아야 한다.
편집 리비전과 글꼴 세대도 독립적으로 확인한다. 예제의 Python 메서드는
지원 여부를 검사하므로 이전 라이브러리에서 요청이 동기 측정으로 잘못 기록되지 않는다.

## 검증

- 별도 작업 트리의 `native-skia` 개발 빌드에서
  `python3 -B bindings/Native/tests/native_worker_contract.py "$lib"`와
  `python3 -B bindings/Native/tests/session_contract.py "$lib" --native-skia enabled`가 통과했다.
- 처음에는 부분 조판의 `recompose`가 빠져 시간 필드 검사가 실패했다.
  1단계에 실제 묶음별 계측을 반영하고 라이브러리를 다시 빌드한 후 같은 검사를 통과했다.
- 입력 바이트·암호 길이 한도, 잘못된 교체 대상, 손상된 파일 및 암호 오류 후
  기존 문서 보존, 취소, 완료 상태의 마지막 쪽 프레임을 포함했다.
