# PR #9821 리뷰 — 그림과 떨어진 문구의 하이퍼링크 삽입

## 최종 판정

**승인.** 보완 커밋 `c8f3316647`에서 저장·재열기 후 주소·문구 수정과 경계 그림 옆 링크 제거가 통과했다. 최신 devel 병합 트리의 Native 집중 검사 20건과 제출 커밋의 필수 CI를 확인했다.

## 최초 판정
이 절은 최초 제출 커밋 `62894220ff`에 대한 판정이다. 보완 커밋의 결과는 아래 재검증 절에 기록했다.

**머지 보류.** 삽입과 저장은 통과했지만, 이번에 삽입을 허용한 링크를 다시 열었을 때 주소와 표시 문구를 수정할 수 없다. 링크 끝에 그림이 접한 경우 제거도 실패한다. 본문·표 셀에서 HWP와 HWPX로 저장하고 다시 연 뒤 같은 링크를 정상적으로 수정·제거하며 그림·기존 링크를 보존하는 근거가 필요하다.

## 접수 정보

- 원 PR은 turbobit의 [#9821](https://github.com/edwardkim/rhwp/pull/9821)이며 연결 이슈는 [#9762](https://github.com/edwardkim/rhwp/issues/9762)다. edwardkim 지정은 API에서 재확인했다.
- 메인테이너 일반 경로와 접수·로컬 검증·다수 PR 사전 분류 절차를 적용했다.
- 원 head `62894220fffdf23c5a90f79eecc21c05c116f783`, 기준 `a4837e45c2dc7b7455d46aaee3d66e6431ef298f`, 병합 트리 `b10ad4b4da279637ab40843ebca3f4f2e1238583`다. 병합 시뮬레이션과 공백 검사가 통과했다.

## 검증 결과

- Linux의 최소 글꼴 환경에서 원 PR의 Native 집중 테스트 3건이 모두 통과했다. 본문·표 셀에서 그림이 떨어져 있거나 링크 경계에 닿은 경우의 삽입, 그림 데이터와 글자 슬롯, HWP/HWPX 반복 저장, 범위 안에 그림이 있는 요청의 거절을 확인했다.
- 원 회귀가 생성하는 문서에 임시 진단을 추가했다. 제품 소스는 원 head를 사용했다. 본문·표 셀, 저장 형식 2종, 그림 조건 3종으로 12개 문서를 저장하고 다시 열었다. 각 동작은 동일 저장본을 새로 열어 독립 실행했다. 진단 소스는 실행 뒤 복원했다.

| 그림 조건 | 주소 변경 | 표시 문구 변경 | 링크 제거 |
| --- | --- | --- | --- |
| 없음 | 4/4 성공 | 4/4 성공 | 4/4 성공 |
| 링크에서 떨어짐 | 4/4 거절 | 4/4 거절 | 4/4 성공 |
| 링크 끝 경계 | 4/4 거절 | 4/4 거절 | 4/4 거절 |

- 기존 `devel`은 그림과 같은 문단에서 링크를 새로 삽입할 수 없다. 후보는 새 삽입을 허용한다. `update_hyperlink_command`와 `replace_hyperlink_text_native`는 여전히 `PicturePolicy::Reject`를 사용한다. 제거 경로는 그림이 접한 글자 좌표까지 링크 범위에 포함시킨다. Studio의 링크 대화상자도 이 수정·제거 경로를 호출한다.
- 회귀는 그림 슬롯과 저장 바이트 보존에 적용된다. 이번 보류 판정은 실제 편집 계약에서 확인한 것으로, 브라우저나 새 인쇄 증거로 판정한 결과가 아니다.
- 원 head의 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/47227481023)와 [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/47232040659)가 성공했다. [CodeQL](https://github.com/edwardkim/rhwp/runs/144695851558) 결과는 기준 분석 구성 3개 미수집에 따른 neutral이다.

## 기여자 보완 재검증

**기존 보류 사유를 해소했다.** [기여자 답변](https://github.com/edwardkim/rhwp/pull/9821#issuecomment-7402473919) 뒤 제출된 `c8f33166479dd14ae5eb07e2538e6c647958b8c5`에서 주소 수정·문구 변경·링크 제거가 저장 슬롯 순서로 그림의 링크 소속을 검사한다.

- 최신 `devel` `fd7107590e07303b267fcff5133d6af81ccc5bb3`의 병합 트리 `ee5d71c6d934c4f7dc2e1f8c1ce0c5a59407953e`에 충돌과 diff 공백 오류가 없다. 변경된 구현과 회귀 파일의 blob은 제출 head와 동일하다.
- 병합 소스에서 최소 글꼴 환경으로 Native 집중 검사 20건을 통과했다. 기존 진단의 편집 호출 36건을 동일하게 수행했으며, 이전에 거절된 20건이 모두 성공했다. 기여자의 회귀 7건에서 그림 위치·데이터와 기존 링크 보존, 링크 안에 실제로 그림이 들어가는 경우의 거절을 확인했다.
- 최신 devel에 반영된 [#9799](https://github.com/edwardkim/rhwp/pull/9799)의 링크 끝 입력·저장 회귀 12건도 통과했다. 진단 소스는 실행 뒤 제거했다.
- 해당 head의 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/47281920864) 및 [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/47292164876)가 통과했다. [CodeQL](https://github.com/edwardkim/rhwp/runs/144891937369)의 neutral 사유는 기준 분석 구성 3개 미수집이다.

## 병합과 후속 처리

- `fd7107590e` 이후 새 devel 커밋이 없는 시점에 병합 트리를 다시 계산했다. Native 검증 트리와 동일한 `ee5d71c6d934c4f7dc2e1f8c1ce0c5a59407953e`였다.
- edwardkim의 [승인 리뷰](https://github.com/edwardkim/rhwp/pull/9821#pullrequestreview-6189283464) 뒤 원 PR을 [`3db57cfd51`](https://github.com/edwardkim/rhwp/commit/3db57cfd519bcbbe017ce51af9a15c258d71ad44)로 일반 병합했다. 실제 병합 트리가 검증 트리와 일치한다.
- [실행 시간 메타데이터 갱신](https://github.com/edwardkim/rhwp/actions/runs/47338420243)이 성공했다. 연결 이슈 [#9762](https://github.com/edwardkim/rhwp/issues/9762)는 기록 반영 뒤 완료 여부를 확인한다.
