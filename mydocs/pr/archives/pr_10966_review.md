# PR #10966 검토 — Ctrl·Cmd로 글자처럼 취급하는 표와 그림 복사

## 최종 판정

**메인터너 보정 후 수용 가능** — #10965 해결 범위의 로컬 검증 완료.

[5c175c75e5](https://github.com/edwardkim/rhwp/commit/5c175c75e5eea364611a543470a5a78737b5ad49)에서 macOS E2E의 복사 키를 Cmd로 바꿨다. Ctrl로 복사한 뒤 문맥 메뉴가 이어지는 이동 입력을 가렸다. 복사와 이동을 구분하는 제품 코드는 유지했다. 통합 후보의 원격 검사와 병합은 별도로 확인한다.

## 접수 정보

- [원 PR](https://github.com/edwardkim/rhwp/pull/10966) · @anthem82 · `task/10965-ctrl-drag-copy` · Closes [#10965](https://github.com/edwardkim/rhwp/issues/10965)
- 착수 시 일반 PR, 리뷰어 미지정, 단독 병합 가능. jangster77을 지정하고 검토했다.
- GitHub 접수 기준 `184c850965972c15de82a46ee42c17d6eea30fbf` · 원 head `9c51b3d02b886098fd2467ea43204b029f71adb7` · [원 PR 필수 검사 통과](https://github.com/edwardkim/rhwp/actions/runs/52101164022/job/161226912705)
- 통합 기준 `6bd5ec7e85958a73eb64086b8624e3a4d6e680b6` · 누적 순서 1번째 · 적용 [9c9059d7b2](https://github.com/edwardkim/rhwp/commit/9c9059d7b2f057e3fe3d95012fc4462159f00670) · Rust·WASM `f6c071c43d161d68b77876be982bd470f93eb013` · Studio `f6c071c43d161d68b77876be982bd470f93eb013`

## 변경과 검토 범위

수정 전에는 Mac에서도 보조 키를 누르고 표를 끌면 원래 문단의 표가 사라졌다. 이제 복사할 개체의 번호를 다시 부여하고 원본과 놓을 위치를 먼저 확인한다. 이동과 복사가 같은 줄 재배치 절차를 사용한다.

원 PR을 단독 적용해도 충돌이 없다. 원 PR 사이에 필수 선행 관계는 없고 같은 브리지와 편집 명령 목록을 공유한다. 번호순 누적 결과는 병합 시뮬레이션의 트리와 일치했다.

## 검증 입력과 결과

`rhwp-studio/e2e/inline-control-ctrl-drag-copy.test.mjs`

Mac Chrome에서 Cmd로 표와 그림을 복사한 뒤 일반 드래그로 이동하는지 확인했다. inline_control_copy의 같은 문단 앞뒤·본문과 칸 사이·자기 칸 안 복사·거절 시 원본 보존·HWP와 HWPX 재열기를 확인했다.

[편집기 검증](../assets/integration_10966_11004_20261228/browser/README.md) · [반복 저장](../assets/integration_10966_11004_20261228/roundtrip/README.md) · [보정 이유](../assets/integration_10966_11004_20261228/studio.md) · [로컬 검사](../assets/integration_10966_11004_20261228/local.md)

## 시각 증적과 남은 차이

편집 명령을 실행해야 차이가 나타나는 변경이다. 새로 만든 표의 상태와 실제 브라우저 입력을 판정 근거로 삼았다. 이 PR 자체에는 대조할 인쇄 TSV가 없다. [#11004의 조판 검증](../assets/integration_10966_11004_20261228/blank-pages/README.md)과 [#10994의 독립 인쇄 대조](../assets/integration_10966_11004_20261228/kli/README.md), [보호 문서 전쪽](../assets/integration_10966_11004_20261228/protected.tsv)에서 따로 검사했다.

글자처럼 취급하지 않는 개체의 복사는 포함하지 않는다. 원 PR의 Lint가 전체 이력을 받는 중 취소돼 집계가 실패했다. 동일 head의 Lint와 의존 검사 재실행이 통과했다. 공통 CI 개선은 [#10998 분석](../assets/integration_10966_11004_20261228/checkout.md)에 따로 기록했다.

## Merge 후 contributor PR comment 계획

병합 커밋과 통합 CI, 이 기록 및 브라우저 결과를 연결하고 보정이 필요했던 재현 조건과 수정 전후를 안내한다. 병합 후 관련 이슈 상태를 확인한다.
