# 원형 채우기 독립 Print 대조군

Issue: #7642

`radial-corner-print-contract.hwpx`는 한컴이 저장한 정상 HWPX 구조를 바탕으로 만든
6쪽 통제 입력이다. 글자/용지 속성을 보존하고 저장 줄 캐시를 제거했으며, 각 쪽의
단일 셀에 `RADIAL`, `step=50`, `stepCenter=50`, `#C8CCF8 → #FFFFFF`를 명시했다.

| 쪽 | 셀 너비 × 높이 (HWPUNIT) | 중심 x/y (%) |
| --- | --- | --- |
| 1 | 18000 × 18000 | 50 / 50 |
| 2 | 24000 × 12000 | 50 / 50 |
| 3 | 12000 × 24000 | 50 / 50 |
| 4 | 24000 × 12000 | 0 / 50 |
| 5 | 24000 × 12000 | 100 / 50 |
| 6 | 24000 × 12000 | 50 / 0 |

기준 `radial-corner-print-contract-2020.pdf`는 같은 바이트를 MCP `engine=2020`으로
한컴 `11.0.0.9136`에서 Print한 6쪽 PDF다. 실제 결과는 `pdf_print_method=0`,
`pdf_output_mode=hancom2020_pdf_driver_one_up`이며 job은
`08972b0f-ccf0-4ae8-8bbc-682250eb06e1`이다. PDF 저장/내보내기나 RHWP의 출력이 아니다.

- HWPX: 8,749바이트, SHA-256 `01884d8ea148e21fdb68194dd23c353c635903e4fc19d8b242e1efbe1d0aaf0d`
- PDF: 35,457바이트, SHA-256 `1f0a7707198e81b8bd9a93efe9e5e6a35fe3ffd9e0131ebb4851c71e9ec2d1a8`

진단 원본 `radial-gradient-contract-r3.hwpx` 및 그 Print PDF와 각각 바이트가 같다.
전쪽 Native/fresh WASM/실제 SVG 브라우저 출력의 실루엣은 모두 100%다.
96dpi 독립 PDF의 타원 path에서 얻은 중심·반경을 ±2 CSS px로 보호하고 셀 소유·내용
순서·누락·중복·포함·비겹침 검사도 유지한다. 테스트는
`tests/cases/verified_radial_print_geometry.rs`, 세부 검증은
`mydocs/working/task_m100_7642_stage1414.md`에 있다.

## 원뿔형 채우기 재현 입력

`conical-center-contract.hwpx`는 위 여섯 셀에서 채우기 유형만 `CONICAL`로 바꾼 문서다.
`Contents/header.xml`의 여섯 `type="RADIAL"`을 `type="CONICAL"`로 치환했다.
쪽별 셀 크기, 중심과 색은 위 표와 같다. 입력 SHA-256은
`0268b7dd751592d6ce6b089b4148dd4f038183f284410e652a5f1834402bcc48`이다.

저장소 루트에서 다음 명령으로 같은 쪽의 세 출력을 비교할 수 있다. 쪽 번호는 0부터 시작한다.

```sh
input=tests/fixtures/gradient/conical-center-contract.hwpx
rhwp export-png "$input" --profile print --dpi 96 --page 0 -o output/conical/png
rhwp export-svg "$input" --backend layer --profile print --page 0 -o output/conical/svg
rhwp export-pdf "$input" --backend direct --profile print --page 0 -o output/conical/first.pdf
```

v0.9.1에서 첫 쪽 정사각형 셀의 같은 가로줄을 96 DPI로 읽으면 다음처럼 갈린다.

| 좌표 (x, y) | Native PNG의 RGB | layer SVG를 librsvg로 그린 RGB |
| --- | --- | --- |
| (101, 216) | 246, 246, 253 | 226, 228, 251 |
| (201, 216) | 200, 204, 248 | 226, 228, 251 |
| (301, 216) | 246, 246, 253 | 226, 228, 251 |

SVG는 이 셀에 수직 `linearGradient`를 기록한다. Direct PDF는
`non-linear gradient fill`에서 내보내기를 중단한다. 위 수치는 두 경로의 차이를
재현하기 위한 관측값이다. 같은 입력의 한컴 2020 Print 6쪽은 0°에서 오른쪽에 원래 색, 왼쪽에 흰색을
그린다. [중심·방향별 Print, Native, WASM, layer SVG 색 측정](conical-print-measurement.md)
