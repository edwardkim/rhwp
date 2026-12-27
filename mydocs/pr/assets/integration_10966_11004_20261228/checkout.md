# Lint가 Git 이력을 받는 중에 멈춘 경우 (#10998)

[#10966 Lint의 첫 실행](https://github.com/edwardkim/rhwp/actions/runs/52101164022/job/161102327216)은 checkout에서 끝났다. Git fetch 시작 이후 실행 제한까지 약 45분 동안 명령이 끝났다는 기록이 없다. 따라서 전송이 멈춘 정확한 원인이나 서버 측 장애 여부는 알 수 없다. [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/52101164022/job/161118769461)는 다섯 묶음의 테스트가 통과한 뒤에도 취소된 Lint를 반영하여 실패했다. 이 판정은 유지한다.

## 재시도 범위

Lint의 저장소 이력은 원 PR과 기준판의 공통 조상을 찾는 데 사용한다. 전체 이력과 기존 제한 시간은 유지한다. [고정한 checkout의 Git fetch](https://github.com/actions/checkout/blob/3d3c42e5aac5ba805825da76410c181273ba90b1/src/git-command-manager.ts#L315-L319)는 [재시도 함수](https://github.com/actions/checkout/blob/3d3c42e5aac5ba805825da76410c181273ba90b1/src/retry-helper.ts#L3-L5)를 사용한다. 이 함수는 Git이 오류를 반환해야 다음 시도를 시작한다.

Lint의 checkout 단계에서는 Git HTTP 전송 속도가 180초 동안 1,024 B/s 미만이면 현재 전송을 끝낸다. 첫 두 시도가 실패하면 각각 10~20초 후 다시 시도한다. 세 번째까지 실패하면 작업이 실패한다. 정상 전송과 실제 코드 검사에는 별도 반복을 추가하지 않는다. [실험 결과](retry.json)에 시도 횟수와 종료 상태를 기록했다. 원격 전송이 끝난 후 로컬 디스크 처리 지연에는 이 조건이 적용되지 않는다.

## 축약 실험

고정한 checkout 버전의 재시도 함수와 로컬 Git HTTP 저장소로 시험했다. 시간만 180초에서 2초로 줄이고 속도 하한과 재시도 사이 대기 시간은 유지했다. 각 시도 후 가져온 참조가 서버 커밋과 일치하는지 확인했다.

| 서버 응답 | git fetch 시도 횟수 | 결과 |
|---|---:|---|
| 즉시 응답 | 1 | 성공, 참조 일치 |
| 첫 두 요청 무응답 | 3 | 성공, 참조 일치 |
| 계속 무응답 | 3 | 종료 코드 128, 참조 미생성 |

회귀 검사는 Lint의 checkout 단계가 저속 감지 조건을 설정하는지, 전체 이력이 유지되는지, Rust 테스트가 모두 통과해도 Lint 실패·취소가 최종 성공으로 처리되지 않는지 확인한다.

## Archive에서 파일 본문을 받는 단계

[#10994 Archive E](https://github.com/edwardkim/rhwp/actions/runs/52129854587/job/161194156370)는 첫 fetch에 성공했다. 이후 `git checkout`에서 약 59분 26초가 지나 60분 제한으로 종료됐다. [sparse checkout에서 파일 본문을 받는 호출](https://github.com/actions/checkout/blob/3d3c42e5aac5ba805825da76410c181273ba90b1/src/git-source-provider.ts)은 초기 fetch의 재시도 함수 밖에서 실행된다. 로컬 실험에서도 지연된 본문을 가져오다가 실패하면 한 번의 요청으로 종료됐다.

Archive A~E에서는 첫 실행부터 같은 저속 감지 조건을 사용한다. 직전 checkout의 실제 결과가 실패이고 실행이 취소되지 않았을 때만 같은 버전의 action과 같은 sparse 옵션으로 다시 실행한다. 이미 성공하면 바로 다음 빌드 단계로 진행한다. 최종 실패가 빌드로 이어지지 않도록 세 번째 호출에는 실패를 허용하지 않는다. 저속 전송을 포함해 checkout 자체가 실패하면 최대 세 단계까지 진행한다. 최초 fetch가 매번 실패한다면 단계별 내부 재시도를 합쳐 최대 9번까지 fetch할 수 있다. 리뷰용 PNG만 제외하는 기존 범위와 60분 상한을 유지한다.

워크플로에서 읽은 조건과 설정으로 로컬 Git HTTP 서버의 파일 본문 전송을 실제로 끊고 복구했다. 저속 감지는 2초로 축약했고 GitHub 단계 실행과 취소는 모의했다. 1·2·3번째 시도에서 성공한 경우에만 파일 내용 확인 후 빌드에 진입했다. 첫 실패 또는 두 번째 실패 뒤 취소하면 추가 요청이 없었다. 세 번 모두 실패하면 빌드에 진입하지 않았다.

원 PR 재실행은 기여자 브랜치의 기존 설정을 사용했다. [#10966 두 번째 실행](https://github.com/edwardkim/rhwp/actions/runs/52101164022/job/161220109850)의 checkout은 393초에 끝났다. 이 결과는 기존 실행의 일시적인 지연과 새 설정의 재시도 검증을 구분하기 위해 남긴다.
