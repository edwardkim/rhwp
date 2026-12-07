# PR #9988 선 삽입 방향 검토

기여자는 ArcSolver, 연결 이슈는 #9979다. 원 커밋 `5d917f2fedd2ef2eb1ecf9c749b8eeccecc686b5`를 확인했다.
비교 기준은 `upstream/devel` `eada9623a7c011ce1b9070a5081d5bc412441023`이다.
검사와 기능 커밋을 `56d7e6b947`, `6d71b94fda` 순서로 적용했다.
최신 devel에 충돌 없이 적용됐다.

선 삽입 경로에서 드래그 방향을 실제 시작점과 끝점에 반영한다. 네 방향의 드래그와
HWP·HWPX 저장 후 두 번의 재열기를 검사했다. 오른쪽 아래에서 시작한 화살표의
최종 Native와 브라우저 WASM 출력은 한컴 2024 인쇄본 1쪽 대비 각각 100.00%다.

원 커밋의 Build & Test와 정책 검사가 통과했다.

[한컴 Print·Native·브라우저 대조와 입력 해시](../assets/arcsolver-20261207/README.md) · [원 PR](https://github.com/edwardkim/rhwp/pull/9988) · [연결 이슈](https://github.com/edwardkim/rhwp/issues/9979)

커밋에 보존한 입력과 기준 PDF는 실행 파일의 SHA-256과 대조했다.
전체 로컬 검사 결과와 정본 대비 기존 차이는 [공통 검증 기록](../assets/arcsolver-20261207/README.md#전체-회귀와-보호-문서-대조)에 연결한다.
