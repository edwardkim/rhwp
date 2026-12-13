# PR #10249 검토 — 미주 잉크 범위 재계산 비용 절감

## 최종 판정

**병합 완료**. 2026-12-13에 검토자 edwardkim이 두 원 PR을 각각 승인하고 세 원 커밋을 포함하는 [#10255](https://github.com/edwardkim/rhwp/pull/10255)를 일반 병합했다. GitHub에서 [#10249](https://github.com/edwardkim/rhwp/pull/10249)도 병합 완료로 확인했다. [병합 커밋 2538ad4ea3](https://github.com/edwardkim/rhwp/commit/2538ad4ea335b663d139b92f86f8598bdc74e213)의 트리 `e723e144b34aa0c9ddc9ed3fb4573292cedcac9a`는 로컬에서 검증한 누적 후보와 같다.

작업지시자는 기존 한컴 인쇄 차이와 보호 하한 미달 701행을 기준판과 후보의 점수와 PNG가 같은 범위에서 이번 두 건에 한해 수용했다. 농업직업교육 보고서의 대체 글꼴 대조도 이 범위에 포함한다. Chrome에서 대체 OTF가 실제로 로드됐는지는 확인되지 않았다. 공식 하한과 지정 글꼴은 유지한다. 후속 성능 개선을 위해 [#10177](https://github.com/edwardkim/rhwp/issues/10177)을 열어 둔다.

[원 커밋 승인 리뷰](https://github.com/edwardkim/rhwp/pull/10249#pullrequestreview-6318431273)

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR | [#10249](https://github.com/edwardkim/rhwp/pull/10249) · turbobit · `devel` 대상 |
| 원 head | `412a67f41d62dec6e64286dfcfff81990599e3cb` |
| 검토 시점 devel | `4f21e105a5325e5f098f290a7521aaa4d6225d5b` |
| 로컬 병합 결과 | `4fa63ef02f516fd0db7a320fa742cb7bcf61d9a6` · 트리 `b8908bd6a49b74b1acb3b3a77f00971193040ef2` |
| 관련 이슈 | [#10177](https://github.com/edwardkim/rhwp/issues/10177) 참조. 자동 종료 대상에서 제외 |
| 담당 | 기여자 turbobit, 검토자 edwardkim. Draft가 아니며 지정 뒤 다시 조회함 |

## 변경과 검토 범위

`ba02c0f461`은 측정한 표와 셀의 가변 길이 값에 길이를 기록하고 실수는 비트 표현으로 비교한다. 구조체 필드를 모두 분해해 판정 입력이 빠지지 않도록 했다.
`412a67f41d`는 기존 단 바닥 계산에 이어 미주 잉크 범위 측정에도 별도의 조판 상태를 보관한다. `stored_ink_fit.inc.rs`에서 이미 놓은 항목과 후보를 구분하고, `ReplayInputs::of_extent`와 `Kept::continues_into`가 문단의 전역 번호·판과 소유자, 배치 입력, 앞부분과 뒤 두 항목을 확인한다. 이어 갈 수 없으면 전체를 다시 계산한다.
기여자가 보고한 되돌림 R3~R5는 공개 문서에서 조건 하나의 누락을 단독으로 검출하지 못했다. 현 구현에는 해당 확인이 남아 있다. 미주가 같은 위치에서 교체되는 입력 등으로 검증을 강화할 여지는 남는다.

미주 단에 넣을 후보의 폭·높이 규칙과 문서의 저장 필드는 바뀌지 않았다. 앞부분을 생략하고 이어 놓은 경우와 전체 재배치를 비교하고, 실제 쪽수와 문항·해설 위치를 대조했다.

## 검증 입력과 결과

- 원 head 검사 [CI](https://github.com/edwardkim/rhwp/actions/runs/48991491929) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/48991491871) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/48991491907) · [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/48991491799) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/48991491732). 모두 성공했다. 별도 정책 컨트롤러에 시작 실패 이력이 있으나 해당 커밋의 최종 `CI Impact Policy`는 성공이고 필수 `Build & Test`도 통과했다.
- [원 커밋 CI 재사용 조건](../../manual/pr_review_workflow.md)에 따라 같은 커밋의 전체 Rust 회귀와 Native Skia 전체 묶음을 중복 실행하지 않았다. 제품·테스트·검증 자원 보정은 없다. 최신 기준과의 병합 시뮬레이션과 `git diff --check`를 통과했다.
- 공개 글꼴 5개만 보이는 환경에서 release-test 및 native-skia로 집중 회귀 8개를 통과했다. 현재 자동 수집 묶음은 005·014·020·024이다. 로컬 nextest 0.9.137은 권장판 0.9.140보다 낮아 별도 CI 시간 관찰용 JUnit 설정에 경고를 냈다. 집중 검사 결과는 실행 수와 성공 수로 확인했다.
- [실행·쪽별 검증 자료](../assets/turbobit-20261213/README.md). 공개 자료와 큰 용지 대조본 37개의 재생 검증, Chrome에서 5종의 미주 편집·양 형식 반복 저장·복원을 확인했다. 네 문서의 열기 중앙값 감소율은 devel 대비 Native 27.13~32.19%, Chrome 37.21~43.89%다.

## 시각 증적과 남은 차이

세 빌드 모두 [목표 문서](../assets/turbobit-20261213/targets.tsv)의 Native·Chrome 각 91쪽이 같다. 각 15쪽이 98% 미만이며 그중 9월 교육 HWPX 7쪽은 90% 미만이다. 20쪽 하단의 문항 위치 차이도 같았다. [누적 후보의 보호 검증](../assets/turbobit-20261213/protected.tsv)은 기준판과 5,264행이 일치하며 기존 미달 701행을 포함한다. 개별 비교와 누적 비교의 범위, 한컴 인쇄 대조 그림은 검증 자료에 구분했다.

## Merge 후 contributor PR comment 계획

미주 잉크 범위 측정에 앞선 조판 상태를 재사용한 효과를 기준판과 비교한다. 원 커밋의 CI와 집중 회귀, [병합 커밋 2538ad4ea3](https://github.com/edwardkim/rhwp/commit/2538ad4ea335b663d139b92f86f8598bdc74e213), [#10177](https://github.com/edwardkim/rhwp/issues/10177)의 후속 범위를 밝히고 기여자에게 감사한다.
[비교 그림과 측정 근거](../assets/turbobit-20261213/README.md)에서 네 문서의 Native·WASM 그림 8장을 증적을 반영한 커밋에 고정한다. 9월 교육 20쪽 양쪽 단의 문항 위치 차이는 세 빌드에서 같았다. 나머지 세 쪽의 수식·그래프·해설 위치에도 새 차이가 없었다.

| 문서 | 쪽 | 렌더러 | 90% 미만 / 전체 | 실루엣 raw | pixel match | visual_accuracy_proxy_percent |
| --- | ---: | --- | ---: | ---: | ---: | ---: |
| 2022년 9월 교육 HWPX | 20 | Native | 7/23 | 50.78470% | 90.39948% | 15.09942% |
| 2022년 9월 교육 HWPX | 20 | WASM | 7/23 | 51.30924% | 90.58817% | 15.49215% |
| 2022년 10월 교육 HWPX | 17 | Native | 0/18 | 98.61085% | 92.06819% | 32.44292% |
| 2022년 10월 교육 HWPX | 17 | WASM | 0/18 | 98.63578% | 91.67755% | 29.75984% |
| 2022년 11월 실전 HWP | 18 | Native | 0/21 | 98.48328% | 92.31648% | 26.36935% |
| 2022년 11월 실전 HWP | 18 | WASM | 0/21 | 98.56331% | 93.02063% | 29.32826% |
| 2024년 9월 미주 간격 HWP | 21 | Native | 0/24 | 97.04919% | 93.43775% | 24.30567% |
| 2024년 9월 미주 간격 HWP | 21 | WASM | 0/24 | 96.40367% | 94.08970% | 28.99985% |

90% 미만은 각 문서에서 재검토 대상이 된 쪽수다. 자동 일치율은 보조 지표다. 공개 댓글에 [Visual Sweep 절차](../../manual/verification/visual_sweep_guide.md#github-merge-comment)와 확대 판독 결과를 함께 적는다.
