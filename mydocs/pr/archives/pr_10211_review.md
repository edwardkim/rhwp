# PR #10211 용지 치수 검토

## 최종 판정

**메인터너 보정 후 수용 가능.** 용지 복구 결과를 그림 어울림과 표지, 관련 편집 경로에 적용했다. 2026-12-12 KST에 작업지시자가 기존 차이의 범위와 대체 글꼴 및 수용 PR의 처리를 승인했다. 수용 PR의 최신 CI와 셀프 리뷰를 확인한 뒤 일반 병합한다.

원 제출 커밋 `5ba36fcd9f290baca39ee37463ff6ec82c13d4cc`와 메인테이너 보정 `dedf3ef9a4060fdb6a6c6b99cb0a46e01dedac37`를 검증 후보 `6abbd704f74c68ec2b689b75eafdf02f149812a7`에 보존했다. 기준 `devel`은 #10213을 포함한 `d131c6af67d80621cbc141bc0643f5a6aaf32165`다. 병합 시뮬레이션은 후보와 같은 트리 `d866bcce21ab891ba38553b30be7c1af070bf3fc`를 얻었다. [원 PR](https://github.com/edwardkim/rhwp/pull/10211) · [원 커밋 CI](https://github.com/edwardkim/rhwp/actions/runs/48760645776) · [원 커밋 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/48767838523)

## 보정과 검증

`PageDef`에서 조판용 용지 치수와 저장 좌표계의 본문 폭을 계산한다. 그림 어울림 문단을 분류할 때와 뒤 개체의 앵커를 등록할 때 같은 본문 폭과 차선 판정을 적용한다. 표지의 그림 비율, 기존 페이지 분할의 높이, 각주·머리말·꼬리말·표의 보조 편집과 CLI의 그림 삽입 범위도 공통 치수를 사용한다. 읽기·저장에서는 원래 용지 필드와 방향을 보존한다. [승인한 보정 계획](pr_10211_review_impl.md)

- 정상 세로·가로 용지, 그림 어울림, 앵커 이월을 확인한 4개 문서 36쪽은 Native와 브라우저 최적화 WASM 모두 기준 `devel`과 점수·PNG·배치 트리가 같다. 그림 어울림 대조군 6쪽의 기존 인쇄 차이는 Native 94.47%, WASM 94.13%였다. [36쪽 전쪽 대조](../assets/turbobit-20261211/geometry-comparison.tsv) · [그림 어울림 비교](../assets/turbobit-20261211/geometry-portrait-square-p06.png)
- 최적화 WASM에서 문서 3개를 편집하고 HWP·HWPX로 각각 두 번 저장·재열기했다. 원래 구역 치수와 쪽수, 각 단계의 렌더 트리를 두 빌드에서 동일하게 확인했다. [저장 검사](../assets/turbobit-20261211/roundtrip-geometry.json)
- #10213의 KLI 표본에서 36행 8열 표와 이어지는 출처 문단이 한 쪽에 배치됐다. Native와 WASM 모두 독립 Print 대비 100.00%였다. 편람 HWPX 383쪽도 두 소스의 출력이 같았다. [기준 기능과 정본 보호 검증](../assets/turbobit-20261211/README.md)

[#10093](https://github.com/edwardkim/rhwp/issues/10093)의 용지 치수 범위를 다룬다. 표 행 수·글자 크기의 앞선 해결은 [#10167](https://github.com/edwardkim/rhwp/pull/10167)과 [#10168](https://github.com/edwardkim/rhwp/pull/10168)에 있으며, 성능 후속 범위는 [#10177](https://github.com/edwardkim/rhwp/issues/10177)에서 추적한다.

## 병합 뒤 원 PR 기록

원 기여를 보존한 최종 수용 PR, 실제 병합 SHA, 공통 용지 치수 보정, 반복 저장 검증과 대표 비교 그림을 연결한다. 원 PR의 완료 상태와 댓글을 API에서 확인한다.
