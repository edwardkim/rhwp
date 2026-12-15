# #10259 5단계 · Native 쪽 크기를 일괄 조회하고 렌더 트리 공유

## 변경

#10113의 단일 쪽 크기 경로와 같은 96 DPI 화면 크기를 구역 순서대로 최대 256쪽까지
돌려준다. 세션과 worker가 `pageSizes`, `maxPageSizes`를 알린다. 시작 쪽과 개수,
덧셈 넘침, 마지막 쪽, 문서와 revision을 확인한다. 결과를 받기 전까지 쪽당 16바이트를
worker 한도에 반영한다. 전체 쪽을 래스터로 출력할 때 캐시된 레이어 트리를 쓴다.

C ABI v1의 기존 요청은 유지된다. Rust에서 `NativeRuntimeCommand`나
`NativeRuntimeOutput`을 전수 매칭하는 호출자는 새 `PageSizes` 분기를 처리해야 한다.

## 확인

- 단계별 `cargo build --locked -p rhwp --lib`와 `issue_10259_native_page_sizes`의
  기본 기능 검사를 실행했다. 구역별 크기가 개별 조회와 일치했고 트리를 만들지 않았다.
  worker의 제출 한도와 완료 수신 뒤 환불을 확인했다.
- Python 소스 5개를 컴파일하고 Qt 예제의 큐와 완료 콜백을 모의 worker로 실행했다.
  1·256·257·383·512쪽에서 요청 횟수는 각각 1·1·2·2·2회였다.
  구버전에서는 기존과 같이 쪽당 한 번 요청했다. 일부만 도착하거나 문서가 바뀐 결과는 게시하지 않았다.
  PySide6 실화면은 미측정이다. 이 수치는 화면 지연을 뜻하지 않는다.
- PySide6-Essentials 6.10.2를 분리 설치해 `QT_QPA_PLATFORM=offscreen`에서
  `native_window_smoke.py` 78건, 뷰포트 타일 11건, 접근성 계약 14건을 확인했다.

[구현 계획](../plans/task_m100_10259_impl.md)의 일괄 승인 범위로 진행했다.
