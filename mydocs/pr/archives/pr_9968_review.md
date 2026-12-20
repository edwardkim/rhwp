# PR #9968 검토 — Frontend Canvas 검사 체크아웃 시간 단축

## 최종 판정

**승인.** 최적화 WASM을 사용하는 Frontend package job에서 PR 검토 자료만 sparse checkout으로 제외했다. 개발 WASM 경로와 보호문서 검사를 실행하는 다른 job은 전체 체크아웃을 유지한다. CI 변경이므로 옵션 2로 이 기록을 별도 문서 PR에 반영했다.

- 검토 대상 [PR #9968](https://github.com/edwardkim/rhwp/pull/9968), 작성자 `jangster77`
- 검증 head `8a049f384c2724baeaf554d5304b52b8b649d64e`, 비교 base `48e6cbe0c012e68e61c04e016a8379a5910915d3`
- CI가 실행되는 동안 #9965·#9971이 devel에 반영됐다. 최신 기반 `375a91ee89a027e19fad2afa51fa90deb147d5d8`에서 충돌 없이 병합을 시뮬레이션했고, 실제 병합 tree와 일치했다. #9965 뒤에도 Frontend 검사는 루트 `pkg/`를 읽는다.
- devel 병합 [`b06cf69a6898`](https://github.com/edwardkim/rhwp/commit/b06cf69a6898f399bece6360337ba01426501e8b)

## 변경과 검증

- `.github/workflows/ci.yml`의 sparse checkout 분기는 기존 최적화 WASM·Canvas 실행 조건과 같다. 전체 127,632개 추적 경로를 Git 패턴으로 대조해 `mydocs/pr/assets/` 아래 80,121개만 제외함을 확인했다. 기존 검사 명령·기준, 업로드, job 권한, 필수 검사 집계는 유지한다.
- 체크아웃 SHA 불일치 검사 두 곳은 명시적인 실패로 정리했다. 기존 macOS Bash 3.2에서 단독 `[[ … ]]` 실패가 `set -e`만으로 중단되지 않았다. 잘못된 SHA에서는 종료 코드 1을 반환하고 증적 파일과 artifact 이름을 기록하지 않았다. SHA가 일치할 때의 증적 형식은 같다.
- 로컬 workflow 계약 검사 147건과 Node 검사 105건, actionlint, diff 검사, 병합 시뮬레이션이 통과했다. 제품 소스와 조판 변경이 없어 별도 Visual Sweep과 제품 빌드는 수행하지 않았다.
- 최신 head에서 Full CI와 필수 `Build & Test`, Native Skia, CodeQL, Adapter inter-diff, Proptest가 통과했다. 초기 정책 Controller의 `pull_request_target` 실행은 시작 단계에서 실패했지만 후속 `workflow_run`이 같은 head의 정책 성공을 게시했다. [Full CI](https://github.com/edwardkim/rhwp/actions/runs/47667952802) · [최종 정책 판정](https://github.com/edwardkim/rhwp/actions/runs/47671485236)
- 실제 PR의 Frontend job은 Canvas 전용 checkout을 1분 12초에 마쳤다. 최적화 WASM 빌드, Studio 단위 검사 2,856건, Canvas gate, 반응형 검사와 증적 업로드가 성공했다. [Frontend 실행](https://github.com/edwardkim/rhwp/actions/runs/47667952802/job/146140426872)
- 병합 후 B·C·D·E 워커의 측정으로 대상 45개의 duration 메타데이터를 갱신했다. [갱신 실행](https://github.com/edwardkim/rhwp/actions/runs/47671559969) · [게시 커밋](https://github.com/edwardkim/rhwp/commit/d816d8a3acddd90b4a058bffe76d6bc9c22ac541)

## 성능과 품질 검사

동일 실험 head `b1e388af6adeba54c5e046c67b3d44ce617dbaba`에서 Ubuntu 24.04, Rust 캐시 miss 조건으로 비교했다. 체크아웃은 4분 05초에서 1분 15초로, Git pack은 9.02 GiB에서 2.35 GiB로 줄었다. Frontend job 전체 시간에는 서로 다른 러너 CPU의 빌드 시간 차이도 포함된다. [전체 체크아웃](https://github.com/edwardkim/rhwp/actions/runs/47663202087) · [Sparse checkout](https://github.com/edwardkim/rhwp/actions/runs/47663205371)

Studio TAP 3,182건의 이름과 결과, 반응형 검사 2,666건, Canvas 3건의 판정, CanvasKit 준비 검사 8건과 JS·WASM 해시가 일치했다. Undo 스택 깊이는 260과 254였으며 두 실행 모두 삭제한 103개 항목을 복원했다. [A/B 상세](https://github.com/edwardkim/rhwp/issues/9956#issuecomment-7459866842)

## 이슈 후속 처리

[#9956](https://github.com/edwardkim/rhwp/issues/9956)의 포크 캐시·WASM 전달 계측과 원본 저장소 재측정을 완료했다. WASM 공유는 검사 결과를 유지했지만 원본 저장소 표본에서 완료 시간이 3분 07초 늘어 채택을 보류했다. 캐시 저장 복구와 WASM 공유는 [#9912](https://github.com/edwardkim/rhwp/issues/9912)·[#9913](https://github.com/edwardkim/rhwp/issues/9913)에서 이어간다. #9956은 원 PR 병합 직후 [devel 이슈 종료 작업](https://github.com/edwardkim/rhwp/actions/runs/47671559684)에서 자동으로 닫혔다. [포크 실험](https://github.com/edwardkim/rhwp/issues/9956#issuecomment-7458668677) · [원본 저장소 실험](https://github.com/edwardkim/rhwp/issues/9956#issuecomment-7459241864)
