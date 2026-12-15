# PR #10377 리뷰 — 수동 회귀와 태그 WASM 빌드 준비 시간 단축

## 최종 판정

**승인.** 작업지시자 승인 후 [작성자 자체 검토](https://github.com/edwardkim/rhwp/pull/10377#pullrequestreview-6356628248)와 전체 검사를 마치고 2026-12-16에 일반 권한으로 병합했다. 별도 리뷰 요청과 미해결 보류 의견은 없었다.

| 항목 | 검토 기록 |
| --- | --- |
| 대상 | [#10377](https://github.com/edwardkim/rhwp/pull/10377) · postmelee → devel · 2개 파일, +29 / −10 |
| 코드 | `09aa1f27a48a9b184c2d757194a333e2045930e6` · 기준 `6562ddba4ab748c80c7d7db1e5b7e874a723b653` |
| 병합 | [5460617ab1779c2fa58b4a752a03b95dc7062c4c](https://github.com/edwardkim/rhwp/commit/5460617ab1779c2fa58b4a752a03b95dc7062c4c) · 검토 당시 CLEAN · 시뮬레이션 트리 `9abc24a54ae2` 일치 |

## 변경과 검증

[수동 회귀의 시간 초과](https://github.com/edwardkim/rhwp/actions/runs/49334378216/job/151812026202)를 계기로 `wasm-build`에서 검토 증적 폴더 `mydocs/pr/assets/`를 체크아웃에서 제외하고 Android와 .NET의 강제 삭제를 생략했다. 시간제한은 30분에서 35분으로 늘려 러너 편차를 수용했다. 수동·태그 조건, Rust 버전, 최적화 명령, 캐시와 업로드 파일의 경로·보관 기간을 확인했다. 일반 PR의 프런트엔드 작업은 이 변경의 적용 대상에서 제외된다.

[포크 최종 대조](https://github.com/postmelee/rhwp/actions/runs/49582048181)에서 같은 CPU 모델과 캐시 미적중 조건으로 실행했다. 체크아웃은 237초에서 94초로 줄었고 정리 127초를 생략했다. WASM 빌드는 1,141초에서 1,175초로 늘었지만 전체는 1,527초에서 1,292초로 235초 줄었다. 후보 빌드 직후 여유 공간은 79GiB였다. 양쪽 ZIP의 무결성, 파일 7개의 이름과 SHA-256 일치, WASM 유효성을 검증했다. 실제 릴리스 태그는 생성하지 않았다.

로컬 검사 세 묶음(370건, 229건, 420건)과 actionlint를 통과했다. [전체 CI](https://github.com/edwardkim/rhwp/actions/runs/49588110857/job/152721419646)와 [최종 정책 검사](https://github.com/edwardkim/rhwp/actions/runs/49594770003)를 확인했다. 최초 정책 컨트롤러의 시작 실패 후 후속 정책 판정이 성공했다. PR 검사 31건 성공, 6건 조건부 생략이다.

제품·조판·렌더링 규칙, 편집·저장 경로와 검증 입력은 바뀌지 않았다. 패키지 빌드 자체를 비교했으므로 문서별 HWP/HWPX/PDF나 페이지별 시각 TSV를 새로 만들지 않았다. 빌드 입력 경로와 러너 여유 공간의 변화는 [#9911](https://github.com/edwardkim/rhwp/issues/9911)에서 관측한다.

[실행 시간 자료 게시](https://github.com/edwardkim/rhwp/actions/runs/49603354316/job/152752410640)의 원본 병합 SHA가 일치했고 `published=true`였다. [자료 커밋 702ebe61364e157d27d3267308d2279f9b4e8914](https://github.com/edwardkim/rhwp/commit/702ebe61364e157d27d3267308d2279f9b4e8914)에 반영됐다.
