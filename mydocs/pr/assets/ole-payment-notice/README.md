# 납입고지서의 OLE 미리보기에서 표를 덮는 비트맵

[문서 이슈 475](https://github.com/planet6897/rhwp-issue-docs/issues/475)는 양식 `20164935`의 1쪽에서 발생한다.
양양군 수도급수 조례 시행규칙 별지 제3호서식의 제목 아래에 납입통지서, 금액란과 영수란이
나란히 있어야 한다. 수정 전에는 그 자리에 검은 사각형이 보인다.

## 재현과 근거

원본에서 표시는 OLE의 `OlePres000`이 담당한다. 대조본은 통합 문서,
불필요한 그림과 문서 정보를 제외하고 미리보기, 본문, 개체 위치와 크기를 보존했다.
미리보기 119,192바이트의 SHA-256은
`38ed07f5eb29e04f50482eaba0b4aa06575b37d16bb1ba7b74debabe93b33c27`이다.
한컴 2024에서 이 OLE 대조본을 열면 화면에 표의 안쪽 선과 금액란이 보인다.

[초기 비트맵 구현](../../../working/archives/task_195_stage13.md)은 복사 외의 래스터 연산을 미해결로 남겼다.
[PR #7270](https://github.com/edwardkim/rhwp/pull/7270)의 통합 커밋 `5b481c8b2c`은
WMF 주석에 나뉘어 들어간 EMF를 복원한다. 이 문서에서도 주석 10개의 EMF 81,172바이트를
복원한다. [PR #10574](https://github.com/edwardkim/rhwp/pull/10574) 이후에도
`EMR_STRETCHDIBITS`는 배경과 결합하는 방법을 읽지 않고 그림을 복사한다.

미리보기 끝의 `EMR_STRETCHDIBITS`는 검은색 한 픽셀을 959×505 영역에
`SRCPAINT`로 결합한다. [MS-EMF 2.3.1.7](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-emf/89c0d808-0dea-413f-be40-2e9e51fa36ac)의
레코드 시작 기준 68바이트 위치에 있는 값은 `0x00EE0086`이다.
[GDI의 래스터 연산표](https://learn.microsoft.com/en-us/windows/win32/gdi/ternary-raster-operations)에 따르면
목적 색에 0을 비트 OR 연산하거나 모든 비트가 1인 값을 비트 AND 연산하면 목적 색이 그대로 남는다.
[MS-WMF의 비트 수 정의](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-wmf/792153f4-1e99-4ec8-93cf-d171a5f33903)에 따라
32비트 BI_RGB의 상위 바이트와 24비트 행 끝의 정렬 바이트는 색상에서 제외한다.

## 재생 경로

HWP의 OLE 컨테이너에서 복원한 EMF는 `shape_layout`에서 정한 개체 영역에 그린다.
`emf::converter::Player`가 만든 SVG를 화면에서 사용하며, `paint::metafile`의
인쇄 경로도 출력 장치 배율을 반영해 같은 변환기를 호출한다. 개체의 원점, 양식의
물리 크기, 본문 줄과 페이지 경계는 바꾸지 않았다.

파서는 `BitBltRasterOperation`을 보존한다. `StretchDIBits::preserves_destination`은
압축되지 않은 24·32비트 BI_RGB에서 전체 색상 값을 확인한다. 검은색 `SRCPAINT`와
흰색 `SRCAND`는 기존 그림이 남는 연산이므로 SVG에 새 그림을 넣지 않는다.
손상된 EMF+ 앞부분을 살릴 때 그릴 내용이 있는지, OLE 차트의 전체 프레임을 덮는
장치 비트맵이 있는지 판정할 때도 같은 조건을 쓴다. 검은색 복사, 반대 색상,
여러 색이 섞인 그림, 잘린 데이터는 이 조건을 통과하지 않는다.
임의의 두 색에 대한 비트 단위 합성은 이번 범위에 포함하지 않았다.

## 번호란과 날짜란

표가 드러난 뒤에도 SVG에서 연속 공백이 줄어 번호와 날짜를 쓸 자리가 좁았다.
[MS-EMF 2.2.5](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-emf/dd585d0a-5d7c-4034-963a-1141af836972)의
`OutputDx`는 이웃한 문자 셀의 원점 사이 거리다. ‘제’의 전진 16에 공백 여섯 개의
전진 각 5를 더하면 ‘호’는 46 논리 단위 뒤에 시작한다.

왼쪽 정렬 가로쓰기에서 이 배열을 UTF-16 코드 단위로 누적해 공백 뒤 단어의 시작점을
`tspan`에 지정한다. 원문과 공백은 보존하고 단어 안의 결합과 자간은 글꼴 처리를 따른다.
마지막에만 공백이 있는 숫자, 두 방향 전진, 글리프 인덱스, 회전 글꼴,
불완전하거나 원문과 겹치는 전진 배열은 기존 그리기 경로를 유지한다.

문자마다 원점을 지정한 초기 실험에서는 기존 보고서의 숫자 배치도 바뀌었다.
#8677의 17쪽은 95.02%에서 94.99%로, #10455의 101쪽은 96.36%에서 96.35%로
낮아졌다. 공백 뒤의 단어에만 적용한 후 두 쪽의 SVG가 모두 변경 전과 같아졌다.
대조 문서 20개의 인쇄 SVG 1,310쪽 중 7쪽이 달라졌다. 첫 실험에서 달라진 30쪽을
한컴 인쇄본과 다시 비교했을 때 Native 3쪽이 개선되고 27쪽이 유지됐다.
이 비교는 변경 범위 확인용이며 각 보고서 전체에 대한 품질 판정에는 쓰지 않았다.

## 재현 자료와 측정

원본에 들어 있는 통합 문서와 문서 속성을 공개하지 않도록 미리보기의 EMF만 꺼냈다.
그림의 바이트를 바꾸지 않고 한컴 2024에서 회색조 그림으로 삽입한
[재현본](../../../../samples/ole-payment-notice/notice-emf.hwp)과
[인쇄본](../../../../pdf/ole-payment-notice/notice-emf-hwp-2024.pdf)을 함께 제공한다.
이 PC에서는 OLE 개체와 컬러 EMF를 그대로 인쇄하면 한컴 PDF에서도 검은색으로 나왔다.
회색조 인쇄본에는 원본의 독립 한컴 2022 인쇄본과 같이 표 안쪽의 선과 글자가 보인다.

| 파일 | 크기(바이트) | SHA-256 |
|---|---:|---|
| notice-emf.hwp | 15,872 | `a1ccc499c47117f822c7234c7e7ce087d69b02aca610bd865c7f2962a84f7c86` |
| notice-emf-hwp-2024.pdf | 1,521,113 | `e704af906ade40a50ba83cad988863d4567fc15267383b641818531dd82c0414` |
| BIN0001.emf | 81,172 | `cbc50f64f6c4bc4e72871fd214057b26251da04aa305c39d81b92689d4ffdd1d` |

Hwp 2024 13.0.0.564에서 인쇄 메뉴로 Hancom PDF 1.3.0.404를 선택해 한 쪽씩 인쇄했다.
모아 찍기를 사용하지 않았고 인쇄 작업 `a19a6349-c6ee-4c75-810a-0e68f0e325c3`의 결과 해시와 대조했다.
2026-12-22에 Windows에서 `visual_sweep.py`의 Print 프로필과 `--compat 2024`,
96 DPI, 색상 경계 보정 전 2px `silhouette_raw_match_percent`를 사용했다.
공개 재현본의 기준 PDF와 두 경로의 출력은 모두 1쪽이며 1쪽 점수가 전쪽 최저값이다.
수정 전은 `71722cf49610`, 수정 후는 `93d7edd6341f`에서 측정했다.

| 경로 | 수정 전 | 수정 후 | 대표 이미지 |
|---|---:|---:|---|
| Native Skia | [41.84%](base-native.tsv) | [99.02%](native.tsv) | [수정 전](notice-emf-p001-base-native-review.png) · [비교](notice-emf-p001-native-review.png) · [겹쳐 보기](notice-emf-p001-native-overlay.png) |
| fresh WASM Canvas | [41.90%](base-wasm.tsv) | [98.97%](wasm.tsv) | [비교](notice-emf-p001-wasm-review.png) · [겹쳐 보기](notice-emf-p001-wasm-overlay.png) |

‘납입통지서’ 제목과 번호란, 주소와 성명란, 시설비와 수수료의 금액 칸, 납부 안내문,
하단의 날짜와 영수란을 대조했다. 한컴 회색조 인쇄본에서 글자와 선이 더 짙다.
오른쪽 네 번째 양식이 일부만 보이는 경계는 원본 EMF와 한컴 인쇄본에서도 같다.

### OLE 대조 결과 (참고용)

원본은 양식 식별자 `20164935`로 관리한다. 별도 대조본은 통합 문서를 빼고
`OlePres000`과 개체 배치를 유지했다. 수정 전과 수정 후 모두 원본과 대조본의
Native PNG가 바이트 단위로 일치했다. 아래 표는 대조본 1쪽과 한컴 2022 인쇄본을
`--compat 2022`로 비교한 결과다. 공식 제출 판정에는 위의 한컴 2024 인쇄본을 사용했다.

| 경로 | 수정 전 | 수정 후 |
|---|---:|---:|
| Native | [42.23%](ole-base-native.tsv) | [100.00%](ole-native.tsv) |
| fresh WASM | [42.11%](ole-base-wasm.tsv) | [99.96%](ole-wasm.tsv) |

### 공통 보호 검사

[편람 Native 383쪽 TSV](handbook-native.tsv)의 최저값은 99.97%였다.
[기여자 공통 검사](../../../../scripts/data/contributor_visual_gate.json)의 네 문서는
각각 1쪽이다. Native와 fresh WASM의 두 자리 표시값은 모두 100.00%다.

| 문서 ID | Native | fresh WASM |
|---|---|---|
| `52ee61fe7201e36b` | [TSV](common/52ee61fe7201e36b/native.tsv) · [비교](common/52ee61fe7201e36b/native-review.png) · [겹쳐 보기](common/52ee61fe7201e36b/native-overlay.png) | [TSV](common/52ee61fe7201e36b/wasm.tsv) · [비교](common/52ee61fe7201e36b/wasm-review.png) · [겹쳐 보기](common/52ee61fe7201e36b/wasm-overlay.png) |
| `59f6ab1155623bda` | [TSV](common/59f6ab1155623bda/native.tsv) · [비교](common/59f6ab1155623bda/native-review.png) · [겹쳐 보기](common/59f6ab1155623bda/native-overlay.png) | [TSV](common/59f6ab1155623bda/wasm.tsv) · [비교](common/59f6ab1155623bda/wasm-review.png) · [겹쳐 보기](common/59f6ab1155623bda/wasm-overlay.png) |
| `cdacd874b6e6ac66` | [TSV](common/cdacd874b6e6ac66/native.tsv) · [비교](common/cdacd874b6e6ac66/native-review.png) · [겹쳐 보기](common/cdacd874b6e6ac66/native-overlay.png) | [TSV](common/cdacd874b6e6ac66/wasm.tsv) · [비교](common/cdacd874b6e6ac66/wasm-review.png) · [겹쳐 보기](common/cdacd874b6e6ac66/wasm-overlay.png) |
| `d03a9dde3d5dc7ac` | [TSV](common/d03a9dde3d5dc7ac/native.tsv) · [비교](common/d03a9dde3d5dc7ac/native-review.png) · [겹쳐 보기](common/d03a9dde3d5dc7ac/native-overlay.png) | [TSV](common/d03a9dde3d5dc7ac/wasm.tsv) · [비교](common/d03a9dde3d5dc7ac/wasm-review.png) · [겹쳐 보기](common/d03a9dde3d5dc7ac/wasm-overlay.png) |
