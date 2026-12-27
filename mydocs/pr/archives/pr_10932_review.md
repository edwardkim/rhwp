# PR #10932 리뷰 — 문서 전환 중 찾기와 바꾸기

## 최종 판정

**메인터너 보정 후 수용 가능**. 문서 교체 이벤트에서 이전 결과를 즉시 지우고 치환 전에 문서 세대를 확인한다. 초기화 전 치환 두 검사 모두 수정 전 실패하고 수정 후 통과했다. 브라우저 32건에서 교체 시점과 일반 치환을 대조했다.

- 누적 순서 6/7. 원 커밋 `c7c81dfd26d35c2f3452e06cc8be5bd877a98b93`을 `10dd7c53289dee7c53cc597d4016794c069efca0`에 병합해 보존했다. 일곱 원본은 개별 적용이 가능하다. #10933 통합 시 #10929와 겹친 한국어·영어 카탈로그에서 두 변경을 모두 유지했다.
- 보완 커밋 `e6f3ee5f8d50a163593115f9141088db97a45947`. [보완 계획](dragonnite1221_20261227_review_impl.md)과 [최종 로컬 검증](../assets/dragonnite1221-20261227/correction/README.md)에 원본과 수정 결과를 구분했다. 수용 대상은 보완을 포함한 통합본이다.

[통합 PR #10952](https://github.com/edwardkim/rhwp/pull/10952)의 코드 제출본 `688d1becef7f199003839762f71d3fc605e8af54`에서 [CI](https://github.com/edwardkim/rhwp/actions/runs/52077614917)와 [최종 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/52080798410)가 성공했다. [셀프 리뷰와 잔여 조건](pr_10952_review.md)에 검사별 범위를 정리했다.

## 보완 전 원 PR 판정

**머지 보류 — 새 문서로 바뀐 직후 이전 문서의 검색 위치로 다른 글자를 치환할 수 있다.**

## 접수 정보

| PR | 작성자 | 대상 | 변경 파일 | 줄 변화 | 개별 병합 상태 |
| --- | --- | --- | ---: | ---: | --- |
| #10932 | dragonnite1221-lgtm | devel | 5 | +202 / −7 | MERGEABLE / CLEAN |

- [원 PR #10932](https://github.com/edwardkim/rhwp/pull/10932)은 `dragonnite1221-lgtm:fix/find-replace-stale-hit`에서 `edwardkim/rhwp:devel`로 제출했다. GitHub 자동 종료 대상은 없다.
- 일반 PR로 접수했다. 요청된 사용자와 팀이 모두 비어 있어 2026-12-27 14:51:13 KST에 `edwardkim` 단독 지정을 재확인했다. 지정 전후 head는 `c7c81dfd26d35c2f3452e06cc8be5bd877a98b93`로 같다.
- 로컬에서 기준 `5b180ce8d7772227a3bf285ff3c542149c748371`에 개별 병합한 트리는 `de8705118b1131477bbe3916e16490adf13a42bb`다. 충돌과 공백 오류가 없다.
- 원 커밋을 유지한 로컬 검토본은 `79d825022ccde820aa82ce9fce7105b20946894e`다. #10927 → #10930 → #10928 → #10929 → #10931 → #10932 → #10933 순으로 합쳤다. 이 순서는 검토 재현용이다.

## 검토 범위와 실행 결과

- 한국어·영어 Chrome 159에서 일반 찾기, 검색어 변경, 대소문자 옵션, 실행 취소, 커서 이동 실패, 새 문서와 파일 열기 완료 뒤의 바꾸기 등 28개 동작은 누적본에서 통과했다.
- 첫 문서 `alpha beta`에서 `alpha`를 찾고 바꿀 글자에 `X`를 넣는다. 찾기 창을 유지한 채 `other data alpha`가 있는 HWPX를 연다. 파일 교체 이벤트 직후 실제 마우스 클릭을 보내고, 별도로 초기화 완료 뒤에 클릭한다. 검사에서는 두 입력의 순서를 이벤트로 제어했다.
- 개별 병합본의 한국어 실행에서 문서 교체 4.6ms 뒤 클릭이 들어왔고 초기화의 무효화 신호는 56.1ms 뒤에 도착했다. 영어도 각각 3.4ms와 59.4ms였다. 이는 한 번의 관측값이며 통과 기준은 이벤트 순서와 원문 보존이다.
- 두 언어 모두 이전 위치의 `other`가 사라져 `X data alpha`가 됐다. 초기화 후 변경 상태는 `false`였으며 HWP와 HWPX 저장본에서 같은 치환을 확인했다. 초기화 뒤에 처음 누른 대조군은 `other data alpha`를 유지했다. 누적본도 같았다. 기존 devel에서는 초기화 직후와 완료 후 모두 오치환이 재현됐다.
- `src/main.ts`는 문서 교체 시 `document-swapped`를 먼저 내보낸다. 현재 `FindDialog`가 구독한 `document-replaced`는 이후 `initializeDocument` 진입 때 도착한다. 교체 즉시 이전 검색 결과를 무효화하고 치환 직전에도 현재 문서에서 얻은 결과인지 확인해야 한다. 교체 직후와 완료 후 양쪽에서 첫 클릭이 원문을 바꾸지 않는 검사를 추가한다.

## 증거와 보완 조건

- [검토본과 실행 결과](../assets/dragonnite1221-20261227/README.md)와 [공개 입력의 출처·SHA-256](../assets/dragonnite1221-20261227/inputs.tsv)을 대조했다. 합성 입력은 위 재현 절차를 따른다.
- [비시각 검사 기록 규칙](../../manual/pr_review/visual_fixture_evidence.md#회귀-테스트-파일-첫머리의-측정-근거)에 따라 `rhwp-studio/tests/find-replace-stale-hit.test.ts` 첫머리에 검사 유형, 갱신 일시, 입력과 기대 동작의 근거, 쪽별 실루엣 측정을 적용하지 않는 이유를 기록한다. 다른 문서의 점수는 인용하지 않는다.
- 검토 과정에서 기여자 브랜치를 수정하지 않았다. 보완 후에는 이 PR의 동작과 변경 범위에 맞는 회귀 검사를 새 커밋에서 재확인한다.

## 최초 검토 시점의 원격 상태

- 제출 SHA의 [CI](https://github.com/edwardkim/rhwp/actions/runs/52038591381)와 [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/52038591293)이 성공했다. `Build & Test`와 `CI Impact Policy`의 최종 상태도 성공이다. 프런트엔드 Canvas 검사 대상이다. Rust 전체 회귀를 실행한 것으로 집계하지 않았다.
- 초기 `pull_request_target` 실행에 `startup_failure` 기록이 남아 있다. 판정 근거는 현재 원 커밋에 게시된 [정책 감사 결과](https://github.com/edwardkim/rhwp/actions/runs/52041092016)다.
- 로컬 판정과 GitHub 승인 리뷰는 별도다. 원격 댓글·승인 리뷰·병합은 실행하지 않았다. 조치 직전에 최신 기준, 원 head와 검사 결과를 재확인한다.
