# PR #10642 리뷰 — 오래된 이슈 16차 및 원 PR 5건 통합

## 최종 판정

**메인터너 보정 후 승인.** 최종 로컬 검증과 code head의 전체 CI를 완료했다. 문서 trailing head의 필수 검사를 확인한 뒤 병합한다.

## 접수 및 범위

- 통합 [#10642](https://github.com/edwardkim/rhwp/pull/10642), 최신 비교 기준 `71722cf49610aae079d1627923949af8961f3d46`, 검증 code head `5edd33c55e5309f4a3a52e91fee2148d7418c4c4`, 제품 코드 `38543250c748cc4aaa5a243961418637cce1f11b`. 최종 테스트 입력 정정 `001e87c839` 이후 전체 회귀를 재실행했다.
- 원 PR [#10628](pr_10628_review.md)은 메인터너 보정 후 승인, [#10630](pr_10630_review.md), [#10631](pr_10631_review.md), [#10634](pr_10634_review.md), [#10635](pr_10635_review.md)는 승인. 각 원 head, 체리픽 커밋, 실제 원본의 편집·변환·반복 재저장 증적은 개별 문서에 기록했다.
- 해결 이슈 #9094·#9275·#9312·#9320·#9356·#9357·#9382·#9387·#10507·#10544. 기존 기준으로 해결이 확인된 #9358과 #9321은 별도 증거 댓글과 close를 완료했다.
- 최신 devel 병합 시뮬레이션 종료 0, 본인 열린 PR 조회 결과 0건. 제출 및 code CI 완료 시점의 devel SHA가 동일했다.

## 로컬 검증

[통합 분석과 원본·PDF·시각 증적](../assets/issues-oldest-batch16-20261222/README.md) · [최종 검증](../assets/issues-oldest-batch16-20261222/local-validation.json).

- 독립 공식 한컴 2020 PDF 직접 비교 17개 입력, Native·fresh WASM 각각 110쪽 최저 98.49%·98.02%, 98% 미만 0쪽. #10544 실제 문제 2쪽 양쪽 100.00%.
- 보호문서 전체 24종, 양쪽 5,264쪽 공식 기준 하락·누락·상승 0쪽. sample10 1쪽 연결 그림 3개를 공급해 99.96%를 확인했다. 운문산 21쪽 및 단축키 7쪽은 기존 기준과 최종 후보의 양쪽 PNG가 동일하다.
- 전체 일반 회귀 15,821건 통과(기존 skip 43건), 신규·변경 sample 15개 보안 검사, Native Skia 라이브러리 57건과 CI 동일 21그룹 220건, 공개 기여자 8개 검사, Studio TypeScript 및 JS 3,004건(기존 skip 2건), fmt·Native/WASM/workspace Clippy·release 빌드 및 라이브러리·doc test·workspace 빌드·suite/unit tier 검사 성공.
- 실제 원 PR Native 34단계, 반복 편집·재저장 18단계 및 fresh WASM 원본 8종의 16개 저장 경계, 구역 나누기 6조건·HWP/HWPX 재열기 24건 확인. 독립 한컴 쪽수 원장 16종 추가.

## 코드 head GitHub Actions

`5edd33c55e5309f4a3a52e91fee2148d7418c4c4`의 [CI](https://github.com/edwardkim/rhwp/actions/runs/50937674247), [Canvas Render Diff](https://github.com/edwardkim/rhwp/actions/runs/50937673952), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50937674037), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/50937674165), [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/50937674109), [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/50937673990)가 성공했다. 초기 advisory controller의 job 없는 startup_failure 이후 [최종 policy 감사](https://github.com/edwardkim/rhwp/actions/runs/50941676758)가 성공하고 정확한 code head에 SUCCESS를 발행했다. 성공 34개, 생략 7개, 실패·대기 0개, CLEAN/MERGEABLE. [전체 CI 기록](../assets/issues-oldest-batch16-20261222/code-ci.json).

## 후속처리

최종 병합 SHA의 증적 링크로 해결 이슈 10건의 완료 댓글과 종료, 원 PR 5건의 기여자 검토 의견 게시·리뷰 요청 정리·종료를 확인한다. `post_merge.md`에 따라 devel 동기화와 검토 전용 브랜치·산출물 정리를 진행한다.
