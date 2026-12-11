# PR #10214 미주 조판 성능 검토

## 최종 판정

**승인.** 원 제출 커밋을 검증한 통합 후보로 수용한다. 2026-12-12 KST에 작업지시자가 동일하게 재현된 기존 차이와 수용 PR의 처리를 승인했다. 수용 PR의 최신 CI와 셀프 리뷰를 확인한 뒤 일반 병합한다.

원 PR은 같은 미주 문단을 연이어 배치할 때 이미 복제하고 구성한 문단을 다시 사용한다. 동일한 문단 판의 단 바닥·잉크 범위용 구성을 따로 보관한다. 문단을 수정할 수 있는 참조를 얻으면 판 번호를 갱신하고 아직 놓지 않은 문단은 매번 투영한다. 미주 조판을 시작할 때 재생 데이터를 초기화한다.

원 제출 커밋 `dbe09a22eb2f416a6d0d05511465b73d09a61c41`를 검증 후보 `6abbd704f74c68ec2b689b75eafdf02f149812a7`에 보존했다. 기준은 #10213이 반영된 `devel` `d131c6af67d80621cbc141bc0643f5a6aaf32165`다. [원 PR](https://github.com/edwardkim/rhwp/pull/10214) · [원 커밋 CI](https://github.com/edwardkim/rhwp/actions/runs/48773181762) · [원 커밋 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/48779270242)

## 동작과 실측

- 미주 재측정과 문단 재사용 집중 검사가 통과했다. Native CLI에서 공개 문서 4개를 같은 코어에 고정하고 각각 7회씩 교대로 열었을 때 후보의 문서 열기 중앙값은 7.35~9.91% 줄었다. 별도 5회 대조의 최대 RSS 중앙값은 72~1,868 KiB 늘었다. [시간 실측](../assets/turbobit-20261211/endnote-timing.tsv) · [메모리 실측](../assets/turbobit-20261211/endnote-rss.tsv)
- 미주 원본·대조군 5종의 Native와 브라우저 WASM 각 91쪽은 기준 `devel`과 점수·PNG·배치 트리가 같다. 최적화 WASM에서 미주를 편집하고 HWP·HWPX 두 형식으로 두 번 반복 저장·재열기한 결과도 같았다. [전쪽 대조](../assets/turbobit-20261211/endnote-comparison.tsv) · [반복 저장](../assets/turbobit-20261211/roundtrip-endnote.json)
- 9월 교육 HWPX는 한컴 2024 Print 대비 기존 7·9·13·16·19·20·21쪽이 양쪽 렌더러에서 90% 미만이었다. 두 소스의 23쪽 점수와 PNG가 렌더러별로 모두 같았다. 최저인 20쪽은 Native 51.35%, WASM 51.11%다. 이 7쪽은 작업지시자가 승인한 한정 수용 조건을 충족했다. [한컴 Print](../../../pdf/issue10177/sep-2022-hwpx-hancom2024-print.pdf) · [20쪽 비교](../assets/turbobit-20261211/endnote-sep2022-p20.png)
- 98% 미만인 다른 목표 쪽과 정본 하한 미달은 두 빌드에서 같은 범위로 확인했다. 새 하락 여부, 정본 보호 기록과 대체 글꼴 조건은 검증 원장에 연결한다. [전쪽 검증과 수용 범위](../assets/turbobit-20261211/README.md)

[#10177](https://github.com/edwardkim/rhwp/issues/10177)의 단계별 성능 개선이다. [#10219](https://github.com/edwardkim/rhwp/pull/10219)는 이 원 커밋을 포함한 별도 후속 PR이다.

## 병합 뒤 원 PR 기록

원 기여를 보존한 수용 PR과 병합 SHA, 미주 재생의 작업량 감소와 시간 실측, 출력·저장 검증, 기존 7쪽의 수용 근거를 원 PR에 연결한다. 게시된 댓글과 원 PR의 완료 상태를 API에서 확인한다.
