# PR #10652 검토 — #10644·#10646 및 오래된 이슈 #10179·#9172 개선

## 최종 판정

**승인**. 제품 head `feca6c963f0bfa02454faf98923f0670f7822268`에서 개별 주장, 전체 쪽 시각 대조, 저장·재열기, 보호 문서 및 회귀를 확인했다. 병합 전 최신 trailing head의 필수 검사와 mergeability를 확인한다. 사용자 자동 승인 범위에 따른 통합과 후속 처리다.

## 변경과 검토 범위

- 원 PR #10644, [개별 검토](pr_10644_review.md). 비표준 HWPX 접두어 저장의 기존 호환을 메인터너 보정 `318ed24cc2fbb8836d1c43ab67ca82a4e083bc75`로 보완했다.
- 원 PR #10646, [개별 검토](pr_10646_review.md). 실제 5개 문서에서 문단 편집 후 전체 폭 조회 1→0 및 저장 SHA 동일을 검증했다.
- #10179, 264→263쪽 과업지시서 조판, 표 frame·반복 제목 및 굵은 글자 전진 개선. Native·fresh WASM 각각 263쪽 최소 98.58%/98.62%, 98% 미만 0쪽.
- #9172, 실제 한컴 2020 꼬리말 CF_HTML 양쪽·짝수·홀수 변환 보존. Chrome Studio 실제 붙여넣기, HWP·HWPX 각각 두 차례 저장·재열기 검증 및 Native·fresh WASM 12쪽 모두 100.00%.
- #10537 기존 해결 확인 후 종료, #8699 공개 합성 재현에서 기존 해결 확인.

기준 `c89c19eca75fbce342af8e1dc09292ddfe863c9c`. [개별 분석과 증적](../assets/issues-oldest-batch18-20261222/README.md).

## 검증

- 최종 최소 글꼴 Nextest 15,843건 통과, 43건 생략, 실패 0. Native Skia CI 대응 21개 모듈 및 lib 4,037건 통과. 모든 Rust lint, workspace build, fmt와 suite policy 통과.
- 보호 문서 Native·fresh WASM 각 24종·2,632쪽 공식값 하락·상승 0. `sample10` 첫 실행의 외부 연결 그림 누락은 세 원본 공급으로 해소하고 1쪽 99.96% 재확인.
- Studio 전체 단위 3,009건 통과·2건 생략, 실제 Chrome 신규 꼬리말 E2E와 문단 재구조화 E2E 15건 통과. 새 WASM 로컬 대체 빌드 및 Studio build 통과.
- [최종 로컬 검증](../assets/issues-oldest-batch18-20261222/local-validation.json) · [공동 Native](../assets/issues-oldest-batch18-20261222/protected-native-validation.json) · [공동 WASM](../assets/issues-oldest-batch18-20261222/protected-wasm-validation.json).

## GitHub CI

코드 head의 [CI](https://github.com/edwardkim/rhwp/actions/runs/51003585581), [Canvas Render Diff](https://github.com/edwardkim/rhwp/actions/runs/51003585378), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51003585470), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/51003585489), [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/51003585466), [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/51003585293) 모두 성공. 초기 job 없는 controller startup_failure 이후 [최종 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/51008525877)가 정확한 head에 SUCCESS 발행. 성공 34개, 생략 7개, 실패·대기 0개, CLEAN. [CI 기록](../assets/issues-oldest-batch18-20261222/code-ci.json).

## 병합 후 조치

#10636·#10645·#10179·#9172 해결 근거 및 증적 댓글 게시 후 종료, #8699 현행 재현 결과 게시 후 종료. 원 PR #10644·#10646 기여자에게 최종 검토와 증적을 게시하고 reviewer 요청 정리 및 종료. 병합 SHA의 nextest duration 게시 결과를 확인하고 최종 devel 동기화 및 검토 브랜치·output 정리를 수행한다.
