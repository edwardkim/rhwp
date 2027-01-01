# #9911 프런트엔드 release WASM과 Archive B 빌드 비용 개선

작업 브랜치는 `task/9911-release-archive`이다. [PR #11331](https://github.com/edwardkim/rhwp/pull/11331)의
[프런트엔드](https://github.com/edwardkim/rhwp/actions/runs/53150349507/job/164588034893)는 최적화 빌드에
16분 38초를 썼다. 이 중 Cargo가 14분 36초를 차지했다. [Archive B](https://github.com/edwardkim/rhwp/actions/runs/53150349507/job/164588074146)는
빌드 단계 11분 31초 뒤 CLI만 51초 더 빌드하고 2,672건을 406.919초에 실행했다.

- [개발 환경 가이드](../manual/dev_environment_guide.md)에 따라 표준 회귀용 WASM의 rhwp 패키지에만
  코드 생성 분할 16개를 적용한다. 의존성·Native·배포 설정, release 최적화·LTO·crate 유형·wasm-opt를
  유지한다. 생산·소비 시 입력 키와 빌드 기록에서 분할 설정을 대조한다.
- Archive B의 release-test에서 같은 대상 목록과 CLI를 한 빌드 그래프에 배치한다.
  기존 nextest list와 CLI 검증, 실행 건수 대조, 시간 자료 수집 및 보호 검사를 유지한다.
- 로컬에서 실제 래퍼와 워크플로 셸의 인수·실패 전파 및 캐시 검증을 확인한다. GitHub Actions에서
  체크아웃과 빌드·실행, 전체 경과 시간을 나누고 검사 이름·결과와 브라우저의 산출물 사용을 대조한다.
  검증 누락이나 회귀가 있으면 통합을 보류하고 해당 최적화를 되돌린다.
