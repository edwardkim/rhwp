# PR #10633 리뷰 — 오래된 이슈 15차 및 원 PR 3건 통합

## 최종 판정

**메인터너 보정 후 수용 가능 — 전체 로컬 검증 및 최종 코드 head의 CI 통과.** 문서-only trailing head의 검증 후 병합한다.

## 접수 및 범위

- 통합 [#10633](https://github.com/edwardkim/rhwp/pull/10633), 실제 비교 기준 `2edbfad2c835dbf6c030ebbe1e11f17b02ae1e60`, 최초 제출 code head `22dc3bb925e5d5e9af9015b0857002588a6be9b7`, 보호 해시 보정 head `3dddf8edc0252e7fa9fa655925ec92ef537e4280`, 최종 렌더링 소스 `8397026e2cd8947b60c21fa40da54c5d38563b2d`.
- 최신 원격 기준 `5d51a5aed6f5a55f9de36717b80b8da9b15372bf`의 #10632 옛한글 검색·치환 변경과 현재 통합 후보의 변경 파일 교집합은 0개, 최종 병합 시뮬레이션 종료 0. 본인 열린 PR 조회 성공 결과 0건. 기존 검증 후보를 유지했다.
- 원 PR [#10621](pr_10621_review.md), [#10625](pr_10625_review.md)는 승인, [#10622](pr_10622_review.md)은 메인터너 보정 후 수용 가능. 각 문서에 원 head, 체리픽 커밋 및 비교 근거를 기록했다.
- #10323·#10498·#10425·#7857·#7992·#10612·#10613·#9389·#8021 해결, #8114는 유효 생성 API와 직렬화 결함을 개선하되 초과 크기 프레임 원본의 추가 검토를 위해 유지한다. 원 PR #10622가 해결한 #10577·#10580·#10582도 통합했다.

## 로컬 검증

[통합 분석과 증적](../assets/issues-oldest-batch15-20261222/README.md) · [최종 검증](../assets/issues-oldest-batch15-20261222/local-validation.json) · [한컴 인쇄 출처](../assets/issues-oldest-batch15-20261222/print-terminal-pairs.json).

- 공식 대조 Native·fresh WASM 각 247쪽, 최저 98.58%·98.62%, 98% 미만 0쪽. IP 통계 보고서 WASM 76쪽의 동일 환경 0.01%p 차이는 내장 JPEG 전체 RGB와 물리 위치가 동일함을 확인했다.
- 보호문서 24문서 48개 데이터셋 5,264행 하락·누락 0행, 농업직업교육 보고서 582쪽 양쪽 99.98% → 100.00%, 보호 기준 상향. [보호 통합 기록](../assets/issues-oldest-batch15-20261222/protected-validation.json).
- 최소 글꼴 환경의 최종 일반 회귀 15,793건 전부 통과, 기존 skip 43건. 신규·변경 sample 17건 보안 검사 및 SVG snapshot 통과. 초기 수식 소유·API 위임·필드 사전 오류 20건 보정 후 focused 60건 통과. 공용 CLI 교체 경합을 배제한 일반 회귀 전체 재실행에서 나머지 5건도 통과했다.
- Native Skia 라이브러리 2건 및 CI 대응 21개 그룹 220건, Studio 3,004건(기존 skip 2건), TypeScript·실제 E2E·형식·Native/WASM/workspace Clippy·doc test·release·workspace 빌드 모두 통과.
- [최종 라우팅과 래스터 동일성](../assets/issues-oldest-batch15-20261222/final-routing-identity.json)에서 기존 시험지 21쪽의 render tree가 devel과 동일하고, 보호문서의 실제 수식 포함 문서 4건 및 원 PR 주장 입력에서 최종 페이지 항목이 동일함을 확인했다.

## 코드 head GitHub Actions

최초 head의 [Lint](https://github.com/edwardkim/rhwp/actions/runs/50884177546/job/157063675298)에서 보호 기준 상향 뒤 공통 검사 SHA 두 곳의 갱신 누락이 검출됐다. 두 참조를 새 manifest 및 TSV 해시와 동기화하고 Python Visual Sweep 계약 검사 292건을 통과했다. Rust·WASM 및 시각 산출물은 동일하므로 최종 로컬 검증 근거를 재사용했다. `3dddf8edc0252e7fa9fa655925ec92ef537e4280`의 [CI](https://github.com/edwardkim/rhwp/actions/runs/50886012092) 가 성공했다. 성공 35개, 조건부 생략 7개, 실패·대기 0개, CLEAN/MERGEABLE. [Canvas](https://github.com/edwardkim/rhwp/actions/runs/50886011809) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50886011758) · [최종 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/50891698099) · [전체 결과](../assets/issues-oldest-batch15-20261222/code-ci.json).

## 후속처리

최종 병합 SHA의 증적 링크로 원 PR 3건의 검토 의견을 게시하고 리뷰 요청을 정리한 뒤 닫는다. 해결 이슈 12건의 실제 종료 및 검증 댓글, #8114의 개선 범위와 열린 상태를 확인한다. `post_merge.md`에 따라 devel 동기화 및 작업 전용 로컬·원격 브랜치와 산출물을 정리한다.
