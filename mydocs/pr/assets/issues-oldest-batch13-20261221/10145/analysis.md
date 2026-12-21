# #10145 단 시작 인라인 수식 문단의 앞 간격

이슈에 공개된 합성 HWP5 생성 스크립트로 저장 줄 없는 원본과 저장 줄이 있는
원본을 각각 만들었다. 두 파일 모두 한컴 2020 Hancom PDF 인쇄 성공이다.
두 Print의 첫 단 표지 기준선은 107.6424pt, 둘째 단 표지는 188.5536pt로 같다.
기준 devel에서는 두 호환 모드 모두 둘째 단 표지가 앞 간격을 잃었다.

HWP5 출처의 단 상단에서 인라인 수식과 본문이 같은 문단 앞 간격을 소비한다.
저장 줄이 없거나 원본 첫 줄 좌표가 실제 앞 간격과 일치하는 경우에만 복원한다.
부유 개체/표/별도 줄 수식은 기존 흐름을 유지한다.
공식 Print 기준의 단 표지 상대 좌표를 ±1px로 검사한다.


## 최종 직접 검증

제품 코드 `0002ca6849018a194b892136a215c3c28455ee46`, 기준 `f6b98eddf30265ef308cd05471065ca655442e9b`. 실제 데스크톱 한컴 Print PDF를 96 DPI raw 2px 실루엣으로 비교했다. 전쪽 비교 결과의 소수 두 자리 표시값 기준으로 98% 미달이 없다.

| 문서 | 출력 | 기준 최저 | 후보 최저 | 증적 |
| --- | --- | --- | --- | --- |
| repro_a_nols | native | 25.13% | 100.00% | [TSV](final/native/repro_a_nols/silhouette.tsv) · [review](final/native/repro_a_nols/review-001.png) · [overlay](final/native/repro_a_nols/overlay-001.png) |
| repro_a_withls | native | 25.13% | 100.00% | [TSV](final/native/repro_a_withls/silhouette.tsv) · [review](final/native/repro_a_withls/review-001.png) · [overlay](final/native/repro_a_withls/overlay-001.png) |
| repro_a_nols | wasm | 25.64% | 100.00% | [TSV](final/wasm/repro_a_nols/silhouette.tsv) · [review](final/wasm/repro_a_nols/review-001.png) · [overlay](final/wasm/repro_a_nols/overlay-001.png) |
| repro_a_withls | wasm | 25.64% | 100.00% | [TSV](final/wasm/repro_a_withls/silhouette.tsv) · [review](final/wasm/repro_a_withls/review-001.png) · [overlay](final/wasm/repro_a_withls/overlay-001.png) |
