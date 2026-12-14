# PR #10278 검토 — 미주 단 재생의 이어 하기 판정

## 최종 판정

**승인**

초기 개별 병합본에서 10개 검사 모두 통과했다. 통합 검증에 포함했으며 이 PR의 소스는 그대로 유지했다. [두 PR의 검증 결과](../assets/turbobit-10268-10278/README.md)를 함께 확인한다.

## 접수 정보

- [#10278](https://github.com/edwardkim/rhwp/pull/10278) · turbobit · Open · devel 대상 · 리뷰어 edwardkim 지정 확인
- [#10177](https://github.com/edwardkim/rhwp/issues/10177) 성능 개선의 후속이다. 이슈 전체를 종료하지 않는다.
- 원 커밋 `bac19fa6bf4f16efed85d259e4623fe7ff45e528`의 [필수 검사](https://github.com/edwardkim/rhwp/actions/runs/49105388969/job/151068317075)가 성공했다. GitHub에서 병합 충돌은 없었다. 원 PR에는 자동 CI 요약이 게시돼 있었고 승인 리뷰는 없었다.
- 최초 기준 `4c254ee93fe4cd28c96742464eab5288fca3aaaa`에 이 PR만 합친 트리는 `2945f3c899dfad3b3e8570d17ff23111492f2a5f`이다. 두 원 커밋을 순서대로 병합해 보존했다.
- 제품 검증 커밋은 `85112ea2ed33786438d1e248cacc5432ab93e9ba`, 검사와 실측 주석까지 포함한 커밋은 `5f358fd4f0e79ad2f0a15bbe9ebb889024c89ba2`다. 최신 기준 `ea761a992105d61f8c4f0fd513a65d6666f5dff2`를 합친 `6fdd8ce2a1fc4293b121f5ca2cc6f0ee6826dac4`에서 다시 확인했다. 원격 통합 PR은 이 검토와 별도로 새 커밋의 CI와 셀프 리뷰를 거친다.

## 변경과 검증 범위

[재생 상태 비교](../../../src/renderer/typeset/notes/endnotes/replay_resume.rs)의 `Kept::continues_into`가 저장한 항목 위치·입력·소유자와 다음 입력·소유자를 `Kept::verdict`에 전달한다. 항목 길이, 설정, 앞부분, 읽은 문단의 전역 번호·판, 미주 소유자, 표 측정 판단의 순서를 유지했다. 단의 시작 높이와 구역은 [실제 호출부](../../../src/renderer/typeset/notes/endnotes/stored_ink_fit.inc.rs)가 설정에 넣는다. 이 PR은 실제 배치·측정·이월 계산과 상태 저장 시점을 바꾸지 않는다.

[판정 검사](../../../tests/cases/issue_10177_extent_resume_verdict.rs)에서 같은 입력과 읽은 범위 밖의 교체는 허용한다. 읽은 범위 안의 전역 번호만 바뀐 경우, 판만 바뀐 경우, 판이 없는 경우, 소유자가 달라진 경우, 문단 밖의 입력이 달라진 경우, 항목 교체·부족은 거절한다. 이 8개 동작 검사와 시작 높이·구역의 전달 및 구역별 초기화를 확인하는 2개 소스 검사가 독립 병합본과 통합 후보에서 통과했다.

## 검사 전용 Rust 진입점

`ExtentReplayProbe`와 `extent_replay_verdict`는 `#[doc(hidden)]`이지만 외부 Rust 코드에서 실제로 호출할 수 있다. 외부 소비 코드의 컴파일로 확인했다. 이 표기는 문서 노출을 제어하며 접근 권한에 영향을 주지 않는다. 저장소의 [표 배치 검사](../../../src/renderer/layout/table_layout.rs)와 [PDF 검사](../../../src/renderer/pdf.rs)에도 숨긴 진입점이 있다.

전역 문단 번호와 판 중 하나만 달라진 경우는 실제 문서 편집으로 분리하기 어렵다. 테스트에서 일반 조판과 같은 `ReplayInputs::of_extent`와 `Kept::verdict`를 직접 거치는 이점을 고려해 검사 전용으로 유지할 것을 권한다. 정상 범위의 항목과 정렬된 슬롯을 사용하는 내부 검증 목적에 한정한다. 안정된 편집 API로 안내하지 않는다. 실제 문서의 결과는 별도로 전쪽 SVG·편집·반복 저장으로 대조했다.

## 수용 범위

목표 318행과 보호 5,264행에서 최신 devel의 같은 쪽과 측정값·출력 PNG가 모두 같았다. 목표 98% 미달 28행과 보호 하한 미달 457행, 농업직업교육 보고서 한 종의 진단용 대체 글꼴 조건은 이 통합에 한해 수용했다. 2022년 9월 교육 HWPX의 7개 쪽은 두 렌더러 모두 90% 미만이다. 20쪽의 23번·27번 위치 차이가 남는다. 기존 조판 문제를 해결한 것으로 처리하지 않으며 정본과 글꼴 허용 목록은 유지한다.

## Merge 후 contributor PR comment 계획

지정 리뷰어가 기여에 감사하고 원 head와 통합 PR, 실제 병합 SHA와 포함 여부, 해당 CI 결과, [공동 검증 기록](../assets/turbobit-10268-10278/README.md)을 연결한다. 같은 판정 함수를 사용하는 숨긴 검사 진입점을 이번에 유지한다고 답한다. 테스트 10건의 의미와 추가한 10월 교육 문서의 7개 짧은 용지 변형에서 Native와 브라우저를 대조한 결과를 알린다. 원 기여에 별도 코드 보정이 없었음을 적는다. 미주 성능 관련 [상위 이슈](https://github.com/edwardkim/rhwp/issues/10177)는 계속 열어 둔다.

[Visual Sweep 판독 방법](../../manual/verification/visual_sweep_guide.md#github-merge-comment)과 함께 같은 입력의 [전체 측정값](../assets/turbobit-10268-10278/targets.tsv)과 [그림별 보조값](../assets/turbobit-10268-10278/panels.tsv)을 제공한다. 아래 쪽의 양쪽 출력을 병합 커밋의 그림으로 첨부한다. 수식과 첨자·화살표 형태 유지, 기존 인쇄 차이의 위치와 이번 수용 범위를 설명한다.

| 대상 | 쪽 | Native | 브라우저 | 90% 미만 쪽수 |
| --- | ---: | ---: | ---: | ---: |
| oct-2022-hwpx | 17 | [98.64%](../assets/turbobit-10268-10278/oct-2022-hwpx-17-native.png) | [98.67%](../assets/turbobit-10268-10278/oct-2022-hwpx-17-wasm.png) | 0/18 |
| endnote-control-hwp | 3 | [97.58%](../assets/turbobit-10268-10278/endnote-control-hwp-3-native.png) | [99.95%](../assets/turbobit-10268-10278/endnote-control-hwp-3-wasm.png) | 0/5 |
| sep-2022-hwpx | 20 | [50.96%](../assets/turbobit-10268-10278/sep-2022-hwpx-20-native.png) | [51.17%](../assets/turbobit-10268-10278/sep-2022-hwpx-20-wasm.png) | 7/23 |
