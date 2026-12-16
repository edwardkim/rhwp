# #10406 전쪽 검증 자료

2026-12-16 Windows에서 코드와 회귀 검사를 포함한 `65f2114de1caeeae89b873e429975c5d403a2dee`를 검증했다. 기준은 `89a59ab8cf05a1b831ab06e299e29ae15c38dd8b`이다. 리베이스 전 빌드와 검증한 커밋 사이에 엔진·빌드 입력의 차이는 없다.

- Native Skia SHA-256은 `3480f9795c0b47db04165a02a16ff252805e9f3ebd4531c0460f89cfe670ec8d`이다.
- 최적화한 fresh WASM SHA-256은 `09ea079b4e954058d7e277003a2c193d104efbd02a03232ea7a347146531b843`이다. Chrome 159.0.8154.59에서 실행했다.
- 소방청 문서는 한컴 2020 인쇄본 두 쪽을 96dpi에서 비교했다. [원본과 기준 PDF의 해시, 수정 전후 결과](../README.md)에 기록한 두 TSV와 이번 전쪽 TSV가 바이트 단위로 일치했다. 아래 표의 쪽 번호는 원본 기준이다. 비교 도구가 한 쪽씩 패널을 만들면서 그림 안의 순번은 p001로 시작한다.
- 편람 HWPX [Native TSV](handbook-native.tsv)는 383쪽 모두 정본과 대조했다. 130쪽은 99.97%, 나머지 382쪽은 100.00%로 표시됐다. 정본보다 낮아진 쪽은 없다.
- 공통 보호 문서는 `visual_sweep_contributor.py --public-webfonts`로 검사했다. Native와 fresh WASM의 전쪽 8건 모두 통과했다. 그림 자르기 문서에서 두 경로의 반올림 전 최저값은 99.99756%다.

| 문서와 쪽 | Native | fresh WASM |
|---|---|---|
| 소방청 1쪽 | [TSV](../native.tsv) · [비교](fire-p1-native-review.png) · [겹쳐 보기](fire-p1-native-overlay.png) | [TSV](../wasm.tsv) · [비교](fire-p1-wasm-review.png) · [겹쳐 보기](fire-p1-wasm-overlay.png) |
| 소방청 2쪽 | [TSV](../native.tsv) · [비교](fire-p2-native-review.png) · [겹쳐 보기](fire-p2-native-overlay.png) | [TSV](../wasm.tsv) · [비교](fire-p2-wasm-review.png) · [겹쳐 보기](fire-p2-wasm-overlay.png) |
| 라틴 본문 1쪽 | [TSV](re-03-latin-only-hancom-native.tsv) · [비교](re-03-latin-only-hancom-native-review.png) · [겹쳐 보기](re-03-latin-only-hancom-native-overlay.png) | [TSV](re-03-latin-only-hancom-wasm.tsv) · [비교](re-03-latin-only-hancom-wasm-review.png) · [겹쳐 보기](re-03-latin-only-hancom-wasm-overlay.png) |
| 좁은 셀 1쪽 | [TSV](angle-2400-native.tsv) · [비교](angle-2400-native-review.png) · [겹쳐 보기](angle-2400-native-overlay.png) | [TSV](angle-2400-wasm.tsv) · [비교](angle-2400-wasm-review.png) · [겹쳐 보기](angle-2400-wasm-overlay.png) |
| 그림 자르기 1쪽 | [TSV](pic-crop-01-native.tsv) · [비교](pic-crop-01-native-review.png) · [겹쳐 보기](pic-crop-01-native-overlay.png) | [TSV](pic-crop-01-wasm.tsv) · [비교](pic-crop-01-wasm-review.png) · [겹쳐 보기](pic-crop-01-wasm-overlay.png) |
| 그룹 도형 1쪽 | [TSV](shape-group-02-native.tsv) · [비교](shape-group-02-native-review.png) · [겹쳐 보기](shape-group-02-native-overlay.png) | [TSV](shape-group-02-wasm.tsv) · [비교](shape-group-02-wasm-review.png) · [겹쳐 보기](shape-group-02-wasm-overlay.png) |

라틴 본문의 세 줄과 좁은 셀의 줄바꿈 위치가 유지된다. 잘라낸 그림 두 개의 테두리와 파란 띠가 같은 자리에 있고 인쇄본의 글자 윤곽은 조금 흐리다. 그룹 도형의 지도 외곽과 섬, 녹색 채움이 유지된다. 소방청 문서에서는 두 쪽 모두 가로선 아래로 쪽번호가 분리되며 WASM의 쪽번호 획이 조금 진하다.
