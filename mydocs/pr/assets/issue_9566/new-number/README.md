# #9566 후속 조사 — 새 번호 지정과 제목 표의 공백

[원본 HWP](../../../../../samples/multi-table-001.hwp)의 첫 쪽 문단 15에 ‘가’를 입력하고 저장한다. [원본 한글 2020 인쇄 결과](../../../../../pdf/issue9566/multi-table-001-2020.pdf)에서 2쪽 ‘기구’는 y=94.35pt에 있다. 기준판이 저장한 [HWPX 인쇄 결과](print-2020/base-body-hwpx-2020.pdf)에서는 118.35pt가 된다. [수정판 결과](print-2020/candidate-body-hwpx-2020.pdf)에서는 다시 94.35pt다.

## 원인

문단·셀 번호는 0부터 센다. 문단 17은 48,188 HU 폭에 48,184 HU 제목 표를 글자처럼 배치하고 그 뒤에 새 쪽 번호 1을 지정한다. 공백까지 들어갈 여유가 없다. 공백 한 글자 때문에 한글 2020에서 20pt × 120% = 24pt, 즉 96 DPI에서 32px인 줄 하나가 더 생긴다.

| 구역 0 문단 17 | 원본 | 기준판에서 저장 | 수정판에서 저장 |
| --- | --- | --- | --- |
| HWP `PARA_TEXT` | 표, `0x12 nwno`, CR | 표, U+0020, `0x15 nwno`, CR | 표, `0x15 nwno`, CR |
| UTF-16 유닛 수 | 17 | 18 | 17 |
| HWP에서 바로 내보낸 HWPX의 본문 순서 | | U+0020, 표, `newNum` | 표, `newNum` |

`0x12`에는 자동 번호 `atno`와 새 번호 지정 `nwno`가 모두 올 수 있다. 표시 문자가 필요한 자동 번호에만 자리표가 남게 했다. 저장기의 기존 `0x15 nwno` 기록 방식은 유지한다. 실제 공백을 포함한 예전 저장본은 그대로 읽는다.

## 신규 편집과 인쇄

각 편집은 같은 원본을 새로 열어 독립적으로 실행했다. [실제 편집본 5쌍](actual.tsv)의 ZIP을 풀어 비교하면 `Contents/section0.xml` 문단 17의 `<hp:t> </hp:t>`만 달랐다. [인쇄 내역](actual-print.json)에 입력·PDF의 SHA-256과 인쇄·다운로드 식별자를 기록했다.

| 편집 | 한글 2020 쪽수 | 제목 ‘Ⅰ.’의 y (pt) | ‘기구’의 y (pt) |
| --- | --- | --- | --- |
| 문단 15에 ‘가’ 삽입 | 2 → 2 | 86.86632 → 62.86632 | 118.35 → 94.35 |
| 조직도 셀 11의 위·아래 여백을 각각 별도 편집 | 각각 3 → 2 | 86.86632 → 62.86632 | 118.35 → 94.35 |
| 병합 셀 88의 위·아래 여백을 각각 별도 편집 | 각각 3 → 2 | 86.86632 → 62.86632 | 118.35 → 94.35 |

[셀 11 위 여백 수정 전](print-2020/base-cell11-top-hwpx-2020.pdf)과 [수정 후](print-2020/candidate-cell11-top-hwpx-2020.pdf)의 2쪽을 비교할 수 있다. 여백 자체는 보존되어 위 여백을 바꾼 경우 ‘장관’의 위치는 본문 편집본보다 24pt 아래에 있다.

HWP 저장본도 두 경우를 직접 인쇄했다. HWP에서는 공백이 표 뒤에 있어 제목 위치가 유지되고 다음 소제목부터 24pt 차이가 났다. [본문 편집](print-2020/candidate-body-hwp-2020.pdf)은 2쪽이고 [셀 11 위 여백](print-2020/candidate-cell11-top-hwp-2020.pdf)은 3쪽에서 2쪽이 되었다. [HWP 인쇄 4건](hwp-print.json)은 서버가 스크립트를 비활성화한 보조 대조다.

### 재현

편집 호출은 다음과 같다. 매번 원본에서 시작해 두 형식으로 내보냈다. 각 결과를 다시 열어 같은 형식으로 한 번 더 저장했다.

```js
doc.insertText(0, 15, 0, '가')
doc.beginBatch()
doc.endBatch()
```

```js
// cell은 11 또는 88, side는 'Top' 또는 'Bottom'
doc.setCellProperties(0, 19, 0, cell, JSON.stringify({['padding' + side]: 2400}))
```

