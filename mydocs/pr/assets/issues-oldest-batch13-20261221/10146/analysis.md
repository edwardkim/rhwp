# #10146 저장 줄 없는 HWPX 복합 인라인 수식의 기준선

이슈 작성자가 공개한 합성 HWPX에서 앞뒤 본문 위치는 최신 devel의 두 호환
모드가 같다. 수식의 내부 기준선은 아직 다르다. 한컴 2020 Hancom PDF의
첫 수식 숫자 기준선은 126.821pt, 기준 devel의 compat 2022는 약 118.06pt,
compat 2024는 약 127.04pt이다.

선언 상자 80.4667px는 현재 자연 수식 폭 81.3467px를 포함하지 못한다.
기존 미계산 호스트 봉인의 자연 표시 원점 선택은 정상적인 포함 프레임(이전
#7873 정본)의 명시된 예약을 보존하기 위한 계약이다. 포함하지 못하는
상자만 일반 paint 기준선 투영을 소비하며, 보호된 상자는 기존대로 유지한다.
문단에서 소비하는 외부 선언 예약은 변경하지 않는다.

두 호환 모드의 독립 기준선 ±1px와 기존 포함 프레임의 자연 paint 원점을
회귀 검사한다.

## 글자 테두리와 복합 분수 첨자 추가 대조

원본은 문단 테두리가 아니라 같은 글자 모양에 연결된 글자 테두리다. 한컴 2020 Print의 실제 2962HU/94% 테두리는 135.53~175.33px이고 기존 후보는 132.27~171.76px이었다. 높이·기준선만 바꾼 독립 대조군에서 2962HU/85% 및 70%는 상단 132.02px을 유지한다. 3500HU/94%는 136.17px, 2400HU/94%는 134.89px이다. 줄 높이의 85%보다 큰 기준선 거리만큼 글자 테두리를 아래로 이동하는 공통 배치 규칙으로 확인했다.

별도 한컴 2020 Print 20쪽에서 본체 900, 1100, 1200, 1500HU와 일반 글자·일반 분수 괄호·단일 위첨자 괄호·복합 분수 첨자 괄호·근호의 분수 위첨자를 대조했다. 1100HU 일반 숫자는 분자보다 19.50px 아래, 복합 괄호의 안쪽 분자는 바깥 위첨자 분자보다 8.95px 아래다. 기존 프레임 표에 없는 크기나 기존 분수 위첨자 계약으로 판단할 수 없는 괄호에서 실제 수식 글리프의 원점과 크기를 소비하도록 후보를 보정했다. 새 Native·WASM 전체 비교 결과는 아래에 기록한다.


## 최종 직접 검증

제품 코드 `0002ca6849018a194b892136a215c3c28455ee46`, 기준 `f6b98eddf30265ef308cd05471065ca655442e9b`. 실제 데스크톱 한컴 Print PDF를 96 DPI raw 2px 실루엣으로 비교했다. 전쪽 비교 결과의 소수 두 자리 표시값 기준으로 98% 미달이 없다.

| 문서 | 출력 | 기준 최저 | 후보 최저 | 증적 |
| --- | --- | --- | --- | --- |
| repro_unpositioned_eq_nolineseg | native | 47.72% | 100.00% | [TSV](final/native/repro_unpositioned_eq_nolineseg/silhouette.tsv) · [review](final/native/repro_unpositioned_eq_nolineseg/review-001.png) · [overlay](final/native/repro_unpositioned_eq_nolineseg/overlay-001.png) |
| repro_unpositioned_eq_nolineseg | wasm | 47.60% | 100.00% | [TSV](final/wasm/repro_unpositioned_eq_nolineseg/silhouette.tsv) · [review](final/wasm/repro_unpositioned_eq_nolineseg/review-001.png) · [overlay](final/wasm/repro_unpositioned_eq_nolineseg/overlay-001.png) |
