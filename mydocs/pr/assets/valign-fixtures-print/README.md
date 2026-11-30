# 중첩 표 세로 정렬 합성 문서의 독립 한컴 Print

[#1690](https://github.com/edwardkim/rhwp/pull/1690)과 [#1712](https://github.com/edwardkim/rhwp/pull/1712)에서 다룬
[네 합성 HWPX](../../../../samples/valign_fixtures/README.txt)를 Windows Hancom 2020
`11.0.0.9172`에서 한 면에 한 쪽씩 인쇄했다. Print 방법은 0, 입력 전처리는 `none`이며 각 PDF는
595 × 841 pt 한 쪽이다. [영수증](receipts.json)에 원본 경로와 SHA-256, 보관 PDF 경로와
SHA-256, 각 작업 ID·Print 결과·다운로드 결과를 기록했다. Print에 사용한 원본의 바이트는
[고정 커밋](https://github.com/edwardkim/rhwp/tree/2f4f60fbffa1cbed1d7baa8b6d36f40f0940dee0/samples/valign_fixtures)과
일치한다.

## 위치 판독

모든 y 값은 첫 쪽의 위에서 아래로 잰 PDF pt다. `CENTERME`의 글리프 상단은 Poppler 26.07.0
`pdftotext -bbox-layout`의 `yMin`으로, 텍스트 기준선은 pypdfium2 5.13.0의
`FPDFText_GetCharOrigin`으로 구했다. 이어지는 `INNER`들은 화면에서 위에 있는 것부터 나열했다.

| 원본 | Print PDF | CENTERME 글리프 상단 | CENTERME 기준선 | INNER 기준선 | HOSTLINE 기준선 |
| --- | --- | ---: | ---: | --- | ---: |
| 가운데, 중첩 표 하나 | [PDF](centered_cell_nested_table-hwpx-2020.pdf) | 185.570 | 193.828 | 242.255, 317.173 | 445.913 |
| 가운데, 중첩 표 둘 | [PDF](cell_vcenter_multi_nested_overcount-hwpx-2020.pdf) | 200.554 | 208.812 | 242.255, 287.206, 332.157, 377.108 | 505.847 |
| 아래, 중첩 표 하나 | [PDF](cell_vbottom_nested_overcount-hwpx-2020.pdf) | 267.561 | 275.819 | 324.365, 399.284 | 445.913 |
| 가운데, under-count 가드 | [PDF](cell_vcenter_nested_undercount-hwpx-2020.pdf) | 219.014 | 227.272 | 275.819, 350.737 | 512.800 |

가운데 정렬 세 쪽에서 바깥 셀 위쪽 테두리부터 `CENTERME` 글리프 상단까지의 여백과
마지막 내부 표 아래쪽 테두리부터 바깥 셀 아래쪽 테두리까지의 여백이 약 0.14 pt 이내로 같다.
같은 바깥 셀 크기의 두 단일 중첩 표를 비교하면, 아래 정렬의 `CENTERME` 기준선이
81.991 pt 내려가고 마지막 내부 표 아래에 1.44 pt가 남는다. 두 쪽의 `HOSTLINE` 위치는
같다. 중첩 표 두 개의 `INNER1`, `INNER2`는 한 쪽에 두 번씩 나타나며 `HOSTLINE`은
네 쪽 모두 바깥 표 아래에 있다. 테두리 좌표는 PDFium의 선 경계 상자 중심에서 읽고
96 DPI 래스터 이미지에서도 위치와 순서를 확인했다.

이 표는 [기존 SVG 게이트](../../../../tools/valign_offset_gate.py)의 결과를 조사할 때
참조할 수 있다. PDF 글리프 상단과 SVG 텍스트 기준선의 의미가 다르므로, 두 출력의
텍스트 기준선을 같은 단위로 환산해 비교한다.

## 재현

저장소 루트에서 다음 명령으로 파일 형태와 Poppler 글리프 상자를 확인한다.
`pdftoppm -r 96 -png -singlefile "$pdf" /tmp/valign-print-page`로 첫 쪽을 검토할 수 있다.

```sh
python3 tools/oracle_public/verify_print_receipt_index.py --repo-root .
for pdf in mydocs/pr/assets/valign-fixtures-print/*.pdf; do
  pdfinfo "$pdf" | awk '/^(Creator|Producer|Pages|Page size):/'
  pdftotext -bbox-layout "$pdf" - | awk '/>CENTERME<|>INNER[12]<|>HOSTLINE</'
done
```

PDFium에서는 페이지의 `get_textpage()`에서 각 마커의 문자 인덱스를 찾고, 그 첫 글자의
`FPDFText_GetCharOrigin` 결과를 `page.get_height() - origin_y`로 환산한다.
테두리는 `page.get_objects(filter=[raw.FPDF_PAGEOBJ_PATH])`의 수평 선 중
바깥 셀과 내부 표의 `get_bounds()`에서 같은 위쪽 기준으로 환산한다.
[#9595](https://github.com/edwardkim/rhwp/pull/9595)의 Hancom 2020 영수증 지원이 포함된
감사기는 아래 명령에서 이 네 쌍의 Print 증거·파일 바이트를 판정한다.

```sh
python3 tools/oracle_public/audit_print_pairs.py --repo-root . \
  --receipts mydocs/pr/assets/valign-fixtures-print/receipts.json
```