- [HWP 바이트](record-evidence.tsv)는 Section0 최상위 문단 17의 `PARA_TEXT`를 리틀 엔디언 2바이트 단위로 기록했다. [HWPX 본문 순서](xml-evidence.tsv)는 문단의 직접 run 자식만 세고, 표 안의 글은 제외했다.
- [WASM 재개방 결과](wasm-evidence.tsv) 52행에는 원본 1회, 편집 5종 × 5단계, 기존 문서 및 대조본 14개, 기존 HWP와 HWPX 두 형식의 재편집 12회가 있다. 마지막 26행은 제목의 실제 공백 여부, 쪽수와 2쪽 렌더 트리 SHA-256이 모두 동일하다.
- [내보낸 파일 예시](exports)는 셀 11 위 여백을 편집한 HWP와 HWPX다. 독립 인쇄용 [입력](inputs)의 HWPX는 스크립트 두 항목과 `Contents/content.hpf`의 해당 선언만 양쪽에서 똑같이 제외했다. 나머지 ZIP 항목이 원래 내보낸 파일과 같음을 확인했다. 한글 2020 11.0.0.9172의 한컴 PDF 드라이버 1쪽씩 인쇄를 사용했다. HWPX 24건의 서버 전처리는 모두 `none`이었다.
- 좌표는 `pdftotext -f 2 -l 2 -bbox`의 `word yMin`이다. 표 안에 있는 실제 글자의 위치도 ‘장관’과 ‘소속기관(64)’에서 확인했다.

## 공백만 바꾼 독립 대조

