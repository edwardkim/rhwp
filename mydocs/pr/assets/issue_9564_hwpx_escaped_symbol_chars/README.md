# #9564·#10064 시각 증적

`table-cell-notes.hwpx`의 구역 0 각주와 미주에 번호 형식 `userChar`를 지정했다. 세 장식 문자와 첫 문단의 글머리표에 모두 `<`를 적용했다. 각 빌드는 자신이 저장한 HWPX를 다시 열었다.

- 후보는 `959303ca1e`에서 빌드했다. 이 커밋은 이슈별 커밋으로 나누기 전 것이며 `src`는 PR head `b48ffbc2dc`와 같다.
- 입력 생성 명령, 해시, 재개봉 쪽수는 [inputs.tsv](inputs.tsv)에 있다. 기준 편집본은 해시만 수록한다.
- 저장 파일 비교는 XML 8개/8개 일치, HWPX 파일 SHA-256 일치다.
- 편집본 한컴 Print 대조는 **미검증(기준 PDF 없음)**이다.
- 원본은 Native Skia 및 fresh WASM Canvas2D에서 Print, 96 DPI, `--compat 2022`로 전체 2쪽을 측정했다. 이 호환 모드는 한컴 2020 Print에 해당한다.
- 편집본도 같은 Print 모드와 해상도를 썼다. `RHWP_FONT_PATH`에 macOS 사용자 글꼴 경로와 저장소의 등록 웹폰트 HCR Dotum과 HCR Batang 캐시를 지정했다. 캐시 식별자는 `49bf312aec309ba88c3eb612c591c2d8e28b765c156c808691850137431bb1bf`, `b3192018e3bd4da76b29b0530f71c79fb6f465a2b7cd41308bc38f9a4ae09a6c`다.
- 한컴 PDF의 Creator는 `Hwp 2020 11.0.0.9136`, Producer는 `Hancom PDF 1.3.0.550`다.

## 입력과 기준 PDF

| 구분 | 경로 | SHA-256 | 바이트 | 쪽수 |
| --- | --- | --- | --- | --- |
| 원본 HWPX | `samples/semanticist21-20261123/table-cell-notes.hwpx` | e29e01b145e5be2f301b3d6ca5129af0b6f4cd0e65b0393eaca712f3eb593aac | 8076 | 2 |
| 한컴 Print PDF | `pdf/semanticist21-20261123/table-cell-notes-hwpx-2020.pdf` | 76d3f3cfb467c31baa109c2d15992c13fb183c54364376c5244939de35c8de31 | 13131 | 2 |

## 다시 읽은 장식 문자

| 빌드 | 각주 prefix/suffix/user | 미주 prefix/suffix/user | 글머리표 | 쪽수 | 번호 ID |
| --- | --- | --- | --- | --- | --- |
| 기준 | ["&","&","&"] | ["&","&","&"] | `&` | 2 | 1 |
| 후보 | ["<","<","<"] | ["<","<","<"] | `<` | 2 | 1 |

## 편집본 대표 1쪽과 전체 RGB 차이

두 렌더러 모두 1쪽 첫 문단의 글머리표가 `&`에서 `<`로 바뀌었다. 1쪽의 각주 표기와 2쪽의 미주 표기는 같은 픽셀로 그려졌다. 각주와 미주의 구역 장식 문자는 API 재조회에서 후보가 `<`를 보존했다.

| 렌더러 | 왼쪽 기준, 오른쪽 후보 | 차이 표시 |
| --- | --- | --- |
| Native Skia | [review](table-cell-notes-lt-p1-native-review.png) | [overlay](table-cell-notes-lt-p1-native-overlay.png) |
| fresh WASM | [review](table-cell-notes-lt-p1-wasm-review.png) | [overlay](table-cell-notes-lt-p1-wasm-overlay.png) |

동일 렌더러의 두 RGB 이미지에서 세 채널 중 하나라도 다른 픽셀을 센다. 좌표 원점은 각 PNG의 왼쪽 위다. 오른쪽과 아래쪽 경계는 범위에 포함하지 않는다. Overlay의 빨강은 기준, 파랑은 후보, 보라는 양쪽 잉크가 겹친 차이다.

| 렌더러 | 쪽 | RGB 차이 픽셀 | 차이 좌표 (x0,y0,x1,y1) |
| --- | --- | --- | --- |
| Native Skia | 1 | 68 | `113,133,123,144` |
| Native Skia | 2 | 0 | `none` |
| fresh WASM | 1 | 67 | `113,133,123,144` |
| fresh WASM | 2 | 0 | `none` |

