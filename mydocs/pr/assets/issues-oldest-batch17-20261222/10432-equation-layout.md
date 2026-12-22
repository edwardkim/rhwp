# #10432 중첩 첨자와 수식 경계

제보식 21개와 이중 프라임 크기 15개의 합성 HWPX를 만들고 데스크톱 한글
2024 Hancom PDF Print로 출력했다. 입력과 기준 PDF는 `samples/issue10432/`,
`pdf/issue10432/`에 둔다.

- 중첩 첨자의 첫 글줄은 축소된 내부 첨자의 높이와 구분해 기준선을 연결한다.
- 현대 문서의 붙어 있는 작은따옴표 쌍은 U+2033과 같은 한 글리프로 처리한다.
- rm/it 시작 경계에서 바깥 연산자 간격이 잘못 전파되던 경로를 수정한다.
- 한컴 Print에서 읽은 상대 원점과 글리프 개수를 회귀 검사한다.
- Native 수식 21개 기준 93.38% → 후보 99.54%, 이중 프라임 15개 후보 100.00%.
  최종 fresh WASM은 각각 99.55%, 100.00%이다. 실제 한컴 PDF의 세 프로그램 HCR Batang·Haansoft Batang·HyhwpEQ를 공급했다. 전체 보호문서는 통합 검증 결과에 연결한다.

[수식 후보 overlay](10432/equations-native.png) · [크기 후보 overlay](10432/primes-native.png) · [수식 WASM](10432/equations-wasm.png) · [크기 WASM](10432/primes-wasm.png)
