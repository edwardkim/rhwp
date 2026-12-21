# #10074 TAC 그림과 글앞 도형의 앵커 분리

1단 및 2단 HWPX에서 끝 문단 안에 11000HU 정사각형 TAC 그림과 용지 하단 `IN_FRONT_OF_TEXT` 도형을 배치했다. 같은 위치의 그림과 도형을 서로 다른 문단에 둔 두 대조군도 만들었다. 기준 devel에서는 같은 문단인 경우 1단 5개 문단, 2단 3개 문단이 본문 하단을 넘어 `LAYOUT_OVERFLOW`로 떨어졌다. 대조군은 overflow가 없다. 한컴 2020 / Hancom PDF에서는 두 경우 모두 앞 본문이 단 상단에 정상 출력된다.

재조판 인라인 도형 resolver가 글앞·글뒤 도형까지 `AbsolutePageFrame`으로 발행해 레이아웃의 단 시작 y가 하단 도형의 바닥으로 이동했다. 실제 절대 페인트 원점을 보존하면서 본문 흐름을 소비하지 않는 `AbsoluteOverlay` 소유를 구분한다. 자리차지하는 저장 프레임의 기존 단 시작 예약은 유지한다.


## 최종 직접 검증

제품 코드 `0002ca6849018a194b892136a215c3c28455ee46`, 기준 `f6b98eddf30265ef308cd05471065ca655442e9b`. 실제 데스크톱 한컴 Print PDF를 96 DPI raw 2px 실루엣으로 비교했다. 전쪽 비교 결과의 소수 두 자리 표시값 기준으로 98% 미달이 없다.

| 문서 | 출력 | 기준 최저 | 후보 최저 | 증적 |
| --- | --- | --- | --- | --- |
| 10074-1col-same | native | 51.21% | 100.00% | [TSV](final/native/10074-1col-same/silhouette.tsv) · [review](final/native/10074-1col-same/review-001.png) · [overlay](final/native/10074-1col-same/overlay-001.png) |
| 10074-1col-split | native | 100.00% | 100.00% | [TSV](final/native/10074-1col-split/silhouette.tsv) · [review](final/native/10074-1col-split/review-001.png) · [overlay](final/native/10074-1col-split/overlay-001.png) |
| 10074-2col-same | native | 63.33% | 100.00% | [TSV](final/native/10074-2col-same/silhouette.tsv) · [review](final/native/10074-2col-same/review-001.png) · [overlay](final/native/10074-2col-same/overlay-001.png) |
| 10074-2col-split | native | 100.00% | 100.00% | [TSV](final/native/10074-2col-split/silhouette.tsv) · [review](final/native/10074-2col-split/review-001.png) · [overlay](final/native/10074-2col-split/overlay-001.png) |
| 10074-1col-same | wasm | 51.20% | 100.00% | [TSV](final/wasm/10074-1col-same/silhouette.tsv) · [review](final/wasm/10074-1col-same/review-001.png) · [overlay](final/wasm/10074-1col-same/overlay-001.png) |
| 10074-1col-split | wasm | 100.00% | 100.00% | [TSV](final/wasm/10074-1col-split/silhouette.tsv) · [review](final/wasm/10074-1col-split/review-001.png) · [overlay](final/wasm/10074-1col-split/overlay-001.png) |
| 10074-2col-same | wasm | 63.30% | 100.00% | [TSV](final/wasm/10074-2col-same/silhouette.tsv) · [review](final/wasm/10074-2col-same/review-001.png) · [overlay](final/wasm/10074-2col-same/overlay-001.png) |
| 10074-2col-split | wasm | 100.00% | 100.00% | [TSV](final/wasm/10074-2col-split/silhouette.tsv) · [review](final/wasm/10074-2col-split/review-001.png) · [overlay](final/wasm/10074-2col-split/overlay-001.png) |
