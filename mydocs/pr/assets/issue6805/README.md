# #6805 쪽 제한 자리차지 그림 검증

기여자가 공개한 익명화 [재현 원본](https://github.com/edwardkim/rhwp/issues/6805)을 저장소에 보존하고 독립 [한컴 2020 Print](../../../../pdf/issue6805/repro_floating_pic-2020.pdf)를 비교했다. [MCP 영수증](print-receipt.json). 입력과 PDF 해시는 영수증에 기록했다.

최초 기준 SHA `24b460ac686e2a589c2578eca3c636b857eeba3b`, 보정 코드 `4fb8ca16d9`. #10474 병합 후 충돌 없이 기준 `d8c0d4b56acca2ca310b363d75f668a700c60f41`로 리베이스했으며 Rust 렌더링 source는 동일하다. 최종 검증 SHA `7de5e465d4fd0141e1510c436d1d26e4d7866737`. 96 DPI raw 실루엣 판정. 두 backend 모두 6쪽이며 1·2쪽의 그림 소속을 복구했다. 3~6쪽은 기존 수준을 유지했다.

- Native [기준 전쪽 TSV](native/base/silhouette.tsv) · [후보 전쪽 TSV](native/fixed/silhouette.tsv) · [2쪽 review](native/fixed/review-002.png) · [2쪽 overlay](native/fixed/overlay-002.png).
- fresh WASM [기준 전쪽 TSV](wasm/base/silhouette.tsv) · [후보 전쪽 TSV](wasm/fixed/silhouette.tsv) · [2쪽 review](wasm/fixed/review-002.png) · [2쪽 overlay](wasm/fixed/overlay-002.png).

1·2·5쪽에서 Native와 fresh WASM이 각각 100.00%로 확인되어, 독립 PDF의 그림 bbox를 96 DPI로 환산한 좌표를 회귀 검사의 ±1px 기대값으로 사용했다.

## 신규 fixture 코퍼스 진단

기준 `d8c0d4b56acca2ca310b363d75f668a700c60f41`과 후보 `002e33e0510cb32438fb6e745720abb7bc540f3d`에서 같은 신규 원본의 `layout-anomaly --json`을 대조했다. 두 판 모두 `offCanvasCount=1`, `overflowCount=1`, `textOverlapCount=0`, 6쪽이고 진단의 페이지·노드·bbox도 동일하다. 4쪽 `TextLine26`은 원본의 큰 저장 줄 상자를 보고하지만 실제 글자는 한컴 Print의 y888.55~911.34px 범위에 있다. 해당 쪽은 두 backend에서 99.96%로 유지됐다. [진단 전후 JSON](layout-anomaly-comparison.json)에 원본/PDF SHA와 실제 진단을 남겼다. 새 fixture 규약 4.3.1에 따라 기존 수치와 동일한 두 원장의 행 및 독립 6쪽 정답지 행을 등록한다.

## 전체 검증

[최종 검증 기록](validation.json) · [보호 비교 48 데이터셋·5,264쪽](protected/comparison.json) · [후보 정본 형식 전쪽 TSV](protected/candidate.tsv) · [기여자 공통 보호 검사 8건 전쪽 TSV와 대표 PNG](contributor-gate/comparison.json). 전체 회귀 15,445 PASS/0 FAIL/46 skip, Native Skia 라이브러리·통합 모듈 4,257 PASS/0 FAIL/12 ignored. 보호 모든 표시값 동일.
