# PR #10706 셀프 리뷰 — Studio 편집 PR 5건 통합 및 표시 언어 즉시 전환

- 작성자 jangster77. **승인**. [통합 PR #10706](https://github.com/edwardkim/rhwp/pull/10706).
- base `0f41af15295350b520873118683104e20767fc95`, 제품 head `a3546bf91ee58cf6ef2d6618824279a67af5e294`, CI head `b7be28e180c714243c4f8525bf16983d8550bbe3`.
- 원 PR별 최신 head·reviewer 확인 후 충돌 없이 번호순 적용. [매핑](../assets/integration_10705_20261223/cherry-pick-map.json).

| 원 PR | 판정 | 개별 기록 |
| --- | --- | --- |
| #10695 | 승인 | [리뷰](pr_10695_review.md) |
| #10700 | 메인터너 보정 후 수용 가능 | [리뷰](pr_10700_review.md) |
| #10701 | 승인 | [리뷰](pr_10701_review.md) |
| #10702 | 승인 | [리뷰](pr_10702_review.md) |
| #10703 | 승인 | [리뷰](pr_10703_review.md) |

#10700에서는 늦은 클립보드 응답이 새 문서에 삽입되는 실제 결함을 메인터너가 보정했다.
#10705는 설정 확인 시 표시 언어를 즉시 변경하며 기존 문서·편집 이력·캐럿·선택을 보존한다.
[한국어 화면](../assets/integration_10705_20261223/issue10705-immediate-ko.png) ·
[영어 화면](../assets/integration_10705_20261223/issue10705-immediate-en.png) ·
[로컬 검증](../assets/integration_10705_20261223/validation.md).

## CI 및 병합 조건

- [CI](https://github.com/edwardkim/rhwp/actions/runs/51335982944) · [Canvas](https://github.com/edwardkim/rhwp/actions/runs/51335982544) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51335982867) · [Adapter](https://github.com/edwardkim/rhwp/actions/runs/51335982670) · [Proptest](https://github.com/edwardkim/rhwp/actions/runs/51335982860) · [Print receipts](https://github.com/edwardkim/rhwp/actions/runs/51335982567) 성공.
- 초기 policy controller startup_failure 후 [동일 head 재평가](https://github.com/edwardkim/rhwp/actions/runs/51340536019) 성공. mode=selective, rust=0, fe=package, render=1, ql=js. Check run 20 성공·20 생략·1 neutral, 정책 status 성공, MERGEABLE/CLEAN. [증적](../assets/integration_10705_20261223/code-ci.json).
- 문서-only trailing head의 fast-pass와 required checks 성공 후 병합한다. 이슈 #10694, #10696, #10697, #10698, #10699, #10705의 완료 근거와 원 PR별 정식 Comment review를 게시해 종료한다. devel 동기화·전용 브랜치 및 산출물 정리를 완료한다.