전체 차이 원문은 [edited-page-differences.tsv](edited-page-differences.tsv)에 있다.

## 원본 전체 쪽의 PDF 대조

| 빌드 | 렌더러 | 종료 | 쪽수 | 최저값 | 최저 쪽 | 90% 미만 |
| --- | --- | --- | --- | --- | --- | --- |
| 기준 | Native Skia | 0 | 2 | 100.00% | [1,2] | 없음 |
| 기준 | fresh WASM | 0 | 2 | 100.00% | [1,2] | 없음 |
| 후보 | Native Skia | 0 | 2 | 100.00% | [1,2] | 없음 |
| 후보 | fresh WASM | 0 | 2 | 100.00% | [1,2] | 없음 |

기준판과 후보판의 원본 PNG를 같은 렌더러끼리 대조했을 때 RGB 차이는 전체 0픽셀이다.

| 빌드 | 렌더러 | 전쪽 TSV 원문 | producer SHA | 쪽수 | 최저값 (%) | TSV SHA-256 | 바이트 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 기준 | Native Skia | [base/native/table-cell-notes-hwpx-2020_silhouette.tsv](base/native/table-cell-notes-hwpx-2020_silhouette.tsv) | 65f4039b159d20d40ea30e9302c62b0fb2fc2d4e | 2 | 100.00 | 75a9bab7c2e3c98ae402a8caf9e39fecf6b6081c5a8aa222f99b01cf9da24690 | 152 |
| 기준 | fresh WASM | [base/wasm/table-cell-notes-hwpx-2020_silhouette.tsv](base/wasm/table-cell-notes-hwpx-2020_silhouette.tsv) | 65f4039b159d20d40ea30e9302c62b0fb2fc2d4e | 2 | 100.00 | 75a9bab7c2e3c98ae402a8caf9e39fecf6b6081c5a8aa222f99b01cf9da24690 | 152 |
| 후보 | Native Skia | [native/table-cell-notes-hwpx-2020_silhouette.tsv](native/table-cell-notes-hwpx-2020_silhouette.tsv) | 959303ca1ecee38a14a3ef7f26c566b31da8171a | 2 | 100.00 | 75a9bab7c2e3c98ae402a8caf9e39fecf6b6081c5a8aa222f99b01cf9da24690 | 152 |
| 후보 | fresh WASM | [wasm/table-cell-notes-hwpx-2020_silhouette.tsv](wasm/table-cell-notes-hwpx-2020_silhouette.tsv) | 959303ca1ecee38a14a3ef7f26c566b31da8171a | 2 | 100.00 | 75a9bab7c2e3c98ae402a8caf9e39fecf6b6081c5a8aa222f99b01cf9da24690 | 152 |

## 빌드 신원

| 빌드 | producer SHA | 파일 | SHA-256 | 바이트 |
| --- | --- | --- | --- | --- |
| 기준 | 65f4039b159d20d40ea30e9302c62b0fb2fc2d4e | rhwp | 21b36f6a924cd35cd1d874e21931416ac9dcf192d6e68b83374871fb2292f523 | 68249472 |
| 기준 | 65f4039b159d20d40ea30e9302c62b0fb2fc2d4e | pkg/rhwp.js | aa03683d1e6f889c034f7f232f1dd3a940b32417c8f31a7136333fa1d855458d | 646389 |
| 기준 | 65f4039b159d20d40ea30e9302c62b0fb2fc2d4e | pkg/rhwp_bg.wasm | 7b1b9136de4836f668874744cf8e6b72008a5fa9333ed6664c3dc775d7fed9f2 | 29156681 |
| 후보 | 959303ca1ecee38a14a3ef7f26c566b31da8171a | rhwp | 70b54eeb53cc528886e7efa7bbaea1b68a5605967e17d21e4b06a6dc6fe5d46a | 68175840 |
| 후보 | 959303ca1ecee38a14a3ef7f26c566b31da8171a | pkg/rhwp.js | aa03683d1e6f889c034f7f232f1dd3a940b32417c8f31a7136333fa1d855458d | 646389 |
| 후보 | 959303ca1ecee38a14a3ef7f26c566b31da8171a | pkg/rhwp_bg.wasm | 59d234ca929f7401e47b18a8316976567f318c3ae3b8f65573d6c844372cf30a | 29157054 |
