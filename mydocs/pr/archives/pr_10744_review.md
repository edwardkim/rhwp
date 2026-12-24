# PR #10744 통합 리뷰 — HWPX·HWP 저장 속성 보존

## 최종 판정

**메인터너 보정 후 승인.** 원 PR [#10736](https://github.com/edwardkim/rhwp/pull/10736)의 최종 head `aee1a18a754dfc99d7a6b0f8f83cfa89c0719d2a`를 최신 devel `d8a585049085767c8d79f60940f26f9c210978ee`에 적용했다. [개별 리뷰](pr_10736_review.md)에는 두 실제 저장 반례와 수용 근거를 기록했다.

code head `97b15e9f81ba52353a83382ad39a004eeef60cb4`의 CI 성공 34개, skip 7개, 실패 0개, merge 상태 CLEAN. [CI](https://github.com/edwardkim/rhwp/actions/runs/51469809841) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/51469809698) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51469809975) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/51469809891) · [Proptest](https://github.com/edwardkim/rhwp/actions/runs/51469809955) · [Print receipt](https://github.com/edwardkim/rhwp/actions/runs/51469809706) · [최종 정책](https://github.com/edwardkim/rhwp/actions/runs/51474063092). [검사 영수증](../assets/issues-oldest-batch29-20261224/code-ci.json).

## 검증

- 수식 범주, OLE 종류·기준선·모니커·표시 방식, 캡션 줄 맞춤 속성 보존. 유효 XML boolean `true`와 HML의 명시적 NONE 수식 범주 손실을 실제 수정 전 회귀 실패로 확인하고 메인터너 보정했다.
- 공식 실물 7종·합성 1종의 원문과 한컴 HWP 속성 레코드 일치. Native/fresh WASM 편집·재저장 각각 64/64건, 이전 저장본 20/20건 보존.
- 기준 vs 후보 Native/fresh WASM의 18문서 각 367쪽 총 734쪽 SVG 바이트 동일. 보호문서 반복 검증 비해당.
- 최소 글꼴 Mac nextest 15,956건, 신규 원본 커밋 확인 뒤 코퍼스·보안 91건, 집중 회귀 36건, fmt·Native/WASM Clippy·workspace build/Clippy·suite/tier·font preflight 성공. 새 표본의 5개 baseline 행은 기존 devel과 동일한 검출 좌표·건수로 확인했다. [로컬 검증](../assets/issues-oldest-batch29-20261224/local-validation.json) · [공식 원본 출처](../assets/issues-oldest-batch29-20261224/official-source-receipts.json) · [전쪽 해시](../assets/issues-oldest-batch29-20261224/render-hash-comparison.json).
- 오래된 열린 이슈 74건 재검토. #10742 중복 근거로 종료, 남은 재현 경계와 별도 기여자 진행 상태 [접수 기록](../assets/issues-oldest-batch29-20261224/old-issues-review.md).

## 후속 처리

문서-only trailing head의 실제 fast-pass CI 및 mergeability를 확인한다. 병합 후 원 PR에 최종 검증·보정 근거를 리뷰로 전달하고 리뷰 요청을 정리해 종료한다. 기여자의 별도 저장소에 있는 문서 이슈 번호는 edwardkim/rhwp의 이슈 종료 대상으로 지정하지 않는다. `devel` 동기화, 원격·로컬 임시 브랜치 및 검토 산출물 정리를 수행한다.
