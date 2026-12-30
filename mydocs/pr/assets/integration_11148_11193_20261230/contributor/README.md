# 기여자 공통 보호 검사

`e9bbb0bdfd`에서 다시 컴파일한 Native Skia와 로컬 fresh WASM으로
`scripts/visual_sweep_contributor.py`를 실행했다. WASM은 macOS의 `scripts/wasm-pack-locked.sh --target web --out-dir pkg --no-opt` 절차를 별도 출력 위치에서 사용했다.
네 문서 모두 각 경로에서 공식 두 자리 표시값 100.00%를 유지했다.
사진 자르기 문서의 반올림 전 값은 99.99756%다. 위·아래 그림의 글자 윤곽과 하단 색 띠에 잔차가 있어 픽셀 일치와 구분한다.
[실행 파일과 입력 해시 및 결과](results.json)에 각 쪽의 비교 그림과 겹침 그림 경로를 기록했다.

| 문서 | Native | WASM |
|---|---|---|
| re-03-latin-only-hancom.hwp | [전쪽](re-03-latin-only-hancom/native/silhouette.tsv) · [비교](re-03-latin-only-hancom/native/review_001.png) · [겹침](re-03-latin-only-hancom/native/overlay_001.png) | [전쪽](re-03-latin-only-hancom/wasm/silhouette.tsv) · [비교](re-03-latin-only-hancom/wasm/review_001.png) · [겹침](re-03-latin-only-hancom/wasm/overlay_001.png) |
| angle-2400.hwpx | [전쪽](angle-2400/native/silhouette.tsv) · [비교](angle-2400/native/review_001.png) · [겹침](angle-2400/native/overlay_001.png) | [전쪽](angle-2400/wasm/silhouette.tsv) · [비교](angle-2400/wasm/review_001.png) · [겹침](angle-2400/wasm/overlay_001.png) |
| pic-crop-01.hwp | [전쪽](pic-crop-01/native/silhouette.tsv) · [비교](pic-crop-01/native/review_001.png) · [겹침](pic-crop-01/native/overlay_001.png) | [전쪽](pic-crop-01/wasm/silhouette.tsv) · [비교](pic-crop-01/wasm/review_001.png) · [겹침](pic-crop-01/wasm/overlay_001.png) |
| shape-group-02.hwp | [전쪽](shape-group-02/native/silhouette.tsv) · [비교](shape-group-02/native/review_001.png) · [겹침](shape-group-02/native/overlay_001.png) | [전쪽](shape-group-02/wasm/silhouette.tsv) · [비교](shape-group-02/wasm/review_001.png) · [겹침](shape-group-02/wasm/overlay_001.png) |
