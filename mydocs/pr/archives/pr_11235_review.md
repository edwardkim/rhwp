# PR #11235 self-review — Studio 부분 조판의 쪽 단위 화면 재사용(#11232 1라운드)

## 최종 판정

**승인(조건부)** — 출력 불변 증거(base/후보 같은 쪽 SVG 전부 동일)와 전후 실측
(왕복 페인트 11→4회), rhwp-studio 범위 게이트 통과를 확인했다. 이 기록을 추가한
최종 trailing head의 required check와 mergeability를 재확인한 뒤 병합한다.

## 라우팅

~~~text
base route: collaborator_self_merge.md
modifiers: intake_and_review.md, local_validation.md(범위표: rhwp-studio만 변경),
  review_only_fast_pass.md(A.0), post_merge.md
loaded documents: pr_review_workflow.md(3.2.1), pr_review/README.md,
  collaborator_self_merge.md, intake_and_review.md(2.7), local_validation.md,
  review_only_fast_pass.md(A.0), post_merge.md(후속), e2e-cdp.md(실측 수단)
current head: code head (CI 절의 SHA) + 기록 trailing (작성 시점 참고)
~~~

## 접수 정보와 변경 범위

- [PR #11235](https://github.com/edwardkim/rhwp/pull/11235), edwardkim, `devel` 대상.
  Refs #11232(이슈 생성·assignee 지정 후 착수, 수행계획 승인 2026-12-31).
- 검증 base `548f943d06`. push 시점 devel 전진 없음 — 본 기록도 A.0 배치와 push 전
  merge-tree 0을 따른다.
- 변경: rhwp-studio TS 전용 4파일(`viewport-document-owner.ts`·`-protocol.ts`·
  `-client.ts`·`-view.ts`) + 계약 테스트. Rust/WASM 비접촉. 커밋 5개(수행계획 →
  Y1·Y2·Y3 → 기록).

## 조판 원칙 준수 검토(2.7)

조판·렌더링 코드 비접촉(그리기 함수는 동일, 생략 여부만 변경)이며 차이 행만 적는다.

| 검토 항목 | 근거 | 판정 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 범위표(rhwp-studio만 변경): `tsc --noEmit` 통과, `npm test` 3,141/3,141, 실제 브라우저 동작(CDP e2e 전부 PASS). 일반 Open PR | 충족 |
| 구현 근거와 일반성 | 휴리스틱 아님 — 재사용 조건은 revision(내용)·layoutRevision(조판·총쪽수 확정) 쌍의 일치라는 기존 무효화 계약 그대로이며, 판정 단위만 창 전체→쪽으로 바꿨다. 같은 쌍에서 같은 쪽의 픽셀이 동일하다는 성질은 owner가 paint를 생략하는 근거이자 연구 §5B 실측(중복 쪽 SVG 동일)으로 확인된 것 | 충족 |
| 전후 실측의 타당성 | view 경로는 기존 코드가 retained를 전달하지 않았으므로(worker `publish(..., undefined)`), 같은 빌드의 ack 미전달 실행이 기존 동작과 의미상 동일 — 단일 빌드 두 모드 실측으로 비교. 페인트 11→4회, 재방문 창 0회 | 충족 |
| 출력 불변(핵심 증거) | base/후보 모드의 같은 쪽 SVG 문자열 4종 전부 동일(e2e). 소비자 `show()`는 무페인트 쪽을 기존 표면 유지로 수용하고 frame만 갱신, 3쪽 밖 표면 축출(frame=undefined)이 ack의 실보유 일치를 보장 | 충족 |
| 반례 검증 | 편집(revision 증가) 직후 낡은 ack 전 쪽 재그리기 2/2(e2e 전체 스택), complete 전이(layoutRevision 증가) 후 재사용 금지(단위), 부분 보유·순서 무관(단위). 배율은 open 명령에만 있어 세션 내 고정 — 비해당 사유 기록 | 충족 |
| 기존 검사의 기대값 재검토 | 옛 전부-아니면-전무 계약을 고정한 검사 1건을 쪽 단위 계약으로 갱신 — 사양이 아니라 이전 구현의 고정이었고, 유효 보호(paintUnchanged 의미·revision 반례)는 유지·강화. 수행계획 §6에 근거 기록 | 충족 |
| Visual Sweep | 조판 비접촉·paint 코드 불변이라 비해당 — SVG 동일성 검증으로 갈음 | 비해당 |

## 검증 근거

- 커밋 단위: Y1~Y3 각각 tsc + 대상 테스트 통과(최종 15/15), 전체 npm test 3,141건.
- e2e: 편람 383쪽 HWP, SVG 렌더, 실제 WASM(`pkg` 최신 빌드), CDP host 모드.
  스크립트·보고서는 `output/pr-review/11232/` 보존, 수치는 PR 본문에 원문 수록.

### 정확한 code head의 GitHub Actions

code head `c77c6fabaa`. check-run 집계: 성공 15, 범위 외 skip 23(TS 전용 변경으로
Rust 축 잡 생략 — impact policy 정상 동작), neutral 1(GHAS CodeQL), 실패 0.

| 정확한 code head의 실행 | 확인 결과 |
| --- | --- |
| [CI 52910901083](https://github.com/edwardkim/rhwp/actions/runs/52910901083) | 완료 success. frontend(tsc·테스트) 축 성공, Rust 축은 범위 외 skip. |
| [CodeQL 52910901060](https://github.com/edwardkim/rhwp/actions/runs/52910901060) · [Render Diff 52910901090](https://github.com/edwardkim/rhwp/actions/runs/52910901090) · [Proptest 52910900998](https://github.com/edwardkim/rhwp/actions/runs/52910900998) · [Adapter inter-diff 52910901045](https://github.com/edwardkim/rhwp/actions/runs/52910901045) | 완료 success. |
| CI Impact Policy Controller 52910900906 | startup_failure — push 시각 이벤트 경합(비필수, check-run 미생성, 기지 현상). |

### 코드 검토 결과

자동 검토(high, 검증 pass 포함) 결과 **중요 발견 없음(0건)**. client API 호출자
전수·e2e 소비자·prepare 생략 시 글꼴 준비 상태·ack의 structured-clone·무페인트 쪽의
transfer 목록·전부-일치 병렬 지점을 코드 대조로 확인했다.

- **참고(기록 보완)**: 수행계획서가 링크한 연구 문서
  (`mydocs/feedback/win31_write_file_cache_rhwp.md`)가 저장소 미커밋 상태라 커밋된
  문서에서 죽은 링크가 된다 — trailing 커밋에서 로컬 문서 표기로 정정. 연구 문서
  3편(2·3장·1차 실측 보고서)의 커밋 여부는 작업지시자 결정 사항으로 남긴다.

## 병합 전 남은 조건

이 self-review와 오늘할일만 추가한 문서-only trailing head의 required check를 완료하고,
head SHA·mergeable을 재확인한 뒤 병합한다(병합 지시는 라운드 승인에 포함됨). 병합 뒤
post_merge.md 7의 실행 순서를 따른다.
