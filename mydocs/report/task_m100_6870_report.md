# #6870 여러 쪽 부동 표와 호스트 글줄 복원 결과

- 원본 공개 HWPX의 최신 devel 출력은 4쪽이며 한컴 2020 Hancom PDF Print는 3쪽이었다. 후보 Native/fresh WASM 3쪽 모두 복원했다.
- 공동 문단의 자리차지 표와 어울림 표의 원점, 행 분할 예산, 마지막 조각 뒤 호스트 글줄의 소유권을 맞췄다. 복수 인라인 양식이 차지하는 실제 폭으로 줄을 재구성하며 물리 행 상자와 내용 컷을 구분했다.
- Native/fresh WASM의 원본 3쪽 raw 값은 각각 100.00%, 99.94%, 99.97%. 실제 한컴 HWP 재저장본의 Native 3쪽은 동일하고 fresh WASM은 100.00%, 99.95%, 99.98%. 독립 Print의 표 괘선과 글줄 기준선 ±2px 회귀 통과.
- 전체 nextest 15,449 PASS/0 FAIL, 46 skip. Native Skia 4,257 PASS/0 FAIL/12 ignored, Rust 필수 검사 30단계 통과. 보호 24종 Native/fresh WASM 5,264쪽 모두 공식 TSV 해시 동일. 기여자 공통 공개 웹폰트 검사 8/8 통과.
- [원인 분석과 전쪽 증적](../pr/assets/issue6870/README.md) · [전체 보호문서 결과](../pr/assets/issue6870/protected/comparison.json) · [검증 기록](../pr/assets/issue6870/validation.json).

기준 `b92932c176d99ec3f2d7e8f441d19b2c7fca0354`, 제품 소스 `f67a4761c4`. #10483 병합 뒤 무충돌 리베이스하고 제품·입력 트리 동일성을 확인했다.