[이전 표 높이 수정 검토 자료](https://github.com/seo-rii/rhwp/tree/f68e29e3a084aa8797b1bf3c95845db75cfdbe54/mydocs/pr/assets/issue_536/review-20261228-followup/reopen)의 편집본 7개로 원인을 분리했다. 각 HWPX에서 문단 17의 `<hp:t> </hp:t>` 하나만 제외하고 포장 전 모든 ZIP 항목의 바이트를 대조했다. 이 대조본은 이번 수정판의 내보내기 결과와 별도로 만들었다.

- `105-edited`와 중첩 표 2건은 표 **뒤**에 공백이 있었다. 공백을 없애자 제목 위치는 그대로이고 ‘기구’, ‘장관’, ‘소속기관(64)’의 y가 각각 24pt 줄었다. 105 편집본은 2쪽, 중첩 표는 각 3쪽을 유지했다.
- `122-cell` 4건은 표 **앞**에 공백이 있었다. 공백을 없애자 제목부터 24pt 위로 가고 3쪽이 사라졌다. 이 결과는 새로 편집한 4건과도 일치한다.
- [7쌍의 좌표와 본문 해시](controlled.tsv) 및 [인쇄 내역](controlled-print.json)을 따로 보관했다.

셀 여백을 바꾼 뒤 조직도 표 높이를 다시 계산하는 #10958은 별도 작업이다. 여기서 바꾼 부분은 HWP5의 새 번호 지정 제어를 읽을 때 원본에 없던 공백이 생기는 동작이다. 기존 HWPX에 이미 들어간 공백을 지우거나 표 높이를 보정하지 않는다.

[재개방 좌표](reopen-geometry.tsv)의 단위는 96 DPI px이다. 이번 코드만 적용해 직접 편집한 셀 여백 4건은 한글 인쇄에서 2쪽으로 돌아왔다. 다만 rhwp로 다시 열면 기준판과 수정판 모두 조직도 마지막 줄과 다음 표가 셀 11에서 15.9px, 셀 88에서 17.5px 겹친다. #10958의 표 높이 보정이 들어간 기존 대조본 4건에서는 두 표 사이 간격이 4.1px다. 두 원인을 구분하기 위해 새 저장본과 이 대조본의 측정 결과를 따로 기록했다.

## Native로 원본부터 변형을 다시 만든 결과

[재생성한 HWP 4개와 HWPX 3개](exports/native)를 [저장 결과 표](native-export.tsv)에 기록했다. `105-over`는 문단 19의 조직도 표 바깥 높이를 75 HU 줄여 저장한 문서다. 그 파일을 다시 열고 문단 15에 ‘가’를 넣어 `105-edited`를 만들었다. 중첩 표는 같은 조직도를 새 표의 첫 칸에 넣어 저장한 뒤 다시 열어 본문을 편집했다. `narrow`에서는 ‘정책보좌관’ 칸의 안쪽 폭을 2,000 HU로 줄였다.

HWP 4개에서 문단 17은 모두 공백 없는 17유닛이다. HWPX 3개는 스크립트와 관련 선언을 제외하고 각각의 독립 대조본과 ZIP 항목을 비교했다. `version.xml`만 달랐고 본문 XML은 바이트 단위로 같았다.

## 검증 기준

- 기준 소스 `c0fc8c6cfe80fc2fa6aa626717eed815ebd336ce`와 `mydocs/`만 다른 `0e98fc0af74fd417d00f1b74cc13b55ad27eee53`의 [CI 실행](https://github.com/edwardkim/rhwp/actions/runs/52656330774) 아티팩트 18203065613을 사용했다. 기준 WASM SHA-256은 `c121b5356094bf7391bcfb44bf9f2f95ad1120108ebd7244306ad6916e4d2f81`이다.
- [수정판 코드](https://github.com/seo-rii/rhwp/commit/03263fb63caf117d92c095a6cd3ccd5ce3103d5b)와 같은 [CI 실행](https://github.com/seo-rii/rhwp/actions/runs/52680377761)의 `rhwp-wasm-pkg` 아티팩트 18212651278을 사용했다. WASM SHA-256은 `13fcf33fea5370801c30fd642aad6b3ae0f3703ebc9dcf14088546a0889567ab`이다.

[형식을 번갈아 바꾼 저장 결과](transcode.tsv)도 별도로 확인했다. 본문 편집을 한 번 더 한 뒤 HWP → HWPX로 바꾸면 기준판의 공백은 표 뒤에, HWPX → HWP로 바꾸면 표 앞에 남는다. 수정판은 두 경로 모두 표와 새 번호 사이에 문자도, 표 앞 공백도 없다.

## 인쇄 시각 대조

`scripts/visual_sweep.py --silhouette-only --rasterizer png --compat 2022 --dpi 96`에서 `silhouette_raw_match_percent`를 쪽별로 기록했다. 한컴 인쇄 PDF와 쪽수를 대조하고 PNG도 직접 판독했다. 90% 하한이 충족된 경우에도 상태는 `not_evaluated`이며, 하한 미달 표 대조본은 `re_review_required`로 기록했다. 각 디렉터리의 `evidence.json`에 입력·출력 식별자와 상태 원문을 기록했다. WASM은 각 빌드의 CI 산출물을 Chromium Canvas2D에서 실행했다. 미주 모양을 읽는 보조 CLI는 `00760157ba0ecaeef5ccdbd3857438ebd6e03cfe` 버전이다. 각 빌드의 WASM이 직접 쪽 이미지를 그렸다.

| 한글 2020 인쇄와 비교한 입력 | 기준판 1쪽 | 기준판 2쪽 | 수정판 1쪽 | 수정판 2쪽 |
| --- | --- | --- | --- | --- |
| Native [원본 HWP 기준판](visual/base/native/original/silhouette.tsv) · [수정판](visual/native/original/silhouette.tsv) | 98.58% | 99.99% | 98.58% | 99.99% |
| Native [문단 15 편집 후 저장한 HWPX 기준판](visual/base/native/base-body/silhouette.tsv) · [수정판](visual/native/candidate-body/silhouette.tsv) | 98.58% | 49.02% | 98.58% | 99.99% |
| WASM [원본 HWP 기준판](visual/base/wasm/original/silhouette.tsv) · [수정판](visual/wasm/original/silhouette.tsv) | 98.50% | 99.99% | 98.50% | 99.99% |
| WASM [문단 15 편집 후 저장한 HWPX 기준판](visual/base/wasm/base-body/silhouette.tsv) · [수정판](visual/wasm/candidate-body/silhouette.tsv) | 98.50% | 48.94% | 98.50% | 99.99% |

Native 양쪽은 같은 Rust 1.93.1과 `--no-default-features --features wasm-api,native-skia,native-webfont-download`로 빌드했다. 기준판에서 기본 기능과 Native Skia로 추가 빌드한 결과도 그림과 TSV가 같았다. 미편집 원본 두 쪽의 PNG는 Native끼리, WASM끼리 각각 SHA-256까지 같다. 본문 편집은 각 빌드로 직접 내보낸 HWPX와 그 파일을 한글에서 인쇄한 PDF를 짝지었다. [기준판의 실제 한컴 PDF 출력](visual/base/hancom/base-body/pdf-002.png)과 [기준판 WASM](visual/base/wasm/base-body/rhwp_002.png)은 제목부터 어긋난다.

[본문 편집 HWPX의 WASM 전쪽 결과](visual/wasm/candidate-body/silhouette.tsv)는 98.50%, 99.99%다. [한컴 표지](visual/hancom/candidate-body/pdf-001.png)와 [WASM 표지](visual/wasm/candidate-body/rhwp_001.png)에는 입력한 ‘가’와 날짜가 모두 남아 있고 서체와 제목 그림자 모양에 차이가 있다. [한컴 2쪽](visual/hancom/candidate-body/pdf-002.png), [Native 2쪽](visual/native/candidate-body/rhwp_002.png), [WASM 2쪽](visual/wasm/candidate-body/rhwp_002.png)에서 ‘일반현황’, 조직도, 인원·예산 표와 하단 쪽 번호의 순서와 위치를 확인했다.

문단 15 편집본에서 문제가 나타나는 2쪽의 측정 PNG를 `scripts/visual_sweep_contributor.py`의 `make_reviews`에 전달해 아래 비교 이미지를 생성했다.

| 2쪽 | Native | fresh WASM |
| --- | --- | --- |
| 기준판 | [비교](visual/base/native/base-body/review_002.png) · [겹침](visual/base/native/base-body/overlay_002.png) | [비교](visual/base/wasm/base-body/review_002.png) · [겹침](visual/base/wasm/base-body/overlay_002.png) |
| 수정판 | [비교](visual/native/candidate-body/review_002.png) · [겹침](visual/native/candidate-body/overlay_002.png) | [비교](visual/wasm/candidate-body/review_002.png) · [겹침](visual/wasm/candidate-body/overlay_002.png) |

### 별도 표 높이 대조본의 해석

[기존 공개 측정과 공백을 제거한 7개 대조본](visual/comparison.tsv)에서 `prior`는 #10958에서 측정한 `3f9fb219ce1`의 기록이고 `isolated`는 이번 후보 코드로 해당 공백만 제거한 파일을 열어 본 결과다. 입력과 표 구현이 모두 다르므로 위의 동일 조건 기준판·수정판 비교와 구분한다.

셀 4건의 공백 제거 대조본은 Native와 WASM 모두 2쪽 99.99%다. 너비가 충분한 중첩 표 대조본의 2·3쪽은 양쪽 모두 99.99%, 99.98%다. 나머지 두 입력에는 별도 표 높이 문제가 남는다.

기존 `105-edited`는 조직도 높이를 75 HU 줄인 뒤 저장한 추가 대조 입력이다. 공백을 제거한 [WASM 2쪽](visual/wasm/105-edited-no-phantom/silhouette.tsv)은 이전 53.05%에서 97.69%까지 회복했다. 이 결과에는 이번 PR 범위 밖의 표 높이 차이가 남아 있어 98%에 미달한다.

조직도 표를 다시 넣은 두 추가 대조 중 [너비가 충분한 경우](visual/wasm/122-nested-wide-no-phantom/silhouette.tsv)는 98.50%, 99.99%, 99.98%다. [칸을 좁힌 경우](visual/wasm/122-nested-narrow-no-phantom/silhouette.tsv)는 98.50%, 54.33%, 49.23%다. 후자의 독립 인쇄에서는 2·3쪽 ‘정책보좌관’이 세 줄로 보인다. rhwp는 첫 줄 ‘정책’만 표시하고 나머지 행을 약 27px 위로 당긴다. 제목 표와 새 번호 지정 제어가 없는 3쪽에서도 같은 현상이 확인된다.

두 잔여 차이를 기준판과 다시 비교했다. [105 기준판](visual/base/wasm/105-edited-no-phantom/silhouette.tsv)과 [좁은 칸 기준판](visual/base/wasm/122-nested-narrow-no-phantom/silhouette.tsv)은 동일한 HWPX 입력을 사용했다. 동일한 대조를 Native에서도 진행했다. [105](visual/base/native/105-edited-no-phantom/silhouette.tsv)의 2쪽은 97.69%, [좁은 칸](visual/base/native/122-nested-narrow-no-phantom/silhouette.tsv) 2·3쪽은 54.40%, 49.20%다. 5쪽 전체에서 기준판과 수정판의 PNG, PDF 래스터, 실루엣 TSV SHA-256이 Native끼리, WASM끼리 각각 일치한다. 이 입력들은 새 번호 공백을 분리하기 위해 만든 별도 HWPX로, 입력을 읽을 때 이번에 바꾼 HWP5 제어 문자 파서를 통과하지 않는다.

## 집중 회귀 검사

수정판 Native와 동일한 라이브러리에 기존 통합 검사 모듈 5개를 연결해 18개를 실행했고 모두 통과했다. 번호 앞뒤의 실제 공백과 글자 오프셋, 표 뒤 새 번호의 HWP·HWPX 저장 순서, 다른 제어와의 위치 관계 및 #9566 원본 보존을 검사했다.

| 모듈 | 통과 |
| --- | --- |
| [auto_number_after_control](../../../../../tests/cases/auto_number_after_control.rs) | 4 |
| [auto_number_trailing_placeholder](../../../../../tests/cases/auto_number_trailing_placeholder.rs) | 4 |
| [issue_10859_control_row_after_new_number](../../../../../tests/cases/issue_10859_control_row_after_new_number.rs) | 2 |
| [issue_9566_source_cell_line_cache](../../../../../tests/cases/issue_9566_source_cell_line_cache.rs) | 3 |
| [issue_9982_control_right_after_number](../../../../../tests/cases/issue_9982_control_right_after_number.rs) | 5 |
