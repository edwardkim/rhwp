# PR #9701 검토 — 고정 커밋에서 한컴 Print 원본 추가·변경 탐지

**승인.** 검토한 코드 head는 `99adf54f75cb38e5d79629610a609f71c5d0ac5e`이고 기준 devel은 `a85b3941fb85e1331f5feaf95746c7b3c05784f2`다. 명시한 두 커밋의 Git tree에서 네 검증 경로의 HWP/HWPX를 대조한다. 추가·교체된 일반 파일의 실제 바이트에서 SHA-256을 계산하고 삭제와 비정규 파일의 상태를 각각 남긴다. 동일 내용의 새 경로와 기존 경로의 바이트 교체를 구분한다.

- 실제 Git 테스트로 동일 입력 재실행, 작업 트리 변동, 한글 경로, 삭제, symlink, 동명 바이트 교체와 이동 ref 거절을 확인했다. `python3 -m unittest discover -s tools/oracle_public/tests` 60건이 통과했다.
- 고정 Git 객체를 사용해 `d8c68ada` → `a85b3941`의 원본 변경 0건과 `2f4f60fb` → `584aee2f`의 원본 추가 459건을 확인했다.
- [코드 head의 CI](https://github.com/edwardkim/rhwp/actions/runs/46601287377), [Print 영수증 색인 검사](https://github.com/edwardkim/rhwp/actions/runs/46601287184), [코드 분석](https://github.com/edwardkim/rhwp/actions/runs/46601287305)이 성공했다. 변경 범위는 검증 원본 조사 도구와 테스트, 사용 지침이다. 렌더러와 기준 PDF는 기존 출력 조건을 유지한다.
- 리뷰 기록이 포함된 최종 head의 필수 검사 후 병합한다. 신규 원본의 실제 인쇄 및 색인 연결은 [#9700](https://github.com/edwardkim/rhwp/issues/9700)에서 이어서 추적한다.
