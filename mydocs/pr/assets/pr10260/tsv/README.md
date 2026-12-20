# PR #10260의 쪽별 원본 TSV

[검토 기록](../../../archives/pr_10260_review.md)과 [입력 및 비교 조건](../provenance.tsv)을 함께 확인한다.
기준 `4782f3f6ab`과 기여자 변경을 반영한 `06f3f36ea1`의 Native 및 최적화 WASM으로 측정했다.
`6017375164`와 메인테이너 보완본 `2f020cbae1`은 각각 이 두 빌드와 제품 소스가 동일하다.
시험 글꼴을 바꾼 뒤 두 수식 문서를 [다시 출력해 비교](../visual-replay.tsv)했다.

| 출력 | 원 수식 글꼴 없음 | 원 수식 글꼴 공급 | 보호 문서 |
| --- | --- | --- | --- |
| 기준 Native | [14종](base/native/absent/) | [14종](base/native/supplied/) | [24종](base/native/protected/) |
| 기준 WASM | [14종](base/wasm/absent/) | [14종](base/wasm/supplied/) | [24종](base/wasm/protected/) |
| 후보 Native | [14종](candidate/native/absent/) | [14종](candidate/native/supplied/) | [24종](candidate/native/protected/) |
| 후보 WASM | [14종](candidate/wasm/absent/) | [14종](candidate/wasm/supplied/) | [24종](candidate/wasm/protected/) |

14종은 [목표 문서 11종](../target.tsv)과 [추가 대조 3종](../control.tsv)이다.
[보호 문서 대조](../protected.tsv)에는 정본 하한과 기존 차이를 함께 남겼다.
