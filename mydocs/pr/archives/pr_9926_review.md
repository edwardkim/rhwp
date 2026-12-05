# PR #9926 검토 — Archive A의 두 번째 checkout 제거

[PR #9926](https://github.com/edwardkim/rhwp/pull/9926)의 코드 head는 `0ded16d806b6cce41a36015d76f0bca6fc5f5726`이었다. 작업지시자 승인 후 [병합 커밋](https://github.com/edwardkim/rhwp/commit/ab45da94b17a69570fbb2ec8ff3df367c1ebbb27)으로 devel에 반영했다. CI 변경의 옵션 2에 따라 검토 기록을 별도 PR로 남긴다.

## 실행 경로와 검증

A는 빌드 checkout에서 동일한 package·library·profile·필터·partition으로 테스트한다. 기존 이름의 후속 check는 예상 건수와 실행 건수를 대조하고 shard count를 게시한다. B~E의 archive 전송과 소요 시간 자료 게시를 upstream에서 확인했다. 제품 코드·조판·시각 기준은 변경 범위 밖이었다.

- 동일 기준의 [대조 PR](https://github.com/postmelee/rhwp/pull/13)과 [후보 PR](https://github.com/postmelee/rhwp/pull/14)에서 A 3,797개와 A~E 총 14,460개의 그룹·바이너리·이름·결과가 일치했다. A의 기존 skip 12건도 같았다.
- PR 대기는 35분 17초에서 30분 39초, 러너 합계는 284분 6초에서 270분으로 줄었다. A의 두 번째 checkout 9분 25초를 제거했으나 첫 checkout이 4분 39초에서 14분 17초로 늘어 A 러너 합계는 3분 28초 증가했다. 전체 단축량은 1회씩 실행한 관측값이다.
- 로컬 actionlint와 workflow 계약 346개, Node 정책 계약 226개가 통과했다. [upstream Full CI](https://github.com/edwardkim/rhwp/actions/runs/47570877589)와 정책 판정을 포함한 최종 결과는 성공 31개·조건부 생략 5개였다.

## 재시도와 결정

11월 6일~12월 6일 upstream PR 847개·CI 1,591건에서 동일 run 재시도 49건을 확인했다. A 빌드와 테스트를 모두 재실행한 경우가 30건, 둘 다 생략한 경우가 19건이었고 테스트만 재실행한 경우는 없었다. 작성자 외 소유자·협업자의 새 head 실행 31건 중 17건은 둘 다 실행했고 14건은 둘 다 생략했다. 최근 사용 기록과 실제 테스트 보존 결과에 따라 A에는 빌드 checkout 재사용 방식을 채택했다. [재시도 예시](https://github.com/edwardkim/rhwp/actions/runs/42473948444/attempts/2) · [측정 상세 및 종료된 이슈](https://github.com/edwardkim/rhwp/issues/9914)
