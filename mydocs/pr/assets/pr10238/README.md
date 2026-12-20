# #10238 그림을 소유한 글자 모양과 아래 밑줄

2026-12-15 KST에 같은 Linux 호스트에서 측정했다. [검토 기록](../../archives/pr_10238_review.md)과 [입력·인쇄본의 SHA-256](inputs.tsv), [두 빌드의 SHA-256](builds.tsv)을 함께 확인한다.

- 기준은 `781ba14247e8e0a54d9961d6d716b13ff412e651`, 보완 소스는 `4fe3629eead3b789c8b9263185f4f55dc870f76e`다. 빌드마다 Native 실행 파일과 새로 최적화한 WASM 및 로더를 따로 고정했다.
- `scripts/visual_sweep.py --silhouette-only`로 한컴 인쇄와 Native Skia 및 Chrome Canvas 2D 출력을 비교했다. 96 DPI에서 색상 경계 보정 전 2px 실루엣 `silhouette_raw_match_percent`를 쪽별로 읽었다. [공급한 글꼴 19개](target-fonts.tsv)의 순서는 두 빌드에서 같다. [Native 쪽별 대조](supply-native.tsv)와 [WASM 쪽별 대조](supply-wasm.tsv)에 출력과 기준 인쇄 이미지 해시도 남겼다.
- 아래 표의 수치는 첫 쪽이자 문서 전체의 최저값이다. 괄호 안은 전쪽 수다. 행마다 Native와 WASM의 TSV 원본을 연결했다. 선 모양 대조본은 보완본의 반복 간격을 별도로 검증했다.

| 문서 | devel Native·WASM | 보완 Native | 보완 WASM | 인쇄 근거 |
| --- | --- | --- | --- | --- |
| GNE 입찰 공고문 HWP (7) | 97.29%·97.29% | [98.05%](current/native/gne.tsv) | [98.04%](current/wasm/gne.tsv) | 한컴 2024 |
| 서로 다른 글자 모양 HWP (1) | 92.13%·92.13% | [100.00%](current/native/qr-static-2020.tsv) | [100.00%](current/wasm/qr-static-2020.tsv) | 한컴 2020 |
| 저장 줄 정보 없는 HWPX (1) | 92.12%·92.12% | [100.00%](current/native/qr-mixed-2020.tsv) | [100.00%](current/wasm/qr-mixed-2020.tsv) | 한컴 2020 |
| 12pt·24pt 선 모양 HWPX (1) | 별도 측정 | [99.93%](current/native/qr-patterns.tsv) | [99.93%](current/wasm/qr-patterns.tsv) | 한컴 2020 |

## 원본과 직접 판독

공개 공고문은 Hwp 2018 10.0.0.10640 저장본이다. 기준은 원 기여에 포함된 [Hwp 2024 13.0.0.564의 Hancom PDF 1.3.0.404 인쇄본](../../../../pdf/issue10202/gne_bid_notice_qr_underline-2024.pdf)이다. 저장소 인쇄 감사에서 이 쌍의 상태는 `candidate`다. 기여자가 제공한 출력과 제품 정보를 근거로 삼았다. 별도로 요청한 2020 인쇄는 PDF 검증에 실패해 사용하지 않았다.

[공고문 Native 확대](gne-native-detail.png)와 [WASM 확대](gne-wasm-detail.png)에서 QR 그림 아래쪽과 검은 표 괘선을 확인했다. 파란 선은 그림 폭 끝까지 이어지고 괘선과 구분된다. 2~7쪽의 점수와 PNG는 각 출력 경로의 devel과 같다. 기여자 [Native](../issue_10202/native/gne_silhouette.tsv)·[WASM](../issue_10202/wasm/gne_silhouette.tsv)의 1쪽은 98.06%·98.05%로 이번 측정보다 각각 0.01%p 높다. 현재 공급으로 원 기여를 실행한 Native에서도 98.05%였다. 서로 다른 호스트의 차이를 밝힐 자료는 충분하지 않다.

[한컴 2020 인쇄 영수증](receipts.json)은 아래 대조본 세 쌍에 해당한다. 한컴 11.0.0.9172의 Hancom PDF 프린터에서 각 1쪽씩 인쇄했고 전처리는 없었다. 입력과 PDF의 해시를 다시 계산했으며 감사 도구는 세 쌍을 모두 `verified`로 판정했다.

