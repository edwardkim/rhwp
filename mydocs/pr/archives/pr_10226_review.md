# PR #10226 용지 치수 복구 및 미주 재생 검토

## 최종 판정

**승인.** 작업지시자가 로컬 보완과 기존 차이의 한정 수용 및 수용 PR의 일반 병합을 승인했다. `32686c2879b2d93b03f56186f314468c9ecae467`의 GitHub 검사와 동일 head의 셀프 리뷰를 확인해 [병합 커밋 `a8903911ae`](https://github.com/edwardkim/rhwp/commit/a8903911aee4d892eb626f1c3af73db4b56cc202)으로 `devel`에 반영했다. [수용 PR](https://github.com/edwardkim/rhwp/pull/10226) · [셀프 리뷰](https://github.com/edwardkim/rhwp/pull/10226#pullrequestreview-6308471904)

## 반영한 기여

| 원 PR | 보존한 제출 커밋 | 반영 범위 |
| --- | --- | --- |
| [#10211](https://github.com/edwardkim/rhwp/pull/10211) | `5ba36fcd9f290baca39ee37463ff6ec82c13d4cc` | 용지 치수 복구. 메인터너 보정 `dedf3ef9a4060fdb6a6c6b99cb0a46e01dedac37`에서 그림 어울림, 후속 앵커·표지·보조 편집까지 공통 치수 적용. [검토 기록](pr_10211_review.md) |
| [#10214](https://github.com/edwardkim/rhwp/pull/10214) | `dbe09a22eb2f416a6d0d05511465b73d09a61c41` | 문단의 판 번호를 기준으로 미주 재생의 준비 결과 재사용. [검토 기록](pr_10214_review.md) |

검증한 제품 코드 커밋은 `6abbd704f74c68ec2b689b75eafdf02f149812a7`, 검증 기준은 `devel` `d131c6af67d80621cbc141bc0643f5a6aaf32165`다. 두 원 제출 커밋이 병합의 조상이고, 병합 트리가 기준 `d131c6af67d80621cbc141bc0643f5a6aaf32165`에서 미리 계산한 `17a5e9e0e815dd56bc99f3466b67bdc4a38ceaa9`와 같다.

## 검증 결과

- Native와 브라우저 WASM 각 127쪽, 보호 문서 5,264개 비교에서 후보와 `devel`의 점수와 PNG가 같았다. 원 보고서의 지정 글꼴을 확보할 수 없어 승인한 `MunhwaGothicStd-Regular.otf`를 농업직업교육 보고서에 공급했다. 대체 공급의 Native·WASM 각 609쪽이 두 빌드에서 같았다.
- 9월 교육의 기존 90% 미달 7쪽, 다른 목표 미달 8쪽, 기존 정본 하한 미달 676행의 한정 수용을 기록했다. [쪽별 검증·공급 해시](../assets/turbobit-20261211/README.md)
- 로컬 Rust 회귀 14,976건이 통과했고 nextest는 51건을 건너뛰었다. Native Skia 278건과 집중 검사 9건, Rust lint, HWP·HWPX 반복 저장·재열기 16회도 통과했다.
- 제출 head의 GitHub 검사와 최종 정책 감사가 성공했다. [CI](https://github.com/edwardkim/rhwp/actions/runs/48894993401) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/48894993302) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/48894993285) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/48894993346) · [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/48894993395) · [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/48894993247) · [최종 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/48899745555)

초기 정책 분류는 실행 작업 배정 전에 종료됐다. 제품 검사가 끝난 뒤 제출 head의 자동 감사에서 성공을 확인했다. [초기 실행](https://github.com/edwardkim/rhwp/actions/runs/48894993157)

## 후속 범위

[#10093](https://github.com/edwardkim/rhwp/issues/10093)과 [#10177](https://github.com/edwardkim/rhwp/issues/10177)은 후속 범위를 계속 추적한다. [#10219](https://github.com/edwardkim/rhwp/pull/10219)는 #10214의 원 커밋을 포함한 별도 후속 PR이다.
