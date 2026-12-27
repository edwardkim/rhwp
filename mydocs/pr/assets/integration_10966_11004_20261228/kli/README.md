# #10994 · HWP5에서 내보낸 HWPX의 마지막 출처 줄

[기여자 PR](https://github.com/edwardkim/rhwp/pull/10994) · [발췌와 출처](../../kli-tail-pagination/README.md) · [HWPX 저장 및 인쇄](../../kli-tail-pagination/hwp5-origin-hwpx/README.md) · [대조표](direct.tsv) · [실행물과 입력 및 페이지별 수치](verification.json)

## 재현 결과

기준판 첫 저장본에서는 표 아래 마지막 출처인 OECD가 2쪽으로 밀렸다. 한컴 인쇄본에는 없는 머리말까지 1쪽 상단에 보였다. 첫 쪽의 실루엣은 두 출력 모두 98%를 넘었지만, 실제 쪽수와 내용 순서가 어긋나 검증에 실패했다. 후보에서는 한컴 인쇄본처럼 마지막 행과 출처 다섯 줄이 1쪽에 함께 있고 머리말이 나타나지 않는다.

| 출력 | 기준 HWPX 1쪽 | 원 PR HWPX 1쪽 | 후보 HWPX 1쪽 | 직접 판독 |
|---|---:|---:|---:|---|
| Native Skia | [98.81%](base/native/hwpx/silhouette.tsv) | [99.97%](../../kli-tail-pagination/hwp5-origin-hwpx/candidate/native/extract-silhouette.tsv) | [100.00%](candidate/native/hwpx/silhouette.tsv) | [기준](base/native/hwpx/review_001.png) · [후보](candidate/native/hwpx/review_001.png) · [겹침](candidate/native/hwpx/overlay_001.png) |
| fresh WASM Canvas2D | [98.80%](base/wasm/hwpx/silhouette.tsv) | [99.94%](../../kli-tail-pagination/hwp5-origin-hwpx/candidate/wasm/extract-silhouette.tsv) | [100.00%](candidate/wasm/hwpx/silhouette.tsv) | [기준](base/wasm/hwpx/review_001.png) · [후보](candidate/wasm/hwpx/review_001.png) · [겹침](candidate/wasm/hwpx/overlay_001.png) |

후보에서 형식별로 확인한 한 쪽 전체의 raw 실루엣은 각각 99.99956%였다. 두 자리 표시값 100.00%에서도 표 머리 대각선 근처에 색상 경계의 차이 1픽셀이 남았다. 각 출력의 HWP와 HWPX는 래스터 해시가 동일하고 한컴 인쇄본 두 개를 그린 래스터도 동일하다. 판정에는 채널별 색상이나 시각 보조값을 대신 쓰지 않았다.

## 재현 조건

- 기준판은 `6bd5ec7e85958a73eb64086b8624e3a4d6e680b6`, 후보의 렌더링 코드는 `f6c071c43d161d68b77876be982bd470f93eb013`다. 기준판은 체리픽 전에 보존한 실행 파일과 WASM을 명시했다. [검증 기록](verification.json)에서 각 실행물과 Visual Sweep 스크립트의 SHA-256을 확인할 수 있다.
- [HWP](../../../../../tests/fixtures/kli-tail-pagination/extracted.hwp)와 [HWPX](../../../../../tests/fixtures/kli-tail-pagination/extracted-hwp5-origin.hwpx)를 각각 [HWP 인쇄본](../../../../../pdf/kli-tail-pagination/extracted-2020.pdf), [HWPX 인쇄본](../../../../../pdf/kli-tail-pagination/extracted-hwp5-origin-2020.pdf)에 대조했다. 두 PDF는 한컴 2020의 Hancom PDF 프린터로 1-up 인쇄했다. 검증 범위는 이 발췌 자료의 전쪽이다. 원 기여자가 보조 자료로 언급한 34쪽 전체판을 독립 재검증한 수치로 해석하지 않는다.
- `rhwp export-hwpx extracted.hwp round1.hwpx --verify-pages --json`을 실행하고 같은 절차로 첫 저장본을 다시 내보냈다. 기준판에서는 1 → 2 → 2쪽, 후보에서는 1 → 1 → 1쪽이다. 두 빌드에서 첫 저장본은 제출 HWPX와 같고, 1·2차 저장본 모두 CLI와 브라우저의 파일 해시가 일치했다.
- Chrome에서 HWP를 열고 `HwpDocument.exportHwpx()`와 재열기를 두 번 반복했다. `pageCount()`, `getPageText()`, `getPageControlLayout()`, `getPageTextLayout()`으로 36행 8열 표와 출처 다섯 줄을 확인했다. HWPX ZIP 내부의 `META-INF/rhwp-hwp5-origin` 항목 이름만 메모리에서 변경한 대조군은 두 판 모두 2쪽이다.
- `scripts/visual_sweep.py --file-target <키> <문서> <인쇄본> --rhwp-bin <실행물> --dpi 96 --compat 2022 --page-workers 1 --embed-fonts=full --font-path <글꼴_디렉터리> --out <결과>`로 인쇄 프로필을 검사했다. 검증 글꼴은 한컴바탕 `HBATANG.TTF`와 한양중고딕 `SPJGT.otf`다. WASM에서는 `--wasm-pkg <같은_판의_web_패키지>`를 추가했다. 기준 HWPX만 `--page 1`로 대응하는 한 쪽을 비교했고, 전체 쪽수 불일치는 그대로 기록했다.
- 같은 PNG를 `--silhouette-only --png-pair <출력> <인쇄본> --page 1`로 다시 채점한 TSV와 직접 판독용 이미지의 raw 수치를 대조했다. [검증 기록](verification.json)에 TSV·PNG 해시와 2px 이웃의 미일치 범위를 보존했다. 원 PR에 함께 제출된 [보호문서 대조](protection.tsv)는 통합 보호 검증 결과를 재사용했다.
