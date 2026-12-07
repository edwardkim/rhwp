# PR #9989 그림·도형 캡션 기본값 검토

기여자는 ArcSolver, 연결 이슈는 #9981이다. 원 커밋 `688fde1f2d0149c4810d3d00b9717a20ef45ef64`을 확인했다.
비교 기준은 `upstream/devel` `eada9623a7c011ce1b9070a5081d5bc412441023`이다.
검사와 기능 커밋을 `760f506314`, `4c0f504b58` 순서로 적용했다.
최신 devel에 충돌 없이 적용됐다.

새 캡션에 크기와 간격이 생략되면 30mm·3mm를 적용한다. 설정에 포함된 크기와
간격, 저장·재열기 뒤의 캡션 속성은 검사한 세 저장 경로에서 유지됐다. 자연 해상도
128px 그림과 도형의 한컴 2024 인쇄본 각 1쪽은 Native·브라우저 모두 100.00%다.

16px 그림을 확대하는 대조에서는 독립 Print와 Native의 그림 보간이 달랐다.
같은 저장본을 최신 devel과 후보에서 그린 Native PNG의 SHA-256이 같다. 그림과
캡션 사이 경계와 간격은 직접 대조했다. 원 커밋의 Build & Test와 정책 검사가 통과했다.

[한컴 Print·Native·브라우저 대조와 입력 해시](../assets/arcsolver-20261207/README.md) · [원 PR](https://github.com/edwardkim/rhwp/pull/9989) · [연결 이슈](https://github.com/edwardkim/rhwp/issues/9981)

커밋에 보존한 입력과 기준 PDF는 실행 파일의 SHA-256과 대조했다.
전체 로컬 검사 결과와 정본 대비 기존 차이는 [공통 검증 기록](../assets/arcsolver-20261207/README.md#전체-회귀와-보호-문서-대조)에 연결한다.

## 통합 결과

`abd218ced2`의 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/47740176922)와
[최종 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/47746486687)가 성공했다.
원 기여 커밋을 포함한 [통합 PR #10009](https://github.com/edwardkim/rhwp/pull/10009)를
[병합 커밋 `f007be7e9300`](https://github.com/edwardkim/rhwp/commit/f007be7e930037af1b94c81f1914f12099292424)으로 `devel`에 반영했다.
원 PR은 [종료 리뷰](https://github.com/edwardkim/rhwp/pull/9989#pullrequestreview-6215492193)를 게시한 뒤 닫았다.
연결 이슈 #9981는 [완료 설명](https://github.com/edwardkim/rhwp/issues/9981#issuecomment-7471418487)을 남기고 종료했다.
