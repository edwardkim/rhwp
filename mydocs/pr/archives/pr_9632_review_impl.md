# PR #9632 메인테이너 보정 구현

원 head는 `caafbceb146bc3595d295c46e2aa9b165266e71b`이며 최신 devel 비교 기준은 `a85b3941fb85e1331f5feaf95746c7b3c05784f2`다.

## 보정 범위

원 PR은 단 정의만 든 빈 칸 문단에 합성 줄을 만들고, 글 앞으로 표의 잔여 행을 다음 쪽에 보존했다. `grow-tail-only-continuation.hwpx`에서는 새 전체 행 처리 분기가 기존 셀 유닛 컷에 앞서면서 1쪽 하단 괘선이 독립 한컴 Print보다 약 2px 내려갔다. `src/renderer/typeset/controls/decoration_table.rs`에서 기존 셀 컷을 먼저 사용하도록 했다. 컷이 있으면 현재 쪽의 괘선과 다음 쪽의 시작을 같은 소유 결과에서 읽는다. 컷이 없고 모든 내용이 들어간 행에는 원 PR의 전체 행 보존을 적용한다.

## 검증

기존 `pdf/pr9349-cell-floats/grow-tail-only-continuation-2020.pdf`에 96 DPI로 비교했다. 보정 전 Native 1쪽 raw 99.19%, 보정 후 두 쪽 100.00%였다. 1쪽 `NESTED 00`부터 `NESTED 35` 및 `END`, 2쪽 나머지 행의 소속은 유지했다. 원 #9440의 단 정의와 제어 없는 대조군, 마지막 행이 들어가는 장식 표, 잔여 행이 다음 쪽에 가는 장식 표, 여러 높이의 대조군은 보정본 Native에서 모두 전쪽 100.00%였다. 별도 한컴 2024 재저장 대조군은 최신 devel과 보정 후보에서 조판 2024, 전 2쪽 Native 100.00%였다.

## 식별자

- 로컬 보정 commit `f27e5149fbf5628a34bb3c333186636018fca16f`
- 정확한 최신 devel 검증 commit `e0994db754e28bf66849fc29736f21937df0e934`
- 검증 tree `4716d159f100bc409b07260a24e84b6e2a98db73`

새 WASM에서도 하단 괘선 사례는 두 쪽 모두 100.00%로 복원됐다. Native와 fresh WASM의 두 쪽 review 및 1쪽 overlay를 직접 읽었다. 원 #9440의 행 보존 대조군은 fresh WASM 전쪽 최저 99.99%, 잔여 행 이월과 높이 대조군은 100.00%였다. 같은 Mac에서 관측한 보정 전 수치를 유지했다. Studio 파일 열기에서도 해당 패키지 바이트의 SHA-256과 각 문서의 쪽수·내용 소속을 확인했다.

원본 HWPX의 첫 쪽 바깥 표 상·하단 괘선 간격을 기존 한컴 PDF의 벡터 선분에서 측정했다. 기존 행 소속·상하 관계 검사에 한컴 Print의 96 DPI 하단 괘선 중심 y=1304.37px를 기준으로 ±2px 검사를 추가했다. 원 PR의 하단 중심은 y=1306.413px로 해당 검사가 실패했다. 보정 코드에서 같은 검사를 포함한 중첩 표 6건, 표 이월 2건, 단 정의 3건이 통과했다. [전쪽 TSV와 대표 판독](../assets/pr_9632/maintainer-correction/README.md)
