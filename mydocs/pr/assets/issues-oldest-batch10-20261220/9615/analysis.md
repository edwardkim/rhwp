# #9615 Canvas 보충 메트릭의 유효하지 않은 글자 크기

기준판에서 공개 입력 198.hwpx는 더 이상 예외가 발생하지 않았다. 주변 유효 런을 잃는 일반 경로는 동일 코드로 재현할 수 있었다. 유효한 두 emoji 런의 스타일 중 하나만 0 높이로 지정한 합성 HWPX에서 `InvalidStyle`이 전체 수집을 중단시켰다. 유효하지 않은 스타일에 대한 개별 요청만 건너뛰어 기본 조판과 다른 유효 런 수집은 계속한다. 그 밖의 오류와 응답 검증은 그대로 적용한다.

회귀 입력 `tests/fixtures/issue9615/{valid,mixed}.hwpx`는 합성 재현이며 실제 공개 원본과는 구분한다. 유효한 이웃의 요청 key·font·cluster와 render tree 생성 여부를 검사한다.

Mac 최소 글꼴 집중 검사 PASS (`current-focused-v2.log`).

최종 fresh WASM에서도 공개 198.hwpx 1쪽은 유효한 요청 목록을 반환했고, 합성 유효 입력은 😀·😁, 유효하지 않은 스타일과 섞인 입력은 😁 요청을 정상 반환했다. [실제 재생 로그](final-wasm-replay.txt).
