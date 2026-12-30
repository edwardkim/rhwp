---
kind: investigation
status: historical
canonical: mydocs/manual/pr_review/visual_fixture_evidence.md
last_verified: 2026-12-30
---

# #5890 한쪽 도형의 이동을 취소했을 때 연결선 복원

[기준판](https://github.com/edwardkim/rhwp/commit/8929f2683581da4c64a0e04d95671b7e7d9462a3)에서는
한쪽 도형을 오른쪽으로 한 칸 옮겼다가 취소하면 선이 도형에서 11.3px 떨어졌다.
[후보](https://github.com/edwardkim/rhwp/commit/d4fb82e33e22e4d14cb49ced2ac66a4b7b724c5a)에서는 원래 꺾임과
양 끝이 돌아왔다. 도형 72건과 그림 6건에서 취소 156회, 다시 실행 156회 모두
선의 좌표와 경로, SVG 전체, HWP와 HWPX로 내보낸 바이트가 해당 동작 전후의 기준과 일치했다.
기준판과 후보의 편집 직전과 이동 직후 출력도 78건 모두 같았다.

[원인과 조치](../../../../tech/investigations/oldest3_20261230/5890.md) · [빌드 대조](builds.tsv) · [입력과 저장본](documents.tsv) · [쪽별 판정](pages.tsv) · [동작별 이력](history.tsv)

## 1쪽 전체 비교

공개 [원본 네 개](../../../../../samples/semanticist21-20261124-rework/)를 각각 열고 왼쪽 도형을
오른쪽으로 한 칸 옮긴 뒤 실행 취소했다. 같은 형식으로 저장한
[기준판](saved/reference/)과 [후보](saved/candidate/)를 다시 열어 원본에 대응하는
[한글 2020 인쇄본](../../../../../pdf/semanticist21-20261124-rework/)과 비교했다.
도형이 실제로 움직인 동안에는 끝점과 경로를 검사하고 원위치 인쇄본으로 채점하지 않았다.

| 한 쪽짜리 입력 | 원본 두 판 모두 | 기준판 취소 저장본 | 후보 취소 저장본 |
| --- | ---: | ---: | ---: |
| 꺾은선 HWP | 100.00% / 100.00% | 99.61% / 99.61% | 100.00% / 100.00% |
| 꺾은선 HWPX | 100.00% / 100.00% | 99.61% / 99.61% | 100.00% / 100.00% |
| 곡선 HWP | 100.00% / 100.00% | 99.50% / 99.50% | 100.00% / 100.00% |
| 곡선 HWPX | 100.00% / 100.00% | 99.50% / 99.50% | 100.00% / 100.00% |

| 선과 실행 경로 | 기준판 실행 취소 | 후보 실행 취소 |
| --- | --- | --- |
| 꺾은선 HWP Native | [대조](pairs/reference/native/stroke/review_001.png) · [겹침](pairs/reference/native/stroke/overlay_001.png) | [대조](pairs/candidate/native/stroke/review_001.png) · [겹침](pairs/candidate/native/stroke/overlay_001.png) |
| 꺾은선 HWP WASM | [대조](pairs/reference/wasm/stroke/review_001.png) · [겹침](pairs/reference/wasm/stroke/overlay_001.png) | [대조](pairs/candidate/wasm/stroke/review_001.png) · [겹침](pairs/candidate/wasm/stroke/overlay_001.png) |
| 곡선 HWP Native | [대조](pairs/reference/native/arc/review_001.png) · [겹침](pairs/reference/native/arc/overlay_001.png) | [대조](pairs/candidate/native/arc/review_001.png) · [겹침](pairs/candidate/native/arc/overlay_001.png) |
| 곡선 HWP WASM | [대조](pairs/reference/wasm/arc/review_001.png) · [겹침](pairs/reference/wasm/arc/overlay_001.png) | [대조](pairs/candidate/wasm/arc/review_001.png) · [겹침](pairs/candidate/wasm/arc/overlay_001.png) |

수치는 Native / fresh WASM 순서의 2px 이웃 raw 실루엣이다. 자동 경고는 없었지만,
기준판의 대조 이미지에서 왼쪽 사각형의 오른쪽 변과 선 사이가 비었다.
후보에서는 꺾은선·곡선 모두 그 틈이 사라졌다. 100.00%는 비교 범위의 실루엣 판정이다.
가는 선의 밝기와 경계 픽셀은 달라질 수 있다. 후보의 픽셀 일치율은 99.87%이고
잉크 영역의 시각 보조값은 52.32~57.64%다.

## 78가지 동작

Node.js 24.15.0에서 각 빌드의 Studio `moveSelectedPicture`, `CommandHistory`,
`WasmBridge`와 WASM을 실행했다. 선택 정보와 화면 갱신 콜백은 시험용으로 주입했다.
브라우저의 키보드 이벤트 전송과 화면 캡처는 이 측정에 포함하지 않았다.

- 도형 72건. [공개 HWPX와 HWP](../../../../../samples/semanticist21-20261124-rework/)는
  `public`과 `publicHwp`, [끝점 위치가 바뀐 HWPX](../../../../../tests/fixtures/issue_9692/)는
  `standard`, [앞서 저장한 HWP](../../integration_11130_11146_20261229/5890/c5/)는
  `preHwp`다. `transform`은 `standard`의 연결선 이동 행렬과 배율 행렬에 가로 이동
  +10과 −10을 각각 넣은 표본이다. `standard`와 `transform`만 시작 전에 선을 한 번
  갱신했다. `transformHwp`는 갱신한 `transform`을 기준판에서 HWP로 내보낸 결과다.
  6가지 입력 조건마다 꺾은선과 곡선, 왼쪽과 오른쪽 도형, 3가지 키 순서를 조합했다.
- 그림 6건. `publicPic`은 공개 꺾은선 HWPX에 [로고](../../../../../assets/logo/logo-16.png)를
  왼쪽 도형과 같은 위치(5000, 5000), 같은 크기(6000×4500)로 넣고 선의 시작점을 그림에
  연결했다. 그림의 `id`와 시작점의 `subjectIDRef`는 모두 123456이다.
  `signedPic`은 그림의 가로 위치를 500으로 바꾸고 선을 갱신한 뒤 왼쪽으로
  한 칸 옮기면 위치가 −350이 되는 경우다. 그림의 위치 속성은 음수를 허용한다.
- `once`는 한 칸, `repeat`는 같은 방향 두 칸, `roundtrip`은 한 칸 갔다 돌아오는 입력이다.
  기본 한 칸은 오른쪽 3mm(850 HWPUNIT)이고 `signedPic`만 왼쪽부터 시작한다.
  두 키 사이의 230ms는 한 명령으로 합쳐지는 조건이다.

한 건마다 실행 취소와 다시 실행을 두 번씩 반복했다. 편집 전과 실행 취소 후,
이동 후와 다시 실행 후를 비교했다. `max_px`는 직접 읽은 상태와 두 형식으로 재열기한 상태에서
측정한 x·y 오차의 최댓값이다. 각 기대 좌표를 75 HWPUNIT당 1px로 환산해 화면 API와 같은
소수 첫째 자리에서 대조했다. `mid_x`는 첫 교환의 안쪽 제어점 평균 x(HWPUNIT)다.
`route`는 양 끝·외곽·제어점과 SVG의 선 경로, `svg`는 직접 표시한 SVG 전체,
`hwp`와 `hwpx`는 내보낸 바이트를 나타낸다. 1은 두 차례 모두 일치한다는 뜻이다.

## 재검증

[시각 비교 절차](../../../../manual/verification/visual_sweep_guide.md#github-merge-comment)를 적용했다.
원본과 저장본을 합친 32건에 누락 쪽, 90% 미만, 자동 경고는 없었다. 각 판에서
`undo-connector-stroke-hwp` Native와 `undo-connector-arc-hwp` WASM의 대표 이미지를
확인했다. 후보의 꺾은선과 곡선이 모두 도형에 이어졌고 한글 범례와 수치도 판독할 수 있었다.
주황색 경계는 얇은 선의 색상 차이로 남았다.

| 저장본 | 경로 | 원본 TSV | 바이트 | 측정 기록 |
| --- | --- | --- | ---: | --- |
| 후보 꺾은선 | Native | [TSV](pairs/candidate/native/stroke/silhouette.tsv) | 132 | [매니페스트](pairs/candidate/native/stroke/silhouette_manifest.json) |
| 후보 곡선 | Native | [TSV](pairs/candidate/native/arc/silhouette.tsv) | 132 | [매니페스트](pairs/candidate/native/arc/silhouette_manifest.json) |
| 기준판 꺾은선 | Native | [TSV](pairs/reference/native/stroke/silhouette.tsv) | 130 | [매니페스트](pairs/reference/native/stroke/silhouette_manifest.json) |
| 기준판 곡선 | Native | [TSV](pairs/reference/native/arc/silhouette.tsv) | 130 | [매니페스트](pairs/reference/native/arc/silhouette_manifest.json) |
| 후보 꺾은선 | WASM | [TSV](pairs/candidate/wasm/stroke/silhouette.tsv) | 132 | [매니페스트](pairs/candidate/wasm/stroke/silhouette_manifest.json) |
| 후보 곡선 | WASM | [TSV](pairs/candidate/wasm/arc/silhouette.tsv) | 132 | [매니페스트](pairs/candidate/wasm/arc/silhouette_manifest.json) |
| 기준판 꺾은선 | WASM | [TSV](pairs/reference/wasm/stroke/silhouette.tsv) | 130 | [매니페스트](pairs/reference/wasm/stroke/silhouette_manifest.json) |
| 기준판 곡선 | WASM | [TSV](pairs/reference/wasm/arc/silhouette.tsv) | 130 | [매니페스트](pairs/reference/wasm/arc/silhouette_manifest.json) |

[이동 이력 보정](https://github.com/edwardkim/rhwp/commit/a2118e87372d6ce94bf85262b9feaed868b4c0b8)을 포함한
후보와 기준판을 같은 Mac에서 따로 빌드했다. 로컬 WASM은 `scripts/wasm-pack-locked.sh --target web --out-dir pkg --no-opt`로 생성했다.
기존 PDF 4건의 `pdfinfo`는 모두 Hwp 2020 11.0.0.9136, Hancom PDF 1.3.0.550이다.
한글 2020 인쇄본의 조판 설정은 `--compat 2022`, 프로필은 print, 해상도는 96dpi다.
글꼴은 자동 공급했으며 비교한 페이지에는 도형과 선만 있다. 공급 파일 각각의 SHA-256을
문자열로 정렬해 줄바꿈으로 구분하고 마지막에도 줄바꿈을 넣은 뒤 다시 SHA-256을 계산했다.

저장소 루트에서 각 판의 실행 파일을 `RHWP`, 웹 패키지를 `PKG`에 지정하고 실행한다.
`DOC`는 원본 또는 해당 판의 실행 취소 저장본이다. 다음 예는 후보의 꺾은선 HWP를 대조한다.

```sh
DOC=mydocs/pr/assets/oldest3_20261230/5890/saved/candidate/connector-stroke.hwp
PDF=pdf/semanticist21-20261124-rework/connector-stroke-hwp-2020.pdf
venv/bin/python scripts/visual_sweep.py --rhwp-bin "$RHWP" --file-target undo-connector-stroke-hwp "$DOC" "$PDF" --compat 2022 --dpi 96 --out output/5890/native
venv/bin/python scripts/visual_sweep.py --rhwp-bin "$RHWP" --wasm-pkg "$PKG" --file-target undo-connector-stroke-hwp "$DOC" "$PDF" --compat 2022 --dpi 96 --out output/5890/wasm
```

[PNG 대조표](pairs.tsv)는 두 PNG가 같은 경우에 한해 파일을 한 번씩 보관한다.
각 TSV와 매니페스트의 SHA-256은 이 표에 있고, TSV 해시는 매니페스트와 일치한다.
`pages.tsv`의 `metric_path`가 가리키는 폴더에는 원본 PNG 두 장과 대표 compare·review·overlay,
동일 PNG의 `--silhouette-only --png-pair` 재채점 TSV와 매니페스트가 있다.
재채점에는 원문을 다시 렌더링하지 않으므로 DPI는 null, 게이트는 `not_evaluated`다.
`pages.tsv`의 게이트는 각 원문과 인쇄본을 직접 비교한 실행에서 읽었다.

## 중간 빌드의 재검증

[시각 검증 후보](https://github.com/edwardkim/rhwp/commit/d4fb82e33e22e4d14cb49ced2ac66a4b7b724c5a)에서
[중간 코드](https://github.com/edwardkim/rhwp/commit/9251422cf4468a101037e735cb6dda357f3d7807)까지 바뀐 조판 조건은 단별 폭이 다른 문서의
그림과 배율이 바뀐 글상자의 줄 처리다. 78건의 편집 전 HWPX 본문은 모두 1단이며 묶음과
글상자는 없었다. 중간 WASM으로 같은 동작을 다시 실행했다. 각 동작의 끝점·경로와 저장 후
다시 연 좌표가 같았고, 여섯 상태의 SVG·HWP·HWPX 총 1,404개는 후보와 바이트가 모두 같았다.
따라서 [원본과 실행 취소 저장본의 쪽별 판정](pages.tsv)은 위 후보로 실행한 측정을 재사용했다.

[빌드 식별값](reuse-tools.tsv) · [중간 동작별 대조](reuse.tsv)

`ordered_sha256`은 편집 전, 이동, 취소 1, 다시 실행 1, 취소 2, 다시 실행 2 순으로
각 상태의 SVG·HWP·HWPX 파일 SHA-256을 소문자 16진수로 적고 각 값 뒤에 줄바꿈(LF)을
붙인 18줄의 SHA-256이다.

## 연속 이동 제한을 반영한 Studio

[연속 입력을 네 건씩 묶는 변경](https://github.com/edwardkim/rhwp/commit/bb8ae3cf9b6c0e25095cbe34774bbd9c1728795c)은
위 중간 빌드에서 Studio의 `command.ts`만 바꾸었다. 같은 WASM에 이 Studio를 연결해
78건을 다시 실행했다. 한 번 또는 두 번 누른 뒤의 동작 기록과 1,404개 파일도 모두
같았다. `reuse.tsv`의 `studio_files_equal`은 해당 조작에서 추가로 확인한 파일 수다.

### 실제 WASM에서 5,000회 연속 이동

[꺾은선 HWPX](../../../../../samples/semanticist21-20261124-rework/connector-stroke.hwpx)의 왼쪽
도형을 오른쪽으로 다섯 번, 왼쪽으로 다섯 번 이동하는 순서를 500회 반복했다. 위와 같은
Studio 이동 함수를 사용하고 명령 시각은 100ms 간격으로 주입했다. 변환 ID는 실제 WASM에서
받고 반환했다. 표의 개수는 브리지가 받은 ID 중 반환하지 않은 수다.

| Studio | 적용된 이동 | 최초 실패 | 최대 ID 수 | 이동 완료 시 ID 수 | 실행 취소 / 다시 실행 | 이력 초기화 후 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 보정 전 | 4,096 | 4,097번째 | 4,096 | 4,096 | 미실시 | 0 |
| 보정 후 | 5,000 | 없음 | 4,001 | 4,000 | 1,000 / 1,000 | 0 |

[실행 기록](long-input.tsv) · [1,000회마다 저장·재열기 대조](long-saves.tsv)

보정 전에는 그림 변환 보관 한도에서 멈췄다. 보정 후에는 매 이동과 실행 취소·다시 실행 때
도형의 가로 위치가 기대값과 일치했다. 이력 1,000개로 마지막 이동 4,000회를 취소하고
다시 실행했다. 1,000회마다 읽은 양 끝과 경로, SVG 및 두 형식의 저장 바이트도 해당
시점과 같았다. 이 검사는 실제 시간당 입력 처리량을 측정하지 않는다.

## 조판 보정 후 최종 재검증

[조판 보정 e792a51024](https://github.com/edwardkim/rhwp/commit/e792a51024b1e28965bd1257c463edc23436429a)에서 새로 만든
[실행 파일과 WASM](repair-builds.tsv)으로 다시 확인했다. 앞의 검사에서 사용한 기준판과
한글 2020 인쇄본은 유지했다. 이전에 기록한 빌드 정보와 새 빌드 정보를 구분했다.

- [편집 동작 78건](repair-history.tsv)에서 끝점, 꺾은선과 곡선의 경로, 저장 후 다시 연 위치가 모두 같았다.
  동작마다 여섯 상태의 SVG·HWP·HWPX 18개씩 총 1,404개가 앞서 확인한 후보 및 Studio 보정판과 바이트 단위로 같았다.
  `ordered_sha256`의 집계 순서는 [기존 대조](reuse.tsv)와 같다.
- [연속 입력](repair-long.tsv)은 새 WASM을 유지하고 Studio의 이동 명령만 보정 전후로 바꾸어 대조했다.
  보정 전에는 4,097번째 이동에서 한도에 닿았다. 보정 후 5,000회 이동, 이력 1,000개 취소와 다시 실행을 완료했고
  초기화 뒤에는 보관 중인 변환 ID가 없었다. [저장·재열기](repair-saves.tsv)도 1,000회마다 비교했다.
- 원본 4개와 실행 취소 저장본 4개를 Native·fresh WASM으로 다시 출력했다.
  [총 16건의 판정과 그림 해시](repair-pages.tsv)에서 모두 raw 100.00%였고 각 입력의 출력 PNG, 기준 PDF 그림, 비교 그림, 오버레이 및 검토 그림이
  이전 후보의 같은 입력과 모두 일치했다. 해당 표의 `metric_path`는 같은 원본 픽셀 쌍을 가리킨다.
  대표 그림과 쪽별 판정 파일은 그대로 유지했다.
