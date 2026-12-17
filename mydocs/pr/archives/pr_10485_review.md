# PR #10485 검토 — 공동 앵커 부동 표의 분할 및 후속 본문 복원

## 최종 판정

**승인**

- [#6870](https://github.com/edwardkim/rhwp/issues/6870)의 제보 공개 원본 HWPX를 독립 데스크톱 한컴 2020 Hancom PDF Print로 비교했다. 기준 `b92932c176d99ec3f2d7e8f441d19b2c7fca0354`, code head `871730304499a7afc9fe0dbf20daeaa1586d89b9`.
- 앞 자리차지 표와 뒤 어울림 표의 공동 원점, 시작 조각 예산과 실제 표 경계, 뒤 글줄을 마지막 조각에만 배정하도록 복원했다. 셀 내 체크 양식의 실제 줄 폭과 내용 컷·물리 행 상자도 보정했다. 기준 4쪽을 실제 Print 3쪽으로 복원하고 Native/fresh WASM 1·2·3쪽 100.00% / 99.94% / 99.97%를 확인했다. 한컴 재저장 HWP도 최소 99.94%. 기존 4건 overlap·4건 text-overlap 해소, 새 이상 신호 0건.
- 독립 Print 괘선 및 실제 글줄 기준선을 검증하는 96 DPI ±2px 고정형 회귀 통과. 공개 원본의 인쇄 영수증과 독립 쪽수 원장 등록을 포함했다.
- 최소 글꼴 전체 nextest 15,449 PASS, 0 FAIL, 46 skip. Native Skia 라이브러리와 CI 지정 21모듈 4,257 PASS, 0 FAIL, 12 ignored. fmt, Native/WASM Clippy, workspace build/Clippy, suite manifest, 링크 등 통과. 신규 원본 명시 보안 코퍼스 6 PASS.
- 24종 보호문서 5,264쪽의 Native/fresh WASM 공식 두 자리 표시값 및 TSV SHA-256 전체 동일. 공개 웹폰트 기여자 공통 검증 8/8 통과. 편람 HWP/HWPX 양쪽 backend 전쪽 포함.
- #10483 병합 후 무충돌 리베이스 및 제품·입력 트리 동일 확인. 리베이스 전후 추가 변경은 #10483 검토 문서와 오늘할일 두 파일이었다. 기준 4쪽과 후보 3쪽의 점수, 페이지별 raw/review/overlay, 실제 재저장 해시를 [증적](../assets/issue6870/README.md)에 연결했다. [전체 검증](../assets/issue6870/validation.json) · [보호문서](../assets/issue6870/protected/comparison.json) · [보고서](../../report/task_m100_6870_report.md).

## GitHub CI

[CI](https://github.com/edwardkim/rhwp/actions/runs/50165293222), [Canvas visual diff](https://github.com/edwardkim/rhwp/actions/runs/50165293077), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50165293023), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/50165293207), [Print receipts](https://github.com/edwardkim/rhwp/actions/runs/50165292959), [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50170726650) 모두 성공. 최종 code head의 MERGEABLE / CLEAN 상태를 확인했다.

CI 실행 정의·정책 변경이 없어 검토 문서와 오늘할일을 원 PR의 trailing commit에 반영한다. 최종 head 검사 완료 후 병합하고 #6870을 종료한다.