1. 공고문의 그림을 이용해 [A·그림·B가 있는 HWPX](../../../../samples/issue10202/qr-mixed.hwpx)를 만들었다. 앞뒤 글자와 그림의 밑줄을 독립적으로 바꿨다. 저장 줄 정보가 없는 경우도 확인한다.
2. 한컴 2020에서 첫 대조본을 HWP로 저장했다. 첫 저장본의 SHA-256은 `c2f5b6c6710d10dc3332dce2d4c559a888f15a91fea0bbb61683f2e106d35924`이다. 이 파일은 인쇄 시 스크립트 전처리가 기록됐다. 빈 스크립트 스트림을 제외한 [정적 HWP](../../../../samples/issue10202/qr-static.hwp)를 새로 인쇄했다. 나머지 8개 스트림은 바이트까지 일치했다.
3. [12pt·24pt 대조본](../../../../samples/issue10202/qr-patterns.hwpx)으로 선 길이와 간격을 확인했다. HWPX의 DASH와 DOT는 한컴 HWP 저장 시 각각 2와 1이 된다. 출력 단계에서 같은 펜으로 해석했다. 여섯 줄 대조본의 넷째 줄에서 [반복 거리](repeat.tsv)는 인쇄 2.399px, 양쪽 출력 2.400px다.

[그림 폭에 해당하는 획 수](native-strokes.tsv)의 `pre-514/pr`은 초기 devel `514c5c68e7`과 원 기여를 합친 `55a306be42`의 제품 코드로 만든 Native 실행 파일이다. 측정 도구는 기준 작업공간에서 호출했다. 실행 파일 SHA-256은 `a42dd99da66b2204037a55955bab69ffceba0c13efb31073dfae8ce76b3ef38b`이다.

한컴 HWP에서 첫 줄의 UTF-16 위치 0·1·9에 적용되는 글자 모양은 14·9·14, 둘째 줄은 9·14·9다. 9에만 밑줄이 있다. 원 PR은 첫 두 줄에서 밑줄을 그릴 대상을 뒤바꾸고 이중선을 한 줄만 그렸다. 저장 줄 정보가 없는 HWPX에서는 그림의 밑줄이 모두 빠졌다. 두 형식의 보완본에서 그림 아래 획은 위에서부터 1·0·2·1·1·0개다. 그림만 있는 다섯째 줄과 무장식 여섯째 줄도 구별했다.

확대 그림은 공고문에서 위에서 아래로, 여섯 줄 대조본에서 왼쪽부터 읽는다. Native는 한컴 인쇄·devel·원 PR·보완본, WASM은 한컴 인쇄·devel·보완본 순서다.

| 대조본 | Native 확대 | WASM 확대 | 한컴 인쇄·출력·겹침 대조 |
| --- | --- | --- | --- |
| 공고문 | [QR 행](gne-native-detail.png) | [QR 행](gne-wasm-detail.png) | [Native](current/native/gne-review.png) · [겹침](current/native/gne-overlay.png) · [WASM](current/wasm/gne-review.png) · [겹침](current/wasm/gne-overlay.png) |
| 정적 HWP | [6개 행](qr-static-2020-native-detail.png) | [6개 행](qr-static-2020-wasm-detail.png) | [Native](current/native/qr-static-2020-review.png) · [겹침](current/native/qr-static-2020-overlay.png) · [WASM](current/wasm/qr-static-2020-review.png) · [겹침](current/wasm/qr-static-2020-overlay.png) |
| 재조판 HWPX | [6개 행](qr-mixed-2020-native-detail.png) | [6개 행](qr-mixed-2020-wasm-detail.png) | [Native](current/native/qr-mixed-2020-review.png) · [겹침](current/native/qr-mixed-2020-overlay.png) · [WASM](current/wasm/qr-mixed-2020-review.png) · [겹침](current/wasm/qr-mixed-2020-overlay.png) |

## 새 devel과의 대조

#10364의 표 셀 정렬, 삼각 글머리표와 행 묶음 컷, 되감긴 셀 그림, 너비가 다른 다단을 각각 `mapo` 1쪽, `civil-petition` 24쪽, `rowbreak` 8쪽, `unequal-columns` 1쪽으로 점검했다. [Native 34쪽](added-native.tsv)과 [브라우저 34쪽](added-wasm.tsv)의 점수와 PNG 해시가 모두 기준과 같다. 최저는 각각 99.55%와 99.87%다. #10368은 후속 기록이다.

## 정본 보호 검증

