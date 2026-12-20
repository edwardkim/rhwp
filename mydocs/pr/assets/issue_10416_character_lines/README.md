# #10416 가운데 선과 이중 물결선 검증

2026-12-17 · [문제와 구현](../../../report/task_m100_10416_report.md) · [이슈](https://github.com/edwardkim/rhwp/issues/10416)

## 편집과 저장

[시험용 원본](../../../../samples/issue10416/character-lines.hwpx)을 열고 그대로 HWPX로 저장했다.
두 실행 경로에서 `devel`은 `CENTER` 2개와 `DOUBLEWAVE` 4개를 모두 잃었고 수정본은 6개를 모두 보존했다.
같은 소스에서 생성한 Native와 브라우저 저장본의 SHA-256도 같았다.
[빌드 및 저장본별 해시](builds.tsv)와 [부분 편집 후 반복 저장 기록](../../../report/assets/issue10416/roundtrip.tsv)을 함께 확인할 수 있다.

| 빌드 | Native | 브라우저 WASM | 가운데 선 | 이중 물결선 |
| --- | --- | --- | ---: | ---: |
| `devel` | [99.91%](lines-base-native.tsv) | [99.91%](lines-base-wasm.tsv) | 0 | 0 |
| 수정본 | [100.00%](native/lines.tsv) | [100.00%](wasm/lines.tsv) | 2 | 4 |

왼쪽 두 수치는 저장 전 원문을 각 빌드에서 열어 [한컴 독립 인쇄본](../../../../pdf/issue10416/character-lines-2024.pdf)과 비교한 값이다.
오른쪽 두 개수는 저장한 `Contents/header.xml`에서 확인했다. 화면의 실루엣만으로는 속성 유실을 가려내기 어렵다.
한컴 원본 인쇄, Native Skia, 브라우저 인쇄의 확대 그림을 위쪽에, SVG, Studio Canvas2D, Studio CanvasKit을 아래쪽에 배치했다.
이중 물결선은 한컴이 더 촘촘하고 진하다. 열 문단의 장식 순서, 가운데 선과 독립 취소선이 겹치는 위치 및 색을 대조했다.

![글자 장식의 출력 경로별 대조](backend-detail.png)

- 원본 1쪽의 [Native 비교](lines-p001-native-review.png)와 [겹침](lines-p001-native-overlay.png), [WASM 비교](lines-p001-wasm-review.png)와 [겹침](lines-p001-wasm-overlay.png)을 확인했다.
  `devel`의 [Native](lines-p001-base-native.png)와 [WASM](lines-p001-base-wasm.png)도 같은 원본으로 검사했다.
- [Native Skia](lines-p001-skia.png), [SVG](lines-p001-svg.png), [Studio Canvas2D](lines-p001-canvas2d.png), [Studio CanvasKit](lines-p001-canvaskit.png)을 비교했다.
  Chrome 156에서 각 화면이 요청한 렌더러로 실행됐고, 받아온 WASM 응답 3건의 해시가 검증용 패키지와 같았다.
  CanvasKit 소프트웨어의 기본 설정과 호환 설정에서 생성한 화면 또한 같았다.
- 그림 밑줄은 [Native 비교](mixed-p001-native-review.png)와 [겹침](mixed-p001-native-overlay.png), [WASM 비교](mixed-p001-wasm-review.png)와 [겹침](mixed-p001-wasm-overlay.png) 및 [반복 간격](../../../report/assets/issue10416/repeat.tsv)을 확인했다.
- [입력별 19쪽 전쪽 수치와 해시](../../../report/assets/issue10416/controls.tsv)에 대응하는 [Native TSV 13개](native)와 [WASM TSV 13개](wasm)는 측정한 PNG를 `--silhouette-only --png-pair`로 재채점해 대조했다. 원래 출력은 96 DPI다.

## 검증 파일

[입력과 인쇄본별 해시](source-files.tsv)는 [반복 저장 검사](../../../report/assets/issue10416/roundtrip.tsv)의 파일도 포함한다.
공개 입력에서 만든 중간 파일을 측정에 먼저 사용하고, 보존할 파일을 아래 경로에 배치했다.
`b74b078ef987cc9f74dc238dba76296387b88f11`의 Git 객체와 측정 파일을 비교해 입력·인쇄본·연결 그림 78개가 모두 바이트 단위로 같음을 확인했다.

- [대조본](../../../../tests/fixtures/issue10416)의 `hancom`은 원본을 한/글 2024로 변환한 파일이다.
  `unmodified-2`와 `edited-2`는 무편집 및 각 문단 앞 다섯 글자 편집 뒤 각각 두 번째로 저장한 결과다.
  `legacy`는 이전 표기 `DOUBLE_WAVE`로 저장된 대조본이며 `center`는 가운데 선과 독립 취소선의 모양 조합을 바꿨다.
  `top`과 `bottom`은 위쪽과 아래쪽 선을 각각 열 종류로 지정했다.
- [원본 인쇄 기록](../../../report/assets/issue10416/print-receipts.json)과 [추가 인쇄 기록](../../../report/assets/issue10416/control-print-receipts.json)은 전처리 없이 한/글 2024에서 한 면에 한 쪽을 인쇄한 작업이다.
  [보조 인쇄 기록](auxiliary-prints.tsv)의 HWP 세 건은 `scripts_disabled`가 기록된 별도 대조다. 독립 기준으로 사용하지 않았다.
  원본과 무편집 HWP·HWPX 재인쇄, 부분 편집 HWP와 HWPX의 재인쇄를 각각 96 DPI로 대조해 각 그룹 안에서 다른 픽셀이 0개임을 확인했다.

## 정본과 현재 devel 대조

- 기준 `11684e841d8009d31b2277f80c254c2fef1e34bf`, 제품 변경 `11601183d36b023047a12d1997a5515de4338cf2`, 검증 시점 `0076f3a5bd108c48da56eb714b87a862e397e4db`.
- [정본](../visual-protected-baseline/final.tsv) 기록 커밋 `9890971b6b2e45b6560fa5b9b81daf4d7066464b`.
  [매니페스트](../visual-protected-baseline/manifest.json)의 `table_sha256`과 TSV의 실제 해시 `e9996c777f1d21726fa80a527968aa73d630ed4dcf877f034e9193463ec1d9e2`가 같다.
  매니페스트 SHA-256은 `e13cd4965bc6cb060bdc9c42c4bc4c2369235539759568fdd124ac4b89139715`다.
- Linux에서 문서 24종의 입력·독립 PDF 해시, 조판 세대, 출력 경로, 쪽 번호로 대응하고, 두 빌드에서 실제 이미지와 TSV의 해시를 재확인했다.
  OS 전용 코드 변경은 없다. Native는 Skia, 최적화한 WASM은 Chrome의 Canvas2D 인쇄 경로를 사용했다.
  처음에 `devel` 빌드가 직전에 사용한 후보의 WASM을 재사용했다. 그 결과를 제외하고 다시 컴파일한 뒤 위의 저장 결과와 실행 파일 해시로 각 빌드를 구별했다.

| 경로 | 전쪽 | 정본보다 낮음 | 정본보다 높음 | devel 대비 하락 | 정밀 수치 차이 | PNG 차이 | 누락 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [Native](protected-native.tsv) | 2,632 | 430 | 32 | 0 | 0 | 0 | 0 |
| [WASM](protected-wasm.tsv) | 2,632 | 210 | 13 | 0 | 0 | 0 | 0 |

정본보다 높은 쪽과 낮은 쪽은 따로 집계했다. 전체 측정에서 정본 미달이 있어 정본을 갱신하지 않았다.
문서별 요약에는 두 빌드의 TSV 해시, 입력과 인쇄본의 해시를 기록했다. `previous_pr_png_mismatch`는 [이전 #10238](../pr10238/README.md)의 보완본과 비교한 참고 열이다.
이번 비교에는 새로 빌드한 `devel`을 사용했다.

- [Native 요약](summary-native.tsv) · [미달 쪽](protected-native-below.tsv) · [기준 TSV](protected/base/native) · [후보 TSV](protected/candidate/native)
- [WASM 요약](summary-wasm.tsv) · [미달 쪽](protected-wasm-below.tsv) · [기준 TSV](protected/base/wasm) · [후보 TSV](protected/candidate/wasm)
- 행정업무운영 편람 HWPX 383쪽은 [Native](protected/candidate/native/handbook-hwpx.tsv) 최저 99.97%, [WASM](protected/candidate/wasm/handbook-hwpx.tsv) 최저 99.96%다. 130쪽은 [Native 비교](protected/handbook-hwpx-native-130-review.png)와 [겹침](protected/handbook-hwpx-native-130-overlay.png), [WASM 비교](protected/handbook-hwpx-wasm-130-review.png)와 [겹침](protected/handbook-hwpx-wasm-130-overlay.png)을 확인했다.

## 글꼴과 판독 범위

[지정 순서와 공급 해시](font-programs.tsv)는 [문서별 공급 목록](../../../verification/protected-font-supply/manifest.json)의 문서와 출력 경로를 기준으로 한다.
허용된 해시 쌍과 제외 목록을 대조했다. 파일 327종을 공급했으며 글꼴 파일은 포함하지 않았다.
농업직업교육 보고서의 `MG.TTF`(`7a91c5c5bca026d7a8c4889622e9693ab95faa85794875b3b6c9d4d4a8377ffd`)는 구하지 못했다.
양쪽 빌드의 두 경로에 `MunhwaGothicStd-Regular.otf`(`2a21cc8f1ec413efbdc5dfbc792724d14bc9345b8ab3e6e39de903ff68de9c62`)를 똑같이 공급해 609쪽을 비교했다.
기준과 후보의 정밀 수치와 PNG는 두 경로에서 각각 모두 같았다. 정본 미달은 이 보고서에서 Native 214쪽, WASM 191쪽이다.
[이전 #10238](../pr10238/README.md)의 WASM PNG와는 26쪽의 해시가 다르다. 이 26쪽의 두 자리 측정값은 이전 검증과 같고, 이번에 새로 빌드한 기준과 후보 사이에서는 PNG도 모두 같다.

첫 쪽의 [Native 관측](observation-native.tsv)과 [WASM 관측](observation-wasm.tsv)에 실제 공급 순서와 등록 또는 선택 기록의 해시, 저장소 도구의 판정을 적었다.
두 빌드의 관측 결과는 경로별로 동일했다. 정식 관측 도구로 실제 선택까지 확인된 문서는 각각 7종이다.
Native 11종은 선언된 글꼴 환경과의 차이, 5종은 첫 쪽의 fallback 기록 부족, WASM 16종은 요청한 글리프의 선택 기록 부족으로 확정하지 못했다. 두 경로 모두 1종은 위의 `MG.TTF` 해시가 다르다.
전쪽의 미달 사유를 모두 글꼴 차이로 단정할 수 없어 글꼴별 하한 조정을 적용하지 않았다.

정본에 미달한 모든 쪽, 문서 첫 쪽과 편람 HWPX 130쪽의 비교 그림과 겹침 그림을 같은 측정 PNG에서 다시 만들었다.
생성 도구에서 측정값이 일치했는지 확인하고 [Native 453쌍](protected/visual-checks-native.tsv), [WASM 232쌍](protected/visual-checks-wasm.tsv)의 해시를 기록했다.
아래 확대 그림은 미달이 있는 문서별로 그중 가장 낮은 쪽을 택했다. 왼쪽은 한컴 인쇄, 오른쪽은 수정본이다.
이미지 전체의 해시로 기준과 수정본의 동일성을 확인했다.

- [Native 확대](protected/inspect-native.png)와 [위치](protected/crops-native.tsv)에서 `sample16` 2022년 저장본 30쪽의 흰 원 크기, 형식 사양서 16쪽의 영문 글꼴, 시행령 13쪽의 본문 획과 간격 차이를 확인했다.
- [WASM 확대](protected/inspect-wasm.png)와 [위치](protected/crops-wasm.tsv)에서 표의 숫자, 형식 사양서의 영문, 농업직업교육 보고서 46쪽의 글자 폭과 굵기를 확인했다.

| 쪽 | Native 비교와 겹침 | WASM 비교와 겹침 |
| --- | --- | --- |
| 시행령 13쪽 | [비교](protected/decree-native-13-review.png) · [겹침](protected/decree-native-13-overlay.png) | [비교](protected/decree-wasm-13-review.png) · [겹침](protected/decree-wasm-13-overlay.png) |
| 농업직업교육 보고서 | [245쪽](protected/agri-vocational-native-245-review.png) · [겹침](protected/agri-vocational-native-245-overlay.png) | [46쪽](protected/agri-vocational-wasm-46-review.png) · [겹침](protected/agri-vocational-wasm-46-overlay.png) |
| 영월 3쪽 | [비교](protected/yeongwol-native-3-review.png) · [겹침](protected/yeongwol-native-3-overlay.png) | [비교](protected/yeongwol-wasm-3-review.png) · [겹침](protected/yeongwol-wasm-3-overlay.png) |

## 실행과 판정

`scripts/visual_sweep.py --silhouette-only --rasterizer png --dpi 96 --embed-fonts=full`에 각 입력과 PDF, `--compat`, `--rhwp-bin`, 순서별 `--font-path`를 전달했다.
등록된 환경 파일은 `--font-environment`로, 브라우저 패키지는 `--wasm-pkg`로 전달했다.
`sample10` 브라우저 출력에는 원본이 참조하는 `oracle.gif`, `rdb02.gif`, `s1.jpg`를 `--linked-image`로 연결했다.
색상 경계 보정 전 2px 내용 실루엣 일치율의 두 자리 표시값을 정본과 비교했다. 자동 90% 판정과 기준 대비 차이에는 정밀값을 사용했다.

```sh
python -m scripts.visual_sweep_review \
  --devel "$BASE_RESULTS" --candidate "$CANDIDATE_RESULTS" \
  --devel-sha 11684e841d8009d31b2277f80c254c2fef1e34bf \
  --candidate-sha 0076f3a5bd108c48da56eb714b87a862e397e4db \
  --review-record reviewed-pages.json
```

[판정 입력](reviewed-pages.json)에 편람 두 형식 전쪽 등 고정 좌표 검증과 관련된 1,590행을 지정하고, 글꼴별 하한 조정은 적용하지 않았다.
추가로 전체 5,264행에서 98% 미만을 모두 찾았다. 유일한 항목인 시행령 Native 13쪽은 정본 100.00%, 기준과 후보가 각각 97.27%였다. 해당 쪽의 [위 첨자 검사](../../../../tests/cases/issue_7737_decree_superscript_flow.rs)는 본문과 기호의 소속·관계를 확인한다.

[도구 판정](numeric-review.json)은 `re_review_required`이며 종료 코드는 1이다.
48개 데이터 세트의 5,264행에서 640행이 `below_protected_display`로 분류됐다.
측정 누락, 90% 미만, 기준 대비 하락이나 두 빌드 사이의 PNG 차이는 없었다.

## 이번 제출의 수용 범위

2026-12-17 작업지시자가 #10416에 한해 기준과 후보의 정밀 점수·표시값·PNG가 모두 같은 기존 미달 640행(Native 430행, WASM 210행)을 수용했다.
농업직업교육 보고서의 `MunhwaGothicStd-Regular.otf` 대체도 두 경로 각각 609쪽 전체가 일치한 조건으로 이 문서에 한해 수용했다.
새 하락, 누락, 출력 차이 및 검사 실패에는 적용하지 않는다. 도구의 원래 판정, 정본과 글꼴 허용 목록은 유지했다.

제출 전 02:11 KST에 확인한 `edwardkim`의 열린 PR은 Draft 포함 0건이었다. 리뷰어 지정으로 제외한 PR과 개별 병합 대조 대상도 각 0건이다.
`git merge-tree --write-tree upstream/devel 5b883fe985`는 기준 `11684e841d`에서 충돌 없이 종료 코드 0을 반환했고 결과 트리는 후보와 같았다.
