# 로컬 리뷰 검증 준비 개선 1단계

Issue #9918 · 연관 #9919 · [구현 계획](../plans/task_m100_9918_impl.md)

## 구현

- [검토 대기열과 SHA 검사](../../scripts/review_guard.py)에서 공용 target의 실제 경로별로
  명령 전체에 OS 잠금을 건다. 작업 사본이 달라도 같은 경로를 쓰면 차례를 기다린다.
  이미 준비한 기준판은 별도 검증 뒤 바로 사용하고, 대기 중 새로 완성된 기준판도 다시 찾는다.
- [기준판](../../scripts/review_base_tools.py)은 빌드 조건·원본 의존 파일 기록·도구·산출물과
  선택한 probe를 검증한다. 새 검토명에는 검증한 파일만 독립 복사한다. 브라우저 소비 기록은
  새로 얻는다. [통합 모듈 실행](../../scripts/run-rust-test.mjs)은 같은 묶음에서 suite와 CLI
  준비를 공유한다. 개별 모듈의 Cargo 명령과 필터는 유지한다.
- [격리 사전 검사](../../scripts/review_font_preflight.py)는 기존 합성 검사 전에 저장소 fixture,
  임시 폴더 두 곳의 TTF·OTF 생성·읽기·삭제를 확인한다.
- [계측](../../scripts/review_nextest.py)은 고정한 SHA 검사를 완료할 때까지 성공을 확정하지 않는다.
  원 PR 전체·devel은 한 번의 원격 조회로 대조한다. 시작 직전과 성공 직후에 확인한다.

## 검증

기준 `7acbe9e8bfa7`에서 분기했다. [로컬 절차](../manual/pr_review/local_validation.md)에
새 실행 예시와 직접 실행한 외부 작업의 한계를 기록했다. Rust 제품 코드, CI 정의·판정,
최소 글꼴 격리 및 정본 검증 범위에는 변경이 없다.

- Python 리뷰 검사 52건, Node suite·CLI·Skia 검사 33건과 시각 판정 검사 13건 통과.
  검토 중 원 PR 변경, 대기 중 기준판 도착, 빌드 조건 변경, 변조, probe 실패, 0건과 CLI 교체를 포함한다.
- macOS 격리 프로세스에서 CoreText 236→180개 글꼴 가족, 시스템 정보 464→237개 파일.
  사용자 경로 0개, 개인 글꼴 차단, 저장소 fixture 8개 읽기, Fontconfig 기본 파일 5개를 확인했다.
  Apple SD 산돌고딕 Neo의 실제 파일 SHA-256과 ‘한글’ 두 글리프가 격리 전후 같았다.
- CI의 release-test 단계에서 통합 모듈 21개를 추출했다. 구현 커밋을 고정한 뒤 이전 절차와
  새 절차의 동일 입력 비교, 전체 회귀와 lint 결과를 최종 보고서에 기록한다.