[보호 정본](../visual-protected-baseline/final.tsv)의 기록 커밋은 `9890971b6b2e45b6560fa5b9b81daf4d7066464b`다. TSV의 SHA-256 `e9996c777f1d21726fa80a527968aa73d630ed4dcf877f034e9193463ec1d9e2`는 [매니페스트](../visual-protected-baseline/manifest.json)의 `table_sha256`과 같다. 매니페스트 SHA-256은 `e13cd4965bc6cb060bdc9c42c4bc4c2369235539759568fdd124ac4b89139715`다.

[문서별 요약](protected-summary.tsv)에서 입력·독립 PDF의 SHA-256과 조판 세대, 96 DPI, 출력 경로, 쪽 번호로 대응했다. 각 빌드의 전체 TSV와 기준 이미지·생성 PNG의 해시를 실파일과 대조했다. 두 자리 공식값은 십진수로 비교하고 두 빌드의 측정 원값도 확인했다.

| 대상 | 전쪽 | 정본 하한 미달 (두 빌드 공통) | devel보다 낮은 쪽 | PNG 차이 | 누락 |
| --- | ---: | ---: | ---: | ---: | ---: |
| [Native](protected-native.tsv) | 2,632 | 430 | 0 | 0 | 0 |
| [최적화 WASM](protected-wasm.tsv) | 2,632 | 210 | 0 | 0 | 0 |

`python -m scripts.visual_sweep_review`에 두 빌드의 SHA와 측정 경로를 지정했다. [하한 조정 없이 실행한 결과](numeric-review.json)는 `re_review_required`다. 640개 모두 `below_protected_display`이고 반올림 전 수치까지 두 빌드에서 같다. 최대 차이는 시행령 13쪽 Native에서 정본 100.00%와 두 빌드의 97.27% 사이 2.73%p다. 다른 쪽의 상승으로 상쇄하지 않았다.

[등록 공급 조건](../../../verification/protected-font-supply/manifest.json)에서 지정된 파일의 해시와 허용 쌍, 제외 목록을 대조했다. 농업직업교육 보고서의 `MG.TTF`(`7a91c5c5…`)는 확보하지 못했다. 두 빌드의 두 출력 경로에 같은 `MunhwaGothicStd-Regular.otf`(`2a21cc8f1ec413efbdc5dfbc792724d14bc9345b8ab3e6e39de903ff68de9c62`)를 공급했다. 이 문서 609쪽은 두 경로에서 각각 devel과 모두 같다. 이 중 정본 미달은 Native 214쪽·WASM 191쪽이다. 해당 글꼴 파일은 커밋하지 않았다.

[Native 사전 관측](font-observation-native.tsv)과 [WASM 사전 관측](font-observation-wasm.tsv)은 각 문서 첫 쪽으로 제한했다. 두 빌드에서 파일 순서·등록·관측 기록의 해시가 각각 같았다. 공식 관측 도구로 확인된 쌍은 Native 7종·WASM 6종이다. 자동 공급 환경 차이, 지정 글꼴 부재, 첫 쪽에서의 선택 기록 부재 등은 각 행에 명시했다. 이 관측만으로 640쪽 전체의 차이가 글꼴에서 비롯됐다고 단정할 수 없다.

[대표 영역 목록](inspection.tsv)과 같은 순서로 각 문서의 점수가 가장 낮은 쪽에서 차이가 큰 부분을 확대했다. 왼쪽은 한컴 인쇄, 오른쪽은 devel이며 보완본의 해당 쪽 PNG가 devel과 같음을 별도로 확인했다. [Native](inspect-native.png)에서 흰 원의 크기와 시행령의 본문 획·글자 간격, [WASM](inspect-wasm.png)에서 시행령의 글머리표 크기 등을 확인했다. 신설된 그림 밑줄로 인한 변화는 없었다.

이번 #10238의 결정은 두 빌드의 정밀 점수·표시값·PNG가 같은 기존 미달 640건과 위 보고서의 대체 글꼴에 한정한다. 작업지시자가 이 범위를 수용했다. 새 하락·출력 차이·누락·검사 실패는 포함하지 않는다. 정본 하한과 글꼴 허용 목록은 변경하지 않았다.

행정업무운영 편람 HWPX 383쪽은 이 전쪽 실행에 포함됐다. [Native 원본 TSV](current/native/handbook-hwpx.tsv) 최저 99.97%, [WASM 원본 TSV](current/wasm/handbook-hwpx.tsv) 최저 99.96%이며 정본 하한 미달은 없다.
