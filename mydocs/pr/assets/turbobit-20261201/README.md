# turbobit PR 4건의 독립 검토 증거

최신 `devel` `81aebf3984c7ee6a9a87eac0f07e2287b994aa66`에서 네 원 head를 개별 모의 병합했다.
제품 검증에는 동일 변경을 누적한 로컬 커밋 `61802be083e36fb163d68fb8886769854ee425e1`를 사용했다.
정식 통합은 각 원 PR의 검사와 승인 리뷰 후 개별 merge commit으로 처리했다.
[원 head와 병합 모의 트리](merge-simulations.tsv) · [입력 SHA-256](fixture-sha256.txt)

- 최소 글꼴 환경의 Native 집중 검사 13건이 성공했다. [실행 결과](native-focused.txt)
- `scripts/wasm-pack-locked.sh --target web --release`로 새 패키지를 빌드하고 `wasm-opt`를 완료했다.
  [WASM 해시](candidate-wasm.sha256) · [Node 공개 API](candidate-node-api.json) · [Chrome 공개 API](candidate-browser-api.json)
- 선행 `devel` `ab6ed8784793`의 보존 빌드에서 원 신고 증상을 모두 재현했다. [재현 결과](develop-ab6ed878-wasm-api.json)
- #9686은 본문과 표 셀의 선택한 링크를 해제했다. 대표 본문 장면의 그림 1,600픽셀과 실제 화면 전체가
  해제 전후 같다. [전](hyperlink-before-canvas.png) · [후](hyperlink-after-canvas.png)
- #9688은 원 763쪽에서 쪽별 평문을 보존했다. 그림을 넣은 1쪽의 실제 Chrome 출력은
  [할당 직후](external-gif-live-canvas.png)와 [HWP 재열기](external-gif-hwp-canvas.png),
  [HWPX 재열기](external-gif-hwpx-canvas.png)가 픽셀까지 같다. [Canvas 비교 값](canvas-validation.tsv)
- 정본 보호 입력 23종의 해시와 컨테이너를 대조했다. 실제 HWPX 7종의 manifest에는 #9688이 처리하는 외부 슬롯이 없다.
  [대상 범위](protected-input-scope.tsv)
- 연속 병합 중 #9683과 #9686의 대기 중 시간 자료 갱신이 취소됐다. 마지막 #9688의 실행에서 실제 B–E 자료를
  검증하고 `ci-metrics/nextest-target-durations`에 `b260af1f43`을 게시했다. [자동 갱신](https://github.com/edwardkim/rhwp/actions/runs/46543210009)
