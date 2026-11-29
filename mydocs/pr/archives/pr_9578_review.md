# PR #9578 리뷰 · Studio 메모 이동과 인쇄 통합

## 최종 판정

**승인.** postmelee 님의 메모 PR 다섯 건을 원 작성자와 커밋 이력을 보존해 통합할 수 있다. 원격 병합은 기록을 포함한 최신 head의 필수 검사 통과 뒤에 진행한다.

## 접수와 변경 범위

- [통합 PR #9578](https://github.com/edwardkim/rhwp/pull/9578) · 검토 기준 devel 706594826f318f736773b691828fdf5d11a547b4 · 검증 커밋 e9b5f2c09634036289c222554324bfa42edc9e4f.
- 메인터너 대량 PR 검토 경로를 적용했다. 각 원 PR에 edwardkim을 지정했고 통합 PR은 셀프 리뷰로 검토했다.
- Studio의 메모 이동·여백 카드·댓글 편집·단어 범위·인쇄 옵션이 변경됐다. 공통 조판 엔진 소스는 동일하고 인쇄는 선택한 메모의 여백 합성 경로를 검증했다.

| 원 PR | 정확한 head | 기준 브랜치 |
| --- | --- | --- |
| [#9328](https://github.com/edwardkim/rhwp/pull/9328) | 0234e44f3b00bdf8fdff645cb52d0d0f827bf109 | devel |
| [#9329](https://github.com/edwardkim/rhwp/pull/9329) | 7f44464b435a611d7dea66ac35364ab45b49b4a6 | task/9260-memo-navigation |
| [#9330](https://github.com/edwardkim/rhwp/pull/9330) | 873c1ffd6a72c8439e9274ecd553f12221e01740 | task/9261-memo-margin |
| [#9331](https://github.com/edwardkim/rhwp/pull/9331) | 32923961a699feca1a5190709713db96dc259a69 | task/9262-memo-replies |
| [#9336](https://github.com/edwardkim/rhwp/pull/9336) | e8e88e875c569f12679953f5a4081a4bc892c0a6 | task/9259-memo-word-range |

## 검증

- 최신 devel과의 병합 시뮬레이션에서 각 원 head를 보존하고 문서 링크와 Git diff를 검사했다.
- 새 최적화 WASM에서 Studio 2,841개가 통과했고 2개는 실행 제외됐다. TypeScript와 배포용 빌드가 성공했다.
- 실제 Chrome에서 본문과 표 셀의 메모 위치 이동, 좁은 화면의 여백 표시, 댓글과 실행 취소, HWP·HWPX 각 두 차례 저장 및 재열기를 통과했다.
- 실제 PDF 생성까지 포함한 인쇄 브라우저 검증의 assertion 142개가 통과했다. PDF의 쪽수, 검색 텍스트, 안내선과 메모 이어쓰기를 확인했다.
- 정확한 제출 head의 제품 검사와 CI 정책이 성공했다. [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46208071001/job/141183161501) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46210593626).

## 병합 후 확인

원 PR 다섯 건의 반영 상태와 관련 이슈 #9259·#9260·#9261·#9262·#9333의 종료 여부를 확인한다. 감사 댓글에는 통합 PR, 병합 SHA, 각 기능의 검증 범위를 기록한다.

## 병합 확인

최종 기록 커밋 1f35e4870c0a3827543437e7e33b5bddd1270c40의 필수 CI와 정책 검사 성공 뒤 일반 병합했다. 병합 커밋 b5fc423a884b1d7ce249c1f26e22e2f268b8d0c7의 소스가 로컬 병합 시뮬레이션 트리와 같고 원 PR 다섯 건의 커밋을 모두 포함함을 확인했다. [최종 Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46210724141/job/141183832878) · [최종 CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/46210813494) · [셀프 리뷰](https://github.com/edwardkim/rhwp/pull/9578#pullrequestreview-6100887471).

## 원 PR과 이슈 완료 결과

원 PR #9328은 GitHub에서 병합 처리됐다. #9329·#9330·#9331·#9336은 각각 통합 결과를 댓글로 연결해 완료 종료했다. 이슈 #9259·#9260·#9261·#9262·#9333은 모두 완료 상태와 확인 댓글을 검증했다.

- [원 PR #9328 완료 댓글](https://github.com/edwardkim/rhwp/pull/9328#issuecomment-7248764248)
- [원 PR #9329 완료 댓글](https://github.com/edwardkim/rhwp/pull/9329#issuecomment-7248764884)
- [원 PR #9330 완료 댓글](https://github.com/edwardkim/rhwp/pull/9330#issuecomment-7248765835)
- [원 PR #9331 완료 댓글](https://github.com/edwardkim/rhwp/pull/9331#issuecomment-7248766852)
- [원 PR #9336 완료 댓글](https://github.com/edwardkim/rhwp/pull/9336#issuecomment-7248767972)
