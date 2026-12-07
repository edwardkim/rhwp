# PR #9991 표에 대한 편집 이후 외곽 폭 검토

기여자는 ArcSolver, 연결 이슈는 #9983이다. 원 커밋 `d54e3c66e557ba508bbbc0181f1d625a6de53cdc`을 확인했다.
비교 기준은 `upstream/devel` `eada9623a7c011ce1b9070a5081d5bc412441023`이다.
검사와 기능 커밋을 `95974ad565`, `a960cf3d24` 순서로 적용했다.
최신 devel에 충돌 없이 적용됐다.

행마다 전 셀을 탐색하는 코드는 2,048행·16열의 크기 갱신에서 95.60ms를 사용했다.
보완 소스는 결합 표에 기존 공통 열 계산을 적용하며, 행만 삭제할 때 저장한 폭을 유지한다.
보완 소스에서 같은 크기 갱신은 별도 비교의 세 실행에서 모두 1ms 미만이었다.

한컴 2024가 결합 표를 다시 저장한 결과는 칸 폭 그대로와 외곽 폭 21,000 HWPUNIT였다.
두 행의 폭 합계를 같게 만든 경우도 같다. 후보가 저장한 세 결합 표는 Native·브라우저
전쪽 100.00%였다. 기존 실물 표본은 devel에서 행 삭제 후 폭이 47,953에서 40,768
HWPUNIT로 감소했다. 보완본은 HWP·HWPX에서 47,953 HWPUNIT를 유지했다.

행 삭제 표가 있는 1쪽은 Native 99.89%·브라우저 WASM 99.87%였다. 두 형식의 82쪽
최저값은 각각 93.04%·93.32%다. 98% 미만인 7쪽에 대해 동일한 쪽 선택과 글꼴 공급으로
devel 및 보완본의 내보내기를 비교해 기존 차이를 확인했다. 본문 XML의 차이는 대상 표의
외곽 폭 필드 하나다.

원 커밋의 Build & Test와 정책 검사가 통과했다.

작업지시자는 2026-12-07에 위 7쪽의 기존 차이만 이번 검토에서 수용했다.

성능 보완 `71556d25a7` 뒤에 한컴 저장 폭의 대조 결과를 반영한 `106a5cf192`를 적용했다.
회귀 검사 `04568dbb80`은 결합 표 21,000과 행 삭제 후 원래 폭의 보존을 검사한다.

[한컴 Print·Native·브라우저 대조와 입력 해시](../assets/arcsolver-20261207/README.md) · [원 PR](https://github.com/edwardkim/rhwp/pull/9991) · [연결 이슈](https://github.com/edwardkim/rhwp/issues/9983)

커밋에 보존한 입력과 기준 PDF는 실행 파일의 SHA-256과 대조했다.
전체 로컬 검사 결과와 정본 대비 기존 차이는 [공통 검증 기록](../assets/arcsolver-20261207/README.md#전체-회귀와-보호-문서-대조)에 연결한다.

## 통합 결과

`abd218ced2`의 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/47740176922)와
[최종 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/47746486687)가 성공했다.
원 기여 커밋을 포함한 [통합 PR #10009](https://github.com/edwardkim/rhwp/pull/10009)를
[병합 커밋 `f007be7e9300`](https://github.com/edwardkim/rhwp/commit/f007be7e930037af1b94c81f1914f12099292424)으로 `devel`에 반영했다.
원 PR은 [종료 리뷰](https://github.com/edwardkim/rhwp/pull/9991#pullrequestreview-6215496628)를 게시한 뒤 닫았다.
연결 이슈 #9983는 [완료 설명](https://github.com/edwardkim/rhwp/issues/9983#issuecomment-7471421267)을 남기고 종료했다.
