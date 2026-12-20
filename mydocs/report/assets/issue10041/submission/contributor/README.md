# 공통 시각 검증 4종

#10041 제출 후보의 Native Skia와 최적화 WASM을 공개 원본 4종의 한컴 인쇄 PDF와 96 DPI로 비교했다. 각 원본은 1쪽이며, 두 출력 모두 네 쪽의 공식 실루엣 표시값이 100.00%였다. 그림 자르기 표본은 반올림 전 99.99756%였다.

렌더러 소스는 `8b246ee2439456bab9bdc044811390f777917a91`이다. [실행 결과](contributor-gate.json)에 8건의 판정과 입력·PDF·실행 파일·WASM·TSV·PNG의 SHA-256을 담았다. [검사 목록](../../../../../../scripts/data/contributor_visual_gate.json)에서 원본과 기준 PDF의 조합을 확인할 수 있다.

| 원본·기준 PDF | 출력 | 전쪽 TSV | 비교 그림 | 겹쳐 보기 |
| --- | --- | --- | --- | --- |
| [re-03-latin-only-hancom.hwp](../../../../../../samples/re-03-latin-only-hancom.hwp) · [한컴 PDF](../../../../../../pdf/re-03-latin-only-hancom-hwp-2020.pdf) | Native Skia | [1쪽](re-03-latin-only-hancom/native/silhouette.tsv) | [비교](re-03-latin-only-hancom/native/review_001.png) | [오버레이](re-03-latin-only-hancom/native/overlay_001.png) |
| [re-03-latin-only-hancom.hwp](../../../../../../samples/re-03-latin-only-hancom.hwp) · [한컴 PDF](../../../../../../pdf/re-03-latin-only-hancom-hwp-2020.pdf) | 브라우저 WASM | [1쪽](re-03-latin-only-hancom/wasm/silhouette.tsv) | [비교](re-03-latin-only-hancom/wasm/review_001.png) | [오버레이](re-03-latin-only-hancom/wasm/overlay_001.png) |
| [angle-2400.hwpx](../../../../../pr/assets/issue_8371/angle-narrow/angle-2400.hwpx) · [한컴 PDF](../../../../../pr/assets/issue_8371/angle-narrow/angle-2400-2020.pdf) | Native Skia | [1쪽](angle-2400/native/silhouette.tsv) | [비교](angle-2400/native/review_001.png) | [오버레이](angle-2400/native/overlay_001.png) |
| [angle-2400.hwpx](../../../../../pr/assets/issue_8371/angle-narrow/angle-2400.hwpx) · [한컴 PDF](../../../../../pr/assets/issue_8371/angle-narrow/angle-2400-2020.pdf) | 브라우저 WASM | [1쪽](angle-2400/wasm/silhouette.tsv) | [비교](angle-2400/wasm/review_001.png) | [오버레이](angle-2400/wasm/overlay_001.png) |
| [pic-crop-01.hwp](../../../../../../samples/pic-crop-01.hwp) · [한컴 PDF](../../../../../../pdf/pic-crop-01-2022.pdf) | Native Skia | [1쪽](pic-crop-01/native/silhouette.tsv) | [비교](pic-crop-01/native/review_001.png) | [오버레이](pic-crop-01/native/overlay_001.png) |
| [pic-crop-01.hwp](../../../../../../samples/pic-crop-01.hwp) · [한컴 PDF](../../../../../../pdf/pic-crop-01-2022.pdf) | 브라우저 WASM | [1쪽](pic-crop-01/wasm/silhouette.tsv) | [비교](pic-crop-01/wasm/review_001.png) | [오버레이](pic-crop-01/wasm/overlay_001.png) |
| [shape-group-02.hwp](../../../../../../samples/shape-group-02.hwp) · [한컴 PDF](../../../../../../pdf/shape-group-02-hwp-2020.pdf) | Native Skia | [1쪽](shape-group-02/native/silhouette.tsv) | [비교](shape-group-02/native/review_001.png) | [오버레이](shape-group-02/native/overlay_001.png) |
| [shape-group-02.hwp](../../../../../../samples/shape-group-02.hwp) · [한컴 PDF](../../../../../../pdf/shape-group-02-hwp-2020.pdf) | 브라우저 WASM | [1쪽](shape-group-02/wasm/silhouette.tsv) | [비교](shape-group-02/wasm/review_001.png) | [오버레이](shape-group-02/wasm/overlay_001.png) |

라틴 본문의 세 줄과 좁은 셀의 괄호 줄바꿈이 두 출력에서 한컴 인쇄와 대응한다. 두 그림 띠의 잘린 가장자리와 그룹 도형의 외곽·채움 위치도 대표 그림으로 확인했다.

같은 소스로 빌드한 실행 파일과 WASM 패키지를 준비한 뒤 저장소 루트에서 실행한다.

```sh
venv/bin/python scripts/visual_sweep_contributor.py --rhwp-bin target/pr-review/release-test/rhwp --wasm-pkg pkg --out output/contributor-gate
```
