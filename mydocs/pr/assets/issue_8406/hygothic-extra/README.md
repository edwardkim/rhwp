# 한컴 PDF의 H2gtrE 가져오기

저장소의 `pdf/issue2164/의견제출서(양식)-hwp-2020.pdf`가 가져오기 입력이며 독립 인쇄 기준입니다. PDF 객체 12의 글꼴 이름은 `INPILL+H2gtrE`입니다. 이 문서에서 해당 글꼴을 쓰는 곳은 1쪽의 제목 다섯 글자와 수신처 일곱 글자입니다. `src/renderer/svg.rs`의 H2GTRE.TTF 파일 대응과 `src/renderer/mod.rs`의 HYGothic-Extra 글꼴 등록 정보를 기준으로 합니다.

## 재현

1. 기준과 후보에서 각각 새 WASM을 초기화하고 `HwpDocument.importPdf(bytes, {layout})`에 `fidelity`와 `editable`을 차례로 전달합니다. `renderPageSvg(0)`의 글꼴과 획을 확인합니다.
2. `exportHwpx()`로 저장한 뒤 새 문서로 엽니다. 이 과정을 한 차례 더 반복합니다. 두 모드의 첫 저장본은 바이트 단위로 같아 [기준](before/import.hwpx)과 [후보](after/import.hwpx)를 한 개씩 보관했습니다.
3. 각 모드에서 원본 PDF를 다시 가져와 `replaceAll("귀하", "귀중", true)`로 편집합니다. HWP 및 HWPX로 각각 두 번 저장해 다시 엽니다. [문자별 추출값](text-runs.tsv)에서 0은 처음, 1과 2는 재개봉 횟수입니다. `edit`는 수신처를 바꾼 경우입니다.
4. `visual_sweep_contributor.render_command`를 통해 실행 계획을 만든 뒤 각 첫 저장본과 원본 PDF를 `scripts/visual_sweep.py --silhouette-only --resume --hwp <HWPX> --pdf <PDF> --key document --rhwp-bin <CLI> --compat 2022 --dpi 96 --page-workers 1 --out <OUT>`로 대조합니다. Native Skia 실행 파일을 지정하고, WASM에서는 같은 소스에서 빌드한 패키지를 `--wasm-pkg`로 전달합니다. `visual_sweep_native_webfonts.prepare`에서 OS 설치 글꼴을 제외하고 공급한 공개 글꼴과 환경을 양쪽에 똑같이 지정합니다. [실측 해시와 공급 내역](measurement.json)을 참고하세요.

## 판독

[잉크 면적](ink.tsv)은 96 DPI의 흰 배경에 합성한 이미지에서 픽셀마다 `(255 - L) / 255`를 더한 값입니다. 왼쪽 위를 원점으로 오른쪽과 아래쪽 경계를 제외한 직사각형을 사용했습니다.

| 영역 | x | y |
|---|---|---|
| 제목 | 270–515 | 63–113 |
| 수신처 | 71–256 | 980–1014 |
| 본문 대조군 | 318–471 | 348–381 |

제목과 수신처의 명시적인 획 폭은 각각 0.64px, 0.4px로 유지됩니다. 글꼴 패밀리가 복원되어 기존 굵기 규칙이 적용됩니다. 공개 대체 글꼴의 윤곽은 원 글꼴과 다르므로 원본과의 면적 차이도 남습니다.

[보호 문서 네 건의 비교표](protection/common/comparison.json)와 [편람 Native 전쪽 결과](protection/handbook/silhouette.tsv)도 함께 확인할 수 있습니다.

## 확인한 범위

제목과 수신처의 위치와 글자 수가 유지됐습니다. 한컴 인쇄 PDF의 제목 면적은 2,665.15px²입니다. Native에서 1,482.47 → 2,131.00px², WASM에서 1,521.33 → 2,135.12px²로 늘었습니다. 가운데 ‘의견제출 요지’의 기존 굵기 차이는 그대로이며 이 글꼴 대응의 대상에서 벗어납니다.

| 출력 | 수정 전 | 수정 후 |
|---|---|---|
| Native Skia | [TSV](before/native/silhouette.tsv) · [비교](before/native/review.png) · [겹쳐 보기](before/native/overlay.png) | [TSV](after/native/silhouette.tsv) · [비교](after/native/review.png) · [겹쳐 보기](after/native/overlay.png) |
| WASM Canvas2D | [TSV](before/wasm/silhouette.tsv) · [비교](before/wasm/review.png) · [겹쳐 보기](before/wasm/overlay.png) | [TSV](after/wasm/silhouette.tsv) · [비교](after/wasm/review.png) · [겹쳐 보기](after/wasm/overlay.png) |
