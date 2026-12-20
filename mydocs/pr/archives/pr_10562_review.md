# PR #10562 검토 — 오래된 이슈 제10차 및 외부 기여 3건

## 최종 판정

**승인 — 이슈 10건과 원 PR 3건의 로컬 검증 및 코드 CI 완료.** 문서 trailing head의 필수 CI와 병합 상태는 이후 확인한다.

[통합 PR #10562](https://github.com/edwardkim/rhwp/pull/10562), self-review `jangster77`, 제품 코드 `b3a648b64b8b420895b372195a5fee0f9521d779`, 제출 head `8092309ef166af31fa236d9a3e33faac74e08e64`, 검증 base `4c2b23ac86c12319856a49f3b2d947d5c48c139b`. PR 생성 당시 최신 `devel` `57f2b9bf85a6e115b4cead057776c68af639f8cd`와의 병합 시뮬레이션은 충돌 없음. 이후 #10563의 문서 기록만 변경되어 검증한 코드 head를 유지했다.

## 개선 항목 및 원 PR

#9431, #9432, #9433, #9439, #9485, #9566, #9570, #9576, #9615, #9622 및 #10558의 관련 #10551. #9430은 선행 devel에서 해결 확인 후 종료했다. [개별 원인·회귀·시각 검증](../assets/issues-oldest-batch10-20261220/README.md).

| 원 PR | 검토 결과 |
| --- | --- |
| [#10557](pr_10557_review.md) | 메인터너 보정 후 수용 가능. 최신 원 head의 저장 행 폭 조건과 통합 후보 동작 일치, 초기 원 head 동일 Mac WASM 두 쪽 픽셀 동일. |
| [#10558](pr_10558_review.md) | 승인. Native 99.39%, WASM 99.50%로 원 PR 측정값 이상 및 98% 이상. |
| [#10560](pr_10560_review.md) | 승인. 최초 기여자, 기본 기능 웹 글꼴 지원 유지 및 기능 제외 의존성 확인. |

## 검증

- 최소 글꼴 전체 회귀 15,667건 통과/실패 0/43 skipped, Native Skia 4,257건 통과, 기능별 Clippy·workspace build·doc test 통과. [검증표](../assets/issues-oldest-batch10-20261220/README.md).
- 정본 보호 Native와 fresh WASM 24종씩 2,632쪽, 전체 5,264쪽 하락 0쪽.
- #9431 99.50/99.51%, #9432 100.00/100.00%, #9439 각 54쪽 최저 98.48/99.73%, #9622 두 삭제 방식 각각 전쪽 100.00%, #9570 원본 20쪽 최저 98.68/98.69%, 주장 14쪽 양쪽 100.00%.
- #9566 편집 후 두 번 저장/열기의 전체 render tree와 SVG 동일. 미편집 원본 2쪽의 기존 Print 97.73%는 devel과 후보 PNG가 픽셀까지 동일하다. 한컴 Print 서버가 HWP 스크립트를 안전 비활성화한 표식을 반환한 비교는 실제 인쇄 근거와 스크립트 무변경 검토를 [별도 기록](../assets/issues-oldest-batch10-20261220/print-provenance.json)하고 공개 oracle의 등록 검증 상태와 혼동하지 않는다.
- 코드 CI 40개 상태 중 성공 34/생략 6/실패 0. [CI](https://github.com/edwardkim/rhwp/actions/runs/50608709005), [Canvas](https://github.com/edwardkim/rhwp/actions/runs/50608708853), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50608708910), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/50608708946), [Adapter](https://github.com/edwardkim/rhwp/actions/runs/50608708913), [정책 감사](https://github.com/edwardkim/rhwp/actions/runs/50611594408). 최초 Controller pull_request_target은 작업 생성 없이 startup_failure였으나 exact head의 workflow_run 자동 감사가 성공 상태를 게시했다. [CI 증거](../assets/issues-oldest-batch10-20261220/code-ci.json).

후행 문서 CI와 병합 후에는 원 PR 3건의 증거 리뷰·reviewer 정리·close, 관련 이슈 11건의 완료 댓글·종료, devel 동기화와 승인된 정리를 수행한다.
