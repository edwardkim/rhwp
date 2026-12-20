# #10259 1단계 · 화면과 인쇄의 읽기 경로에서 레이어 트리 공유

## 변경

소유 결과를 돌려주는 공개 API는 계속 독립적인 복사본을 제공한다.
문서 안의 SVG·PNG·PDF 링크·Canvas·CanvasKit·JSON, WASM 출력은 캐시된
`Arc<PageLayerTree>`를 호출 동안만 유지한다. JSON은 첫 직렬화 때도 트리를 복제하지 않는다.
CanvasKit의 기존 공개 콜백과 enum을 유지하고 작업량 계산을 내부에서 공유한다.

## 확인

- 단계별 소스에서 `cargo build --locked -p rhwp --lib`로 빌드했다.
  해당 rlib를 연결해 `issue_10259_shared_replay`와 `issue_536_shared_layer_tree`를 실행했다.
- 합성 문서의 Screen·Print에서 소유 조회는 각각 한 번 복사했다.
  같은 트리의 첫 JSON 직렬화, SVG 반복 출력, 링크와 CanvasKit 사전 검사에는
  레이어 트리 복사·재생성 및 쪽 트리 복사가 모두 0회였다.
  소유 결과의 너비를 변경해도 캐시 원본은 유지됐다.
- R15의 실제 브라우저 한 프레임당 호출 횟수는 미측정이다.
  필터·부분 그리기의 Rust 소비자만 바꿨으며 특정 횟수만큼 빨라진다고 가정하지 않는다.

[구현 계획](../plans/task_m100_10259_impl.md)의 일괄 승인 범위로 진행했다.
