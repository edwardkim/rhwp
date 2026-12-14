# nextest 실행 시간 게시 직후의 ref 확인

[#10331 실행](https://github.com/edwardkim/rhwp/actions/runs/49299579773)의 첫 시도에서
Archive B·C·D·E의 실제 측정 자료를 수집해 44개 대상의 소요 시간 정책을 갱신했다.
게시 단계는 ref를 갱신한 직후 조회한 SHA가 새 커밋과 다르다는 오류로 종료했다.
원격에는 병합 SHA `edd4b3a3fa313b072bc893a4bf6c58dd09747cef`의 결과인
[메타데이터 커밋 `bdaa656739`](https://github.com/edwardkim/rhwp/commit/bdaa6567399c85c1fcd7a1f8decbfaa2b20fdaa8)이 게시돼 있었다.
같은 측정 파일 4개에서 재구성한 정책과 원격 blob의 Git 해시는
`e1b0fe29e89f757138babc7c8c0a3d428b231b6f`로 일치했다.
[두 번째 시도](https://github.com/edwardkim/rhwp/actions/runs/49299579773/attempts/2)는
이 커밋을 찾아 `unchanged`로 종료했다.

## 수정 및 판정

Git Data API의 비강제 갱신 또는 최초 생성에 성공한 뒤 결과를 확인한다.
직전 값이 다시 보이면 1초, 2초, 4초 간격으로 최대 세 번 읽기만 반복한다.
최초 생성의 경우 이전 값은 ref 부재다. 기대 커밋을 확인하면 같은 실행에서 게시 성공을 기록한다.
다른 작성자의 SHA를 관측하거나 이전 값이 마지막 조회까지 유지되면 이전처럼 실패한다.
게시 전 `devel`과 metrics ref를 대조하는 검사, 기대 SHA 판정, 한 번의 쓰기는 유지한다.

## 회귀 증거

기존 구현에서 새 계약 중 3건이 실패했다. 기존 SHA가 잠시 관측되는 갱신, 조회에서 잠시
보이지 않는 최초 생성, 이전 SHA가 계속 관측될 때의 읽기 횟수다.
보정 후에는 이 사례와 다른 작성자의 SHA 관측, 비강제 단일 쓰기, 권한·서버 오류, 동일 자료 재사용을
포함한 게시 단위 테스트 16건이 모두 통과했다. 실제 #10331 실행의 측정 자료나 제품 CI를 재실행하지 않았다.
