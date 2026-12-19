# PR #10533 리뷰 — 표 칸의 한글 클립보드 붙여넣기

## 최종 판정

**승인.** #7943의 커서·본문·칸 소유권 및 실행 취소 검증을 완료했다.

## 접수 및 통합

- 원 PR [#10533](https://github.com/edwardkim/rhwp/pull/10533), anthem82, head `cf05a06d81a27bcbdbb43ba7e1ee045b5ae37ad4`.
- 기존 통합 후보 `0824921eee`에 추가 체리픽 `103e18430d`. 4개 Studio 파일 변경, 충돌 없음. merge-tree 결과와 실제 트리가 일치한다.
- [원 이슈 #7943](https://github.com/edwardkim/rhwp/issues/7943)의 한글 문서 모델이 포함된 HTML 클립보드가 표 밖 본문으로 붙는 문제를 해결한다.

## 원인과 검증

칸 안에서 SnapshotCommand를 시작한 다음 `undefined`를 반환하면 빈 커서 위치가 만들어지고 이어지는 HTML 붙여넣기가 본문으로 향한다. 기여자의 수정은 스냅샷을 시작하기 전에 칸 여부를 검사해 기존 칸 HTML 경로에 진입한다.

같은 최종 WASM으로 수정 전후 실제 Chrome headless E2E를 실행했다.

| 확인 내용 | 수정 전 | 수정 후 |
| --- | --- | --- |
| 본문 | 가나다라가 들어감 | 기존 빈 문단 유지 |
| 대상 칸 | 빈 칸 | 가나다라 |
| 커서 | 본문 paragraph 0 | 원래 표·칸 path 및 offset 4 |
| 실행 취소 | 본문 보존 단언에서 실패 | 본문·칸 원상 복구 |
| E2E exit | 1 | 0 |

[실제 상태·실행 결과](../assets/integration_20261219_10519_10532/pr10533/validation.json) · [수정 전 화면](../assets/integration_20261219_10519_10532/pr10533/before-error.png).

원 이슈의 정리된 HTML 첨부는 문서 모델 주석이 제거되어 있다. 기여자가 추가한 모델 주석 포함 합성 ClipboardEvent로 해당 분기를 실제 재현했다. OS 클립보드에서 직접 복사한 경우와 중첩 표 경로의 별도 재현은 이번 검사 범위에 포함되지 않았다. 엔진의 문서 모델 칸 진입점 및 각주·미주 보존은 별도 기능 제안 범위다.

## 사전 검사 및 증거 재사용

변경은 `input-handler-keyboard.ts`의 붙여넣기 분기와 E2E, MANIFEST, package script에 한정된다. 기존 통합 후보의 Rust·WASM source 및 렌더러 경로가 동일하며, 재사용한 WASM SHA-256은 `eccfbaab2c89033c5212efc9ffbccd8e7f7ed1c636b3c3f70ebfe5d386973baa`다.

- 최종 Studio unit 2,988 pass, 0 fail, 2 skip.
- Studio 타입·production build 및 WASM binding 계약 5건 통과.
- 실제 E2E 수정 전 실패와 수정 후 성공.
- 같은 Rust·WASM 산출물의 완료한 최소 글꼴 회귀 및 보호문서 전쪽 실측 재사용. 조판 경로를 바꾸는 코드가 없다.

## 접수·적용 기록

[원 head와 체리픽 SHA 매핑](../assets/integration_20261219_10519_10532/cherry-pick-map.json). 리뷰어 jangster77로 지정한 뒤 동일 원 head를 적용했으며, 통합 전 merge-tree 충돌 없음과 실제 체리픽을 확인했다.

## 병합 후 처리

통합 PR의 실제 병합과 CI를 확인한 뒤 원 PR의 검토 코멘트·종료와 #7943 해결을 연결한다.
