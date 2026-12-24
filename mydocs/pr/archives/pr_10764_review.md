# PR #10764 검토 — 수정: 겹친 누름틀에 서로 다른 값을 채우면 성공 대신 충돌로 보고 (문서 #1285)

## 최종 판정

**메인터너 보정 후 수용 가능.** 통합 후보의 로컬 검증을 마쳤다. 병합 전 통합 PR의 코드와 기록 커밋에 대한 CI를 확인한다.

다른 값을 요청할 때 충돌을 반환하고 기존 파일을 보존했다. 빈 누름틀 뒤 본문이 칸을 벗어나던 문제도 보정했다.


검토한 원 head `5762aa907267cead89793cbe4d86d9e1cea036f9` · 통합 검증 입력 `6888b3b690323e97ba19863559e0ceeaf8261431` · 최종 렌더러 `f078eea72b`. 후속 커밋은 #10739의 합성 검증 입력과 회귀 테스트만 추가했다.

## 접수와 적용

[원 PR #10764](https://github.com/edwardkim/rhwp/pull/10764) · planet6897 · 검토자 jangster77. 원 기준 `d531bd3723897b2af82651c234dfa8f78dc98f2e`, 원 head `5762aa907267cead89793cbe4d86d9e1cea036f9`.

통합 기준 `9d2e46f571a807911d75e774b0126846f0c8a79e`. 원 커밋과 통합 커밋의 대응은 다음과 같다.

| 원 커밋 | 통합 커밋 |
|---|---|
| `085aa8efe2164623f90b5948115820907f18346d` | `8871f1a304670724f03d89a2d79662080d3c27e3` |
| `9c76d99946655cdc38b744315d26a08581e3669f` | `6bf11f10a504b15ae56abfc3d14ddfbca54a5616` |
| `2cdc8ecf1e0efdee5f4b511a4ebc41a110ddb76b` | `821fd4bf98c8c1346310b9552d4c61cb74e51ca8` |
| `5762aa907267cead89793cbe4d86d9e1cea036f9` | `2802d85a1295a3d870afae8d7aadc4cb332fad2b` |


통합 순서 1번째로 고유 커밋 26개 중 1~4번을 충돌 없이 적용했다. 원 head에서 실행된 워크플로 4건은 성공했다. [CI Impact Policy Controller](https://github.com/edwardkim/rhwp/actions/runs/51540994408)는 시작 실패로 기록됐다. 통합 후보의 검사 결과는 별도로 확인한다.

## 검토 범위

겹친 누름틀에 같은 값과 서로 다른 값을 넣고 충돌에서 원문을 유지하는지 확인한다. 통합 후보의 안내문 뒤 본문 줄 이동과 저장 결과를 별도 대조한다.

## 메인터너 보정

원 PR의 충돌 검증과 별개로 `3066565.hwpx`에서 안내문 뒤에 이어지는 본문이 편집 화면의 칸 밖으로 나왔다. [배치 분석](../../working/task_m100_10737_stage1.md)과 `9fb69b2ccb`의 보정으로 뒤 문장을 다음 줄에 두었다. #9005 영수증은 가운데 정렬이 있는 행의 높이가 9.33px에서 18.67px로 늘어 `9322c434de`에서 정렬된 줄의 기존 경계를 유지했다. [영수증 비교](../assets/oldest-batch34-20261225/9005/native/receipt/candidate.tsv) · [WASM 비교](../assets/oldest-batch34-20261225/9005/wasm/receipt/candidate.tsv)

## 실제 누름틀 입력

`samples/docs1285`의 HWPX 5개에서 문서별 이름 9~13개를 수집했다. 이름마다 다른 값을 보낸 사전 검사에서 기준판은 모두 종료 코드 0이었고, 후보는 모두 1로 충돌을 보고했다. 같은 값을 보낼 때는 양쪽 모두 0이다. 실제로 이미 저장된 출력에도 다른 값을 요청했다. 5건 모두 종료 코드 1이며 출력 파일의 SHA-256이 유지됐다.

같은 값으로 저장한 결과는 기준판과 후보가 5개 모두 바이트 단위로 같다. `--verify`에서는 `3066801`, `3066803`, `3066821`의 편집 직후 모델과 재열기 모델 사이에 각각 차이 한 건이 남았다. 두 빌드에서 같은 종료 코드 3을 반환했고, 저장한 HWPX를 다시 내보내는 `--verify --verify-pages`는 모두 통과했다. 충돌 검증과 구분해 기록한다.

이 파일에 대한 기존 이탈 예외를 해제했다.


## 검토 기록

[통합 검증](../assets/oldest-batch34-20261225/README.md) · [입력과 커밋](../assets/oldest-batch34-20261225/inputs.json)

[원 head·리뷰어](../assets/oldest-batch34-20261225/pinned-heads.json) · [원 PR별 CI](../assets/oldest-batch34-20261225/source-ci.json) · [체리픽 대응](../assets/oldest-batch34-20261225/cherry-pick.json)

## 시각 대조

96dpi, 인쇄 프로필, 2px 이웃 raw 실루엣을 소수 둘째 자리까지 비교했다. 기준판에 추가 쪽이 있으면 PDF에 대응하는 쪽을 비교하고 추가 쪽 수를 별도 기록했다.

| 문서 | 경로 | 기준 → 후보 쪽수 | 기준 → 후보 최저 | 제출본 | 원 head 재실행 | 기준 TSV | 후보 TSV | 대표 이미지 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 3066565 | native | 1 → 1 | 99.34 → 99.34% | — | — | [base](../assets/oldest-batch34-20261225/10764/native/3066565/base.tsv) | [candidate](../assets/oldest-batch34-20261225/10764/native/3066565/candidate.tsv) | [overlay](../assets/oldest-batch34-20261225/10764/native/3066565/overlay_001.png) · [review](../assets/oldest-batch34-20261225/10764/native/3066565/review_001.png) |
| 3066565 | wasm | 1 → 1 | 99.35 → 99.35% | — | — | [base](../assets/oldest-batch34-20261225/10764/wasm/3066565/base.tsv) | [candidate](../assets/oldest-batch34-20261225/10764/wasm/3066565/candidate.tsv) | [overlay](../assets/oldest-batch34-20261225/10764/wasm/3066565/overlay_001.png) · [review](../assets/oldest-batch34-20261225/10764/wasm/3066565/review_001.png) |

입력 및 인쇄본의 경로·SHA-256·출력 도구와 검토 커밋은 [입력 확인](../assets/oldest-batch34-20261225/inputs.json)에, 경로별 글꼴 공급 목록의 해시와 쪽별 PNG 해시는 [전쪽 비교](../assets/oldest-batch34-20261225/page-comparison.json)에 기록했다.
- [3066565.hwpx](../../../samples/docs1285/3066565.hwpx) · [3066565-2020.pdf](../../../pdf/docs1285/3066565-2020.pdf) · Hwp 2020 11.0.0.9172 · Hancom PDF 1.3.0.550 · 조판 2022

[충돌·기존 파일 보존](../assets/oldest-batch34-20261225/10764-verification.json) · [같은 값 저장과 재열기](../assets/oldest-batch34-20261225/10764-same-value-verify.json)

보정 커밋은 `9fb69b2ccb`와 `9322c434de`다. 기존 행 높이를 지키기 위해 가운데·오른쪽 정렬의 안내문은 원래 정렬 보정을 유지했다. #9005와 #7793의 경계와 인쇄 위치를 함께 확인했다. #9005의 행 높이와 글자 겹침 회귀가 통과했다. [영수증 비교](../assets/oldest-batch34-20261225/9005/native/receipt/candidate.tsv)


## 조판 원칙 준수 검토

| 항목 | 판정 | 근거 |
| --- | --- | --- |
| 제출 전 로컬 검증 | 충족 | 통합 후보에서 전체 회귀, Native Skia와 호스트 WASM 빌드를 확인했다. 일반 Open PR을 사용한다. |
| 선행 분석 | 충족 | 빈 안내문이 들어간 칸의 뒤 문장을 다음 줄에 둔다. #7793의 인쇄 생략과 #9005의 가운데 정렬 행 높이를 함께 확인했다. |
| 구현 근거와 일반성 | 충족 | 안내문과 뒤 글이 같은 줄에 들어가는지 확인하고 정렬 보정이 없는 줄에서만 새 행을 예약한다. |
| 측정과 배치 | 충족 | 안내문 자리와 다음 줄은 편집 화면에서만 적용한다. 저장 및 인쇄에서 본문 순서를 보존했다. |
| 리베이스로 들어온 PR | 비해당 | 최신 devel에서 원 커밋을 순서대로 적용했다. 별도 리베이스는 없었다. |
| 최종 출력 | 충족 | 위 전쪽 비교는 Native와 fresh WASM을 개별 실행했다. 글꼴 공급 해시와 PNG를 확인했다. |
| 분할과 이어받기 | 비해당 | 표 조각의 분할 경계는 변경하지 않았다. |
| 줄 소속과 점유 높이 | 충족 | 안내문 자리와 다음 줄은 편집 화면에서만 적용한다. 저장 및 인쇄에서 본문 순서를 보존했다. |
| 사례와 독립성 | 충족 | #9005 영수증과 실제 누름틀 5건의 충돌·재저장을 대조했다. |
| 기준값 변경 | 충족 | 기존 용지 이탈 예외를 해제했다. 3066565의 81.09px 초과가 사라졌다. |
| 회귀 선행 조건 | 충족 | 한컴 인쇄와 두 경로에서 대상 쪽은 모두 98% 이상이다. [관계와 경계 검사](../../../tests/cases/issue_7793_empty_guide_flow.rs) 3건을 실행했다. |
| 확대 판독 | 충족 | 표의 시작과 마지막 줄, 글자 획과 바깥 경계를 양쪽 출력에서 확인했다. 아래 대표 쪽별 판독에 차이를 기록했다. |
| 주장과 검증 범위 | 충족 | 실제 문서와 합성 입력, 원 head와 보정 결과는 위 표와 검증 기록에 분리해 표시했다. |

[통합 검증 결과](../assets/oldest-batch34-20261225/local-validation.json) · [보호문서 전쪽 비교](../assets/oldest-batch34-20261225/protected-bands.tsv)

## Merge 후 contributor PR comment 계획

[Visual Sweep 정본](https://github.com/edwardkim/rhwp/blob/devel/mydocs/manual/verification/visual_sweep_guide.md#github-merge-comment)에 따라 아래의 대표 쪽을 원 PR의 검토 결과와 함께 게시한다. 통합 후보 1개를 두 경로에서 비교했다. 위치와 남은 차이는 [대표 쪽별 판독](../assets/oldest-batch34-20261225/representative-pages.json)에서 확인했다. 수치는 자동 비교의 보조값이다.

| 입력 | 쪽 | 출력 | raw | pixel match | visual accuracy proxy | 검토 | 오버레이 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 3066565 | 1 | native | 99.34% | 97.72% | 27.99% | [review](../assets/oldest-batch34-20261225/10764/native/3066565/review_001.png) | [overlay](../assets/oldest-batch34-20261225/10764/native/3066565/overlay_001.png) |
| 3066565 | 1 | wasm | 99.35% | 97.68% | 27.47% | [review](../assets/oldest-batch34-20261225/10764/wasm/3066565/review_001.png) | [overlay](../assets/oldest-batch34-20261225/10764/wasm/3066565/overlay_001.png) |

각 이미지의 경로를 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/oldest-batch34-20261225/<상대경로>`에 연결한다. 응답과 SHA-256을 대조한 뒤 원 PR에 전쪽 TSV와 함께 게시한다.

원 head와 병합 상태를 확인한 후 `--body-file`로 게시하고 API와 화면에서 본문 및 첨부를 확인한다. 검토 요청 정리와 원 PR 종료 상태를 재조회한다.
