# PR #10822 셀프 리뷰 — 보고서 하위 폴더의 월별 보관

## 최종 판정

**승인.** 11월까지의 작업별 폴더 340개를 보관하고 12월에 추가된 8개와 공용 폴더 2개를 남겼다.
파일 누락이나 새로 끊긴 링크는 없었다. [이슈 #10819](https://github.com/edwardkim/rhwp/issues/10819)의
요청 범위를 충족했다.

## 검토 범위와 근거

2026년 12월 25일 · [PR #10822](https://github.com/edwardkim/rhwp/pull/10822) · 작성자 및 셀프 리뷰 담당자 `edwardkim`

- 기준 `devel`은 `1426961dae8170a432b3dfe3b4db5450a903c392`, 제출 커밋은
  `2789a97b213750a24cabc6ec8e785d88f367414b`다. 충돌 없이 계산한 병합 트리
  `7a38e8a29696f0218caf90541e3eec5dc3b7263f`는 제출 트리와 같았다.
- [월별 보관 기준](../../manual/codex/docs_and_git_workflow.md#보고서의-작업별-폴더)과
  [선정 계획](../../plans/task_m100_10819_impl.md)을 대조했다. 보고서 파일 3,114개를 모두 보존했다.
  이동한 1,431개 중 1,373개는 원본과 바이트가 같고 나머지는 Markdown 55개와 생성기 3개의 경로 변경이다.
  중복·충돌은 없었다.
- [검증 기록](../../working/task_m100_10819_stage1.md)의 수식 문서 경로와 그림을 읽는 생성기의
  상대 경로를 확인했다. 수식 회귀 입력 HWPX 2개와 원본 그림은 동일하고, 새 경로에서 만든
  HWP·HWPX 9개도 기존 출력과 바이트가 같았다. 제품 조판·렌더링 경로와 테스트 기대값은 변경하지 않았다.
- Rust 집중 검사 19건을 두 번 통과했고 포맷, 기본·WASM·전체 대상 Clippy, 워크스페이스 빌드와
  테스트 구성 검사도 통과했다. 저장소 전체의 기존 링크 오류 753건 중 2건을 복구했다.
  별도 기본 링크·메타데이터 검사의 기존 오류 1건·100건은 기준과 출력이 같았다.

## 원격 검증과 남은 병합 조건

제출 커밋에서 [전체 CI](https://github.com/edwardkim/rhwp/actions/runs/51739947176),
[CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51739947052),
[Adapter](https://github.com/edwardkim/rhwp/actions/runs/51739946947),
[Proptest](https://github.com/edwardkim/rhwp/actions/runs/51739946945)와
[인쇄 영수증 검사](https://github.com/edwardkim/rhwp/actions/runs/51739946987)가 성공했다.
검사 31개가 성공했고 7개가 생략됐다. [최초 정책 실행](https://github.com/edwardkim/rhwp/actions/runs/51739942210)은
작업 시작 전에 종료됐으나 [후속 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/51743585554)가 같은 커밋에 성공을 게시했다.

검토 기록과 오늘할일만 추가한 최종 커밋의 검사와 최신 기준의 병합 가능 여부를 확인한 뒤 일반 병합한다.
병합 후 실행 시간 자료의 게시 결과와 실제 보관 위치를 확인하고 #10819에 결과를 남긴다.
