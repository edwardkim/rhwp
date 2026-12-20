# PR #9990 번호 뒤 수식의 논리 순서 검토

기여자는 ArcSolver, 연결 이슈는 #9982다. 원 커밋 `1243bd2615d8f25093f20bf08bed72ddca2eb8cd`을 확인했다.
비교 기준은 `upstream/devel` `eada9623a7c011ce1b9070a5081d5bc412441023`이다.
검사와 기능 커밋을 `bbec3a01e6`, `9d17aa7adb` 순서로 적용했다.
최신 devel에 충돌 없이 적용됐다.

쪽 번호와 각주 번호 바로 뒤에 수식이 있는 경우, 번호 자리와 수식의 순서를 각각
확인했다. 두 원본의 최종 Native·브라우저 출력은 한컴 2024 인쇄 대비 모두 100.00%다.
수식을 두지 않은 경우의 번호와 본문, HWP·HWPX의 두 차례 저장·재열기도 확인했다.

원 커밋의 Build & Test와 정책 검사가 통과했다.

[한컴 Print·Native·브라우저 대조와 입력 해시](../assets/arcsolver-20261207/README.md) · [원 PR](https://github.com/edwardkim/rhwp/pull/9990) · [연결 이슈](https://github.com/edwardkim/rhwp/issues/9982)

커밋에 보존한 입력과 기준 PDF는 실행 파일의 SHA-256과 대조했다.
전체 로컬 검사 결과와 정본 대비 기존 차이는 [공통 검증 기록](../assets/arcsolver-20261207/README.md#전체-회귀와-보호-문서-대조)에 연결한다.

## 통합 결과

`abd218ced2`의 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/47740176922)와
[최종 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/47746486687)가 성공했다.
원 기여 커밋을 포함한 [통합 PR #10009](https://github.com/edwardkim/rhwp/pull/10009)를
[병합 커밋 `f007be7e9300`](https://github.com/edwardkim/rhwp/commit/f007be7e930037af1b94c81f1914f12099292424)으로 `devel`에 반영했다.
원 PR은 [종료 리뷰](https://github.com/edwardkim/rhwp/pull/9990#pullrequestreview-6215492808)를 게시한 뒤 닫았다.
연결 이슈 #9982는 [완료 설명](https://github.com/edwardkim/rhwp/issues/9982#issuecomment-7471420072)을 남기고 종료했다.
