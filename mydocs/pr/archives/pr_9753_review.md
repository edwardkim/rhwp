# PR #9753 검토 — 그림 교체 뒤 원본 크기와 자르기 경계

## 최종 판정

**메인터너 보정 후 승인.** 교체 그림의 2쪽 인쇄가 HWP·HWPX의 Native·fresh WASM 모두 100.00%를 기록했다. CMYK 그림자가 있는 HWP에서도 원본 치수만 변경되고 그림자 필드는 유지됐다.

[통합 검증 기록](../assets/turbobit-20261202/validation.json) · [보호문서 전쪽 비교](../assets/turbobit-20261202/protected-comparison.tsv)

| 항목 | 값 |
| --- | --- |
| 원 PR·기여자 | [#9753](https://github.com/edwardkim/rhwp/pull/9753), `turbobit`, 대상 `devel` |
| 원 코드·증적 head | `e2eaa88ef1cbcfb2e2116a44198f7ab9e72cf671` · `428fb4dac265189ae6f37fc76478379a18bc9fc2` |
| 통합 기준·메인터너 보정 | `ca27cfa3a9faaed2829e69e8178f4fe43239fe2a` · `1f058df7b32d986280bf776498412f41a6b36391` |
| 관련 이슈·리뷰어 | [#9689 그림 재지정 시 이전 자르기 기준이 남음](https://github.com/edwardkim/rhwp/issues/9689) · `jangster77` |

## 원 PR의 동작

같은 줄의 첫 그림을 작은 PNG로 바꾼 [재현 문서](../assets/issue_9689_picture_replacement/replacement-input.hwp)를 열고, 공개 [원본 HWP](../../../tests/fixtures/issue_7642/no-ls/picture-flow-same-row-no-ls.hwp)에서 추출한 1000×523 JPEG를 `assignPictureImage`로 돌려놓았다. 그림 상자의 크기는 15000×5000 HWPUNIT이며 JPEG의 자르기 기준 크기는 75000×39225 HWPUNIT이다. 최신 `devel`에서는 HWP와 HWPX 모두 실제 JPEG와 자르기 사각형은 돌아오지만 저장된 원본 크기는 이전 PNG의 150×225에 머물렀다. 원 PR은 교체 시 원본 크기도 갱신한다.

독립 대조물은 데스크톱 한컴 2020의 `Hancom PDF` 인쇄물이다. `pdfinfo`에서 `Hwp 2020 0.49.0.0`, `Hancom PDF 1.3.0.550`, 2쪽, 46,130바이트를 확인했다. 한컴 MCP Print 작업은 `360bdd73-11ad-4535-8e64-75e38a4dba0f`이고 SHA-256은 `1ad87bdcb0265492849d495f7a539c37aec00b42e61940023ade8b88c164dad9`이다. [한컴 인쇄 PDF](../../../tests/fixtures/issue_7642/no-ls/picture-flow-same-row-no-ls-print-2020.pdf) · [원본·인쇄물 출처와 해시](../../../tests/fixtures/issue_7642/no-ls/README.md)

## 메인터너 보정 이유와 확인 범위

원 PR은 그림 효과의 끝을 판정하지 못하면 읽기 호환용 위치인 꼬리 오프셋 9에 새 가로·세로 크기를 기록했다. CMYK 그림자가 붙은 HWP 대조군에서 실제 치수는 오프셋 65에 있었다. 원 PR의 대입 코드를 해당 레코드에 적용했더니 그림자 종류 2가 75000으로 바뀌고 그림자 투명도 0.25도 손상됐으며 원래 치수는 150×225 그대로였다. 대조군은 공개 입력의 첫 그림에 효과 필드를 넣어 만든 별도 HWP다.

보정본은 HWP5 효과 필드와 색상 종류별 길이를 판독해 확인한 치수만 갱신한다. 종류를 해석할 수 없는 효과는 원시 바이트를 그대로 보존하고 메모리의 원본 크기와 자르기 사각형을 갱신한다. 이 경우 정의를 모르는 HWP 확장 레코드의 내부 치수까지 변경된다고 보장하지 않는다. 짧은 구형 레코드에는 생략된 효과 플래그와 치수를 채운다. 회귀 검사는 색상 7종에 대해 투명도 필드 유무, 효과 목록, HWP 두 번 저장한 뒤의 원본 바이트와 크기를 확인한다. [회귀 검사](../../../tests/cases/picture_assignment_refreshes_crop_basis.rs) · [한컴 공개 색상 타입 열거형](https://github.com/hancom-io/hwpx-owpml-model/blob/1453388472c703a4b299a0834f425cdac16644b9/OWPML/Class/enumdef.h#L1735-L1744)


최소 글꼴 환경의 Native 집중 회귀에서 그림 교체 세 검사(기존 교체·자르기, 색상 7종의 그림자, 불명 효과와 구형 레코드)가 모두 통과했다.

## 전쪽 시각 검증과 실제 저장

통합 코드 `b12c034fd2672ab42ad126d146db52b31b2045f1`의 fresh WASM 공개 API에서 그림을 교체했다. HWP와 HWPX로 각각 저장하고 HWP→HWP, HWP→HWPX, HWPX→HWP, HWPX→HWPX로 다시 저장해 열었을 때 매번 그림 두 개의 바이트와 2쪽 구성이 유지됐다. 첫 저장본의 실제 HWP 레코드와 HWPX XML도 독립적으로 읽었다. 두 형식 모두 첫 그림의 자르기와 원본 크기는 75000×39225였고, 이웃 그림은 원속성을 유지했다. [저장 필드 대조](../assets/turbobit-20261202/pr-9753/saved-records.json) · [CMYK 그림자 레코드 74바이트 대조](../assets/turbobit-20261202/pr-9753/shadow-effect-records.json)

Visual Sweep에서 각 저장본의 전쪽을 같은 한컴 Print PDF로 대조했다. 다음 값은 96 DPI, 2px 이웃 raw 실루엣이며, 비교 세대 옵션은 한컴 2020 인쇄에 해당하는 `--compat 2022`다.

| 형식과 출력 경로 | 현재 devel 1쪽 / 2쪽 | 원 PR 후보 1쪽 / 2쪽 | 통합 후보 1쪽 / 2쪽 | 통합 후보 2쪽 증적 |
| --- | --- | --- | --- | --- |
| HWP Native | 100.00% / 62.31% | 100.00% / 100.00% | 100.00% / 100.00% | [raw](../assets/turbobit-20261202/pr-9753/candidate-native-hwp-p002-raw.png) · [review](../assets/turbobit-20261202/pr-9753/candidate-native-hwp-p002-review.png) · [overlay](../assets/turbobit-20261202/pr-9753/candidate-native-hwp-p002-overlay.png) |
| HWPX Native | 100.00% / 62.31% | 100.00% / 100.00% | 100.00% / 100.00% | [raw](../assets/turbobit-20261202/pr-9753/candidate-native-hwpx-p002-raw.png) · [review](../assets/turbobit-20261202/pr-9753/candidate-native-hwpx-p002-review.png) · [overlay](../assets/turbobit-20261202/pr-9753/candidate-native-hwpx-p002-overlay.png) |
| HWP fresh WASM | 100.00% / 62.34% | 100.00% / 100.00% | 100.00% / 100.00% | [raw](../assets/turbobit-20261202/pr-9753/candidate-wasm-hwp-p002-raw.png) · [review](../assets/turbobit-20261202/pr-9753/candidate-wasm-hwp-p002-review.png) · [overlay](../assets/turbobit-20261202/pr-9753/candidate-wasm-hwp-p002-overlay.png) |
| HWPX fresh WASM | 100.00% / 62.31% | 100.00% / 100.00% | 100.00% / 100.00% | [raw](../assets/turbobit-20261202/pr-9753/candidate-wasm-hwpx-p002-raw.png) · [review](../assets/turbobit-20261202/pr-9753/candidate-wasm-hwpx-p002-review.png) · [overlay](../assets/turbobit-20261202/pr-9753/candidate-wasm-hwpx-p002-overlay.png) |

원 PR 본문에 실린 TSV 8개 모두 SHA-256을 검산했다. Native와 WASM의 원 PR 후보 TSV 네 개는 파일 해시까지 동일하다. [원 PR 제출표](../assets/turbobit-20261202/pr-9753/submitted-tables.json) · [형식·백엔드별 전체 재측정 TSV](../assets/turbobit-20261202/pr-9753/comparison.tsv) · [입력·바이너리·WASM 해시](../assets/turbobit-20261202/pr-9753/verification.json)

한컴 인쇄본에서 왼쪽 그림은 낮고 오른쪽 그림은 높으며, 왼쪽 그림 바로 아래에 “다음문단”이 있다. 아래의 같은 2쪽에서 그림 내용·자르기·공통 배치와 후속 문단을 확인할 수 있다. [devel의 2쪽 raw](../assets/turbobit-20261202/pr-9753/base-native-hwp-p002-raw.png) · [한컴 Print 2쪽 raw](../assets/turbobit-20261202/pr-9753/hancom-p002.png)

Studio에서 기준·후보가 각각 직접 복원한 HWP 2쪽을 편집 화면으로 열었다. 파일 BLAKE3가 각 브라우저 문서 지문과 일치했다. Canvas2D와 소프트웨어 CanvasKit 모두 같은 경로의 변경 전·후 화면에서 달라진 RGB 픽셀이 0개였다. CanvasKit은 그림 2개를 준비했다. 이 대조는 화면 경로의 호환성을 검사하며 위 표의 인쇄 경로에서 관측한 자르기 복원과 구분한다. [Studio의 실제 입력·백엔드·픽셀 비교](../assets/turbobit-20261202/pr-9753/studio/results.json) · [Canvas2D 2쪽](../assets/turbobit-20261202/pr-9753/studio/candidate-canvas2d-p002.png) · [CanvasKit 2쪽](../assets/turbobit-20261202/pr-9753/studio/candidate-canvaskit-p002.png)


### 같은 입력으로 다시 확인하기

저장소 루트에서 대상 head로 빌드한 WASM 패키지를 넘긴다. 아래 예는 확인한 문단 1의 첫 그림에 원래 JPEG를 대입하고 HWP와 HWPX를 각각 저장한다.

```sh
node --input-type=module - ./pkg <<'JS'
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { pathToFileURL } from "node:url";
const pkg = path.resolve(process.argv[2]);
const api = await import(pathToFileURL(path.join(pkg, "rhwp.js")));
await api.default({ module_or_path: fs.readFileSync(path.join(pkg, "rhwp_bg.wasm")) });
const directory = "mydocs/pr/assets/issue_9689_picture_replacement";
const original = new api.HwpDocument(fs.readFileSync("tests/fixtures/issue_7642/no-ls/picture-flow-same-row-no-ls.hwp"));
const changed = new api.HwpDocument(fs.readFileSync(path.join(directory, "replacement-input.hwp")));
const jpeg = original.getControlImageData(0, 1, "[]", 0);
assert.equal(JSON.parse(changed.assignPictureImage(0, 1, "[]", 0, jpeg, 1000, 523, "jpg")).ok, true);
const out = "output/pr9753-replay";
fs.mkdirSync(out, { recursive: true });
for (const [ext, bytes] of [["hwp", changed.exportHwp()], ["hwpx", changed.exportHwpx()]]) {
  assert.deepEqual(Buffer.from(bytes), fs.readFileSync(path.join(directory, "restored." + ext)));
  fs.writeFileSync(path.join(out, "restored." + ext), bytes);
}
changed.free();
original.free();
JS
```

통합 후보에서 위와 같이 만든 [HWP](../assets/issue_9689_picture_replacement/restored.hwp)와 [HWPX](../assets/issue_9689_picture_replacement/restored.hwpx)는 원 PR 제출 파일과 바이트 단위로 일치했다. 각 SHA-256은 `e05afacbb6afd1718c79725b73441d81885385cc2387a71441ee571551966cd8`와 `59360142e3b82ccb01b72668854df7bb6bd083797e6f5af31f15fb881b138f64`다.

## Merge 후 contributor PR comment 계획

공통 회귀·보호 문서와 통합 head CI 결과는 통합 검토 기록에 연결한다. 병합 뒤 기여자에게 원 PR의 그림 크기 수정과 메인터너의 그림자 필드 보정을 나누어 설명하고 같은 2쪽의 raw·review·overlay를 이미지로 게시한다.

2쪽은 HWP와 HWPX 모두 Native 100.00%, fresh WASM 100.00%다. 한컴 2020 Hancom PDF Print를 pdftoppm으로 96 DPI에서 비교한 점, 그림 상자 안의 복원 내용과 이웃 그림·다음 문단의 배치를 함께 알린다. `comparison.tsv` 및 위 표의 Native·WASM 페이지 증적을 병합 SHA로 고정한다.
