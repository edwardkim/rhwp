# PR #9773 자체 검토

2026-12-04에 작성자 postmelee가 보완 커밋 `a4d65f61db6b`를 `upstream/devel`의 `bf6a2bea11d2`와 대조했다. 변경 범위는 리뷰 매뉴얼과 정본 자산 설명이다.

- 중첩 표 Native 8쪽의 공식값은 양쪽 모두 98.35%였다. 두 공식 TSV의 SHA-256은 `34b29647b98c2dc303a3a596903ab371c239d744b2393f9fb641738cef622ddf`였다.
- 같은 글꼴 차이가 고정한 devel에서도 재현되고 devel과 후보가 모두 98.33%이며 PNG까지 같으면 이 쪽은 통과한다. 후보가 98.32%이거나 새 시각 결함이 있으면 보류한다. 정본 갱신은 기존 공식 TSV와 전쪽을 비교한다.
- 최신 devel과 보완 커밋의 병합 시뮬레이션이 통과했다. 병합 결과는 문서 세 개만 변경한다. 조판 구현과 검증 입력에는 변경이 없어 추가 렌더링은 수행하지 않았다.
- 보완 head의 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/47291883323)와 [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/47292216009)가 통과했다. 기록 커밋의 검사 통과와 병합 가능 상태를 확인한 뒤 병합한다.
